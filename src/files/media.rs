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
    /// Builds the metadata of a file, reading its size from the disk.
    /// If the size cannot be read, `size_bytes` is set to `None`.
    pub fn new(path: PathBuf) -> Self {
        let size_bytes = match metadata(&path) {
            Ok(info) => Some(info.len()),
            // No error message here: unreadable entries are already reported by scan (walkdir).
            Err(_) => None,
        };
        Self {
            path,
            size_bytes,
            modified_at: None,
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
}
