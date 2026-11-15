use std::fs::File;
use std::path::Path;
use serde_json::to_writer_pretty;
use crate::files::catalog::Catalog;
use crate::files::musicfile::MusicFile;
use crate::error::AppError;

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

}