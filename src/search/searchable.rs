use super::types::Field;
use crate::files::{
    imagefile::ImageFile,
    media::{Media, duration_to_string},
    musicfile::{Music, MusicFile},
    videofile::VideoFile,
};

/// Media that can expose additional fields to the search engine.
/// Title and tags are already provided by `Media`.
pub trait Searchable: Media {
    /// Returns `None` when the field is unavailable for this media.
    fn field_value(&self, _field: Field) -> Option<String> {
        None
    }
}

impl Searchable for ImageFile {}
impl Searchable for VideoFile {}

impl Searchable for MusicFile {
    fn field_value(&self, field: Field) -> Option<String> {
        match field {
            Field::Artist => self.artist().map(str::to_owned),
            Field::Album => self.album().map(str::to_owned),
            Field::Year => self.year().map(|year| year.to_string()),
            Field::Duration => self.duration().map(|duration| duration_to_string(Some(duration))),
            _ => None,
        }
    }
}
