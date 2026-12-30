use std::path::Path;
use std::process::{Command, Output};

fn run(folder: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_certiforge"))
        .current_dir(folder)
        .args(args)
        .output()
        .unwrap()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn cli_generates_valid_pdfs_zip_and_report() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    assert_success(&run(root, &["init", "--out", "demo.ckproj"]));
    std::fs::write(
        root.join("people.csv"),
        "nama;acara\nAndré;Rust\nRani;Rust\n",
    )
    .unwrap();
    let validation = run(
        root,
        &[
            "validate",
            "--project",
            "demo.ckproj",
            "--data",
            "people.csv",
            "--json",
        ],
    );
    assert_success(&validation);
    let report: serde_json::Value = serde_json::from_slice(&validation.stdout).unwrap();
    assert_eq!(report["ready"], 2);
    let generated = run(
        root,
        &[
            "generate",
            "--project",
            "demo.ckproj",
            "--data",
            "people.csv",
            "--out",
            "out",
            "--zip",
            "--combine",
        ],
    );
    assert_success(&generated);
    assert!(String::from_utf8_lossy(&generated.stdout).contains("berhasil=2"));
    assert!(
        std::fs::read(root.join("out/André_0001.pdf"))
            .unwrap()
            .starts_with(b"%PDF-")
    );
    assert!(
        std::fs::read(root.join("out/gabungan.pdf"))
            .unwrap()
            .starts_with(b"%PDF-")
    );
    assert!(
        std::fs::read(root.join("out/sertifikat.zip"))
            .unwrap()
            .starts_with(b"PK")
    );
    let report = std::fs::read_to_string(root.join("out/laporan-ekspor.csv")).unwrap();
    assert!(report.contains("2,André_0001.pdf,berhasil"));

    let benchmark = run(
        root,
        &[
            "bench",
            "--project",
            "demo.ckproj",
            "--data",
            "people.csv",
            "--rows",
            "4",
        ],
    );
    assert_success(&benchmark);
    let metrics: serde_json::Value = serde_json::from_slice(&benchmark.stdout).unwrap();
    assert_eq!(metrics["rows"], 4);
}

#[test]
fn preview_rasters_final_pdf_and_decodes_all_qr_error_corrections() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    std::fs::write(root.join("people.csv"), "nama;acara\r\nAndré;Rust\r\n").unwrap();
    for level in ["L", "M", "Q", "H"] {
        let mut template = certiforge_core::Template::demo();
        let qr = template.fields.last_mut().unwrap();
        if let certiforge_core::FieldKind::Qr { ecc, .. } = &mut qr.kind {
            *ecc = serde_json::from_value(serde_json::json!(level)).unwrap();
        }
        let project = format!("{level}.ckproj");
        let file = std::fs::File::create(root.join(&project)).unwrap();
        certiforge_core::write_ckproj(file, &certiforge_core::ProjectPackage::new(template))
            .unwrap();
        let png = format!("{level}.png");
        assert_success(&run(
            root,
            &[
                "preview",
                "--project",
                &project,
                "--data",
                "people.csv",
                "--row",
                "2",
                "--out",
                &png,
            ],
        ));
        let raster = image::open(root.join(png)).unwrap().into_luma8();
        let (width, height) = raster.dimensions();
        assert!(width > height && height > 1000);
        let source = rxing::Luma8LuminanceSource::new(raster.into_raw(), width, height).unwrap();
        let mut bitmap = rxing::BinaryBitmap::new(rxing::common::HybridBinarizer::new(source));
        let mut reader = rxing::qrcode::QRCodeReader::new();
        let found = rxing::Reader::decode(&mut reader, &mut bitmap).unwrap();
        assert_eq!(found.getText(), "CERTIFORGE-0001");
    }
}
