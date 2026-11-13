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
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            size_bytes: None,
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
