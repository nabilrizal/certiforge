use std::io::{Cursor, Write};

use certiforge_core::{
    ImportOptions, ProjectPackage, Template, load_data, read_ckproj, write_ckproj,
};
use zip::write::SimpleFileOptions;

#[test]
fn archives_round_trip_and_reject_traversal() {
    let package = ProjectPackage::new(Template::demo());
    let mut output = Cursor::new(Vec::new());
    write_ckproj(&mut output, &package).unwrap();
    let restored = read_ckproj(Cursor::new(output.into_inner())).unwrap();
    assert_eq!(restored.project, package.project);

    let mut bad = zip::ZipWriter::new(Cursor::new(Vec::new()));
    bad.start_file("assets/../escape", SimpleFileOptions::default())
        .unwrap();
    bad.write_all(b"bad").unwrap();
    let data = bad.finish().unwrap().into_inner();
    assert!(read_ckproj(Cursor::new(data)).is_err());
}

#[test]
fn csv_preserves_leading_zeros_and_windows_names() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("people.csv");
    std::fs::write(
        &file,
        b"nama;nim;biaya\r\nAndr\xe9;00123;1.234,56\r\n;;\r\n",
    )
    .unwrap();
    let data = load_data(&file, &ImportOptions::default()).unwrap();
    assert_eq!(data.headers, ["nama", "nim", "biaya"]);
    assert_eq!(data.rows.len(), 1);
    assert_eq!(data.rows[0].values, ["André", "00123", "1.234,56"]);
    assert_eq!(data.rows[0].index, 2);
}
