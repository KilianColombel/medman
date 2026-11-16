use std::path::Path;
use walkdir::{DirEntry, WalkDir};

use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::files::musicfile::MusicFile;
use std::fs::canonicalize;

const SUPPORTED_EXTENSIONS: [&str; 1] = ["mp3"];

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

        if is_supported(&entry) {
            catalog.music.push(MusicFile::new(entry.path()));
        }
    }
    Ok(catalog)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn should_not_panic_on_files_without_extension() {
        // create a file without extension in temp, scan must not add anything to catalog
        let path = PathBuf::from("file_without_extension");
        let path = std::env::temp_dir().join(path);
        std::fs::write(&path, "hello").expect("write failed");
        let catalog = scan(&path);
        std::fs::remove_file(path).expect("failed to remove the created file");
        assert_eq!(
            0,
            catalog
                .expect("scan failed on a file without extension")
                .music
                .len()
        );
    }

    #[test]
    fn should_return_error_on_unreadable_path() {
        let catalog = scan(Path::new("this_folder_doesnt_exist"));
        assert_eq!(true, catalog.is_err());
    }

    #[test]
    fn should_return_absolute_path_for_relative_path() {
        let path = PathBuf::from("my_first_test_music.mp3");
        std::fs::write(&path, "a sequence of bytes that makes no sense in an mp3")
            .expect("error i couldn't create the mp3 file");
        let catalog = scan(&path);
        std::fs::remove_file(path).expect("error i couldn't remove the mp3 file");
        assert_eq!(
            true,
            catalog.expect("scan failed on a relative path").music[0]
                .metadata
                .path
                .is_absolute()
        );
    }
}
