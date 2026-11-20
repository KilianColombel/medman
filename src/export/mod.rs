pub mod tools;
pub use crate::export::tools::{write2json, write2m3u, write2md, load};
use crate::error::AppError;
use std::path::Path;
use crate::files::catalog::Catalog;

pub enum ExportFormat { Markdown, M3u, Json }

impl ExportFormat {
    pub fn write(&self, catalog : &Catalog, output : &Path, hard : bool) -> Result<(), AppError> {
        match self {
            ExportFormat::Markdown => return write2md(catalog, output, hard),
            ExportFormat::M3u => return write2m3u(catalog, output, hard),
            ExportFormat::Json => return write2json(catalog, output, hard),
        }
    }

    pub fn extension(&self) -> &str {
        match self {
            ExportFormat::Markdown => return "md",
            ExportFormat::M3u => return "m3u",
            ExportFormat::Json => return "json",
        }
    }
}