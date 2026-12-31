//! Offline document generation for CertiForge.

mod batch;
mod columns;
mod data;
mod model;
mod pdf;
mod project;
mod text;
mod tokens;

pub use batch::*;
pub use columns::*;
pub use data::*;
pub use model::*;
pub use pdf::*;
pub use project::*;
pub use tokens::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn check_font(bytes: &[u8]) -> anyhow::Result<()> {
    text::Typeface::new(Some(bytes), 400, false).map(drop)
}
