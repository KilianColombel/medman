use std::path::Path;
use walkdir::{DirEntry, WalkDir};

use crate::files::catalog::Catalog;
use crate::files::musicfile::MusicFile;
use std::fs::canonicalize;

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

pub fn scan(path: &Path) -> Catalog {
    let mut catalog: Catalog = Catalog::default();

    let path = match canonicalize(path) {
        Ok(absolute_path) => absolute_path,
        Err(e) => {
            eprintln!("failed in generating the absolute path : {}", e);
            return catalog;
        }
    };

    //so from here the path is absolute

    let walker = WalkDir::new(path).into_iter();

    for entry in walker {
        let entry = match entry {
            //if there was no problem with walker we keep entry
            Ok(entry) => entry,
            //if walker had a problem for example permission was refused we pass to the next element of the iterator
            Err(e) => {
                eprintln!("Problème avec walkdir : {}", e);
                continue;
            }
        };

        if is_supported(&entry) {
            catalog.music.push(MusicFile::new(entry.path()));
        }
    }
    catalog
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn should_not_panic_on_files_without_extension() {
        // créer un fichier dans temp sans extension scan doit rien rajouter a catalog
        let path = PathBuf::from("fichier_sans_extension");
        let path = std::env::temp_dir().join(path);
        std::fs::write(&path, "hello").expect("erreur de write");
        let catalog = scan(&path);
        std::fs::remove_file(path).expect("erreur de suppression du fichier criee");
        assert_eq!(0, catalog.music.len());
    }

    #[test]
    fn should_not_panic_on_unreadable_path() {
        let catalog = scan(Path::new("this_folder_doesnt_exist"));
        assert_eq!(0, catalog.music.len());
    }

    #[test]
    fn should_return_absolute_path_for_relative_path() {
        let path = PathBuf::from("ma-premiere_music_de_test.mp3");
        std::fs::write(&path, "une suite d'octets qui n'a pas de sens dans le mp3")
            .expect("erreur j'ai pas pu créer le fichier mp3");
        let catalog = scan(&path);
        std::fs::remove_file(path).expect("erreur j'ai pas pu supprimer le fichier mp3");
        assert_eq!(true, catalog.music[0].metadata.path.is_absolute());
    }
}
