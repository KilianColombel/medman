use chrono::{DateTime, Local};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::Accessor;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;
use std::fmt;
use super::tags::Tags;

use super::media::{FileMetadata, Media, duration_to_string};
/// Common properties of a music file: its tags (title, artist, album, year) and its duration.
/// Each value is `None` when it is unknown
pub trait Music: Media {
    fn title(&self)    -> Option<&str>;
    fn artist(&self)   -> Option<&str>;
    fn album(&self)    -> Option<&str>;
    fn year(&self)     -> Option<i32>;
    fn duration(&self) -> Option<Duration>;
}
/// A music file found by `scan`, with its file metadata and its tags
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicFile {
    pub metadata: FileMetadata,
    pub title:    Option<String>,
    pub artist:   Option<String>,
    pub album:    Option<String>,
    pub year:     Option<i32>,
    pub duration: Option<Duration>,
    pub tags:     Tags,
}

impl MusicFile {
    /// Builds a `MusicFile` from `path`:
    /// - the file metadata (size, modification date) with `FileMetadata::new`,
    /// - the audio tags (title, artist, album, year) and duration with Lofty.
    /// 
    /// This function never fails: if the file has no audio tag, a tag is missing,
    /// or the duration can't be read, the matching field is set to `None`.
    pub fn new(path: &Path) -> Self {
        let audio = lofty::read_from_path(path).ok();
        let tag = audio.as_ref().and_then(|audio| {
            audio.primary_tag().or_else(|| audio.first_tag())
        });

        Self {
            metadata: FileMetadata::new(path.to_path_buf()),
            title:    tag.and_then(|t| t.title()).map(|title| title.into_owned()),
            artist:   tag.and_then(|t| t.artist()).map(|artist| artist.into_owned()),
            album:    tag.and_then(|t| t.album()).map(|album| album.into_owned()),
            year:     tag.and_then(|t| t.date()).map(|date| i32::from(date.year)),
            duration: audio.as_ref().map(|audio| audio.properties().duration()),
            tags:     Tags::new(),
        }
    }
}

impl Media for MusicFile {
    fn tags(&self) -> Option<&Tags> {
        Some(&self.tags)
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

/// Here we choose how a `MusicFile` is shown to the user instead of the Debug output.
/// We print the file name first, then the metadata and tags on separate lines,
/// and finally the full path.
/// If a tag is missing we write "NA", and if there is no title we use the file name instead.
/// The duration is formatted with `duration_to_string` (mm:ss, or hh:mm:ss from one hour).
impl fmt::Display for MusicFile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {

        let path = self.path();
        let filename = path.file_name().unwrap().to_str().unwrap(); 
        let title = self.title().unwrap_or(&filename);
        let artist = self.artist().unwrap_or("NA");
        let album = self.album().unwrap_or("NA");
        let year = match self.year {
            Some(y) => y.to_string(),
            None => "NA".to_string(),
        };
        let duration = duration_to_string(self.duration());            

        writeln!(f, "{}", filename)?;
        writeln!(f, "\ttitle: {title}")?;
        writeln!(f, "\tartist: {artist}")?;
        writeln!(f, "\talbum: {album}")?;
        writeln!(f, "\tyear: {year}")?;
        writeln!(f, "\tduration: {duration}")?;
        writeln!(f, "\ttags: {}", self.tags)?;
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
