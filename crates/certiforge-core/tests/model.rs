use certiforge_core::{Mm100, PaperPreset, Pt100, Template};

#[test]
fn paper_sizes_and_units_round_trip() {
    assert_eq!(PaperPreset::F4.size_mm(), (215, 330));
    assert_eq!(PaperPreset::A4.size_mm(), (210, 297));
    assert!((Mm100::mm(25).to_pt() - 70.8661).abs() < 0.001);
    assert_eq!(Pt100::from_pt(36.0).0, 3600);
}

#[test]
fn demo_template_round_trips_and_checks_geometry() {
    let mut template = Template::demo();
    template.validate().unwrap();
    let json = serde_json::to_vec(&template).unwrap();
    let decoded: Template = serde_json::from_slice(&json).unwrap();
    assert_eq!(template, decoded);
    template.fields[0].w = Mm100(0);
    assert!(template.validate().is_err());
}
