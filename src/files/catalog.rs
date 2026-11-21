use super::imagefile::ImageFile;
use super::musicfile::MusicFile;
use super::videofile::VideoFile;
use serde::{Serialize, Deserialize};

/// Media files collected by a scan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub music: Vec<MusicFile>,
    pub images: Vec<ImageFile>,
    pub videos: Vec<VideoFile>,
}
