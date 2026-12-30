use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};

use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde::Serialize;
use tempfile::NamedTempFile;
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::tokens::{neutralize_csv, with_pdf_suffix};
use crate::{Dataset, KrillaBackend, PdfBackend, Planner};

const REPORT: &str = "laporan-ekspor.csv";
const COMBINED: &str = "gabungan.pdf";
const ARCHIVE: &str = "sertifikat.zip";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RowStatus {
    Ready,
    Warning,
    Error,
    Skipped,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowValidation {
    pub row: u32,
    pub status: RowStatus,
    pub export_sequence: Option<u32>,
    pub planned_name: Option<String>,
    pub issues: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct ValidationReport {
    pub ready: usize,
    pub warning: usize,
    pub error: usize,
    pub skipped: usize,
    pub rows: Vec<RowValidation>,
}

#[derive(Default)]
pub struct ValidationOptions<'a> {
    pub duplicate_column: Option<&'a str>,
    pub skip_duplicates: bool,
}

pub fn validate_rows(
    planner: &Planner<'_>,
    dataset: &Dataset,
    options: ValidationOptions<'_>,
) -> Result<ValidationReport> {
    let mut report = ValidationReport::default();
    let mut sequence = 0u32;
    let mut seen = std::collections::HashSet::new();
    let duplicate_index = if let Some(column) = options.duplicate_column {
        Some(
            dataset
                .headers
                .iter()
                .position(|header| header.eq_ignore_ascii_case(column))
                .with_context(|| format!("kolom duplikat tidak ditemukan: {column}"))?,
        )
    } else {
        None
    };
    let mut used = HashMap::new();
    used.insert(COMBINED.to_owned(), COMBINED.to_owned());
    for row in &dataset.rows {
        let duplicate = duplicate_index
            .and_then(|index| row.values.get(index))
            .map(|value| value.trim().to_lowercase())
            .is_some_and(|value| !value.is_empty() && !seen.insert(value));
        let result = if duplicate && options.skip_duplicates {
            report.skipped += 1;
            RowValidation {
                row: row.index,
                status: RowStatus::Skipped,
                export_sequence: None,
                planned_name: None,
                issues: vec!["nilai kunci duplikat".into()],
            }
        } else {
            match planner.plan(dataset, row, sequence) {
                Ok((name, plan)) => {
                    let mut issues = plan.warnings;
                    if duplicate {
                        issues.push("nilai kunci duplikat".into());
                    }
                    let status = if issues.is_empty() {
                        report.ready += 1;
                        RowStatus::Ready
                    } else {
                        report.warning += 1;
                        RowStatus::Warning
                    };
                    let name = unique_name(&name, &used);
                    used.insert(name.to_lowercase(), name.clone());
                    let result = RowValidation {
                        row: row.index,
                        status,
                        export_sequence: Some(sequence),
                        planned_name: Some(name),
                        issues,
                    };
                    sequence += 1;
                    result
                }
                Err(error) => {
                    report.error += 1;
                    RowValidation {
                        row: row.index,
                        status: RowStatus::Error,
                        export_sequence: None,
                        planned_name: None,
                        issues: vec![format!("{error:#}")],
                    }
                }
            }
        };
        report.rows.push(result);
    }
    Ok(report)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    #[default]
    Rename,
    Overwrite,
    Skip,
}

#[derive(Default)]
struct JobState {
    paused: bool,
    cancelled: bool,
}

#[derive(Default)]
pub struct JobControl {
    state: Mutex<JobState>,
    changed: Condvar,
}

impl JobControl {
    pub fn pause(&self, paused: bool) {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .paused = paused;
        self.changed.notify_all();
    }

    pub fn cancel(&self) {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .cancelled = true;
        self.changed.notify_all();
    }

    fn running(&self) -> bool {
        let guard = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let guard = self
            .changed
            .wait_while(guard, |state| state.paused && !state.cancelled)
            .unwrap_or_else(|error| error.into_inner());
        !guard.cancelled
    }
}

#[derive(Debug, Default)]
pub struct BatchOptions {
    pub zip: bool,
    pub combine: bool,
    pub conflict: ConflictPolicy,
    pub rows: Option<Vec<u32>>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchResult {
    pub succeeded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub cancelled: bool,
    pub pdf_bytes: u64,
    pub output: Vec<PathBuf>,
}

fn unique_name(name: &str, occupied: &HashMap<String, String>) -> String {
    if !occupied.contains_key(&name.to_lowercase()) {
        return name.into();
    }
    let stem = name.strip_suffix(".pdf").unwrap_or(name);
    let mut index = 2;
    loop {
        let candidate = with_pdf_suffix(stem, &format!("_{index}"));
        if !occupied.contains_key(&candidate.to_lowercase()) {
            return candidate;
        }
        index += 1;
    }
}

pub fn atomic_write(
    path: &Path,
    overwrite: bool,
    write: impl FnOnce(&mut File) -> Result<()>,
) -> Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temp = tempfile::Builder::new()
        .prefix(".certiforge-")
        .suffix(".part")
        .tempfile_in(parent)?;
    write(temp.as_file_mut())?;
    temp.as_file_mut().sync_all()?;
    commit_file(temp, path, overwrite)
}

fn commit_file(temp: NamedTempFile, path: &Path, overwrite: bool) -> Result<()> {
    let result = if overwrite {
        temp.persist(path)
    } else {
        temp.persist_noclobber(path)
    };
    result
        .map_err(|error| error.error)
        .with_context(|| format!("gagal menyimpan {}", path.display()))?;
    Ok(())
}

struct ExportRow {
    index: usize,
    source: u32,
    sequence: u32,
    name: String,
    overwrite: bool,
}

pub fn run_batch(
    planner: &Planner<'_>,
    data: &Dataset,
    report: &ValidationReport,
    directory: &Path,
    options: &BatchOptions,
    control: &JobControl,
) -> Result<BatchResult> {
    ensure!(
        data.rows.len() == report.rows.len()
            && data
                .rows
                .iter()
                .zip(&report.rows)
                .all(|(row, check)| row.index == check.row),
        "laporan validasi tidak cocok dengan dataset"
    );
    fs::create_dir_all(directory)?;
    let directory = directory.canonicalize()?;
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join(".certiforge.lock"))?;
    lock.try_lock()
        .context("folder keluaran sedang dipakai ekspor lain")?;
    let mut occupied = HashMap::new();
    for entry in fs::read_dir(&directory)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        occupied.insert(name.to_lowercase(), name);
    }
    let selected_rows = options
        .rows
        .as_ref()
        .map(|rows| rows.iter().copied().collect::<HashSet<_>>());
    let selected = |row: u32| {
        selected_rows
            .as_ref()
            .is_none_or(|rows| rows.contains(&row))
    };
    let mut records = BTreeRecords::new();
    let mut result = BatchResult::default();
    let mut work = Vec::new();
    // Reserve all planned names so a rename cannot take a later row's stable name.
    let mut used = occupied.clone();
    for entry in &report.rows {
        if let Some(name) = &entry.planned_name {
            used.insert(name.to_lowercase(), name.clone());
        }
    }
    for (index, entry) in report
        .rows
        .iter()
        .enumerate()
        .filter(|(_, entry)| selected(entry.row))
    {
        let Some(sequence) = entry.export_sequence else {
            let failed = entry.status == RowStatus::Error;
            if failed {
                result.failed += 1;
            } else {
                result.skipped += 1;
            }
            records.insert(
                entry.row,
                String::new(),
                if failed { "gagal" } else { "dilewati" },
                entry.issues.join("; "),
            );
            continue;
        };
        let Some(name) = &entry.planned_name else {
            continue;
        };
        let existing = occupied.get(&name.to_lowercase());
        if existing.is_some() && options.conflict == ConflictPolicy::Skip {
            records.insert(
                entry.row,
                name.clone(),
                "dilewati",
                "berkas sudah ada".into(),
            );
            result.skipped += 1;
            continue;
        }
        let overwrite = existing.is_some() && options.conflict == ConflictPolicy::Overwrite;
        let name = if let Some(existing) = existing {
            if overwrite {
                existing.clone()
            } else {
                unique_name(name, &used)
            }
        } else {
            name.clone()
        };
        used.insert(name.to_lowercase(), name.clone());
        work.push(ExportRow {
            index,
            source: entry.row,
            sequence,
            name,
            overwrite,
        });
    }
    if !work.is_empty() {
        let mut bytes = 0u64;
        let sample = work.len().min(3);
        for row in work.iter().take(sample) {
            let (_, page) = planner.plan(data, &data.rows[row.index], row.sequence)?;
            bytes += KrillaBackend.render(&[page])?.len() as u64;
        }
        let copies = 1 + u64::from(options.zip) + u64::from(options.combine);
        let estimate = (bytes / sample as u64) * work.len() as u64 * copies * 12 / 10;
        ensure!(
            fs2::available_space(&directory)? >= estimate,
            "ruang disk tidak cukup untuk perkiraan ekspor"
        );
    }
    let mut io_failures = 0;
    let mut interrupted = false;
    for chunk in work.chunks(8) {
        if interrupted || !control.running() {
            break;
        }
        let rendered: Vec<_> = chunk
            .par_iter()
            .map(|row| {
                let (_, page) = planner.plan(data, &data.rows[row.index], row.sequence)?;
                KrillaBackend.render(&[page])
            })
            .collect();
        for (row, rendered) in chunk.iter().zip(rendered) {
            if !control.running() || io_failures >= 3 {
                interrupted = true;
                break;
            }
            let path = directory.join(&row.name);
            match rendered {
                Ok(bytes) => match atomic_write(&path, row.overwrite, |file| {
                    Ok(file.write_all(&bytes)?)
                }) {
                    Ok(()) => {
                        io_failures = 0;
                        result.succeeded += 1;
                        result.pdf_bytes += bytes.len() as u64;
                        result.output.push(path);
                        records.insert(
                            row.source,
                            row.name.clone(),
                            "berhasil",
                            report.rows[row.index].issues.join("; "),
                        );
                    }
                    Err(error) => {
                        io_failures += 1;
                        result.failed += 1;
                        records.insert(row.source, row.name.clone(), "gagal", format!("{error:#}"));
                    }
                },
                Err(error) => {
                    io_failures = 0;
                    result.failed += 1;
                    records.insert(row.source, row.name.clone(), "gagal", format!("{error:#}"));
                }
            }
        }
    }
    result.cancelled = !control.running();
    for row in &work {
        if !records.rows.contains_key(&row.source) {
            let failed = !result.cancelled;
            if failed {
                result.failed += 1;
            } else {
                result.skipped += 1;
            }
            records.insert(
                row.source,
                row.name.clone(),
                if failed { "gagal" } else { "dilewati" },
                if failed {
                    "ekspor berhenti setelah tiga kegagalan I/O"
                } else {
                    "ekspor dibatalkan"
                }
                .into(),
            );
        }
    }
    let report_file = directory.join(REPORT);
    atomic_write(&report_file, true, |file| records.write(file))?;
    let combined = directory.join(COMBINED);
    let mut combined_written = false;
    if options.combine && !result.cancelled {
        let mut pages = Vec::new();
        for (row, entry) in data.rows.iter().zip(&report.rows) {
            if let Some(sequence) = entry.export_sequence {
                // Combine the full validation snapshot, including rows outside a retry subset.
                let (_, page) = planner.plan(data, row, sequence)?;
                pages.push(page);
            }
        }
        if !pages.is_empty() {
            let bytes = KrillaBackend.render(&pages)?;
            atomic_write(&combined, true, |file| Ok(file.write_all(&bytes)?))?;
            combined_written = true;
        }
    }
    if options.zip && !result.cancelled {
        atomic_write(&directory.join(ARCHIVE), true, |file| {
            let mut zip = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for path in result
                .output
                .iter()
                .chain(std::iter::once(&report_file))
                .chain(combined_written.then_some(&combined))
            {
                zip.start_file(
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .context("nama arsip tidak valid")?,
                    options,
                )?;
                io::copy(&mut File::open(path)?, &mut zip)?;
            }
            zip.finish()?;
            Ok(())
        })?;
    }
    Ok(result)
}

struct BTreeRecords {
    rows: std::collections::BTreeMap<u32, (String, &'static str, String)>,
}

impl BTreeRecords {
    fn new() -> Self {
        Self {
            rows: std::collections::BTreeMap::new(),
        }
    }

    fn insert(&mut self, index: u32, filename: String, status: &'static str, message: String) {
        self.rows.insert(index, (filename, status, message));
    }

    fn write(&self, file: &mut File) -> Result<()> {
        file.write_all(&[0xef, 0xbb, 0xbf])?;
        let mut writer = csv::Writer::from_writer(file);
        writer.write_record(["baris", "nama_berkas", "status", "pesan"])?;
        for (row, (filename, status, message)) in &self.rows {
            writer.write_record([
                row.to_string(),
                neutralize_csv(filename),
                (*status).into(),
                neutralize_csv(message),
            ])?;
        }
        writer.flush()?;
        Ok(())
    }
}
