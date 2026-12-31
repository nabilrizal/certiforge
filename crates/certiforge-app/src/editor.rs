use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::export::ExportInput;
use anyhow::{Context, Result, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use certiforge_core::{
    ColumnFormat, DataRow, Dataset, FieldKind, ImageSource, ImportOptions, KrillaBackend,
    PdfBackend, Planner, Project, ProjectPackage, RowStatus, Template, ValidationOptions,
    atomic_write, load_data, raster_pdf, read_bounded, read_ckproj, validate_rows, write_ckproj,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

const MAX_ASSET: u64 = 50 * 1024 * 1024;
const MAX_PROJECT: u64 = 256 * 1024 * 1024;

#[derive(Serialize)]
pub struct EditorError {
    code: &'static str,
    message: String,
}

impl EditorError {
    pub fn new(code: &'static str, message: String) -> Self {
        Self { code, message }
    }
}

impl From<anyhow::Error> for EditorError {
    fn from(error: anyhow::Error) -> Self {
        Self::new("EditorError", format!("{error:#}"))
    }
}

#[derive(Clone)]
pub struct Editor {
    path: PathBuf,
    work: Arc<Mutex<Workspace>>,
}

#[derive(Default)]
struct Workspace {
    project_id: String,
    assets: BTreeMap<String, Vec<u8>>,
    data: Option<SessionData>,
}

struct SessionData {
    data: Dataset,
    source: Option<PathBuf>,
    options: ImportOptions,
    skipped: BTreeSet<u32>,
    validation: HashMap<u32, (RowStatus, Vec<String>)>,
    column_formats: BTreeMap<String, ColumnFormat>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenProject {
    project: Project,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetInfo {
    pub asset: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub png_base64: String,
    pub warnings: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetSummary {
    pub headers: Vec<String>,
    pub total: usize,
    pub ready: usize,
    pub warning: usize,
    pub error: usize,
    pub skipped: usize,
    pub options: ImportOptions,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetPage {
    pub rows: Vec<RowDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowDto {
    index: u32,
    values: Vec<String>,
    display_values: Vec<String>,
    status: Option<RowStatus>,
    issues: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct PreviewRow {
    index: u32,
    name: String,
    status: Option<RowStatus>,
    issues: Vec<String>,
}

#[derive(Serialize)]
pub struct PreviewCatalog {
    rows: Vec<PreviewRow>,
    longest: Option<PreviewRow>,
    problem: Option<PreviewRow>,
}

impl Editor {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            work: Arc::new(Mutex::new(Workspace::default())),
        }
    }

    fn work(&self) -> Result<MutexGuard<'_, Workspace>> {
        self.work
            .lock()
            .map_err(|_| anyhow::anyhow!("sesi editor tidak dapat diakses"))
    }

    pub fn new_project(&self, demo: bool) -> Result<Project> {
        let mut template = Template::demo();
        template.id = Uuid::new_v4().to_string();
        if !demo {
            template.name = "Sertifikat Baru".into();
            template.fields.clear();
        }
        let mut project = ProjectPackage::new(template).project;
        if !demo {
            project.export.naming_pattern = "sertifikat.pdf".into();
        }
        *self.work()? = Workspace {
            project_id: project.template.id.clone(),
            ..Workspace::default()
        };
        Ok(project)
    }

    pub fn new_preset(&self, id: &str, english: bool) -> Result<Project> {
        let package = crate::presets::package(id, english)?;
        *self.work()? = Workspace {
            project_id: package.project.template.id.clone(),
            assets: package.assets,
            data: None,
        };
        Ok(package.project)
    }

    pub fn export_input(&self, project: Project) -> Result<ExportInput> {
        let work = self.work()?;
        let package = project_package(&work, project)?;
        let session = work.data.as_ref().context("belum ada data peserta")?;
        let mut data = session.data.clone();
        data.rows
            .retain(|row| !session.skipped.contains(&row.index));
        Ok(ExportInput {
            package,
            data,
            source_directory: session.directory()?,
            skipped: session.skipped.len(),
        })
    }

    pub fn preview_catalog(&self, query: &str, column: Option<&str>) -> Result<PreviewCatalog> {
        let work = self.work()?;
        let session = work.data.as_ref().context("belum ada data peserta")?;
        let column = session
            .data
            .headers
            .iter()
            .position(|header| Some(header.as_str()) == column.or(Some("nama")))
            .unwrap_or(0);
        let query = query.trim().to_lowercase();
        let mut rows = Vec::new();
        let mut longest: Option<PreviewRow> = None;
        let mut longest_length = 0;
        let mut problem: Option<PreviewRow> = None;
        for row in &session.data.rows {
            let name = row.values.get(column).map_or("", String::as_str);
            let validation = session.validation.get(&row.index);
            let status = if session.skipped.contains(&row.index) {
                Some(RowStatus::Skipped)
            } else {
                validation.map(|(status, _)| *status)
            };
            let dto = || PreviewRow {
                index: row.index,
                name: name.to_owned(),
                status,
                issues: validation
                    .map(|(_, issues)| issues.clone())
                    .unwrap_or_default(),
            };
            if rows.len() < 100
                && (name.to_lowercase().contains(&query)
                    || row.index.to_string() == query.trim_start_matches('#'))
            {
                rows.push(dto());
            }
            if matches!(status, Some(RowStatus::Ready | RowStatus::Warning)) {
                let length = name.chars().count();
                if longest.is_none() || length > longest_length {
                    longest_length = length;
                    longest = Some(dto());
                }
            }
            if (status == Some(RowStatus::Warning) && problem.is_none())
                || (status == Some(RowStatus::Error)
                    && problem.as_ref().is_none_or(|row| row.status != status))
            {
                problem = Some(dto());
            }
        }
        Ok(PreviewCatalog {
            rows,
            longest,
            problem,
        })
    }

    pub fn load_project(&self, path: &Path) -> Result<OpenProject> {
        ensure!(
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ckproj")),
            "pilih berkas .ckproj"
        );
        let file = File::open(path).context("gagal membuka proyek")?;
        let meta = file.metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= MAX_PROJECT,
            "ukuran proyek melebihi batas"
        );
        let package = read_ckproj(file)?;
        let project = package.project;
        *self.work()? = Workspace {
            project_id: project.template.id.clone(),
            assets: package.assets,
            data: None,
        };
        Ok(OpenProject { project })
    }

    pub fn restore(&self) -> Result<Option<OpenProject>> {
        let path = self.path.join("recovery.ckproj");
        path.try_exists()?
            .then(|| self.load_project(&path))
            .transpose()
    }

    pub fn has_recovery(&self) -> Result<bool> {
        Ok(self.path.join("recovery.ckproj").try_exists()?)
    }

    pub fn save_project(&self, project: Project, path: Option<&Path>) -> Result<()> {
        let work = self.work()?;
        let package = project_package(&work, project)?;
        if let Some(path) = path {
            ensure!(
                path.extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("ckproj")),
                "gunakan ekstensi .ckproj"
            );
            atomic_write(path, true, |file| write_ckproj(file, &package))
        } else {
            fs::create_dir_all(&self.path)?;
            atomic_write(&self.path.join("recovery.ckproj"), true, |file| {
                write_ckproj(file, &package)
            })
        }
    }

    pub fn add_asset(&self, path: &Path, kind: &str, page: u16) -> Result<AssetInfo> {
        let mut work = self.work()?;
        ensure!(
            !work.project_id.is_empty(),
            "buka proyek sebelum menambahkan aset"
        );
        let bytes = read_bounded(path, MAX_ASSET)?;
        let (bytes, extension, width, height) = if kind == "font" {
            ensure!(bytes.len() <= 20 * 1024 * 1024, "font melebihi batas 20 MB");
            certiforge_core::check_font(&bytes)?;
            (bytes, "ttf", 0, 0)
        } else {
            ensure!(
                matches!(kind, "background" | "image"),
                "jenis aset tidak valid"
            );
            let bytes = if kind == "background" && bytes.starts_with(b"%PDF-") {
                raster_pdf(&bytes, page, 300)?
            } else {
                bytes
            };
            let format =
                image::guess_format(&bytes).context("gambar harus berupa PNG atau JPEG")?;
            ensure!(
                matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg),
                "gambar harus berupa PNG atau JPEG"
            );
            let (width, height) =
                image::ImageReader::with_format(std::io::Cursor::new(&bytes), format)
                    .into_dimensions()?;
            ensure!(
                u64::from(width) * u64::from(height) <= 36_000_000,
                "gambar melebihi batas piksel"
            );
            (
                bytes,
                if format == image::ImageFormat::Png {
                    "png"
                } else {
                    "jpg"
                },
                width,
                height,
            )
        };
        let fingerprint = format!("{:x}", Sha256::digest(&bytes));
        let asset = if kind == "font" {
            format!("fonts/{}.{}", &fingerprint[..24], extension)
        } else {
            format!("assets/{}.{}", &fingerprint[..24], extension)
        };
        let used: usize = work.assets.values().map(Vec::len).sum();
        ensure!(
            work.assets.contains_key(&asset)
                || (work.assets.len() < 500 && used as u64 + bytes.len() as u64 <= MAX_PROJECT),
            "jumlah atau ukuran aset melebihi batas sesi"
        );
        work.assets.entry(asset.clone()).or_insert(bytes);
        Ok(AssetInfo {
            asset,
            width,
            height,
        })
    }

    pub fn preview(&self, project: Project, source_row: Option<u32>) -> Result<Preview> {
        let (package, data, directory, index, sequence) = {
            let work = self.work()?;
            let package = project_package(&work, project)?;
            if let Some(source_row) = source_row {
                let session = work.data.as_ref().context("belum ada data peserta")?;
                ensure!(!session.skipped.contains(&source_row), "baris ini dilewati");
                let mut data = session.data.clone();
                data.rows
                    .retain(|row| !session.skipped.contains(&row.index));
                let index = data
                    .rows
                    .iter()
                    .position(|row| row.index == source_row)
                    .context("baris tidak ditemukan")?;
                (package, data, session.directory()?, index, None)
            } else {
                let data = sample_data(Some(&package.project));
                (package, data, std::env::current_dir()?, 0, Some(0))
            }
        };
        let planner = Planner::new(&package, &directory)?;
        let sequence = if let Some(sequence) = sequence {
            sequence
        } else {
            let report = validate_rows(&planner, &data, ValidationOptions::default())?;
            let row = &report.rows[index];
            row.export_sequence.with_context(|| row.issues.join("; "))?
        };
        let (_, page) = planner.plan(&data, &data.rows[index], sequence)?;
        let bytes = raster_pdf(&KrillaBackend.render(std::slice::from_ref(&page))?, 0, 96)?;
        Ok(Preview {
            png_base64: STANDARD.encode(bytes),
            warnings: page.warnings,
        })
    }

    pub fn import(&self, path: Option<&Path>, options: ImportOptions) -> Result<DatasetSummary> {
        let mut work = self.work()?;
        let data = if let Some(path) = path {
            load_data(path, &options)?
        } else {
            sample_data(None)
        };
        let session = SessionData {
            data,
            source: path.map(Path::to_path_buf),
            options,
            skipped: BTreeSet::new(),
            validation: HashMap::new(),
            column_formats: BTreeMap::new(),
        };
        let summary = session.summary();
        work.data = Some(session);
        Ok(summary)
    }

    pub fn rows(&self, offset: usize, limit: usize) -> Result<DatasetPage> {
        let work = self.work()?;
        let data = work.data.as_ref().context("belum ada data peserta")?;
        let rows = data
            .data
            .rows
            .iter()
            .skip(offset)
            .take(limit.clamp(1, 200))
            .map(|row| {
                let status = data.validation.get(&row.index);
                RowDto {
                    index: row.index,
                    values: row.values.clone(),
                    display_values: data
                        .data
                        .headers
                        .iter()
                        .zip(&row.values)
                        .map(|(header, raw)| {
                            data.column_formats
                                .get(header)
                                .and_then(|format| format.format(raw).ok())
                                .map_or_else(|| raw.clone(), |cell| cell.display)
                        })
                        .collect(),
                    status: if data.skipped.contains(&row.index) {
                        Some(RowStatus::Skipped)
                    } else {
                        status.map(|(status, _)| *status)
                    },
                    issues: status.map(|(_, issues)| issues.clone()).unwrap_or_default(),
                }
            })
            .collect();
        Ok(DatasetPage { rows })
    }

    pub fn edit_row(
        &self,
        index: u32,
        edit: Option<(usize, String)>,
        skipped: Option<bool>,
    ) -> Result<()> {
        let mut work = self.work()?;
        let data = work.data.as_mut().context("belum ada data peserta")?;
        let row = data
            .data
            .rows
            .iter_mut()
            .find(|row| row.index == index)
            .context("baris tidak ditemukan")?;
        if let Some((column, value)) = edit {
            ensure!(value.len() <= 64 * 1024, "nilai sel terlalu panjang");
            *row.values
                .get_mut(column)
                .context("kolom tidak ditemukan")? = value;
        }
        if let Some(skipped) = skipped {
            if skipped {
                data.skipped.insert(index);
            } else {
                data.skipped.remove(&index);
            }
        }
        data.validation.clear();
        Ok(())
    }

    pub fn validate(&self, project: Project) -> Result<DatasetSummary> {
        let mut work = self.work()?;
        let package = project_package(&work, project)?;
        let session = work.data.as_mut().context("belum ada data peserta")?;
        let mut data = session.data.clone();
        data.rows
            .retain(|row| !session.skipped.contains(&row.index));
        let planner = Planner::new(&package, &session.directory()?)?;
        let report = validate_rows(&planner, &data, ValidationOptions::default())?;
        session
            .column_formats
            .clone_from(&package.project.data.column_formats);
        session.validation = report
            .rows
            .into_iter()
            .map(|row| (row.row, (row.status, row.issues)))
            .collect();
        Ok(session.summary())
    }

    pub fn save_csv(&self, path: &Path, headers: Option<Vec<String>>) -> Result<()> {
        let work = self.work()?;
        ensure!(
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("csv")),
            "gunakan ekstensi .csv"
        );
        let source = work.data.as_ref().and_then(|data| data.source.as_ref());
        if let (Some(source), Ok(destination)) = (source, path.canonicalize()) {
            ensure!(
                source.canonicalize()? != destination,
                "pilih nama CSV yang berbeda dari berkas sumber"
            );
        }
        let data = work.data.as_ref();
        let header = headers
            .as_deref()
            .or_else(|| data.map(|data| data.data.headers.as_slice()))
            .context("belum ada kolom")?;
        ensure!(
            !header.is_empty() && header.len() <= 200,
            "jumlah kolom tidak valid"
        );
        atomic_write(path, true, |file| {
            file.write_all(&[0xef, 0xbb, 0xbf])?;
            let mut writer = csv::Writer::from_writer(file);
            writer.write_record(header.iter().map(|v| safe_cell(v)))?;
            if headers.is_some() {
                writer.write_record(std::iter::repeat_n("", header.len()))?;
                writer.write_record(std::iter::repeat_n("", header.len()))?;
            } else if let Some(data) = data {
                for row in &data.data.rows {
                    if !data.skipped.contains(&row.index) {
                        writer.write_record(data.data.headers.iter().zip(&row.values).map(
                            |(column, value)| match data.column_formats.get(column) {
                                Some(format @ ColumnFormat::Number { .. })
                                    if format.format(value).is_ok() =>
                                {
                                    value.clone()
                                }
                                _ => safe_cell(value),
                            },
                        ))?;
                    }
                }
            }
            writer.flush()?;
            Ok(())
        })
    }
}

impl SessionData {
    fn directory(&self) -> Result<PathBuf> {
        Ok(match &self.source {
            Some(source) => source
                .canonicalize()?
                .parent()
                .context("folder sumber tidak tersedia")?
                .into(),
            None => std::env::current_dir()?,
        })
    }

    fn summary(&self) -> DatasetSummary {
        DatasetSummary {
            headers: self.data.headers.clone(),
            total: self.data.rows.len(),
            skipped: self.skipped.len(),
            ready: self
                .validation
                .values()
                .filter(|(status, _)| *status == RowStatus::Ready)
                .count(),
            warning: self
                .validation
                .values()
                .filter(|(status, _)| *status == RowStatus::Warning)
                .count(),
            error: self
                .validation
                .values()
                .filter(|(status, _)| *status == RowStatus::Error)
                .count(),
            options: self.options.clone(),
        }
    }
}

fn safe_cell(value: &str) -> String {
    if value.starts_with(['\t', '\r', '\n']) || value.trim_start().starts_with(['=', '+', '-', '@'])
    {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

fn project_package(work: &Workspace, project: Project) -> Result<ProjectPackage> {
    ensure!(
        work.project_id == project.template.id,
        "proyek aktif sudah berubah"
    );
    let template = &project.template;
    let mut names: BTreeSet<&String> = template.fonts.iter().map(|font| &font.asset).collect();
    names.extend(
        template
            .background
            .iter()
            .map(|background| &background.asset),
    );
    for field in &template.fields {
        if let FieldKind::Image {
            source: ImageSource::Asset { asset },
            ..
        }
        | FieldKind::Signature {
            source: ImageSource::Asset { asset },
            ..
        } = &field.kind
        {
            names.insert(asset);
        }
    }
    let mut assets = BTreeMap::new();
    for name in names {
        let bytes = work
            .assets
            .get(name)
            .with_context(|| format!("aset belum tersedia: {name}"))?;
        assets.insert(name.clone(), bytes.clone());
    }
    Ok(ProjectPackage { project, assets })
}

fn sample_data(project: Option<&Project>) -> Dataset {
    let mut examples = BTreeMap::from([
        ("nama".to_owned(), "Budi Santoso".to_owned()),
        ("acara".to_owned(), "Pelatihan Pengelolaan Data".to_owned()),
        ("nim".to_owned(), "00123".to_owned()),
        ("tanggal".to_owned(), "2026-12-30".to_owned()),
        ("instansi".to_owned(), "Komunitas Belajar".to_owned()),
    ]);
    if let Some(project) = project {
        let mut patterns = vec![
            project
                .export
                .naming_pattern
                .replace('{', "{{")
                .replace('}', "}}"),
        ];
        patterns.extend(
            project
                .template
                .fields
                .iter()
                .filter_map(|field| match &field.kind {
                    FieldKind::Data { text, .. } => Some(text.clone()),
                    FieldKind::Qr { content, .. } => Some(content.clone()),
                    _ => None,
                }),
        );
        for pattern in patterns {
            for suffix in pattern.split("{{").skip(1) {
                if let Some((expression, _)) = suffix.split_once("}}") {
                    let key = expression.split('|').next().unwrap_or_default().trim();
                    if !key.is_empty() {
                        let label = examples.get(key).cloned().unwrap_or_else(|| key.to_owned());
                        let column = project.data.mapping.get(key).map_or(key, String::as_str);
                        examples.entry(column.to_owned()).or_insert(label);
                    }
                }
            }
        }
        for (name, format) in &project.data.column_formats {
            let example = match format {
                ColumnFormat::Text => continue,
                ColumnFormat::Number { .. } => "1234,5",
                ColumnFormat::Date { .. } => "2026-12-30",
                ColumnFormat::Boolean => "ya",
            };
            examples.insert(name.clone(), example.into());
        }
    }
    let headers: Vec<_> = examples.keys().cloned().collect();
    let rows = [
        "Budi Santoso",
        "André Pratama",
        "Siti Nur Aisyah",
        "Rani Wijaya",
        "Dewi Lestari",
    ]
    .iter()
    .enumerate()
    .map(|(index, name)| DataRow {
        index: index as u32 + 2,
        values: examples
            .iter()
            .map(|(key, value)| {
                let typed = project
                    .and_then(|project| project.data.column_formats.get(key))
                    .is_some_and(|format| !matches!(format, ColumnFormat::Text));
                if !typed && key == "nama" {
                    (*name).into()
                } else if !typed && key == "nim" {
                    format!("{:05}", 123 + index)
                } else {
                    value.clone()
                }
            })
            .collect(),
    })
    .collect();
    Dataset { headers, rows }
}
