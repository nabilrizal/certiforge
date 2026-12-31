use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Seek, Write};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::{ColumnFormat, ImportOptions, Template, model::safe_relative};

const MAX_ENTRIES: usize = 512;
const MAX_ENTRY: u64 = 50 * 1024 * 1024;
const MAX_PROJECT: u64 = 256 * 1024 * 1024;
const MAX_JSON: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub schema_version: u32,
    pub template: Template,
    #[serde(default)]
    pub data: ProjectData,
    #[serde(default)]
    pub export: ExportSettings,
    #[serde(default)]
    pub ui: UiState,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProjectData {
    pub source_path: Option<String>,
    pub import_options: ImportOptions,
    pub mapping: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub column_formats: BTreeMap<String, ColumnFormat>,
    pub embed_data: bool,
    pub sample_rows: Vec<BTreeMap<String, String>>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UiState {
    pub current_step: u8,
    pub furthest_step: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExportSettings {
    pub naming_pattern: String,
    pub create_zip: bool,
    pub combine_pdf: bool,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            naming_pattern: "{nama}_{nomor}.pdf".into(),
            create_zip: true,
            combine_pdf: false,
        }
    }
}

pub struct ProjectPackage {
    pub project: Project,
    pub assets: BTreeMap<String, Vec<u8>>,
}

impl ProjectPackage {
    pub fn new(template: Template) -> Self {
        Self {
            project: Project {
                schema_version: 1,
                template,
                data: ProjectData::default(),
                export: ExportSettings::default(),
                ui: UiState::default(),
            },
            assets: BTreeMap::new(),
        }
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            self.project.schema_version == 1,
            "versi proyek tidak didukung"
        );
        ensure!(
            !self.project.data.embed_data && self.project.data.sample_rows.len() <= 5,
            "paket tidak boleh menyimpan dataset peserta"
        );
        self.project.template.validate()?;
        ensure!(
            self.project.data.column_formats.len() <= 200,
            "terlalu banyak pengaturan kolom"
        );
        for format in self.project.data.column_formats.values() {
            format.validate()?;
        }
        ensure!(
            self.assets.len() < MAX_ENTRIES,
            "terlalu banyak aset dalam paket"
        );
        Ok(())
    }
}

fn check_entry(name: &str, size: u64, total: &mut u64) -> Result<()> {
    ensure!(
        safe_relative(name)
            && (name == "project.json"
                || name.starts_with("assets/")
                || name.starts_with("fonts/")),
        "entri paket tidak aman: {name}"
    );
    let max = if name == "project.json" {
        MAX_JSON
    } else {
        MAX_ENTRY
    };
    ensure!(
        size <= max && total.saturating_add(size) <= MAX_PROJECT,
        "ukuran paket melebihi batas"
    );
    *total += size;
    Ok(())
}

pub fn read_ckproj<R: Read + Seek>(reader: R) -> Result<ProjectPackage> {
    let mut archive = ZipArchive::new(reader).context("gagal membaca paket .ckproj")?;
    ensure!(archive.len() <= MAX_ENTRIES, "terlalu banyak entri ZIP");
    let mut project = None;
    let mut assets = BTreeMap::new();
    let mut seen = HashSet::new();
    let mut total = 0;
    for index in 0..archive.len() {
        let file = archive.by_index(index)?;
        let name = file.name()?.into_owned();
        ensure!(
            file.is_file() && !file.is_symlink() && seen.insert(name.to_lowercase()),
            "entri ZIP ganda atau bukan berkas biasa: {name}"
        );
        let size = file.size();
        check_entry(&name, size, &mut total)?;
        let mut bytes = Vec::new();
        file.take(size + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 == size,
            "ukuran entri tidak sesuai: {name}"
        );
        if name == "project.json" {
            project = Some(serde_json::from_slice(&bytes).context("project.json tidak valid")?);
        } else {
            assets.insert(name, bytes);
        }
    }
    let package = ProjectPackage {
        project: project.context("project.json tidak ada")?,
        assets,
    };
    package.validate()?;
    Ok(package)
}

pub fn write_ckproj<W: Write + Seek>(writer: W, package: &ProjectPackage) -> Result<()> {
    package.validate()?;
    let json = serde_json::to_vec_pretty(&package.project)?;
    let mut total = 0;
    check_entry("project.json", json.len() as u64, &mut total)?;
    let mut seen = HashSet::new();
    for (name, bytes) in &package.assets {
        ensure!(
            name != "project.json" && seen.insert(name.to_lowercase()),
            "nama aset ganda: {name}"
        );
        check_entry(name, bytes.len() as u64, &mut total)?;
    }
    let mut zip = ZipWriter::new(writer);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("project.json", options)?;
    zip.write_all(&json)?;
    for (name, bytes) in &package.assets {
        zip.start_file(name, options)?;
        zip.write_all(bytes)?;
    }
    zip.finish()?;
    Ok(())
}
