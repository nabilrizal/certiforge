use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result, ensure};
use certiforge_core::{
    Background, BatchOptions, ConflictPolicy, Dataset, JobControl, KrillaBackend, MAX_ROWS,
    PdfBackend, Planner, ProjectPackage, Template, ValidationOptions, atomic_write, load_data,
    raster_pdf, read_bounded, read_ckproj, run_batch, validate_rows, write_ckproj,
};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::json;

#[derive(Parser)]
#[command(version, about = "Generator sertifikat dan dokumen massal offline")]
struct App {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Buat proyek .ckproj dari template demo atau JSON
    Init {
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        template: Option<PathBuf>,
        #[arg(long)]
        background: Option<PathBuf>,
    },
    /// Tulis template demo sebagai JSON untuk diedit
    Template {
        #[arg(long)]
        out: PathBuf,
    },
    /// Periksa pemetaan, bidang, dan nama berkas per baris
    Validate {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        json: bool,
    },
    /// Ekspor PDF per baris dan laporan CSV
    Generate {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, conflicts_with = "no_zip")]
        zip: bool,
        #[arg(long)]
        no_zip: bool,
        #[arg(long)]
        combine: bool,
        #[arg(long, value_enum, default_value = "rename")]
        conflict: Conflict,
        #[arg(long, conflicts_with = "row")]
        limit: Option<usize>,
        /// Nomor baris sumber untuk diekspor ulang. Dapat diulang.
        #[arg(long)]
        row: Vec<u32>,
    },
    /// Rasterisasi PDF final dari satu baris sumber ke PNG
    Preview {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        row: u32,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 144)]
        dpi: u32,
    },
    /// Ukur waktu dan ukuran ekspor N dokumen
    Bench {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        rows: usize,
    },
}

#[derive(Args)]
struct Input {
    #[arg(long)]
    project: PathBuf,
    #[arg(long)]
    data: PathBuf,
    #[arg(long)]
    sheet: Option<String>,
    #[arg(long)]
    encoding: Option<String>,
    #[arg(long)]
    delimiter: Option<char>,
    #[arg(long)]
    header_row: Option<usize>,
    #[arg(long)]
    no_header: bool,
    #[arg(long)]
    duplicate_column: Option<String>,
    #[arg(long, requires = "duplicate_column")]
    skip_duplicates: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Conflict {
    Rename,
    Overwrite,
    Skip,
}

impl From<Conflict> for ConflictPolicy {
    fn from(value: Conflict) -> Self {
        match value {
            Conflict::Rename => Self::Rename,
            Conflict::Overwrite => Self::Overwrite,
            Conflict::Skip => Self::Skip,
        }
    }
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

impl Input {
    fn load(&self) -> Result<(ProjectPackage, Dataset)> {
        let file = File::open(&self.project).context("gagal membuka proyek")?;
        ensure!(
            file.metadata()?.len() <= 256 * 1024 * 1024,
            "ukuran berkas proyek melebihi batas"
        );
        let package = read_ckproj(file)?;
        let mut options = package.project.data.import_options.clone();
        if self.sheet.is_some() {
            options.sheet.clone_from(&self.sheet);
        }
        if self.encoding.is_some() {
            options.encoding.clone_from(&self.encoding);
        }
        if self.delimiter.is_some() {
            options.delimiter = self.delimiter;
        }
        if let Some(header_row) = self.header_row {
            options.header_row = header_row;
        }
        if self.no_header {
            options.has_header = false;
        }
        let dataset = load_data(&self.data, &options)?;
        Ok((package, dataset))
    }

    fn validation(&self) -> ValidationOptions<'_> {
        ValidationOptions {
            duplicate_column: self.duplicate_column.as_deref(),
            skip_duplicates: self.skip_duplicates,
        }
    }
}

fn main() -> ExitCode {
    match execute(App::parse().command) {
        Ok(code) => code.into(),
        Err(error) => {
            eprintln!("CertiForge: {error:#}");
            ExitCode::from(2)
        }
    }
}

fn execute(command: Command) -> Result<u8> {
    match command {
        Command::Init {
            out,
            template,
            background,
        } => {
            let mut package = if let Some(template) = &template {
                let json = read_bounded(template, 2 * 1024 * 1024)?;
                match serde_json::from_slice::<certiforge_core::Project>(&json) {
                    Ok(project) => ProjectPackage {
                        project,
                        assets: Default::default(),
                    },
                    Err(_) => ProjectPackage::new(
                        serde_json::from_slice(&json).context("JSON template tidak valid")?,
                    ),
                }
            } else {
                ProjectPackage::new(Template::demo())
            };
            if let Some(background) = background {
                let bytes = read_bounded(&background, 50 * 1024 * 1024)?;
                let asset = "assets/background".to_owned();
                package.assets.insert(asset.clone(), bytes);
                package.project.template.background = Some(Background {
                    asset,
                    raster_dpi: 300,
                });
            }
            if let Some(template) = template {
                load_assets(&mut package, parent(&template))?;
            }
            atomic_write(&out, false, |file| write_ckproj(file, &package))?;
        }
        Command::Template { out } => {
            atomic_write(&out, false, |file| {
                serde_json::to_writer_pretty(file, &Template::demo())?;
                Ok(())
            })?;
        }
        Command::Validate { input, json } => {
            let (package, data) = input.load()?;
            let planner = Planner::new(&package, parent(&input.data))?;
            let report = validate_rows(&planner, &data, input.validation())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "siap={} perhatian={} error={} dilewati={}",
                    report.ready, report.warning, report.error, report.skipped
                );
                for row in report.rows.iter().filter(|row| !row.issues.is_empty()) {
                    println!("{}: {}", row.row, row.issues.join("; "));
                }
            }
            return Ok(u8::from(report.error > 0));
        }
        Command::Generate {
            input,
            out,
            zip,
            no_zip,
            combine,
            conflict,
            limit,
            row,
        } => {
            let (package, data) = input.load()?;
            let planner = Planner::new(&package, parent(&input.data))?;
            let report = validate_rows(&planner, &data, input.validation())?;
            let selected = if let Some(limit) = limit {
                ensure!(limit > 0, "--limit harus lebih dari nol");
                Some(
                    report
                        .rows
                        .iter()
                        .filter(|row| row.export_sequence.is_some())
                        .take(limit)
                        .map(|row| row.row)
                        .collect(),
                )
            } else if row.is_empty() {
                None
            } else {
                ensure!(
                    row.iter()
                        .all(|index| report.rows.iter().any(|entry| entry.row == *index)),
                    "satu atau beberapa nomor baris sumber tidak ditemukan"
                );
                Some(row)
            };
            let options = BatchOptions {
                zip: zip || (!no_zip && package.project.export.create_zip),
                combine: combine || package.project.export.combine_pdf,
                conflict: conflict.into(),
                rows: selected,
                previous: None,
                reject_conflicts: false,
            };
            let control = Arc::new(JobControl::default());
            let signal_control = Arc::clone(&control);
            ctrlc::set_handler(move || signal_control.cancel())?;
            let result = run_batch(&planner, &data, &report, &out, &options, &control)?;
            println!(
                "berhasil={} gagal={} dilewati={} dibatalkan={}",
                result.succeeded, result.failed, result.skipped, result.cancelled
            );
            for error in &result.artifact_errors {
                eprintln!("{error}");
            }
            return Ok(u8::from(
                result.failed > 0 || result.cancelled || !result.artifact_errors.is_empty(),
            ));
        }
        Command::Preview {
            input,
            row,
            out,
            dpi,
        } => {
            let (package, data) = input.load()?;
            let planner = Planner::new(&package, parent(&input.data))?;
            let report = validate_rows(&planner, &data, input.validation())?;
            let (index, entry) = report
                .rows
                .iter()
                .enumerate()
                .find(|(_, entry)| entry.row == row)
                .context("nomor baris sumber tidak ditemukan")?;
            let sequence = entry.export_sequence.with_context(|| {
                format!("baris tidak bisa diekspor: {}", entry.issues.join("; "))
            })?;
            let (_, page) = planner.plan(&data, &data.rows[index], sequence)?;
            let bytes = raster_pdf(&KrillaBackend.render(&[page])?, 0, dpi)?;
            atomic_write(&out, false, |file| Ok(file.write_all(&bytes)?))?;
        }
        Command::Bench { input, rows } => {
            ensure!(
                (1..=MAX_ROWS).contains(&rows),
                "jumlah baris benchmark harus 1 sampai {MAX_ROWS}"
            );
            let (package, mut data) = input.load()?;
            ensure!(
                !data.rows.is_empty(),
                "benchmark memerlukan minimal satu baris data"
            );
            data.rows = data
                .rows
                .into_iter()
                .cycle()
                .take(rows)
                .enumerate()
                .map(|(index, mut row)| {
                    row.index = index as u32 + 1;
                    row
                })
                .collect();
            let planner = Planner::new(&package, parent(&input.data))?;
            let directory = tempfile::tempdir()?;
            let start = Instant::now();
            let report = validate_rows(&planner, &data, ValidationOptions::default())?;
            ensure!(
                report.error == 0,
                "benchmark memuat {} baris yang tidak valid",
                report.error
            );
            let result = run_batch(
                &planner,
                &data,
                &report,
                directory.path(),
                &BatchOptions::default(),
                &JobControl::default(),
            )?;
            ensure!(
                result.succeeded == rows,
                "benchmark hanya menghasilkan {} dari {rows} PDF",
                result.succeeded
            );
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            serde_json::to_writer(
                io::stdout().lock(),
                &json!({
                    "rows": rows, "total_ms": elapsed, "ms_per_doc": elapsed / rows as f64,
                    "pdf_bytes_avg": result.pdf_bytes / rows as u64
                }),
            )?;
            println!();
        }
    }
    Ok(0)
}

fn load_assets(package: &mut ProjectPackage, directory: &Path) -> Result<()> {
    package.project.template.validate()?;
    let template = &package.project.template;
    let mut names: Vec<_> = template.fonts.iter().map(|font| &font.asset).collect();
    names.extend(
        template
            .background
            .iter()
            .map(|background| &background.asset),
    );
    for field in &template.fields {
        if let certiforge_core::FieldKind::Image {
            source: certiforge_core::ImageSource::Asset { asset },
            ..
        }
        | certiforge_core::FieldKind::Signature {
            source: certiforge_core::ImageSource::Asset { asset },
            ..
        } = &field.kind
        {
            names.push(asset);
        }
    }
    let directory = fs::canonicalize(directory)?;
    for name in names {
        if package.assets.contains_key(name) {
            continue;
        }
        let source = directory
            .join(name)
            .canonicalize()
            .with_context(|| format!("aset tidak ditemukan: {name}"))?;
        ensure!(
            source.starts_with(&directory),
            "aset berada di luar folder template"
        );
        package
            .assets
            .insert(name.clone(), read_bounded(&source, 50 * 1024 * 1024)?);
    }
    Ok(())
}
