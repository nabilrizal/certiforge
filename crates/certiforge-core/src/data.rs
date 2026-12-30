use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use calamine::{Data, DataRef, Reader, Xlsx, open_workbook, open_workbook_auto};
use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};
use serde::{Deserialize, Serialize};

pub const MAX_ROWS: usize = 50_000;
const MAX_COLUMNS: usize = 200;
const MAX_DATA_BYTES: u64 = 100 * 1024 * 1024;
const MAX_RECORD_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ImportOptions {
    pub has_header: bool,
    pub header_row: usize,
    pub delimiter: Option<char>,
    pub encoding: Option<String>,
    pub sheet: Option<String>,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            has_header: true,
            header_row: 1,
            delimiter: None,
            encoding: None,
            sheet: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Dataset {
    pub headers: Vec<String>,
    pub rows: Vec<DataRow>,
}

#[derive(Debug, Clone)]
pub struct DataRow {
    pub index: u32,
    pub values: Vec<String>,
}

pub fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>> {
    let file = File::open(path).with_context(|| format!("gagal membuka {}", path.display()))?;
    ensure!(
        file.metadata()?.is_file() && file.metadata()?.len() <= max,
        "ukuran atau tipe berkas di luar batas"
    );
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= max, "ukuran berkas melebihi batas");
    Ok(bytes)
}

pub fn load_data(path: &Path, options: &ImportOptions) -> Result<Dataset> {
    ensure!(
        (1..=MAX_ROWS).contains(&options.header_row),
        "nomor baris header di luar batas"
    );
    let extension = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "csv" | "tsv" => load_csv(
            &read_bounded(path, MAX_DATA_BYTES)?,
            options,
            extension == "tsv",
        ),
        "xlsx" => load_xlsx(path, options),
        "xls" | "ods" => load_sheet(path, options, extension == "ods"),
        _ => bail!("format data tidak didukung: {extension}"),
    }
}

fn load_csv(bytes: &[u8], options: &ImportOptions, tsv: bool) -> Result<Dataset> {
    let (encoding, skip) = if let Some(label) = &options.encoding {
        let encoding = Encoding::for_label(label.as_bytes()).context("encoding tidak dikenal")?;
        let skip = Encoding::for_bom(bytes)
            .filter(|(bom, _)| *bom == encoding)
            .map_or(0, |(_, n)| n);
        (encoding, skip)
    } else if let Some(bom) = Encoding::for_bom(bytes) {
        bom
    } else if std::str::from_utf8(bytes).is_ok() {
        (UTF_8, 0)
    } else {
        let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
        detector.feed(bytes, true);
        (detector.guess(None, chardetng::Utf8Detection::Deny), 0)
    };
    let (text, had_errors) = encoding.decode_without_bom_handling(&bytes[skip..]);
    ensure!(
        !had_errors,
        "isi CSV tidak valid untuk encoding {}",
        encoding.name()
    );
    ensure!(
        !text.contains('\0') || encoding == UTF_16LE || encoding == UTF_16BE,
        "CSV berisi byte NUL"
    );
    let delimiter = match options.delimiter {
        Some(delimiter) if matches!(delimiter, ',' | ';' | '\t' | '|') => delimiter as u8,
        Some(_) => bail!("pemisah data tidak valid"),
        None if tsv => b'\t',
        None => sniff_delimiter(&text, options.header_row - 1),
    };
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut rows = Vec::new();
    let mut record = csv::StringRecord::new();
    let mut scanned = 0;
    let mut line = 1u32;
    let source = text.as_bytes();
    while reader.read_record(&mut record)? {
        let position = record.position().context("posisi CSV tidak tersedia")?;
        ensure!(
            reader.position().byte() - position.byte() <= MAX_RECORD_BYTES,
            "rekaman CSV terlalu panjang"
        );
        ensure!(
            rows.len() < MAX_ROWS + options.header_row,
            "terlalu banyak baris CSV"
        );
        ensure!(record.len() <= MAX_COLUMNS, "terlalu banyak kolom CSV");
        // The CSV reader can report the LF of the previous CRLF as the record start.
        // Count physical lines from the decoded bytes, including skipped empty lines.
        let mut start = usize::try_from(position.byte())?;
        while matches!(source.get(start), Some(b'\r' | b'\n')) {
            start += 1;
        }
        while scanned < start {
            if source[scanned] == b'\n'
                || (source[scanned] == b'\r' && source.get(scanned + 1) != Some(&b'\n'))
            {
                line += 1;
            }
            scanned += 1;
        }
        rows.push((line, record.iter().map(str::to_owned).collect()));
    }
    finish(rows, options)
}

fn sniff_delimiter(text: &str, skip: usize) -> u8 {
    let candidates = *b",;\t|";
    let mut best = (0, 0);
    let mut delimiter = candidates[0];
    for candidate in candidates {
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(candidate)
            .has_headers(false)
            .flexible(true)
            .from_reader(text.as_bytes());
        let mut counts = [0usize; MAX_COLUMNS + 1];
        for row in reader.records().skip(skip).take(20).flatten() {
            if (2..=MAX_COLUMNS).contains(&row.len())
                && row.iter().any(|cell| !cell.trim().is_empty())
            {
                counts[row.len()] += 1;
            }
        }
        let score = counts
            .iter()
            .enumerate()
            .filter(|(_, count)| **count > 0)
            .map(|(width, count)| (*count, width))
            .max()
            .unwrap_or_default();
        if score > best {
            best = score;
            delimiter = candidate;
        }
    }
    delimiter
}

fn check_sheet_size(path: &Path, zipped: bool) -> Result<()> {
    let metadata = path.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() <= MAX_DATA_BYTES,
        "ukuran spreadsheet melebihi batas"
    );
    if zipped {
        let mut archive = zip::ZipArchive::new(File::open(path)?)?;
        ensure!(archive.len() <= 10_000, "terlalu banyak entri spreadsheet");
        let mut total = 0u64;
        for index in 0..archive.len() {
            let item = archive.by_index_raw(index)?;
            total = total.saturating_add(item.size());
            ensure!(
                !item
                    .name()?
                    .to_ascii_lowercase()
                    .ends_with("vbaproject.bin"),
                "spreadsheet berisi makro VBA"
            );
            ensure!(
                total <= 256 * 1024 * 1024,
                "ukuran spreadsheet hasil ekstraksi melebihi batas"
            );
        }
    }
    Ok(())
}

fn load_xlsx(path: &Path, options: &ImportOptions) -> Result<Dataset> {
    check_sheet_size(path, true)?;
    let mut workbook: Xlsx<_> = open_workbook(path).context("gagal membaca XLSX")?;
    let sheet = options
        .sheet
        .clone()
        .or_else(|| workbook.sheet_names().first().cloned())
        .context("spreadsheet tidak memiliki sheet")?;
    let mut reader = workbook
        .worksheet_cells_reader(&sheet)
        .with_context(|| format!("gagal membaca sheet {sheet}"))?;
    let mut rows: Vec<(u32, Vec<String>)> = Vec::new();
    let mut allocated_bytes = 0;
    while let Some(cell) = reader.next_cell()? {
        let (source, column) = cell.get_position();
        let source = source + 1;
        if source < options.header_row as u32 || matches!(cell.get_value(), DataRef::Empty) {
            continue;
        }
        let column = usize::try_from(column)?;
        ensure!(column < MAX_COLUMNS, "terlalu banyak kolom XLSX");
        if rows.last().is_none_or(|(line, _)| *line != source) {
            ensure!(
                rows.len() <= MAX_ROWS && rows.last().is_none_or(|(line, _)| source > *line),
                "jumlah atau urutan baris XLSX tidak valid"
            );
            rows.push((source, Vec::new()));
        }
        let value = sheet_cell(&Data::from(cell.get_value().clone()));
        allocated_bytes += value.len() as u64;
        ensure!(
            allocated_bytes <= MAX_DATA_BYTES,
            "nilai sel XLSX melebihi batas"
        );
        let (_, values) = rows.last_mut().context("baris XLSX tidak tersedia")?;
        if values.len() <= column {
            values.resize(column + 1, String::new());
        }
        values[column] = value;
    }
    finish(rows, options)
}

fn sheet_cell(value: &Data) -> String {
    match value {
        Data::Empty => String::new(),
        Data::DateTime(value) => value
            .as_datetime()
            .map_or_else(|| value.to_string(), |date| date.date().to_string()),
        other => other.to_string(),
    }
}

fn load_sheet(path: &Path, options: &ImportOptions, zipped: bool) -> Result<Dataset> {
    check_sheet_size(path, zipped)?;
    let mut workbook = open_workbook_auto(path).context("gagal membaca spreadsheet")?;
    let sheet = options
        .sheet
        .clone()
        .or_else(|| workbook.sheet_names().first().cloned())
        .context("spreadsheet tidak memiliki sheet")?;
    let range = workbook
        .worksheet_range(&sheet)
        .with_context(|| format!("gagal membaca sheet {sheet}"))?;
    let (height, width) = range.get_size();
    ensure!(
        height <= MAX_ROWS + options.header_row && width <= MAX_COLUMNS,
        "ukuran sheet di luar batas"
    );
    let start = range.start().map_or(0, |(row, _)| row);
    let mut rows = Vec::with_capacity(height);
    for (index, row) in range.rows().enumerate() {
        let source = start + u32::try_from(index)? + 1;
        if source < options.header_row as u32 {
            continue;
        }
        let values = row.iter().map(sheet_cell).collect();
        rows.push((source, values));
    }
    finish(rows, options)
}

fn finish(rows: Vec<(u32, Vec<String>)>, options: &ImportOptions) -> Result<Dataset> {
    let mut rows = rows
        .into_iter()
        .skip_while(|(line, _)| (*line as usize) < options.header_row);
    let header = if options.has_header {
        rows.next().context("baris header tidak ditemukan")?.1
    } else {
        Vec::new()
    };
    let rows: Vec<_> = rows
        .filter(|(_, row)| row.iter().any(|cell| !cell.trim().is_empty()))
        .collect();
    ensure!(rows.len() <= MAX_ROWS, "terlalu banyak baris data");
    let width = rows
        .iter()
        .map(|(_, row)| row.len())
        .max()
        .unwrap_or(0)
        .max(header.len());
    ensure!(width != 0, "data tidak memiliki kolom");
    let mut used = HashSet::new();
    let headers = (0..width)
        .map(|index| {
            let label = header
                .get(index)
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
                .map_or_else(|| format!("Kolom {}", index + 1), str::to_owned);
            let mut name = label.clone();
            let mut suffix = 2;
            while !used.insert(name.to_lowercase()) {
                name = format!("{label}_{suffix}");
                suffix += 1;
            }
            name
        })
        .collect();
    let rows = rows
        .into_iter()
        .map(|(index, mut values)| {
            values.resize(width, String::new());
            DataRow { index, values }
        })
        .collect();
    Ok(Dataset { headers, rows })
}
