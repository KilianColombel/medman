use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::path::Path;
use super::media::{FileMetadata, Media};
use super::tags::Tags;
use std::fmt;

/// Common properties of an image file, on top of the `Media` ones:
/// its dimensions in pixels and the date the photo was taken.
/// Each value is `None` when it is unknown. `ImageFile` implements it.
pub trait Image: Media {
    fn dimensions(&self) -> Option<(u32, u32)>;
    fn taken_at(&self) -> Option<&str>;
}

/// An image file and its dimensions, when known
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageFile {
    pub metadata: FileMetadata,
    pub title: Option<String>,
    /// Width and height in pixels
    pub dimensions: Option<(u32, u32)>,
    /// Date and time the photo was taken (EXIF), when known
    pub taken_at: Option<String>,
    /// GPS location where the photo was taken (EXIF), when known
    pub location: Option<String>,
    /// Use to classify an image
    #[serde(default)] // In case we have last version of json file
    pub tags: Tags,
}

impl ImageFile {
    pub fn new(path: &Path) -> Self {
        Self {
            metadata:   FileMetadata::new(path.to_path_buf()),
            title:      None,
            // we read the width and height with the image crate, .ok() gives None if the file can't be read as an image
            dimensions: image::image_dimensions(path).ok(),
            taken_at:   Self::read_taken_at(path),
            location:   Self::read_location(path),
            tags:       Tags::new(),
        }
    }
    /// Reads the date and time the photo was taken from its EXIF data.
    /// Returns `None` if the file can't be opened, has no EXIF, or has no date.
    fn read_taken_at(path: &Path) -> Option<String> {
        // open the image file, None if it can't be opened
        let file = std::fs::File::open(path).ok()?;
        // buffer so the exif crate can read the file chunk by chunk
        let mut buff = std::io::BufReader::new(file);
        // the decoder of the exif crate
        let reader = exif::Reader::new();
        // decode the EXIF block into a list of fields, None if the image has no EXIF
        let exif_data = reader.read_from_container(&mut buff).ok()?;
        // look for the date the photo was taken, None if missing
        // we search in the main image (PRIMARY) because the thumbnail almost never has a date
        let field = exif_data.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY)?;
        // turn the value into text
        Some(field.display_value().to_string())
    }

    fn read_location(path: &Path) -> Option<String> {
        let file =       std::fs::File::open(path).ok()?;
        let mut buffer = std::io::BufReader::new(file);
        let reader =     exif::Reader::new();
        let exif =       reader.read_from_container(&mut buffer).ok()?;

        let lat =  exif.get_field(exif::Tag::GPSLatitude,  exif::In::PRIMARY)?;
        let long = exif.get_field(exif::Tag::GPSLongitude, exif::In::PRIMARY)?;

        // north south east west info verification
        exif.get_field(exif::Tag::GPSLatitudeRef,  exif::In::PRIMARY)?;
        exif.get_field(exif::Tag::GPSLongitudeRef, exif::In::PRIMARY)?;

        let output = format!("{}, {}", lat.display_value().with_unit(&exif), long.display_value().with_unit(&exif));
        Some(output)
    }
}

impl Media for ImageFile {
    fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    fn tags(&self) -> &Tags {
        &self.tags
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

impl Image for ImageFile {
    fn dimensions(&self) -> Option<(u32, u32)> {
        self.dimensions
    }
    //we borrow the taken_at but the texte not the string because we want imagefile to keep it not lose it
    fn taken_at(&self) -> Option<&str> {
        self.taken_at.as_deref()
    }
}

impl fmt::Display for ImageFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path();
        let filename = path.file_name().unwrap_or(path.as_os_str());
        let dimensions = self.dimensions().map(|(width, height)| format!("{width}x{height}")).unwrap_or_else(|| "NA".to_string());
        let taken_at = self.taken_at().unwrap_or("NA");
        let location = self.location.as_deref().unwrap_or("NA");

        writeln!(f, "{}", filename.to_string_lossy())?;
        writeln!(f, "\tdimensions: {dimensions}")?;
        writeln!(f, "\ttaken_at: {taken_at}")?;
        writeln!(f, "\tlocation: {location}")?;
        if !self.tags.is_empty() { writeln!(f, "\ttags: {}", self.tags)?; }
        writeln!(f, "\t{}", path.display())
    }
}

#[cfg(test)]

mod test {

    use super::*;

    #[test]

    pub fn should_read_dimension_of_picture_on_existing_path() {
        let path = Path::new("tests/media/images/A River Runs Through It.png");
        let image = ImageFile::new(path);
        assert_eq!(Some((192, 108)), image.dimensions());
    }

    #[test]

    pub fn should_return_none_if_a_picture_doesnt_have_exif_date() {
        let path = Path::new("tests/media/images/A River Runs Through It.png");
        let image = ImageFile::new(path);
        assert_eq!(None, image.taken_at());
    }
}
