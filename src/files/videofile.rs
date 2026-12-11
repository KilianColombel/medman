use chrono::{DateTime, Local};
use id3::{Tag, TagLike};
use serde::{Deserialize, Serialize};
use std::path::Path;
use super::tags::Tags;
use std::time::Duration;

use super::media::{FileMetadata, Media};
// pub trait Music: Media {
//     fn title(&self) -> Option<&str>;
//     fn artist(&self) -> Option<&str>;
//     fn album(&self) -> Option<&str>;
//     fn year(&self) -> Option<i32>;
//     fn duration(&self) -> Option<Duration>;
// }
// /// A video file stroes its resolution and duration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoFile {
    pub metadata: FileMetadata,
    // pub title: Option<String>,
    // pub director: Option<String>,
    // pub year: Option<String>,
    pub resolution: Option<(u32, u32)>,
    pub duration: Option<Duration>,
    pub tags: Tags,
}

// impl VideoFile {
//     pub fn new(path: &Path) -> Self {
//         let tag = Tag::read_from_path(path).ok();
//         Self {
//             metadata: FileMetadata::new(path.to_path_buf()),
//             resolution: None, // TODO: implement resolution fetching
//             tags: Tags::new(),
//             duration: mp3_duration::from_path(path).ok(),

//         }
//     }
// }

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

    fn tags(&self) -> Option<&Tags> {
        None
    }
}
