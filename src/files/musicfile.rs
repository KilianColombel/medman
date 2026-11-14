use std::path::Path;
use std::time::{Duration, SystemTime};
use serde::{Serialize, Deserialize};

use super::media::{FileMetadata, Media};

pub trait Music: Media {
    fn title(&self) -> Option<&str>;
    fn artist(&self) -> Option<&str>;
    fn album(&self) -> Option<&str>;
    fn year(&self) -> Option<i32>;
    fn duration(&self) -> Option<Duration>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicFile {
    pub metadata: FileMetadata,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<i32>,
    pub duration: Option<Duration>,
}

impl MusicFile {
    pub fn new(path: &Path) -> Self {
        Self {
            metadata: FileMetadata::new(path.to_path_buf()),
            title: None,
            artist: None,
            album: None,
            year: None,
            duration: None,
        }
    }
}

impl Media for MusicFile {
    fn path(&self) -> &Path {
        &self.metadata.path
    }
    fn size_bytes(&self) -> Option<u64> {
        self.metadata.size_bytes
    }
    fn modified_at(&self) -> Option<SystemTime> {
        self.metadata.modified_at
    }
}

impl Music for MusicFile {
    fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
    fn artist(&self) -> Option<&str> {
        self.artist.as_deref()
    }
    fn album(&self) -> Option<&str> {
        self.album.as_deref()
    }
    fn year(&self) -> Option<i32> {
        self.year
    }
    fn duration(&self) -> Option<Duration> {
        self.duration
    }
}
