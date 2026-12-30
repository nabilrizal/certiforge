//! Offline document generation for CertiForge.

mod batch;
mod data;
mod model;
mod pdf;
mod project;
mod text;
mod tokens;

pub use batch::*;
pub use data::*;
pub use model::*;
pub use pdf::*;
pub use project::*;
pub use tokens::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
