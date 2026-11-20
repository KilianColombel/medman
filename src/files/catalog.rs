use super::musicfile::MusicFile;
use serde::{Serialize, Deserialize};

/// Media files collected by a scan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub music: Vec<MusicFile>,
}
