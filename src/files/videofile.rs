use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::path::Path;
use super::tags::Tags;
use std::time::Duration;

use super::media::{FileMetadata, Media};
/// A video file with common media metadata and optional video properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoFile {
    pub metadata: FileMetadata,
    pub title: Option<String>,
    pub resolution: Option<(u32, u32)>,
    pub duration: Option<Duration>,
    pub tags: Tags,
}

impl VideoFile {
    /// Registers the file without decoding its video stream.
    /// Title, resolution and duration remain unknown; search can use the filename.
    pub fn new(path: &Path) -> Self {
        Self {
            metadata: FileMetadata::new(path.to_path_buf()),
            title: None,
            resolution: None,
            duration: None,
            tags: Tags::new(),
        }
    }
}

impl Media for VideoFile {
    fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    fn path(&self) -> &Path {
        &self.metadata.path
    }

    fn size_bytes(&self) -> Option<u64> {
        self.metadata.size_bytes
    }

    fn modified_at(&self) -> Option<DateTime<Local>> {
        self.metadata.modified_at
    }

    fn tags(&self) -> &Tags {
        &self.tags
    }
}

impl std::fmt::Display for VideoFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let path = self.path();
        let filename = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
        let title = self.title().unwrap_or(&filename);
        let resolution = self.resolution
            .map(|(width, height)| format!("{width}x{height}"))
            .unwrap_or_else(|| "NA".into());
        writeln!(f, "{filename}")?;
        writeln!(f, "\ttitle: {title}")?;
        writeln!(f, "\tresolution: {resolution}")?;
        writeln!(f, "\tduration: {}", super::media::duration_to_string(self.duration))?;
        writeln!(f, "\ttags: {}", self.tags)?;
        writeln!(f, "\t{}", path.display())
    }
}
