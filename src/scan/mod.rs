use std::path::Path;
use walkdir::{DirEntry, WalkDir};

use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::files::imagefile::ImageFile;
use crate::files::musicfile::MusicFile;
use std::fs::canonicalize;

/// File extensions kept by `scan`
const SUPPORTED_EXTENSIONS: [&str; 3] = ["mp3", "png", "jpg"];

/// Returns `true` if the entry is a file whose extension is supported,
/// `false` otherwise (for example  a directory or a file without extension).
fn is_supported(entry: &DirEntry) -> bool {
    // we check if the file has an extension
    match entry.path().extension() {
        //if an extension exists we check that it's really a file and also that this extension is supported
        Some(ext) => {
            entry.path().is_file() && SUPPORTED_EXTENSIONS.contains(&ext.to_str().unwrap())
        }
        //the file has no extension (example : License) so we don't take it into account
        None => false,
    }
}

/// Walks `path` recursively and builds a `Catalog` with the supported files it finds.
/// Returns `Err(AppError)` if the path does not exist.
/// Entries that can't be read are skipped with a message on stderr
/// Files are sorted by type: mp3 go to `catalog.music`, png and jpg go to `catalog.images`.
/// Only the path is filled for now (no image dimensions yet).
pub fn scan(path: &Path) -> Result<Catalog, AppError> {
    let mut catalog: Catalog = Catalog::default();

    let path = canonicalize(path)?;

    //so from here the path is absolute

    let walker = WalkDir::new(path).into_iter();

    for entry in walker {
        let entry = match entry {
            //if there was no problem with walker we keep entry
            Ok(entry) => entry,
            //if walker had a problem for example permission was refused we pass to the next element of the iterator
            Err(e) => {
                eprintln!("skipping this file, it can't be read : {}", e);
                continue;
            }
        };
        // we look at the extension to know in which catalog list the file goes (mp3 -> music, png/jpg -> images)
        if is_supported(&entry) {
            match entry.path().extension() {
                Some(ext) if ext == "mp3" => {
                    catalog.music.push(MusicFile::new(entry.path()));
                }
                Some(ext) if ext == "png" || ext == "jpg" => {
                    catalog.images.push(ImageFile::new(entry.path()));
                }
                _ => {}
            }
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests;
