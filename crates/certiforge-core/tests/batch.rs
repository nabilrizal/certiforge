use std::path::Path;

use certiforge_core::{
    BatchOptions, ConflictPolicy, DataRow, Dataset, JobControl, Planner, ProjectPackage, Template,
    ValidationOptions, run_batch, validate_rows,
};

fn dataset(length: u32) -> Dataset {
    Dataset {
        headers: vec!["nama".into(), "acara".into()],
        rows: (1..=length)
            .map(|index| DataRow {
                index: index + 1,
                values: vec![format!("Peserta {index}"), "Pelatihan".into()],
            })
            .collect(),
    }
}

#[test]
fn retries_keep_numbers_and_respect_conflict_policies() {
    let folder = tempfile::tempdir().unwrap();
    let package = ProjectPackage::new(Template::demo());
    let data = dataset(3);
    let planner = Planner::new(&package, folder.path()).unwrap();
    let report = validate_rows(&planner, &data, ValidationOptions::default()).unwrap();
    let out = folder.path().join("out");
    let mut options = BatchOptions {
        rows: Some(vec![4]),
        ..Default::default()
    };
    let export = |out: &Path, options: &BatchOptions| {
        run_batch(
            &planner,
            &data,
            &report,
            out,
            options,
            &JobControl::default(),
        )
        .unwrap()
    };
    assert_eq!(export(&out, &options).succeeded, 1);
    let filename = out.join("Peserta 3_0003.pdf");
    assert!(filename.is_file());
    assert_eq!(export(&out, &options).succeeded, 1);
    assert!(out.join("Peserta 3_0003_2.pdf").is_file());
    options.conflict = ConflictPolicy::Skip;
    assert_eq!(export(&out, &options).skipped, 1);
    options.conflict = ConflictPolicy::Overwrite;
    std::fs::write(&filename, "old PDF").unwrap();
    assert_eq!(export(&out, &options).succeeded, 1);
    assert!(std::fs::read(filename).unwrap().starts_with(b"%PDF-"));
}

#[test]
fn cancelling_a_paused_batch_retains_completed_files_and_writes_report() {
    let folder = tempfile::tempdir().unwrap();
    let package = ProjectPackage::new(Template::demo());
    let data = dataset(300);
    let planner = Planner::new(&package, folder.path()).unwrap();
    let report = validate_rows(&planner, &data, ValidationOptions::default()).unwrap();
    let out = folder.path().join("out");
    let complete = BatchOptions {
        rows: Some(vec![2]),
        ..Default::default()
    };
    let first = run_batch(
        &planner,
        &data,
        &report,
        &out,
        &complete,
        &JobControl::default(),
    )
    .unwrap();
    assert_eq!(first.succeeded, 1);

    let control = JobControl::default();
    control.pause(true);
    control.cancel();
    let result = run_batch(
        &planner,
        &data,
        &report,
        &out,
        &BatchOptions {
            zip: true,
            ..Default::default()
        },
        &control,
    )
    .unwrap();
    assert!(result.cancelled);
    assert_eq!(result.skipped, 300);
    assert!(out.join("Peserta 1_0001.pdf").is_file());
    assert!(out.join("laporan-ekspor.csv").is_file());
    assert!(!out.join("sertifikat.zip").exists());
    assert!(std::fs::read_dir(out).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".part")
    }));
}
