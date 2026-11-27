use std::collections::BTreeSet;
use std::fs::metadata;
use std::path::{Path, PathBuf};
use std::time::Duration;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Local};

/// Information shared by media files.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub path: PathBuf,
    pub size_bytes: Option<u64>,
    pub modified_at: Option<DateTime<Local>>,
}

impl FileMetadata {
    /// Builds the metadata of a file, reading its size and modification date from the disk.
    /// If a value cannot be read, it is set to `None`.
    pub fn new(path: PathBuf) -> Self {
        let infos_meta = metadata(&path);
        let size_bytes = match &infos_meta {
            Ok(info) => Some(info.len()),
            // No error message here: unreadable entries are already reported by scan (walkdir).
            Err(_) => None,
        };

        let modified_at = match &infos_meta {
            Ok(info) => match info.modified() {
                Ok(date) => Some(date.into()),
                Err(_) => None,
            },
            Err(_) => None,
        };
        Self {
            path,
            size_bytes,
            modified_at,
        }
    }
}

/// Common properties of a media file.
pub trait Media {
    fn path(&self) -> &Path;
    fn size_bytes(&self) -> Option<u64>;
    fn modified_at(&self) -> Option<DateTime<Local>>;

    /// Tags attached to the media, or `None` when tags are unavailable.
    fn tags(&self) -> Option<&BTreeSet<String>>;

    fn extension(&self) -> Option<&std::ffi::OsStr> {
        self.path().extension()
    }
}

/// Formats an optional duration as `mm:ss`, or `hh:mm:ss` from one hour, or "NA" when it is unknown.
pub fn duration_to_string(duration: Option<Duration>) -> String {
    match duration {
        Some(d) => {
            //we transorm the duration to seconds 
            let seconds = d.as_secs();
            let hours = seconds / 3600;
            let minutes = (seconds % 3600) / 60;
            let secs = seconds % 60;

            //if we have at least one hour the form will be 
            if hours > 0 {
                format!("{:02}:{:02}:{:02}", hours, minutes, secs)
            } else {
                //if we have less than 1 hour the form will be 
                format!("{:02}:{:02}", minutes, secs)
            }
        }
        None => String::from("NA"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_is_none_if_file_does_not_exist() {
        let meta = FileMetadata::new(PathBuf::from("this_file_does_not_exist"));
        assert_eq!(None, meta.size_bytes);
        assert_eq!(None, meta.modified_at);
    }

    #[test]
    fn metadata_is_some_if_file_exists() {
        //i used write to generate a file that i know its size to check that size_bytes returns it
        let path = PathBuf::from("test_size_bytes.txt");
        std::fs::write(&path, "hello").expect("write didn't work");
        let meta = FileMetadata::new(path.clone());
        std::fs::remove_file(&path).expect("remove didn't work");
        assert_eq!(Some(5), meta.size_bytes);
        assert_ne!(None, meta.modified_at);
    }

    #[test]
    fn duration_to_string_is_na_if_parameter_is_none() {
        assert_eq!("NA", duration_to_string(None));
    }

    #[test]
    fn duration_to_string_if_seconds_are_under_one_hour() {
        assert_eq!("03:05", duration_to_string(Some(Duration::from_secs(185))));
    }

    #[test]
    fn duration_to_string_if_seconds_are_over_one_hour() {
        assert_eq!("01:02:05", duration_to_string(Some(Duration::from_secs(3725))));
    }
}
