use std::collections::HashSet;

use anyhow::{Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Mm100(pub i32);

impl Mm100 {
    pub const fn mm(mm: i32) -> Self {
        Self(mm.saturating_mul(100))
    }

    pub fn to_pt(self) -> f64 {
        f64::from(self.0) * 72.0 / 2540.0
    }

    pub fn from_pt(pt: f64) -> Self {
        Self((pt * 2540.0 / 72.0).round() as i32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Pt100(pub i32);

impl Pt100 {
    pub fn to_pt(self) -> f64 {
        f64::from(self.0) / 100.0
    }

    pub fn from_pt(pt: f64) -> Self {
        Self((pt * 100.0).round() as i32)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PaperPreset {
    A3,
    A4,
    A5,
    A6,
    Letter,
    Legal,
    F4,
}

impl PaperPreset {
    pub const fn size_mm(self) -> (i32, i32) {
        match self {
            Self::A3 => (297, 420),
            Self::A4 => (210, 297),
            Self::A5 => (148, 210),
            Self::A6 => (105, 148),
            Self::Letter => (216, 279),
            Self::Legal => (216, 356),
            Self::F4 => (215, 330),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct HexColor(pub [u8; 3]);

impl HexColor {
    pub fn parse(value: &str) -> Result<Self> {
        let bytes = value.as_bytes();
        ensure!(
            bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit),
            "warna harus berbentuk #RRGGBB"
        );
        let value = u32::from_str_radix(&value[1..], 16)?;
        let [_, r, g, b] = value.to_be_bytes();
        Ok(Self([r, g, b]))
    }
}

impl TryFrom<String> for HexColor {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self> {
        Self::parse(&value)
    }
}

impl From<HexColor> for String {
    fn from(value: HexColor) -> Self {
        let [r, g, b] = value.0;
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub page: PageSpec,
    pub background: Option<Background>,
    #[serde(default)]
    pub fonts: Vec<FontAsset>,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PageSpec {
    pub width: Mm100,
    pub height: Mm100,
    pub margin: Mm100,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Background {
    pub asset: String,
    pub raster_dpi: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FontAsset {
    pub family: String,
    pub asset: String,
    pub weight: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Field {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub kind: FieldKind,
    pub x: Mm100,
    pub y: Mm100,
    pub w: Mm100,
    pub h: Mm100,
    #[serde(default)]
    pub rotation: i32,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "yes")]
    pub visible: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FieldKind {
    Text {
        text: String,
        style: TextStyle,
        fit: Fit,
    },
    Data {
        text: String,
        style: TextStyle,
        fit: Fit,
    },
    AutoNumber {
        number: NumberSpec,
        style: TextStyle,
        fit: Fit,
    },
    Qr {
        content: String,
        ecc: QrEcc,
        quiet_zone_modules: u8,
        foreground: HexColor,
        background: HexColor,
    },
    Image {
        source: ImageSource,
        fit: ImageFit,
    },
    Signature {
        source: ImageSource,
        fit: ImageFit,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NumberSpec {
    pub key: String,
    pub prefix: String,
    pub suffix: String,
    pub start: u32,
    pub padding: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum QrEcc {
    L,
    M,
    Q,
    H,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ImageSource {
    Asset { asset: String },
    Column { column: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum ImageFit {
    Contain,
    Cover,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TextStyle {
    pub font_family: String,
    pub weight: u16,
    pub italic: bool,
    pub font_size: Pt100,
    pub color: HexColor,
    pub align: TextAlign,
    pub valign: VAlign,
    pub line_height_pct: u16,
    pub letter_spacing: Pt100,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Fit {
    pub mode: FitMode,
    pub min_font_size: Pt100,
    pub max_lines: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum FitMode {
    None,
    Shrink,
    WrapShrink,
}

pub(crate) fn safe_relative(path: &str) -> bool {
    !path.is_empty()
        && path.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with([' ', '.'])
                && !part
                    .chars()
                    .any(|c| c.is_control() || "\\:<>|\"?*".contains(c))
                && !windows_reserved(part)
        })
}

pub(crate) fn windows_reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|n| {
            matches!(
                n,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

pub(crate) fn valid_key(value: &str) -> bool {
    let mut bytes = value.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl Template {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.schema_version == 1,
            "versi skema template tidak didukung"
        );
        ensure!(
            !self.id.trim().is_empty() && !self.name.trim().is_empty(),
            "ID dan nama template wajib diisi"
        );
        ensure!(
            (1..=60000).contains(&self.page.width.0) && (1..=60000).contains(&self.page.height.0),
            "ukuran halaman harus positif dan paling besar 600 mm"
        );
        ensure!(
            (0..=self.page.width.0.min(self.page.height.0) / 2).contains(&self.page.margin.0),
            "margin halaman di luar batas"
        );
        ensure!(
            self.fields.len() <= 500 && self.fonts.len() <= 64,
            "template melebihi batas bidang atau font"
        );
        if let Some(background) = &self.background {
            ensure!(
                safe_relative(&background.asset) && background.asset.starts_with("assets/"),
                "path latar tidak aman"
            );
            ensure!(
                (1..=600).contains(&background.raster_dpi),
                "DPI latar harus 1 sampai 600"
            );
        }
        for font in &self.fonts {
            ensure!(
                safe_relative(&font.asset)
                    && font.asset.starts_with("fonts/")
                    && !font.family.trim().is_empty()
                    && (1..=1000).contains(&font.weight),
                "aset font tidak valid"
            );
        }
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        let mut keys = HashSet::new();
        for field in &self.fields {
            ensure!(
                field
                    .id
                    .strip_prefix("f_")
                    .is_some_and(|tail| !tail.is_empty()
                        && tail
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
                    && ids.insert(&field.id),
                "ID bidang tidak valid atau berulang: {}",
                field.id
            );
            ensure!(
                !field.name.trim().is_empty() && names.insert(&field.name),
                "nama bidang kosong atau berulang"
            );
            ensure!(
                (1..=120000).contains(&field.w.0)
                    && (1..=120000).contains(&field.h.0)
                    && (-120000..=120000).contains(&field.x.0)
                    && (-120000..=120000).contains(&field.y.0),
                "geometri bidang di luar batas: {}",
                field.id
            );
            match &field.kind {
                FieldKind::Text { style, fit, .. }
                | FieldKind::Data { style, fit, .. }
                | FieldKind::AutoNumber { style, fit, .. } => {
                    ensure!(
                        (1..=100_000).contains(&style.font_size.0)
                            && (1..=style.font_size.0).contains(&fit.min_font_size.0)
                            && fit.max_lines != 0
                            && (50..=400).contains(&style.line_height_pct)
                            && (1..=1000).contains(&style.weight)
                            && (-10000..=10000).contains(&style.letter_spacing.0),
                        "gaya teks tidak valid: {}",
                        field.id
                    );
                }
                FieldKind::Qr {
                    quiet_zone_modules, ..
                } => ensure!(
                    (4..=32).contains(quiet_zone_modules),
                    "quiet zone QR harus 4 sampai 32 modul"
                ),
                FieldKind::Image { source, .. } | FieldKind::Signature { source, .. } => {
                    if let ImageSource::Asset { asset } = source {
                        ensure!(
                            safe_relative(asset) && asset.starts_with("assets/"),
                            "path aset gambar tidak aman"
                        );
                    }
                }
            }
            if let FieldKind::AutoNumber { number, .. } = &field.kind {
                ensure!(
                    valid_key(&number.key) && keys.insert(&number.key) && number.padding <= 20,
                    "kunci nomor tidak valid atau berulang: {}",
                    number.key
                );
            }
        }
        Ok(())
    }

    pub fn demo() -> Self {
        let style = |size| TextStyle {
            font_family: "Plus Jakarta Sans".into(),
            font_size: Pt100(size),
            weight: 400,
            italic: false,
            color: HexColor([19, 35, 54]),
            align: TextAlign::Center,
            valign: VAlign::Middle,
            line_height_pct: 115,
            letter_spacing: Pt100(0),
        };
        let fit = |min, lines| Fit {
            mode: FitMode::WrapShrink,
            min_font_size: Pt100(min),
            max_lines: lines,
        };
        let field = |id: &str, name: &str, x, y, w, h, kind| Field {
            id: id.into(),
            name: name.into(),
            x: Mm100::mm(x),
            y: Mm100::mm(y),
            w: Mm100::mm(w),
            h: Mm100::mm(h),
            kind,
            visible: true,
            locked: false,
            rotation: 0,
        };
        Self {
            schema_version: 1,
            id: "certiforge-demo".into(),
            name: "Sertifikat Pelatihan".into(),
            page: PageSpec {
                width: Mm100::mm(330),
                height: Mm100::mm(215),
                margin: Mm100::mm(10),
            },
            background: None,
            fonts: Vec::new(),
            fields: vec![
                field(
                    "f_judul",
                    "Judul",
                    20,
                    24,
                    290,
                    25,
                    FieldKind::Text {
                        text: "Sertifikat Pelatihan".into(),
                        style: style(4000),
                        fit: fit(3200, 1),
                    },
                ),
                field(
                    "f_nama",
                    "Nama",
                    20,
                    72,
                    290,
                    38,
                    FieldKind::Data {
                        text: "{{nama|trim}}".into(),
                        style: style(5200),
                        fit: fit(2400, 2),
                    },
                ),
                field(
                    "f_acara",
                    "Acara",
                    20,
                    115,
                    290,
                    18,
                    FieldKind::Data {
                        text: "Atas partisipasi dalam {{acara|trim}}".into(),
                        style: style(2100),
                        fit: fit(1400, 2),
                    },
                ),
                field(
                    "f_nomor",
                    "Nomor",
                    20,
                    149,
                    290,
                    14,
                    FieldKind::AutoNumber {
                        number: NumberSpec {
                            key: "nomor".into(),
                            prefix: "".into(),
                            suffix: "".into(),
                            start: 1,
                            padding: 4,
                        },
                        style: style(1300),
                        fit: fit(1000, 1),
                    },
                ),
                field(
                    "f_qr",
                    "QR",
                    151,
                    169,
                    28,
                    28,
                    FieldKind::Qr {
                        content: "CERTIFORGE-{{nomor}}".into(),
                        ecc: QrEcc::M,
                        quiet_zone_modules: 4,
                        foreground: HexColor([0, 0, 0]),
                        background: HexColor([255, 255, 255]),
                    },
                ),
            ],
        }
    }
}
