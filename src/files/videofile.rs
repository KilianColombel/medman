use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};
use std::time::Duration;

use super::media::{FileMetadata, Media};

/// A video file stroes its resolution and duration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoFile {
    pub metadata: FileMetadata,
    /// Frame width and height in pixels
    pub resolution: Option<(u32, u32)>,
    pub duration: Option<Duration>,
}

impl VideoFile {
    pub fn new(path: &Path) -> Self {
        Self {
            metadata: FileMetadata::new(path.to_path_buf()),
            resolution: None, // TODO: implement resolution fetching
            duration: None, // TODO: implement duration fetching
        }
    }
}

impl Media for VideoFile {
    fn path(&self) -> &Path {
        &self.metadata.path
    }

    fn size_bytes(&self) -> Option<u64> {
        self.metadata.size_bytes
    }

    fn modified_at(&self) -> Option<DateTime<Local>> {
        self.metadata.modified_at
    }

    fn tags(&self) -> Option<&BTreeSet<String>> {
        None
    }
}
