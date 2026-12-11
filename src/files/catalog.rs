use super::imagefile::ImageFile;
use super::media::Media;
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

impl Catalog {
    /// Iterates over borrowed media, in music, image, then video order.
    /// Exposes their common `Media` properties without copying the files.
    pub fn iter(&self) -> impl Iterator<Item = &dyn Media> {
        self.music.iter().map(|file| file as &dyn Media)
            .chain(self.images.iter().map(|file| file as &dyn Media))
            .chain(self.videos.iter().map(|file| file as &dyn Media))
    }

    fn is_empty(&self) -> bool {
        self.music.is_empty() && self.images.is_empty() && self.videos.is_empty()
    }
}

impl fmt::Display for Catalog {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {

        if self.is_empty() {
            return write!(f, "{}", "Empty catalog");
        }

        for music_file in self.music.iter() {
            write!(f, "\n{music_file}")?;
        }

        for image_file in self.images.iter() {
            write!(f, "\n{image_file}")?;
        }
        
        for video_file in self.videos.iter() {
            // write!(f, "\n{video_file}")?;
        }

        Ok(())
    }
}
