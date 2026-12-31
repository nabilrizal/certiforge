use std::fs;

use base64::Engine;
use certiforge_app::editor::Editor;
use certiforge_core::{ColumnFormat, ImportOptions};

#[test]
fn editor_projects_open_and_recover_without_embedding_data() {
    let temp = tempfile::tempdir().unwrap();
    let editor = Editor::new(temp.path().join("recovery"));
    let mut project = editor.new_project(true).unwrap();
    project
        .data
        .sample_rows
        .push([("nama".into(), "Contoh".into())].into());
    let session = editor.import(None, ImportOptions::default()).unwrap();
    assert_eq!(session.total, 5);
    let path = temp.path().join("test.ckproj");
    editor.save_project(project.clone(), Some(&path)).unwrap();
    editor.save_project(project, None).unwrap();
    let package = certiforge_core::read_ckproj(fs::File::open(&path).unwrap()).unwrap();
    assert!(!package.project.data.embed_data);
    assert_eq!(package.project.data.sample_rows.len(), 1);
    assert_eq!(package.project.data.sample_rows[0]["nama"], "Contoh");
    editor.load_project(&path).unwrap();
    assert!(editor.rows(0, 100).is_err());
    assert!(editor.restore().unwrap().is_some());
}

#[test]
fn preview_is_pdfium_png_and_dataset_edits_do_not_overwrite_the_source() {
    let temp = tempfile::tempdir().unwrap();
    let editor = Editor::new(temp.path().join("recovery"));
    let project = editor.new_project(true).unwrap();
    let path = temp.path().join("source.csv");
    let original = "nama;acara;nim\nMelissa;Kursus;001\nReno;Kursus;002\n";
    fs::write(&path, original).unwrap();
    editor
        .import(Some(&path), ImportOptions::default())
        .unwrap();
    editor
        .edit_row(2, Some((0, "Melissa Baru".into())), None)
        .unwrap();
    editor.edit_row(3, None, Some(true)).unwrap();
    let status = editor.validate(project.clone()).unwrap();
    assert_eq!((status.ready, status.skipped), (1, 1));
    let rendered = editor.preview(project.clone(), Some(2)).unwrap();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(rendered.png_base64)
        .unwrap();
    assert!(bytes.starts_with(b"\x89PNG"));
    let repeated = editor.preview(project, None).unwrap();
    assert!(!repeated.png_base64.is_empty());
    assert!(editor.save_csv(&path, None).is_err());
    let clean = temp.path().join("bersih.csv");
    editor.save_csv(&clean, None).unwrap();
    let saved = fs::read_to_string(clean).unwrap();
    assert!(saved.contains("Melissa Baru") && !saved.contains("Reno"));
    assert_eq!(fs::read_to_string(path).unwrap(), original);
}

#[test]
fn column_format_shapes_the_table_but_a_clean_csv_preserves_input_values() {
    let temp = tempfile::tempdir().unwrap();
    let editor = Editor::new(temp.path().join("recovery"));
    let mut project = editor.new_project(true).unwrap();
    let source = temp.path().join("source.csv");
    fs::write(
        &source,
        "nama;acara;biaya;nim\nAndré;Kursus;-1.234,55;00123\n",
    )
    .unwrap();
    project
        .data
        .column_formats
        .insert("biaya".into(), ColumnFormat::Number { decimals: 1 });
    editor
        .import(Some(&source), ImportOptions::default())
        .unwrap();
    assert_eq!(editor.validate(project).unwrap().ready, 1);
    let page = serde_json::to_value(editor.rows(0, 50).unwrap()).unwrap();
    assert_eq!(page["rows"][0]["values"][2], "-1.234,55");
    assert_eq!(page["rows"][0]["displayValues"][2], "-1.234,6");
    assert_eq!(page["rows"][0]["displayValues"][3], "00123");
    let clean = temp.path().join("clean.csv");
    editor.save_csv(&clean, None).unwrap();
    let contents = fs::read_to_string(clean).unwrap();
    assert!(contents.contains("\"-1.234,55\",00123"));
    assert!(!contents.contains("'-1.234,55"));
}
