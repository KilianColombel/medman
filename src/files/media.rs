use std::fs::metadata;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Information shared by media files.
#[derive(Debug, Clone)]
pub struct FileMetadata {
    pub path: PathBuf,
    pub size_bytes: Option<u64>,
    pub modified_at: Option<SystemTime>,
}

impl FileMetadata {
    /// Builds the metadata of a file, reading its size and modification date from the disk.
    /// If a value cannot be read, it is set to `None`.
    pub fn new(path: PathBuf) -> Self {
        let infos_meta = metadata(&path);
        let size_bytes = match &infos_meta {
            Ok(info) => Some(info.len()),
            // No error message here: unreadable entries are already reported by scan (walkdir).
            Err(_) => None,
        };

        let modified_at = match &infos_meta {
            Ok(info) => match info.modified() {
                Ok(date) => Some(date),
                Err(_) => None,
            },
            Err(_) => None,
        };
        Self {
            path,
            size_bytes,
            modified_at,
        }
    }
}

/// Common properties of a media file.
pub trait Media {
    fn path(&self) -> &Path;
    fn size_bytes(&self) -> Option<u64>;
    fn modified_at(&self) -> Option<SystemTime>;

    fn extension(&self) -> Option<&std::ffi::OsStr> {
        self.path().extension()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_bytes_is_none_if_file_does_not_exist() {
        let meta = FileMetadata::new(PathBuf::from("ce_fichier_n_existe_pas"));
        assert_eq!(None, meta.size_bytes);
    }

    #[test]
    fn size_bytes_is_some_if_file_exists() {
        //i used write to generate a file that i know its size to check that size_bytes returns it
        let chemin = PathBuf::from("test_size_bytes.txt");
        std::fs::write(&chemin, "hello").expect("write didn't work");
        let meta = FileMetadata::new(chemin.clone());
        std::fs::remove_file(&chemin).expect("remove didn't work");
        assert_eq!(Some(5), meta.size_bytes);
    }
}
