use std::fs::File;
use std::path::{Path, PathBuf};
use serde_json::to_writer_pretty;
use crate::files::catalog::Catalog;
use crate::error::AppError;
use std::time::Duration;
use std::fs::OpenOptions;
use std::io::Write;
use crate::export::ExportFormat;

/// Writes a catalog to a JSON file.
///
/// If `hard` is `true`, the file is created (or overwritten) with the content of `catalog`.
///
/// If `hard` is `false` and the file already exists, the existing catalog
/// is loaded and only the music files whose path is not already present
/// are added. If the file does not exist, it behaves like `hard = true`.
///
/// # Errors
///
/// Returns an [`AppError`] if the file cannot be created, read or written, or if the existing JSON is invalid.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::tools::write2json;
/// use medman::files::catalog::Catalog;
///
/// let catalog = Catalog::default();
/// // Overwrite the file
/// write2json(&catalog, Path::new("catalog.json"), true).unwrap();
/// // Add only the new music files
/// write2json(&catalog, Path::new("catalog.json"), false).unwrap();
/// ```
pub fn write2json(catalog : &Catalog, output : &Path, hard : bool) -> Result<(), AppError> {
    let file : File;
    if hard {
        file = File::create(output)?;
        to_writer_pretty(file, catalog)?;
    }
    else {
        if output.exists() {
            let mut old_cat = load(output)?;
            for m in &catalog.music {
                match old_cat.music.iter().position(|x| x.metadata.path == m.metadata.path) {
                    Some(i) => old_cat.music[i] = m.clone(),
                    None => old_cat.music.push(m.clone()),
                }
            }
            for i in &catalog.images {
                match old_cat.images.iter().position(|x| x.metadata.path == i.metadata.path) {
                    Some(y) => old_cat.images[y] = i.clone(),
                    None => old_cat.images.push(i.clone()),
                }
            }
            write2json(&old_cat, output, true)?;
        }
        else {
            write2json(catalog, output, true)?;
        }
    }
    return Ok(())
}

/// Formats a duration as `HH:MM:SS`.
pub fn format_duration(d: &Duration) -> String {
    let total = d.as_secs();
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    return format!("{:02}:{:02}:{:02}", h, m, s)
}

/// Writes one Markdown table row per music file of the catalog.
fn write_music_rows(file : &mut File, catalog : &Catalog) -> Result<(), AppError> {
    for m in &catalog.music {
            let title = m.title.as_deref().unwrap_or("N/A");
            let artist = m.artist.as_deref().unwrap_or("N/A");
            let album = m.album.as_deref().unwrap_or("N/A");
            let year = m.year.map(|x| x.to_string()).unwrap_or(String::from("N/A"));
            let duration = m.duration.map(|x| format_duration(&x)).unwrap_or(String::from("N/A"));
            writeln!(file, "| {} | {} | {} | {} | {} |", title, artist, album, year, duration)?;
    }
    Ok(())
}

/// Writes one Markdown table row per image file of the catalog.
fn write_images_rows(file : &mut File, catalog : &Catalog) -> Result<(), AppError> {
    for i in &catalog.images {
        let file_name = i.metadata.path.file_name().and_then(|n| n.to_str()).unwrap_or("N/A");
        let size = i.metadata.size_bytes.map(|x| x.to_string()).unwrap_or(String::from("N/A"));
        let dimensions = i.dimensions.map(|(x, y)| format!("{}x{}", x, y)).unwrap_or(String::from("N/A"));
        let taken_at = i.taken_at.as_deref().unwrap_or("N/A");
        let location = i.location.as_deref().unwrap_or("N/A");
        writeln!(file, "| {} | {} | {} | {} | {} |", file_name, size, dimensions, taken_at, location)?;
    }
    Ok(())
}

/// Writes a catalog to a Markdown file with a music table and an image table.
///
/// If `hard` is `true`, the file is created (or overwritten) with a
/// `## Music` section and a `## Images` section, each with its table.
///
/// If `hard` is `false` and the file already exists, the new music files are
/// added at the end of the music table and the new images at the end of the
/// image table. Duplicates are kept. If the file does not exist, it behaves
/// like `hard = true`.
///
/// Missing fields are written as `N/A`.
///
/// # Errors
///
/// Returns [`AppError::InvalidMarkdown`] if the existing file has no
/// `## Images` section, or an [`AppError`] if the file cannot be read or written.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::tools::write2md;
/// use medman::files::catalog::Catalog;
///
/// let catalog = Catalog::default();
/// // Overwrite the file
/// write2md(&catalog, Path::new("catalog.md"), true).unwrap();
/// // Append new rows at the end
/// write2md(&catalog, Path::new("catalog.md"), false).unwrap();
/// ```
pub fn write2md(catalog : &Catalog, output : &Path, hard : bool) -> Result<(), AppError> {
    let mut file : File;
    if hard {
        file = File::create(output)?;
        writeln!(file, "## Music")?;
        writeln!(file, "| Title | Artist | Album | Year | Duration |")?;
        writeln!(file, "| --- | --- | --- | --- | --- |")?;
        write_music_rows(&mut file, catalog)?;

        writeln!(file)?;

        writeln!(file, "## Images")?;
        writeln!(file, "| File_name | Size | Dimensions | Taken_at | Location |")?;
        writeln!(file, "| --- | --- | --- | --- | --- |")?;
        write_images_rows(&mut file, catalog)?;
    }
    else {
        if output.exists(){
            let old_text = std::fs::read_to_string(output)?;
            file = File::create(output)?;
            match old_text.split_once("## Images") {
                Some((avant, apres)) => {
                    writeln!(file, "{}", avant.trim_end())?;
                    write_music_rows(&mut file, catalog)?;
                    writeln!(file)?;
                    writeln!(file, "## Images{}", apres.trim_end())?;
                    write_images_rows(&mut file, catalog)?;
                },
                None => return Err(AppError::InvalidMarkdown),
            }
        }
        else {
            write2md(catalog, output, true)?;
            return Ok(())
        }
    }
    return Ok(())
}

/// Writes a catalog to an M3U playlist file.
///
/// If `hard` is `true`, the file is created (or overwritten) with the
/// `#EXTM3U` header followed by two lines per music file: an `#EXTINF`
/// line with the duration and "artist - title", then the file path.
///
/// If `hard` is `false` and the file already exists, the music files are
/// appended at the end without rewriting the header. Duplicates are kept.
/// If the file does not exist, it behaves like `hard = true`.
///
/// An unknown duration is written as "-1" and missing fields are left empty.
///
/// # Errors
///
/// Returns an [`AppError`] if the file cannot be created, opened or written.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::tools::write2m3u;
/// use medman::files::catalog::Catalog;
///
/// let catalog = Catalog::default();
/// // Overwrite the playlist
/// write2m3u(&catalog, Path::new("playlist.m3u"), true).unwrap();
/// // Append new music at the end
/// write2m3u(&catalog, Path::new("playlist.m3u"), false).unwrap();
/// ```
pub fn write2m3u(catalog : &Catalog, output : &Path, hard : bool) -> Result<(), AppError> {
    let mut file : File;
    if hard {
        file = File::create(output)?;
        writeln!(file, "#EXTM3U")?;
    }
    else {
        if output.exists() {
            file = OpenOptions::new().append(true).open(output)?;
        }
        else {
            write2m3u(catalog, output, true)?;
            return Ok(())
        }
    }
    for m in &catalog.music {
        let title = m.title.as_deref().unwrap_or("");
        let artist = m.artist.as_deref().unwrap_or("");
        let duration = m.duration.map(|x| x.as_secs() as i64).unwrap_or(-1);
        writeln!(file, "#EXTINF:{},{} - {}", duration, artist, title)?;
        writeln!(file, "{}", m.metadata.path.display())?;
    }
    return Ok(())
}

/// Writes a catalog to a CSV file.
///
/// If `hard` is `true`, the file is created (or overwritten) with a header
/// line (`title,artist,album,year,duration`) followed by one line per music
/// file.
///
/// If `hard` is `false` and the file already exists, the lines are appended
/// at the end of the file without rewriting the header. Duplicates are kept.
/// If the file does not exist, it behaves like `hard = true`.
///
/// Missing fields are left empty and the duration is written as `HH:MM:SS`.
/// Values containing commas or quotes are escaped automatically.
///
/// # Errors
///
/// Returns an [`AppError`] if the file cannot be created, opened or written.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::write2csv;
/// use medman::files::catalog::Catalog;
///
/// let catalog = Catalog::default();
/// // Overwrite the file
/// write2csv(&catalog, Path::new("catalog.csv"), true).unwrap();
/// // Append new lines at the end
/// write2csv(&catalog, Path::new("catalog.csv"), false).unwrap();
/// ```
pub fn write2csv(catalog : &Catalog, output : &Path, hard : bool) -> Result<(), AppError> {
    let file : File;
    let mut wtr;
    if hard {
        file = File::create(output)?;
        wtr = csv::Writer::from_writer(file);
        wtr.write_record(&["title","artist","album","year","duration"])?;
    } 
    else {
        if output.exists() {
            file = OpenOptions::new().append(true).open(output)?;
            wtr = csv::Writer::from_writer(file);
        }
        else {
            write2csv(catalog, output, true)?;
            return Ok(())
        }
    }
    for m in &catalog.music {
        let title = m.title.as_deref().unwrap_or("");
        let artist = m.artist.as_deref().unwrap_or("");
        let album = m.album.as_deref().unwrap_or("");
        let year = m.year.map(|x| x.to_string()).unwrap_or(String::from(""));
        let duration = m.duration.map(|x| format_duration(&x)).unwrap_or(String::from(""));
        wtr.write_record(&[title, artist, album, year.as_str(), duration.as_str()])?;
    }
    wtr.flush()?;
    return Ok(())
}

/// Loads a catalog from a JSON file.
///
/// # Errors
///
/// Returns an [`AppError`] if the file does not exist, cannot be read, or does not contain a valid catalog.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::tools::load;
/// use medman::files::catalog::Catalog;
///
/// let catalog = load(Path::new("catalog.json")).unwrap();
/// println!("{} music files", catalog.music.len());
/// ```
pub fn load(path: &Path) -> Result<Catalog, AppError> {
    let file = File::open(path)?;
    let cat : Catalog = serde_json::from_reader(file)?;
    return Ok(cat)
}

/// Chooses the output path and format of a save.
///
/// The format defaults to JSON when `format` is `None`.
/// The path is `output` when given, otherwise `catalog.<extension>` in the
/// `medman` folder of the user data directory, which is created if needed.
///
/// | `format`  | `output`  | path                             | format |
/// |-----------|-----------|----------------------------------|--------|
/// | `None`    | `None`    | `<data_dir>/medman/catalog.json` | JSON   |
/// | `Some(f)` | `None`    | `<data_dir>/medman/catalog.<ext>`| `f`    |
/// | `None`    | `Some(p)` | `p`                              | JSON   |
/// | `Some(f)` | `Some(p)` | `p`                              | `f`    |
///
/// # Errors
///
/// Returns [`AppError::NoDataDir`] if the user data directory cannot be
/// found, or an [`AppError`] if the `medman` folder cannot be created.
///
/// # Examples
///
/// ```no_run
/// use std::path::{Path, PathBuf};
/// use medman::export::{choose_output, ExportFormat};
///
/// let (path, format) = choose_output(Some(ExportFormat::Markdown), Some(Path::new("music.md"))).unwrap();
/// assert_eq!(path, PathBuf::from("music.md"));
/// assert_eq!(format.extension(), "md");
/// ```
pub fn choose_output(format : Option<ExportFormat>, output : Option<&Path>) -> Result<(PathBuf, ExportFormat),AppError> {
    let f = format.unwrap_or(ExportFormat::Json);
    let out = match output {
        Some(p) => p.to_path_buf(),
        None => {
            let path = dirs::data_dir().ok_or(AppError::NoDataDir)?.join("medman");
            std::fs::create_dir_all(&path)?;
            path.join(format!("catalog.{}", f.extension())) // no ';' <=> returned as out
        },
    };
    return Ok((out, f))
}