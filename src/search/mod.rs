pub mod lexer;
pub mod parser;
pub mod types;
pub mod normalize;
pub mod matching;
//use crate::search::types::Field;
use crate::search::matching::matches_music;
use crate::files::catalog::Catalog;
use crate::error::AppError;

pub fn search_(catalog: &Catalog, text: &str) -> Result<Catalog, AppError> {
    // 1. Parse once. If the text is not a valid query, stop here with an error.
    let query = parser::parse(text).map_err(|_| AppError::WrongQuery)?;

    // 2. Walk through the catalog and keep the matching songs.
    let mut result = Catalog::default();
    for music in &catalog.music{
        if matches_music(music, &query) { // the same
            result.music.push(music.clone()); // add it to result 
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::musicfile::MusicFile;
    use id3::{Tag, TagLike, Version};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    /// Crée un vrai mp3 (copie de sans-tags.mp3) avec les tags donnés,
    /// puis le lit avec MusicFile::new.
    fn music(title: &str, artist: &str, album: &str) -> MusicFile {
        let dir = std::env::temp_dir().join("medman_search_tests");
        std::fs::create_dir_all(&dir).unwrap();

        // nom unique : les tests tournent en parallèle
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = dir.join(format!("{}_{}.mp3", std::process::id(), n));

        std::fs::copy("tests/media/sans-tags.mp3", &path).unwrap();

        let mut tag = Tag::new();
        tag.set_title(title);
        tag.set_artist(artist);
        tag.set_album(album);
        tag.write_to_path(&path, Version::Id3v24).unwrap();

        MusicFile::new(&path)
    }
    fn sample_catalog() -> Catalog {
        let mut c = Catalog::default();
        c.music.push(music("Bohemian Rhapsody", "Queen", "A Night at the Opera"));
        c.music.push(music("Another One Bites the Dust", "Queen", "The Game"));
        c.music.push(music("La Vie en rose", "Édith Piaf", "La Vie en rose"));
        c
    }

    #[test]
    fn several_results() {
        let r = search_(&sample_catalog(), "artist:Queen").unwrap();
        assert_eq!(r.music.len(), 2);
    }

    #[test]
    fn single_result() {
        let r = search_(&sample_catalog(), "title:Bohemian").unwrap();
        assert_eq!(r.music.len(), 1);
    }

    #[test]
    fn no_match_gives_empty_catalog() {
        let r = search_(&sample_catalog(), "artist:Inconnu").unwrap();
        assert!(r.music.is_empty());
    }

    #[test]
    fn empty_catalog_gives_empty_result() {
        let r = search_(&Catalog::default(), "artist:Queen").unwrap();
        assert!(r.music.is_empty());
    }

    #[test]
    fn invalid_query_is_wrong_query() {
        let r = search_(&sample_catalog(), "((( ???");
        assert!(matches!(r, Err(AppError::WrongQuery)));
    }

    #[test]
    fn not_excludes_matches() {
        // "NOT artist:a" existe dans tes tests de parser
        let r = search_(&sample_catalog(), "NOT artist:Queen").unwrap();
        assert_eq!(r.music.len(), 1);
    }

    #[test]
    fn source_catalog_is_unchanged() {
        let c = sample_catalog();
        let _ = search_(&c, "artist:Queen").unwrap();
        assert_eq!(c.music.len(), 3);
    }

    #[test]
    fn case_insensitive() {
        let r = search_(&sample_catalog(), "artist:queen").unwrap();
        assert_eq!(r.music.len(), 2); // échoue si normalize ne gère pas la casse
    }

    #[test]
    fn accent_insensitive() {
        let r = search_(&sample_catalog(), "artist:edith").unwrap();
        assert_eq!(r.music.len(), 1); // échoue si normalize ne retire pas les accents
    }
}