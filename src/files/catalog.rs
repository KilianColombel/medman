use super::imagefile::ImageFile;
use super::musicfile::MusicFile;
use super::videofile::VideoFile;
use serde::{Serialize, Deserialize};
use std::fmt;

/// Media files collected by a scan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub music: Vec<MusicFile>,
    pub images: Vec<ImageFile>,
    pub videos: Vec<VideoFile>,
}


impl fmt::Display for Catalog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {

        if self.music.is_empty() {
            return write!(f, "{}", "Empty catalog");
        }

        for music_file in self.music.iter() {
            write!(f, "\n{music_file}")?;
        }

        Ok(())
    }
}