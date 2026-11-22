pub mod tools;
#[cfg(test)]
mod tests;
pub use crate::export::tools::{write2json, write2m3u, write2md, write2csv, load, choose_output};
use clap::ValueEnum;
use crate::error::AppError;
use std::path::Path;
use crate::files::catalog::Catalog;

/// Output formats available to export a catalog.
///
/// Each format knows how to write a catalog to a file and which file
/// extension it uses.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ExportFormat {
    /// Markdown table, see [`write2md`]. 
    Markdown, 
    /// M3U playlist readable by media players like VLC, see [`write2m3u`].
    M3u, 
    /// JSON file that can be loaded again with [`load`], see [`write2json`].
    Json,
    /// Csv file, see [`write2csv`].
    Csv, 
}


impl ExportFormat {
    /// Writes `catalog` to `output` using this format.
    ///
    /// If `hard` is `true`, the file is replaced. Otherwise the content is
    /// added to the existing file (see each "write2*" function for details).
    ///
    /// # Errors
    ///
    /// Returns an [`AppError`] if the file cannot be created, opened,
    /// read or written.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::path::Path;
    /// use medman::export::ExportFormat;
    /// use medman::files::catalog::Catalog;
    ///
    /// let catalog = Catalog::default();
    /// ExportFormat::Markdown.write(&catalog, Path::new("catalog.md"), true).unwrap();
    /// ```
    pub fn write(&self, catalog : &Catalog, output : &Path, hard : bool) -> Result<(), AppError> {
        match self {
            ExportFormat::Markdown => return write2md(catalog, output, hard),
            ExportFormat::M3u => return write2m3u(catalog, output, hard),
            ExportFormat::Json => return write2json(catalog, output, hard),
            ExportFormat::Csv => return write2csv(catalog, output, hard),
        }
    }

    /// Returns the file extension of this format, without the dot.
    ///
    /// # Examples
    ///
    /// ```
    /// use medman::export::ExportFormat;
    ///
    /// assert_eq!(ExportFormat::Markdown.extension(), "md");
    /// assert_eq!(ExportFormat::M3u.extension(), "m3u");
    /// ```
    pub fn extension(&self) -> &str {
        match self {
            ExportFormat::Markdown => return "md",
            ExportFormat::M3u => return "m3u",
            ExportFormat::Json => return "json",
            ExportFormat::Csv => return "csv",
        }
    }
}