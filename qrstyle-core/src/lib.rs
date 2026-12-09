//! qrstyle-core — motor de generación de QR con estilos.
//!
//! El SVG es la única fuente de verdad: las vistas previas y los PNG se
//! obtienen rasterizando exactamente el mismo documento SVG.

pub mod color;
pub mod content;
pub mod matrix;
pub mod preset;
pub mod preview;
pub mod raster;
pub mod style;
pub mod svg;

pub use color::{contrast_ratio, normalize_hex};
pub use content::{build_content, Content};
pub use matrix::{neighbors, MatrixInfo};
pub use preset::{HistoryEntry, Preset};
pub use raster::{render_png, verify, verify_png, verify_svg, Verification};
pub use style::{
    BodyShape, ClearShape, EccLevel, EyeFrame, EyePupil, Gradient, GradientKind, Logo, LogoClip,
    Style,
};
pub use svg::{generate, generate_text, GeneratedQr, Warning, WarningSeverity};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("contenido vacío")]
    EmptyContent,
    #[error("contenido demasiado largo para un QR (máximo versión 40)")]
    ContentTooLong,
    #[error("color inválido: {0}")]
    InvalidColor(String),
    #[error("logo inválido: {0}")]
    InvalidLogo(String),
    #[error("error generando matriz QR: {0}")]
    Qr(String),
    #[error("error rasterizando SVG: {0}")]
    Raster(String),
    #[error("error de E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("error de JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
