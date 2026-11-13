use std::path::Path;
use walkdir::{DirEntry, WalkDir};

use crate::files::musicfile::MusicFile;

const SUPPORTED_EXTENSIONS: [&str; 1] = ["mp3"];

fn is_supported(entry: &DirEntry) -> bool {
    // on vérifie si le fichier a une extension
    match entry.path().extension() {
        //si une extension existe on vérifie si c'est bien un fichier et aussi si cette extension est supporté
        Some(ext) => {
            entry.path().is_file() && SUPPORTED_EXTENSIONS.contains(&ext.to_str().unwrap())
        }
        //le fichier n'a pas d'extension (exemple : Licence) on le prend pas en consédiration
        None => false,
    }
}

pub fn scan(path: &Path) -> Vec<MusicFile> {
    let mut music_files: Vec<MusicFile> = Vec::new();
    let walker = WalkDir::new(path).into_iter();
    for entry in walker {
        let entry = entry.unwrap(); //TODO gérer l'erreur
        if is_supported(&entry) {
            music_files.push(MusicFile::new(entry.path()));
        }
    }
    music_files
}
