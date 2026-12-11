use std::path::Path;
use walkdir::WalkDir;

use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::files::imagefile::ImageFile;
use crate::files::musicfile::MusicFile;
use crate::files::videofile::VideoFile;
use std::fs::canonicalize;

/// Walks `path` recursively and builds a `Catalog` with the supported files it finds.
/// Returns `Err(AppError)` if the path does not exist.
/// Entries that can't be read are skipped with a message on stderr unless quiet is set.
/// Supports mp3/flac audio, png/jpg images, and mp4/m4v/mkv/avi/mov/webm videos.
/// Extensions are case-insensitive; files are sorted into their catalog collection.
pub fn scan(path: &Path, quiet: bool) -> Result<Catalog, AppError> {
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
                if !quiet { eprintln!("skipping this file, it can't be read : {}", e); }
                continue;
            }
        };
        if !entry.path().is_file() {
            continue;
        }
        let extension = entry.path().extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match extension.as_str() {
            "mp3" | "flac" | "ogg" | "wav" => catalog.music.push(MusicFile::new(entry.path())),
            "png" | "jpg" => catalog.images.push(ImageFile::new(entry.path())),
            "mp4" | "m4v" | "mkv" | "avi" | "mov" | "webm" => {
                catalog.videos.push(VideoFile::new(entry.path()));
            }
            _ => {}
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests;
