use std::fs::File;
use std::io::Write;
use std::path::Path;

use certiforge_core::{ImportOptions, load_data};
use zip::{ZipWriter, write::SimpleFileOptions};

fn make_workbook(path: &Path, last_cell: &str) {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;
    let workbook = r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets>
<sheet name="Peserta" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
    let relationships = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet"
Target="worksheets/sheet1.xml"/></Relationships>"#;
    let root_relationships = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"
Target="xl/workbook.xml"/></Relationships>"#;
    let sheet = format!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
<row r="1"><c r="A1" t="inlineStr"><is><t>nama</t></is></c><c r="B1" t="inlineStr"><is><t>nim</t></is></c></row>
<row r="4"><c r="A4" t="inlineStr"><is><t>Rani</t></is></c><c r="{last_cell}" t="inlineStr"><is><t>00123</t></is></c></row>
</sheetData></worksheet>"#
    );
    let mut zip = ZipWriter::new(File::create(path).unwrap());
    for (name, body) in [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_relationships),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", relationships),
        ("xl/worksheets/sheet1.xml", &sheet),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn xlsx_retains_text_id_and_source_row() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("peserta.xlsx");
    make_workbook(&path, "B4");
    let data = load_data(&path, &ImportOptions::default()).unwrap();
    assert_eq!(data.headers, ["nama", "nim"]);
    assert_eq!(data.rows.len(), 1);
    assert_eq!(data.rows[0].values, ["Rani", "00123"]);
    assert_eq!(data.rows[0].index, 4);
}

#[test]
fn xlsx_rejects_cells_beyond_column_limit() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("sparse.xlsx");
    make_workbook(&path, "XFD4");
    let error = load_data(&path, &ImportOptions::default()).unwrap_err();
    assert!(error.to_string().contains("kolom XLSX"));
}
