use std::io::Cursor;

use certiforge_core::{
    ColumnFormat, DataRow, Dataset, DateInput, DateOutput, Planner, ProjectPackage, Template,
    ValidationOptions, read_ckproj, validate_rows, write_ckproj,
};

#[test]
fn numbers_round_without_losing_precision_and_text_keeps_leading_zeroes() {
    let number = ColumnFormat::Number { decimals: 2 };
    assert_eq!(
        number.format("999.999,995").unwrap().display,
        "1.000.000,00"
    );
    assert_eq!(number.format("-1,995").unwrap().display, "-2,00");
    assert_eq!(number.format("0").unwrap().display, "0,00");
    assert!(number.format("=A1").is_err());
    assert_eq!(ColumnFormat::Text.format("00123").unwrap().display, "00123");
    assert_eq!(
        ColumnFormat::Boolean.format("False").unwrap().display,
        "Tidak"
    );
    assert!(ColumnFormat::Boolean.format("unknown").is_err());
}

#[test]
fn saved_formats_are_used_by_mapped_tokens_and_bad_cells_fail_validation() {
    let mut package = ProjectPackage::new(Template::demo());
    package
        .project
        .data
        .mapping
        .insert("tanggal".into(), "Tanggal Sumber".into());
    package.project.data.column_formats.insert(
        "Tanggal Sumber".into(),
        ColumnFormat::Date {
            input: DateInput::DayFirst,
            output: DateOutput::Long,
        },
    );
    package
        .project
        .data
        .column_formats
        .insert("biaya".into(), ColumnFormat::Number { decimals: 1 });
    package.project.export.naming_pattern =
        "{tanggal}_{tanggal|date:yyyy-MM-dd}_{biaya}.pdf".into();
    let mut bytes = Cursor::new(Vec::new());
    write_ckproj(&mut bytes, &package).unwrap();
    let package = read_ckproj(Cursor::new(bytes.into_inner())).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let planner = Planner::new(&package, directory.path()).unwrap();
    let dataset = Dataset {
        headers: ["nama", "acara", "Tanggal Sumber", "biaya"]
            .map(str::to_owned)
            .into(),
        rows: vec![
            row(2, ["Budi", "Pelatihan", "01/02/2026", "1.234,55"]),
            row(3, ["Rani", "Pelatihan", "31/02/2026", "1.234,55"]),
        ],
    };
    let report = validate_rows(&planner, &dataset, ValidationOptions::default()).unwrap();
    assert_eq!((report.ready, report.error), (1, 1));
    assert_eq!(
        report.rows[0].planned_name.as_deref(),
        Some("1 Februari 2026_2026-02-01_1.234,6.pdf")
    );
    assert!(report.rows[1].issues[0].contains("Tanggal Sumber"));
}

fn row(index: u32, values: [&str; 4]) -> DataRow {
    DataRow {
        index,
        values: values.map(str::to_owned).into(),
    }
}
