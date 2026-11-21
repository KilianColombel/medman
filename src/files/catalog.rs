use super::musicfile::MusicFile;
use serde::{Serialize, Deserialize};
use std::fmt;

/// Media files collected by a scan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub music: Vec<MusicFile>,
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