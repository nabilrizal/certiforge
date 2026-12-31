use std::io::Cursor;

use anyhow::{Context, Result};
use certiforge_core::{Background, FieldKind, HexColor, Mm100, ProjectPackage, Template};
use image::{ImageFormat, Rgb, RgbImage};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Preset {
    id: String,
    title: String,
    title_en: String,
    width: i32,
    height: i32,
    accent: [u8; 3],
}

pub fn package(id: &str, english: bool) -> Result<ProjectPackage> {
    let presets: Vec<Preset> =
        serde_json::from_str(include_str!("../../../src/lib/editor/presets.json"))?;
    let preset = presets
        .into_iter()
        .find(|preset| preset.id == id)
        .context("template tidak ditemukan")?;
    let mut template = Template::demo();
    template.id = Uuid::new_v4().to_string();
    template.name = if english {
        preset.title_en
    } else {
        preset.title
    };
    template.page.width = Mm100::mm(preset.width);
    template.page.height = Mm100::mm(preset.height);
    template.page.margin = Mm100::mm(if preset.width == 105 { 5 } else { 10 });
    let scale = (preset.width * 1000 / 330).min(preset.height * 1000 / 215);
    for field in &mut template.fields {
        field.x.0 = field.x.0 * preset.width / 330;
        field.y.0 = field.y.0 * preset.height / 215;
        field.w.0 = field.w.0 * preset.width / 330;
        field.h.0 = field.h.0 * preset.height / 215;
        if let FieldKind::Qr { .. } = field.kind {
            field.h = field.w;
        }
        match &mut field.kind {
            FieldKind::Text { text, style, fit } => {
                text.clone_from(&template.name);
                style.color = HexColor(preset.accent);
                style.font_size.0 = style.font_size.0 * scale / 1000;
                fit.min_font_size.0 = fit.min_font_size.0 * scale / 1000;
            }
            FieldKind::Data { text, style, fit } => {
                if field.id == "f_acara" {
                    *text = if preset.id == "pelatihan-f4-lanskap" {
                        if english {
                            "For participating in {{acara|trim}}"
                        } else {
                            "Atas partisipasi dalam {{acara|trim}}"
                        }
                    } else {
                        "{{acara|trim}}"
                    }
                    .into();
                }
                style.font_size.0 = style.font_size.0 * scale / 1000;
                fit.min_font_size.0 = fit.min_font_size.0 * scale / 1000;
            }
            FieldKind::AutoNumber { style, fit, .. } => {
                style.font_size.0 = (style.font_size.0 * scale / 1000).max(800);
                fit.min_font_size.0 = (fit.min_font_size.0 * scale / 1000).max(600);
            }
            _ => {}
        }
    }
    let asset = "assets/preset.png".to_owned();
    template.background = Some(Background {
        asset: asset.clone(),
        raster_dpi: 150,
    });
    let w = preset.width as u32 * 5;
    let h = preset.height as u32 * 5;
    let inset = w.min(h) / 28;
    let pixels = RgbImage::from_fn(w, h, |x, y| {
        let edge = x.min(w - 1 - x).min(y.min(h - 1 - y));
        if (inset..inset + 3).contains(&edge) || edge == inset + 9 {
            Rgb(preset.accent)
        } else {
            Rgb([255, 255, 255])
        }
    });
    let mut png = Cursor::new(Vec::new());
    pixels.write_to(&mut png, ImageFormat::Png)?;
    let mut package = ProjectPackage::new(template);
    package.assets.insert(asset, png.into_inner());
    Ok(package)
}

#[cfg(test)]
mod tests {
    use certiforge_core::{
        KrillaBackend, PdfBackend, Planner, raster_pdf, read_ckproj, write_ckproj,
    };

    use super::*;

    #[test]
    fn all_presets_round_trip_and_render() -> Result<()> {
        let presets: Vec<Preset> =
            serde_json::from_str(include_str!("../../../src/lib/editor/presets.json"))?;
        assert_eq!(presets.len(), 6);
        let temp = tempfile::tempdir()?;
        let editor = crate::editor::Editor::new(temp.path().join("autosave"));
        for preset in presets {
            for english in [false, true] {
                let project = editor.new_preset(&preset.id, english)?;
                assert_eq!(project.template.page.width.0, preset.width * 100);
                assert_eq!(project.template.page.height.0, preset.height * 100);
                let package = package(&preset.id, english)?;
                let mut archive = Cursor::new(Vec::new());
                write_ckproj(&mut archive, &package)?;
                archive.set_position(0);
                let restored = read_ckproj(archive)?;
                let planner = Planner::new(&restored, temp.path())?;
                let data = certiforge_core::Dataset {
                    headers: vec!["nama".into(), "acara".into()],
                    rows: vec![certiforge_core::DataRow {
                        index: 2,
                        values: vec!["Budi Santoso".into(), "Pelatihan".into()],
                    }],
                };
                let (_, page) = planner.plan(&data, &data.rows[0], 0)?;
                let pdf = KrillaBackend.render(&[page])?;
                assert!(raster_pdf(&pdf, 0, 72)?.starts_with(b"\x89PNG"));
            }
        }
        Ok(())
    }
}
