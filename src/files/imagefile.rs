use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::SystemTime;

use super::media::{FileMetadata, Media};

/// An image file and its dimensions, when known
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageFile {
    pub metadata: FileMetadata,
    /// Width and height in pixels
    pub dimensions: Option<(u32, u32)>,
}

impl ImageFile {
    pub fn new(path: &Path) -> Self {
        Self {
            metadata: FileMetadata::new(path.to_path_buf()),
            // we read the width and height with the image crate, .ok() gives None if the file can't be read as an image
            dimensions: image::image_dimensions(path).ok(),
        }
    }
}

impl Media for ImageFile {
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
