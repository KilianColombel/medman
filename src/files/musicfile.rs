use id3::{Tag, TagLike};
use mp3_duration;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{Duration, SystemTime};
use std::fmt;

use super::media::{FileMetadata, Media, duration_to_string};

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
        let tag = match Tag::read_from_path(path) {
            Ok(t) => Some(t),
            Err(_) => None,
        };

        let duree = match mp3_duration::from_path(path) {
            Ok(d) => Some(d),
            Err(_) => None,
        };

        Self {
            metadata: FileMetadata::new(path.to_path_buf()),
            title: match &tag {
                Some(t) => match t.title() {
                    Some(st) => Some(st.to_string()),
                    None => None,
                },
                None => None,
            },
            artist: match &tag {
                Some(t) => match t.artist() {
                    Some(st) => Some(st.to_string()),
                    None => None,
                },
                None => None,
            },
            album: match &tag {
                Some(t) => match t.album() {
                    Some(st) => Some(st.to_string()),
                    None => None,
                },
                None => None,
            },
            year: match &tag {
                Some(t) => t.year(),
                None => None,
            },
            duration: duree,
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

impl fmt::Display for MusicFile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {

        let path = self.path();
        let filename = path.file_name().unwrap().to_str().unwrap(); // https://stackoverflow.com/questions/73845791/how-to-remove-path-and-get-the-filename-in-rust
        let title = self.title().unwrap_or(&filename);
        let artist = self.artist().unwrap_or("NA");
        let album = self.album().unwrap_or("NA");

        let duration = duration_to_string(self.duration()); 
            

        writeln!(f, "{}", filename)?;

        writeln!(f, "\ttitle: {title}")?;
        writeln!(f, "\tartist: {artist}")?;
        writeln!(f, "\talbum: {album}")?;
        writeln!(f, "\tduration: {duration}")?;
        writeln!(f, "\t{}", path.display())?;

        Ok(())
    }
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn should_read_tags_of_test_files_with_tags() {
        let path = Path::new("tests/media/MC Borrow - Some ou None.mp3");
        let musc = MusicFile::new(path);
        assert_eq!(Some("Some ou None"), musc.title());
    }
    #[test]

    fn should_put_none_to_tags_of_test_files_without_tags() {
        let path = Path::new("tests/media/sans-tags.mp3");
        let musc = MusicFile::new(path);
        assert_eq!(None, musc.title());
    }
}
