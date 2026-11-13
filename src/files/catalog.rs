use super::musicfile::MusicFile;

/// Media files collected by a scan.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    pub music: Vec<MusicFile>,
}
