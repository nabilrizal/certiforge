use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail, ensure};
use image::{DynamicImage, ImageFormat};
use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule};
use krilla::surface::Surface;
use pdfium_render::prelude::*;
use qrcode::types::Color;
use qrcode::{EcLevel, QrCode};

use crate::model::safe_relative;
use crate::text::{TextLayout, Typeface, layout};
use crate::tokens::{render_filename_with_format, render_tokens_with_format};
use crate::{
    DataRow, Dataset, Field, FieldKind, HexColor, ImageFit, ImageSource, ProjectPackage, QrEcc,
    TextAlign, TextStyle, VAlign, read_bounded,
};

const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
const MAX_PIXELS: u64 = 36_000_000;
static PDFIUM: Mutex<Option<Pdfium>> = Mutex::new(None);

#[derive(Clone, Copy)]
struct BoxPt {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl From<&Field> for BoxPt {
    fn from(field: &Field) -> Self {
        Self {
            x: field.x.to_pt() as f32,
            y: field.y.to_pt() as f32,
            w: field.w.to_pt() as f32,
            h: field.h.to_pt() as f32,
        }
    }
}

enum Element {
    Text {
        font: Typeface,
        text: TextLayout,
        style: TextStyle,
    },
    Qr {
        matrix: QrCode,
        quiet: u8,
        foreground: HexColor,
        background: HexColor,
    },
    Image {
        image: Image,
        fit: ImageFit,
    },
}

pub struct PagePlan {
    width: f32,
    height: f32,
    background: Option<Image>,
    elements: Vec<(BoxPt, i32, Element)>,
    pub warnings: Vec<String>,
}

pub trait PdfBackend: Sync {
    fn render(&self, pages: &[PagePlan]) -> Result<Vec<u8>>;
}

pub struct KrillaBackend;

impl PdfBackend for KrillaBackend {
    fn render(&self, pages: &[PagePlan]) -> Result<Vec<u8>> {
        let mut document = Document::new();
        for plan in pages {
            let settings = PageSettings::from_wh(plan.width, plan.height)
                .context("ukuran halaman PDF tidak valid")?;
            let mut page = document.start_page_with(settings);
            let mut surface = page.surface();
            if let Some(image) = &plan.background {
                surface.draw_image(
                    image.clone(),
                    Size::from_wh(plan.width, plan.height).context("ukuran latar tidak valid")?,
                );
            }
            for (bounds, rotation, element) in &plan.elements {
                surface.push_transform(&Transform::from_rotate_at(
                    *rotation as f32,
                    bounds.x + bounds.w / 2.0,
                    bounds.y + bounds.h / 2.0,
                ));
                match element {
                    Element::Text { font, text, style } => {
                        draw_text(&mut surface, *bounds, font, text, style)
                    }
                    Element::Qr {
                        matrix,
                        quiet,
                        foreground,
                        background,
                    } => draw_qr(
                        &mut surface,
                        *bounds,
                        matrix,
                        *quiet,
                        *foreground,
                        *background,
                    ),
                    Element::Image { image, fit } => draw_image(&mut surface, *bounds, image, *fit),
                }
                surface.pop();
            }
            surface.finish();
            page.finish();
        }
        document
            .finish()
            .map_err(|error| anyhow::anyhow!("gagal menulis PDF: {error:?}"))
    }
}

fn fill(surface: &mut Surface<'_>, color: HexColor) {
    let [r, g, b] = color.0;
    surface.set_fill(Some(Fill {
        paint: rgb::Color::new(r, g, b).into(),
        ..Default::default()
    }));
}

fn rectangle(builder: &mut PathBuilder, bounds: BoxPt) {
    if let Some(rect) = Rect::from_xywh(bounds.x, bounds.y, bounds.w, bounds.h) {
        builder.push_rect(rect);
    }
}

fn draw_text(
    surface: &mut Surface<'_>,
    bounds: BoxPt,
    face: &Typeface,
    text: &TextLayout,
    style: &TextStyle,
) {
    let y = bounds.y
        + match style.valign {
            VAlign::Top => 0.0,
            VAlign::Middle => (bounds.h - text.height) / 2.0,
            VAlign::Bottom => bounds.h - text.height,
        };
    let mut clip = PathBuilder::new();
    rectangle(&mut clip, bounds);
    let Some(clip) = clip.finish() else {
        return;
    };
    surface.push_clip_path(&clip, &FillRule::NonZero);
    fill(surface, style.color);
    for (index, line) in text.lines.iter().enumerate() {
        let x = bounds.x
            + match style.align {
                TextAlign::Left => 0.0,
                TextAlign::Center => (bounds.w - line.width) / 2.0,
                TextAlign::Right => bounds.w - line.width,
            };
        let point = Point::from_xy(x, y + text.ascent + text.line_height * index as f32);
        surface.draw_glyphs(
            point,
            &line.glyphs,
            face.font.clone(),
            &line.text,
            text.size,
            false,
        );
    }
    surface.pop();
}

fn draw_qr(
    surface: &mut Surface<'_>,
    bounds: BoxPt,
    matrix: &QrCode,
    quiet: u8,
    fg: HexColor,
    bg: HexColor,
) {
    let side = bounds.w.min(bounds.h);
    let x = bounds.x + (bounds.w - side) / 2.0;
    let y = bounds.y + (bounds.h - side) / 2.0;
    let mut backdrop = PathBuilder::new();
    rectangle(
        &mut backdrop,
        BoxPt {
            x,
            y,
            w: side,
            h: side,
        },
    );
    if let Some(path) = backdrop.finish() {
        fill(surface, bg);
        surface.draw_path(&path);
    }
    let width = matrix.width();
    let step = side / (width as f32 + 2.0 * f32::from(quiet));
    let offset = f32::from(quiet) * step;
    let mut modules = PathBuilder::new();
    for row in 0..width {
        let mut col = 0;
        while col < width {
            let start = col;
            while col < width && matrix[(col, row)] == Color::Dark {
                col += 1;
            }
            if col == start {
                col += 1;
            } else {
                rectangle(
                    &mut modules,
                    BoxPt {
                        x: x + offset + start as f32 * step,
                        y: y + offset + row as f32 * step,
                        w: (col - start) as f32 * step,
                        h: step,
                    },
                );
            }
        }
    }
    if let Some(path) = modules.finish() {
        fill(surface, fg);
        surface.draw_path(&path);
    }
}

fn draw_image(surface: &mut Surface<'_>, bounds: BoxPt, image: &Image, fit: ImageFit) {
    let (width, height) = image.size();
    let (width, height) = (width as f32, height as f32);
    let scale = match fit {
        ImageFit::Contain => (bounds.w / width).min(bounds.h / height),
        ImageFit::Cover => (bounds.w / width).max(bounds.h / height),
    };
    let (w, h) = (width * scale, height * scale);
    let Some(size) = Size::from_wh(w, h) else {
        return;
    };
    let mut clip = PathBuilder::new();
    rectangle(&mut clip, bounds);
    let Some(clip) = clip.finish() else {
        return;
    };
    surface.push_clip_path(&clip, &FillRule::NonZero);
    surface.push_transform(&Transform::from_translate(
        bounds.x + (bounds.w - w) / 2.0,
        bounds.y + (bounds.h - h) / 2.0,
    ));
    surface.draw_image(image.clone(), size);
    surface.pop();
    surface.pop();
}

fn png(image: DynamicImage) -> Result<Vec<u8>> {
    let mut result = Cursor::new(Vec::new());
    image.write_to(&mut result, ImageFormat::Png)?;
    Ok(result.into_inner())
}

fn load_image(bytes: &[u8]) -> Result<Image> {
    let format = image::guess_format(bytes)?;
    ensure!(
        matches!(format, ImageFormat::Png | ImageFormat::Jpeg),
        "gambar harus PNG atau JPEG"
    );
    let dimensions =
        image::ImageReader::with_format(Cursor::new(bytes), format).into_dimensions()?;
    ensure!(
        u64::from(dimensions.0) * u64::from(dimensions.1) <= MAX_PIXELS,
        "gambar terlalu besar"
    );
    let data = Arc::new(bytes.to_vec()).into();
    let result = if format == ImageFormat::Png {
        Image::from_png(data, true)
    } else {
        Image::from_jpeg(data, true)
    };
    result.map_err(|error| anyhow::anyhow!("gambar tidak valid: {error}"))
}

pub fn raster_pdf(bytes: &[u8], page: u16, dpi: u32) -> Result<Vec<u8>> {
    ensure!(
        bytes.len() <= MAX_IMAGE_BYTES as usize && bytes.starts_with(b"%PDF-"),
        "PDF tidak valid atau terlalu besar"
    );
    ensure!((36..=600).contains(&dpi), "DPI harus 36 sampai 600");
    with_pdfium(|pdfium| {
        let document = pdfium
            .load_pdf_from_byte_slice(bytes, None)
            .context("PDF rusak atau diproteksi sandi")?;
        let page = document
            .pages()
            .get(page.into())
            .context("halaman PDF tidak ditemukan")?;
        let width = (f64::from(page.width().value) * f64::from(dpi) / 72.0).ceil();
        let height = (f64::from(page.height().value) * f64::from(dpi) / 72.0).ceil();
        ensure!(
            (1.0..=20_000.0).contains(&width)
                && (1.0..=20_000.0).contains(&height)
                && width * height <= MAX_PIXELS as f64,
            "raster PDF melebihi batas piksel"
        );
        let config = PdfRenderConfig::new()
            .set_target_width(width as i32)
            .set_target_height(height as i32);
        png(page.render_with_config(&config)?.as_image()?)
    })
}

fn with_pdfium<T>(operation: impl FnOnce(&Pdfium) -> Result<T>) -> Result<T> {
    let mut engine = PDFIUM
        .lock()
        .map_err(|_| anyhow::anyhow!("PDFium tidak tersedia"))?;
    if let Some(pdfium) = engine.as_ref() {
        return operation(pdfium);
    }
    let path = std::env::var_os("PDFIUM_DLL_PATH")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()?
                .parent()
                .map(|dir| dir.join(Pdfium::pdfium_platform_library_name()))
                .filter(|path| path.is_file())
        })
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../resources/pdfium")
                .join(Pdfium::pdfium_platform_library_name())
        });
    let bindings = Pdfium::bind_to_library(&path)
        .with_context(|| format!("PDFium tidak dapat dimuat dari {}", path.display()))?;
    operation(engine.insert(Pdfium::new(bindings)))
}

pub struct Planner<'a> {
    package: &'a ProjectPackage,
    directory: PathBuf,
    fonts: BTreeMap<(String, u16, bool), Typeface>,
    images: BTreeMap<String, Image>,
    background: Option<Image>,
}

impl<'a> Planner<'a> {
    pub fn new(package: &'a ProjectPackage, directory: &Path) -> Result<Self> {
        package.project.template.validate()?;
        let directory = directory
            .canonicalize()
            .context("folder sumber data tidak dapat dibaca")?;
        let template = &package.project.template;
        let mut planner = Self {
            package,
            directory,
            fonts: BTreeMap::new(),
            images: BTreeMap::new(),
            background: None,
        };
        if let Some(background) = &template.background {
            let bytes = package
                .assets
                .get(&background.asset)
                .context("aset latar tidak ditemukan")?;
            let raster;
            let bytes = if bytes.starts_with(b"%PDF-") {
                raster = raster_pdf(bytes, 0, background.raster_dpi)?;
                &raster
            } else {
                bytes
            };
            planner.background = Some(load_image(bytes)?);
        }
        for field in template.fields.iter().filter(|field| field.visible) {
            let style = match &field.kind {
                FieldKind::Text { style, .. }
                | FieldKind::Data { style, .. }
                | FieldKind::AutoNumber { style, .. } => style,
                FieldKind::Image {
                    source: ImageSource::Asset { asset },
                    ..
                }
                | FieldKind::Signature {
                    source: ImageSource::Asset { asset },
                    ..
                } => {
                    let bytes = package
                        .assets
                        .get(asset)
                        .with_context(|| format!("aset gambar tidak ditemukan: {asset}"))?;
                    if !planner.images.contains_key(asset) {
                        planner.images.insert(asset.clone(), load_image(bytes)?);
                    }
                    continue;
                }
                _ => continue,
            };
            let key = (style.font_family.clone(), style.weight, style.italic);
            if planner.fonts.contains_key(&key) {
                continue;
            }
            let font = template
                .fonts
                .iter()
                .filter(|font| font.family == style.font_family)
                .min_by_key(|font| font.weight.abs_diff(style.weight));
            let data = if let Some(font) = font {
                Some(
                    package
                        .assets
                        .get(&font.asset)
                        .context("aset font tidak ditemukan")?
                        .as_slice(),
                )
            } else {
                ensure!(
                    style.font_family == "Plus Jakarta Sans",
                    "font tidak ditemukan: {}",
                    style.font_family
                );
                None
            };
            planner
                .fonts
                .insert(key, Typeface::new(data, style.weight, style.italic)?);
        }
        Ok(planner)
    }

    pub fn plan(
        &self,
        dataset: &Dataset,
        row: &DataRow,
        sequence: u32,
    ) -> Result<(String, PagePlan)> {
        let template = &self.package.project.template;
        let mut numbers = BTreeMap::new();
        for field in &template.fields {
            if let FieldKind::AutoNumber { number, .. } = &field.kind {
                let value = number
                    .start
                    .checked_add(sequence)
                    .context("nomor otomatis melewati batas")?;
                numbers.insert(
                    number.key.as_str(),
                    format!(
                        "{}{:0width$}{}",
                        number.prefix,
                        value,
                        number.suffix,
                        width = usize::from(number.padding)
                    ),
                );
            }
        }
        let formats = &self.package.project.data.column_formats;
        let mut formatted = BTreeMap::new();
        if !formats.is_empty() {
            for (index, header) in dataset.headers.iter().enumerate() {
                if let (Some(format), Some(raw)) = (formats.get(header), row.values.get(index)) {
                    let value = format
                        .format(raw)
                        .with_context(|| format!("kolom {header}"))?;
                    formatted.insert(index, value);
                }
            }
        }
        let column_index = |key: &str| {
            let key = self
                .package
                .project
                .data
                .mapping
                .get(key)
                .map_or(key, String::as_str);
            dataset
                .headers
                .iter()
                .position(|header| header.eq_ignore_ascii_case(key))
        };
        let column = |key: &str| {
            column_index(key)
                .and_then(|index| row.values.get(index))
                .map(String::as_str)
        };
        let lookup = |key: &str, explicit: bool| {
            numbers.get(key).map(String::as_str).or_else(|| {
                let index = column_index(key)?;
                if let Some(value) = formatted.get(&index) {
                    Some(if explicit {
                        value.filter_input.as_str()
                    } else {
                        value.display.as_str()
                    })
                } else {
                    row.values.get(index).map(String::as_str)
                }
            })
        };
        let filename = render_filename_with_format(
            &self.package.project.export.naming_pattern,
            row.index,
            lookup,
        )?;
        let mut plan = PagePlan {
            width: template.page.width.to_pt() as f32,
            height: template.page.height.to_pt() as f32,
            background: self.background.clone(),
            elements: Vec::new(),
            warnings: Vec::new(),
        };
        for field in template.fields.iter().filter(|field| field.visible) {
            let bounds: BoxPt = field.into();
            if bounds.x < 0.0
                || bounds.y < 0.0
                || bounds.x + bounds.w > plan.width
                || bounds.y + bounds.h > plan.height
            {
                plan.warnings
                    .push(format!("{} berada di luar halaman", field.name));
            }
            let element = match &field.kind {
                FieldKind::Text { style, fit, .. }
                | FieldKind::Data { style, fit, .. }
                | FieldKind::AutoNumber { style, fit, .. } => {
                    let content = match &field.kind {
                        FieldKind::Text { text, .. } => text.clone(),
                        FieldKind::Data { text, .. } => {
                            render_tokens_with_format(text, false, lookup)?
                        }
                        FieldKind::AutoNumber { number, .. } => numbers
                            .get(number.key.as_str())
                            .cloned()
                            .unwrap_or_default(),
                        _ => unreachable!(),
                    };
                    ensure!(
                        content.len() <= 4096,
                        "teks bidang terlalu panjang: {}",
                        field.name
                    );
                    if matches!(field.kind, FieldKind::Data { .. }) {
                        ensure!(
                            !content.trim().is_empty(),
                            "nilai wajib kosong: {}",
                            field.name
                        );
                    }
                    let font = self
                        .fonts
                        .get(&(style.font_family.clone(), style.weight, style.italic))
                        .context("font belum dimuat")?;
                    let text = layout(font, &content, style, fit, bounds.w, bounds.h)?;
                    if text.overflow {
                        plan.warnings
                            .push(format!("{} melampaui kotak teks", field.name));
                    }
                    if text.lines.iter().any(|line| line.missing_glyph) {
                        plan.warnings.push(format!(
                            "{} berisi karakter yang tidak didukung font",
                            field.name
                        ));
                    }
                    Element::Text {
                        font: font.clone(),
                        text,
                        style: style.clone(),
                    }
                }
                FieldKind::Qr {
                    content,
                    ecc,
                    quiet_zone_modules,
                    foreground,
                    background,
                } => {
                    let content = render_tokens_with_format(content, false, lookup)?;
                    ensure!(
                        !content.is_empty() && content.len() <= 2953,
                        "muatan QR kosong atau terlalu panjang"
                    );
                    let level = match ecc {
                        QrEcc::L => EcLevel::L,
                        QrEcc::M => EcLevel::M,
                        QrEcc::Q => EcLevel::Q,
                        QrEcc::H => EcLevel::H,
                    };
                    let matrix = QrCode::with_error_correction_level(content.as_bytes(), level)
                        .context("muatan QR tidak muat")?;
                    Element::Qr {
                        matrix,
                        quiet: *quiet_zone_modules,
                        foreground: *foreground,
                        background: *background,
                    }
                }
                FieldKind::Image { source, fit } | FieldKind::Signature { source, fit } => {
                    let image = match source {
                        ImageSource::Asset { asset } => self
                            .images
                            .get(asset)
                            .context("aset gambar belum dimuat")?
                            .clone(),
                        ImageSource::Column { column: key } => {
                            let Some(value) =
                                column(key).map(str::trim).filter(|value| !value.is_empty())
                            else {
                                plan.warnings.push(format!("gambar kosong: {}", field.name));
                                continue;
                            };
                            match self.load_relative_image(value) {
                                Ok(image) => image,
                                Err(error) => {
                                    plan.warnings.push(format!("{}: {error:#}", field.name));
                                    continue;
                                }
                            }
                        }
                    };
                    Element::Image { image, fit: *fit }
                }
            };
            plan.elements
                .push((bounds, field.rotation.rem_euclid(360), element));
        }
        Ok((filename, plan))
    }

    fn load_relative_image(&self, value: &str) -> Result<Image> {
        ensure!(safe_relative(value), "path gambar relatif tidak aman");
        let path = self
            .directory
            .join(value)
            .canonicalize()
            .context("gambar tidak ditemukan")?;
        if !path.starts_with(&self.directory) {
            bail!("gambar berada di luar folder data");
        }
        load_image(&read_bounded(&path, MAX_IMAGE_BYTES)?)
    }
}
