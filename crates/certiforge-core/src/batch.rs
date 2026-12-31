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

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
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
    pub fn is_cancelled(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .cancelled
    }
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

#[derive(Debug, Default, Clone)]
pub struct BatchOptions {
    pub zip: bool,
    pub combine: bool,
    pub conflict: ConflictPolicy,
    pub rows: Option<Vec<u32>>,
    pub previous: Option<BatchResult>,
    pub reject_conflicts: bool,
}

#[derive(Debug, Default, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BatchResult {
    pub succeeded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub cancelled: bool,
    pub pdf_bytes: u64,
    pub output: Vec<PathBuf>,
    pub failed_rows: Vec<u32>,
    pub pending_rows: Vec<u32>,
    pub report_path: Option<PathBuf>,
    pub made_zip: bool,
    pub made_combined: bool,
    pub issues: Vec<BatchIssue>,
    pub artifact_errors: Vec<String>,
    #[serde(skip)]
    records: BTreeRecords,
    #[serde(skip)]
    directory: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchIssue {
    pub row: u32,
    pub filename: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BatchPhase {
    Preparing,
    Writing,
    Combining,
    Archiving,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchProgress {
    pub phase: BatchPhase,
    pub done: usize,
    pub total: usize,
    pub failed: usize,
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

fn destination(
    directory: &Path,
    name: &str,
    occupied: &HashMap<String, String>,
    conflict: ConflictPolicy,
) -> Option<(PathBuf, bool)> {
    match (occupied.get(&name.to_lowercase()), conflict) {
        (Some(_), ConflictPolicy::Skip) => None,
        (Some(existing), ConflictPolicy::Overwrite) => Some((directory.join(existing), true)),
        (Some(_), ConflictPolicy::Rename) => {
            Some((directory.join(unique_name(name, occupied)), false))
        }
        (None, _) => Some((directory.join(name), false)),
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
    run_batch_with_progress(planner, data, report, directory, options, control, |_| {})
}

pub fn run_batch_with_progress(
    planner: &Planner<'_>,
    data: &Dataset,
    report: &ValidationReport,
    directory: &Path,
    options: &BatchOptions,
    control: &JobControl,
    mut progress: impl FnMut(BatchProgress),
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
    if options.reject_conflicts {
        let conflict = |name: &str| occupied.contains_key(&name.to_lowercase());
        ensure!(
            !report
                .rows
                .iter()
                .filter_map(|row| row.planned_name.as_deref())
                .any(conflict)
                && !conflict(REPORT)
                && !(options.zip && conflict(ARCHIVE))
                && !(options.combine && conflict(COMBINED)),
            "folder berisi berkas tujuan baru; periksa dan konfirmasikan lagi"
        );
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
    let mut result = BatchResult::default();
    let mut records = BTreeRecords::default();
    if let Some(previous) = &options.previous {
        ensure!(
            previous.directory == directory,
            "laporan ekspor sebelumnya berasal dari folder yang berbeda"
        );
        records = previous.records.clone();
        result.failed_rows = previous
            .failed_rows
            .iter()
            .copied()
            .filter(|row| !selected(*row))
            .collect();
        result.pending_rows = previous
            .pending_rows
            .iter()
            .copied()
            .filter(|row| !selected(*row))
            .collect();
    }
    let mut work = Vec::new();
    let total = report.rows.iter().filter(|row| selected(row.row)).count();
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
    let publish = |phase, result: &BatchResult, callback: &mut dyn FnMut(BatchProgress)| {
        callback(BatchProgress {
            phase,
            total,
            done: result.succeeded + result.skipped + result.failed,
            failed: result.failed,
        });
    };
    publish(BatchPhase::Preparing, &result, &mut progress);
    if !work.is_empty() && !control.is_cancelled() {
        let mut bytes = 0u64;
        let sample = work.len().min(3);
        for row in work.iter().take(sample) {
            if !control.running() {
                break;
            }
            if let Ok(bytes_for_row) = planner
                .plan(data, &data.rows[row.index], row.sequence)
                .and_then(|(_, page)| KrillaBackend.render(&[page]))
            {
                bytes += bytes_for_row.len() as u64;
            }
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
    publish(BatchPhase::Writing, &result, &mut progress);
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
                        result.failed_rows.push(row.source);
                        records.insert(row.source, row.name.clone(), "gagal", format!("{error:#}"));
                    }
                },
                Err(error) => {
                    io_failures = 0;
                    result.failed += 1;
                    result.failed_rows.push(row.source);
                    records.insert(row.source, row.name.clone(), "gagal", format!("{error:#}"));
                }
            }
            publish(BatchPhase::Writing, &result, &mut progress);
        }
    }
    result.cancelled = control.is_cancelled();
    for row in &work {
        if !records.rows.contains_key(&row.source) {
            let failed = !result.cancelled;
            if failed {
                result.failed += 1;
                result.failed_rows.push(row.source);
            } else {
                result.skipped += 1;
                result.pending_rows.push(row.source);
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
    let report_destination = options
        .previous
        .as_ref()
        .and_then(|previous| previous.report_path.clone())
        .map(|path| (path, true))
        .or_else(|| destination(&directory, REPORT, &occupied, options.conflict));
    if let Some((path, overwrite)) = report_destination {
        match atomic_write(&path, overwrite, |file| records.write(file)) {
            Ok(()) => result.report_path = Some(path),
            Err(error) => result.artifact_errors.push(format!("{REPORT}: {error:#}")),
        }
    }
    result.issues = records
        .rows
        .iter()
        .filter(|(_, (_, status, _))| *status == "gagal")
        .take(200)
        .map(|(row, (filename, _, message))| BatchIssue {
            row: *row,
            filename: filename.clone(),
            message: message.clone(),
        })
        .collect();
    let successful = |row| {
        records
            .rows
            .get(&row)
            .filter(|(_, status, _)| *status == "berhasil")
    };
    let completed: Vec<_> = report
        .rows
        .iter()
        .filter_map(|row| successful(row.row).map(|(name, _, _)| directory.join(name)))
        .collect();
    let mut combined = None;
    if options.combine
        && !result.cancelled
        && let Some((path, overwrite)) =
            destination(&directory, COMBINED, &occupied, options.conflict)
    {
        publish(BatchPhase::Combining, &result, &mut progress);
        let writing = (|| -> Result<bool> {
            let mut pages = Vec::new();
            for (row, entry) in data.rows.iter().zip(&report.rows) {
                if !control.running() {
                    return Ok(false);
                }
                if successful(entry.row).is_some()
                    && let Some(sequence) = entry.export_sequence
                {
                    let (_, page) = planner.plan(data, row, sequence)?;
                    pages.push(page);
                }
            }
            if pages.is_empty() {
                return Ok(false);
            }
            let bytes = KrillaBackend.render(&pages)?;
            if control.running() {
                atomic_write(&path, overwrite, |file| Ok(file.write_all(&bytes)?))?;
                return Ok(true);
            }
            Ok(false)
        })();
        match writing {
            Ok(true) => {
                result.made_combined = true;
                combined = Some(path);
            }
            Ok(false) => {}
            Err(error) => result
                .artifact_errors
                .push(format!("{COMBINED}: {error:#}")),
        }
        result.cancelled = control.is_cancelled();
    }
    if options.zip
        && !result.cancelled
        && let Some((archive, overwrite)) =
            destination(&directory, ARCHIVE, &occupied, options.conflict)
    {
        publish(BatchPhase::Archiving, &result, &mut progress);
        let writing = atomic_write(&archive, overwrite, |file| {
            let mut zip = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for path in completed
                .iter()
                .chain(result.report_path.iter())
                .chain(combined.iter())
            {
                ensure!(control.running(), "ekspor dibatalkan");
                zip.start_file(
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .context("nama arsip tidak valid")?,
                    options,
                )?;
                io::copy(&mut File::open(path)?, &mut zip)?;
            }
            zip.finish()?;
            ensure!(control.running(), "ekspor dibatalkan");
            Ok(())
        });
        result.cancelled = control.is_cancelled();
        if !result.cancelled {
            match writing {
                Ok(()) => result.made_zip = true,
                Err(error) => result.artifact_errors.push(format!("{ARCHIVE}: {error:#}")),
            }
        }
    }
    result.records = records;
    result.directory = directory;
    Ok(result)
}

#[derive(Debug, Default, Clone)]
struct BTreeRecords {
    rows: std::collections::BTreeMap<u32, (String, &'static str, String)>,
}

impl BTreeRecords {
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
