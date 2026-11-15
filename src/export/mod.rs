use std::fs::File;
use std::path::Path;
use serde_json::to_writer_pretty;
use crate::files::catalog::Catalog;
use crate::files::musicfile::MusicFile;
use crate::error::AppError;
use std::time::Duration;
use std::fs::OpenOptions;
use std::io::Write;

/// Writes a catalog to a JSON file.
///
/// If "hard" is "true", the file is created (or overwritten) with the content of "catalog".
///
/// If "hard" is "false" and the file already exists, the existing catalog
/// is loaded and only the music files whose path is not already present
/// are added. If the file does not exist, it behaves like "hard = true".
///
/// # Errors
///
/// Returns an ["AppError"] if the file cannot be created, read or written, or if the existing JSON is invalid.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::write2json;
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
                if !old_cat.music.iter().any(|x| x.metadata.path == m.metadata.path) {
                    old_cat.music.push(m.clone());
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
fn format_duration(d: &Duration) -> String {
    let total = d.as_secs();
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    return format!("{:02}:{:02}:{:02}", h, m, s)
}

/// Writes a catalog to a Markdown file as a table.
///
/// If "hard" is "true", the file is created (or overwritten) with a table
/// header followed by one row per music file.
///
/// If "hard" is "false" and the file already exists, the rows are appended
/// at the end of the file without rewriting the header. Duplicates are kept.
/// If the file does not exist, it behaves like "hard = true".
///
/// Missing fields are written as "N/A".
///
/// # Errors
///
/// Returns an ["AppError"] if the file cannot be created, opened or written.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::write2md;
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
        writeln!(file, "| Title | Artist | Album | Year | Duration |")?;
        writeln!(file, "| --- | --- | --- | --- | --- |")?;
    }   
    else {
        if output.exists(){
            file = OpenOptions::new().append(true).open(output)?;
        }
        else {
            write2md(catalog, output, true)?;
            return Ok(())
        }
    }
    for m in &catalog.music {
        let title = m.title.as_deref().unwrap_or("N/A");
        let artist = m.artist.as_deref().unwrap_or("N/A");
        let album = m.album.as_deref().unwrap_or("N/A");
        let year = m.year.map(|x| x.to_string()).unwrap_or(String::from("N/A"));
        let duration = m.duration.map(|x| format_duration(&x)).unwrap_or(String::from("N/A"));
        writeln!(file, "| {} | {} | {} | {} | {} |", title, artist, album, year, duration)?;
    }
    return Ok(())
}

/// Writes a catalog to an M3U playlist file.
///
/// If "hard" is "true", the file is created (or overwritten) with the
/// "#EXTM3U" header followed by two lines per music file: an "#EXTINF"
/// line with the duration and "artist - title", then the file path.
///
/// If "hard" is "false" and the file already exists, the music files are
/// appended at the end without rewriting the header. Duplicates are kept.
/// If the file does not exist, it behaves like "hard = true".
///
/// An unknown duration is written as "-1" and missing fields are left empty.
///
/// # Errors
///
/// Returns an ["AppError"] if the file cannot be created, opened or written.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::write2m3u;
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


/// Loads a catalog from a JSON file.
///
/// # Errors
///
/// Returns an ["AppError"] if the file does not exist, cannot be read, or does not contain a valid catalog.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use medman::export::load;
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

#[cfg(test)]
mod tests {
    use super::*;

    // Test catalogue
    fn test_cat() -> Catalog{
        let mut m1 = MusicFile::new(Path::new("music/dreams.mp3"));
        m1.title = Some("Dreams".to_string());
        m1.artist = Some("Fleetwood Mac".to_string());
        m1.album = Some("Rumours".to_string());
        m1.year = Some(1977);

        let mut m2 = MusicFile::new(Path::new("music/bohemian.mp3"));
        m2.title = Some("Bohemian Rhapsody".to_string());
        m2.artist = Some("Queen".to_string());
        m2.album = Some("A Night at the Opera".to_string());
        m2.year = Some(1975);
        let mut cat = Catalog::default();
        cat.music.push(m1);
        cat.music.push(m2);
        return cat
    }


    #[test]
    fn t_w2json() {
        let mut cat = test_cat();
        let path = Path::new("test_merge.json");

        // When hard == true
        write2json(&cat, path, true).unwrap();

        // When hard == false
        let mut m1 = MusicFile::new(Path::new("music/dreams.mp3"));
        m1.title = Some("Dreams".to_string());
        m1.artist = Some("Fleetwood Mac".to_string());
        m1.album = Some("Rumours".to_string());
        m1.year = Some(1977);
        cat.music.push(m1);

        // Add the same music
        write2json(&cat, path, false).unwrap();
        let relu1 = load(path).unwrap();
        assert_eq!(2, relu1.music.len());

        let mut m3 = MusicFile::new(Path::new("music/hotel_california.mp3"));
        m3.title = Some("Hotel California".to_string());
        m3.artist = Some("Eagles".to_string());
        m3.album = Some("Hotel California".to_string());
        m3.year = Some(1976);
        cat.music.push(m3);

        // Add new music
        write2json(&cat, path, false).unwrap();
        let relu2 = load(path).unwrap();
        assert_eq!(3, relu2.music.len());
    }   

    #[test]
    fn t_load() {
        let cat = test_cat();
        write2json(&cat, Path::new("test4.json"), true).unwrap();
        let ld = load(Path::new("test4.json")).unwrap();

        // Test of the same number of music
        assert_eq!(cat.music.len(), ld.music.len());
        // Test of the first piece of title
        assert_eq!(cat.music[0].title, ld.music[0].title);
    }

    #[test]
    fn t_format_duration() {
        // Test of the format HH:MM:SS
        assert_eq!("01:02:05", format_duration(&Duration::from_secs(3725)));
        // Test of a zero duration
        assert_eq!("00:00:00", format_duration(&Duration::from_secs(0)));
    }

    #[test]
    fn t_w2md() {
        let cat = test_cat();
        let path = Path::new("test_md.md");

        // When hard == true
        write2md(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the header and the 2 music
        assert_eq!(4, content.lines().count());
        // Test of the first title
        assert!(content.contains("Dreams"));

        // When hard == false
        write2md(&cat, path, false).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the 2 new music added at the end
        assert_eq!(6, content.lines().count());
    }
    
    #[test]
    fn t_w2m3u() {
        let cat = test_cat();
        let path = Path::new("test_m3u.m3u");

        // When hard == true
        write2m3u(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the header and 2 lines per music
        assert_eq!(5, content.lines().count());
        // Test of the first music with an unknown duration
        assert!(content.contains("#EXTINF:-1,Fleetwood Mac - Dreams"));
        // Test of the first path
        assert!(content.contains("music/dreams.mp3"));

        // When hard == false
        write2m3u(&cat, path, false).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the 2 new music added at the end
        assert_eq!(9, content.lines().count());
    }
}