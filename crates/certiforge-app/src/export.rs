use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use anyhow::{Context, Result, ensure};
use certiforge_core::{
    BatchIssue, BatchOptions, BatchPhase, BatchProgress, BatchResult, ConflictPolicy, Dataset,
    JobControl, Planner, ProjectPackage, ValidationOptions, ValidationReport,
    run_batch_with_progress, validate_rows,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct ExportInput {
    pub package: ProjectPackage,
    pub data: Dataset,
    pub source_directory: PathBuf,
    pub skipped: usize,
}

impl ExportInput {
    fn validation(&self) -> Result<ValidationReport> {
        let planner = Planner::new(&self.package, &self.source_directory)?;
        validate_rows(&planner, &self.data, ValidationOptions::default())
    }

    pub fn inspect(&self, output: Option<&Path>) -> Result<ExportPreview> {
        let report = self.validation()?;
        let names: Vec<_> = report
            .rows
            .iter()
            .filter_map(|row| row.planned_name.clone())
            .collect();
        let conflicts = match output {
            Some(output) => count_conflicts(output, &report, &self.package)?,
            None => 0,
        };
        let issues = report
            .rows
            .iter()
            .filter(|row| row.export_sequence.is_none())
            .flat_map(|row| &row.issues)
            .take(3)
            .cloned()
            .collect();
        Ok(ExportPreview {
            ready: names.len(),
            excluded: report.error + report.skipped + self.skipped,
            names: names.into_iter().take(3).collect(),
            conflicts,
            issues,
        })
    }
}

fn count_conflicts(
    output: &Path,
    report: &ValidationReport,
    package: &ProjectPackage,
) -> Result<usize> {
    if !output.try_exists()? {
        return Ok(0);
    }
    let occupied = std::fs::read_dir(output)?
        .map(|entry| entry.map(|file| file.file_name().to_string_lossy().to_lowercase()))
        .collect::<std::io::Result<HashSet<_>>>()?;
    let export = &package.project.export;
    let pdfs = report
        .rows
        .iter()
        .filter(|row| {
            row.planned_name
                .as_ref()
                .is_some_and(|name| occupied.contains(&name.to_lowercase()))
        })
        .count();
    Ok(pdfs
        + usize::from(export.combine_pdf && occupied.contains("gabungan.pdf"))
        + usize::from(export.create_zip && occupied.contains("sertifikat.zip"))
        + usize::from(occupied.contains("laporan-ekspor.csv")))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreview {
    ready: usize,
    excluded: usize,
    names: Vec<String>,
    conflicts: usize,
    issues: Vec<String>,
}

#[derive(Clone, Default)]
pub struct ExportJobs(Arc<Mutex<Option<Job>>>);

struct Snapshot {
    input: ExportInput,
    report: ValidationReport,
    output: PathBuf,
    options: BatchOptions,
}

struct Job {
    id: Uuid,
    snapshot: Arc<Snapshot>,
    control: Arc<JobControl>,
    progress: BatchProgress,
    started: Instant,
    paused: bool,
    cancelling: bool,
    result: Option<BatchResult>,
    error: Option<String>,
    active: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportAction {
    Pause,
    Resume,
    Cancel,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RetryMode {
    Failed,
    Pending,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportStatus {
    pub id: String,
    phase: BatchPhase,
    done: usize,
    total: usize,
    failed: usize,
    elapsed_seconds: u64,
    pub active: bool,
    paused: bool,
    cancelling: bool,
    folder: PathBuf,
    pub result: Option<ExportResult>,
    pub error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub succeeded: usize,
    failed: usize,
    skipped: usize,
    cancelled: bool,
    retryable: usize,
    pending: usize,
    report_path: Option<PathBuf>,
    made_zip: bool,
    made_combined: bool,
    issues: Vec<BatchIssue>,
    artifact_errors: Vec<String>,
}

impl ExportJobs {
    fn lock(&self) -> Result<MutexGuard<'_, Option<Job>>> {
        self.0
            .lock()
            .map_err(|_| anyhow::anyhow!("status ekspor tidak tersedia"))
    }

    pub fn start(
        &self,
        input: ExportInput,
        output: PathBuf,
        conflict: ConflictPolicy,
        confirmed: bool,
    ) -> Result<ExportStatus> {
        ensure!(
            output.is_absolute() && output.is_dir(),
            "pilih folder tujuan yang ada"
        );
        let output = output.canonicalize()?;
        let report = input.validation()?;
        ensure!(
            report.ready + report.warning > 0,
            "belum ada baris yang siap diekspor"
        );
        ensure!(
            confirmed || count_conflicts(&output, &report, &input.package)? == 0,
            "folder berisi berkas tujuan; konfirmasikan kebijakan bentrok"
        );
        let options = BatchOptions {
            zip: input.package.project.export.create_zip,
            combine: input.package.project.export.combine_pdf,
            conflict,
            rows: None,
            previous: None,
            reject_conflicts: !confirmed,
        };
        self.spawn(
            Arc::new(Snapshot {
                input,
                report,
                output,
                options,
            }),
            None,
            None,
        )
    }

    pub fn retry(&self, id: &str, mode: RetryMode) -> Result<ExportStatus> {
        let (snapshot, rows, previous) = {
            let guard = self.lock()?;
            let job = guard
                .as_ref()
                .filter(|job| job.id.to_string() == id)
                .context("ekspor tidak ditemukan")?;
            ensure!(!job.active, "ekspor masih berjalan");
            let result = job.result.as_ref().context("hasil ekspor belum tersedia")?;
            let rows = match mode {
                RetryMode::Failed => result.failed_rows.clone(),
                RetryMode::Pending => result.pending_rows.clone(),
            };
            (job.snapshot.clone(), rows, result.clone())
        };
        ensure!(!rows.is_empty(), "tidak ada baris untuk dilanjutkan");
        self.spawn(snapshot, Some(rows), Some(previous))
    }

    fn spawn(
        &self,
        snapshot: Arc<Snapshot>,
        rows: Option<Vec<u32>>,
        previous: Option<BatchResult>,
    ) -> Result<ExportStatus> {
        let mut slot = self.lock()?;
        ensure!(
            !slot.as_ref().is_some_and(|job| job.active),
            "tunggu ekspor sebelumnya selesai"
        );
        let id = Uuid::new_v4();
        let control = Arc::new(JobControl::default());
        let retrying = rows.is_some();
        let total = rows.as_ref().map_or(snapshot.report.rows.len(), Vec::len);
        *slot = Some(Job {
            id,
            snapshot: snapshot.clone(),
            control: control.clone(),
            paused: false,
            cancelling: false,
            active: true,
            started: Instant::now(),
            result: None,
            error: None,
            progress: BatchProgress {
                phase: BatchPhase::Preparing,
                total,
                done: 0,
                failed: 0,
            },
        });
        let response = slot.as_ref().context("ekspor tidak tersedia")?.status();
        let jobs = self.clone();
        let started = std::thread::Builder::new()
            .name("certiforge-export".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                    || -> Result<BatchResult> {
                        let planner = Planner::new(
                            &snapshot.input.package,
                            &snapshot.input.source_directory,
                        )?;
                        let options = BatchOptions {
                            rows,
                            previous,
                            reject_conflicts: !retrying && snapshot.options.reject_conflicts,
                            ..snapshot.options.clone()
                        };
                        let mut result = run_batch_with_progress(
                            &planner,
                            &snapshot.input.data,
                            &snapshot.report,
                            &snapshot.output,
                            &options,
                            &control,
                            |progress| {
                                if let Ok(mut slot) = jobs.lock()
                                    && let Some(job) = slot.as_mut().filter(|job| job.id == id)
                                {
                                    job.progress = progress;
                                }
                            },
                        )?;
                        if !retrying {
                            result.skipped += snapshot.input.skipped;
                        }
                        Ok(result)
                    },
                ))
                .unwrap_or_else(|_| Err(anyhow::anyhow!("mesin ekspor berhenti mendadak")));
                if let Ok(mut slot) = jobs.lock()
                    && let Some(job) = slot.as_mut().filter(|job| job.id == id)
                {
                    job.active = false;
                    job.paused = false;
                    match result {
                        Ok(result) => {
                            job.progress.done = job.progress.total;
                            job.result = Some(result);
                        }
                        Err(error) => job.error = Some(format!("{error:#}")),
                    }
                }
            });
        if let Err(error) = started {
            *slot = None;
            return Err(error.into());
        }
        Ok(response)
    }

    pub fn status(&self, id: &str) -> Result<ExportStatus> {
        let slot = self.lock()?;
        Ok(slot
            .as_ref()
            .filter(|job| job.id.to_string() == id)
            .context("ekspor tidak ditemukan")?
            .status())
    }

    pub fn is_active(&self) -> bool {
        self.lock()
            .is_ok_and(|slot| slot.as_ref().is_some_and(|job| job.active))
    }

    pub fn control(&self, id: &str, action: ExportAction) -> Result<ExportStatus> {
        let mut slot = self.lock()?;
        let job = slot
            .as_mut()
            .filter(|job| job.id.to_string() == id)
            .context("ekspor tidak ditemukan")?;
        if job.active && !job.cancelling {
            match action {
                ExportAction::Pause => {
                    job.control.pause(true);
                    job.paused = true;
                }
                ExportAction::Resume => {
                    job.control.pause(false);
                    job.paused = false;
                }
                ExportAction::Cancel => {
                    job.control.cancel();
                    job.cancelling = true;
                    job.paused = false;
                }
            }
        }
        Ok(job.status())
    }

    pub fn reveal(&self, id: &str, report: bool) -> Result<()> {
        let current = self.status(id)?;
        let folder = if report {
            current
                .result
                .and_then(|result| result.report_path)
                .context("laporan ekspor belum tersedia")?
        } else {
            current.folder
        };
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            // Explorer can select the CSV without opening a spreadsheet application.
            let path = folder.to_string_lossy();
            let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
            let mut explorer = std::process::Command::new("explorer.exe");
            if report {
                explorer.arg("/select,");
            }
            explorer.arg(path).creation_flags(0x08000000).spawn()?;
        }
        #[cfg(not(target_os = "windows"))]
        std::process::Command::new("xdg-open").arg(folder).spawn()?;
        Ok(())
    }
}

impl Job {
    fn status(&self) -> ExportStatus {
        ExportStatus {
            id: self.id.to_string(),
            phase: self.progress.phase,
            done: self.progress.done,
            total: self.progress.total,
            failed: self.progress.failed,
            elapsed_seconds: self.started.elapsed().as_secs(),
            active: self.active,
            paused: self.paused,
            cancelling: self.cancelling,
            folder: self.snapshot.output.clone(),
            error: self.error.clone(),
            result: self.result.as_ref().map(|result| ExportResult {
                succeeded: result.succeeded,
                failed: result.failed,
                skipped: result.skipped,
                cancelled: result.cancelled,
                retryable: result.failed_rows.len(),
                pending: result.pending_rows.len(),
                report_path: result.report_path.clone(),
                made_zip: result.made_zip,
                made_combined: result.made_combined,
                issues: result.issues.clone(),
                artifact_errors: result.artifact_errors.clone(),
            }),
        }
    }
}
