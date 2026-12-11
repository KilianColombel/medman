pub mod lexer;
pub mod parser;
pub mod types;
pub mod normalize;
pub mod matching;
pub mod searchable;
use crate::search::matching::matches;
use crate::files::catalog::Catalog;
use crate::error::AppError;

pub fn search(catalog: &Catalog, text: &str) -> Result<Catalog, AppError> {
    // 1. Parse once. If the text is not a valid query, stop here with an error.
    let query = parser::parse(text).map_err(|_| AppError::WrongQuery)?;

    // Keep each media type in its original catalog collection.
    Ok(Catalog {
        music: catalog.music.iter()
            .filter(|music| matches(*music, &query)).cloned().collect(),
        images: catalog.images.iter()
            .filter(|image| matches(*image, &query)).cloned().collect(),
        videos: catalog.videos.iter()
            .filter(|video| matches(*video, &query)).cloned().collect(),
    })
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use crate::files::musicfile::MusicFile;
//     use id3::{Tag, TagLike, Version};
//     use std::sync::atomic::{AtomicUsize, Ordering};
//     use std::time::Duration;
//     static COUNTER: AtomicUsize = AtomicUsize::new(0);

//     /// Creates a real mp3 (a copy of sans-tags.mp3) with the given tags,
//     /// then reads it with MusicFile::new.
//     fn music(title: &str, artist: &str, album: &str, year: i32, duration: u64) -> MusicFile {
//         let dir = std::env::temp_dir().join("medman_search_tests");
//         std::fs::create_dir_all(&dir).unwrap();

//         // unique name: the tests run in parallel
//         let n = COUNTER.fetch_add(1, Ordering::SeqCst);
//         let path = dir.join(format!("{}_{}.mp3", std::process::id(), n));

//         std::fs::copy("tests/media/sans-tags.mp3", &path).unwrap();

//         let mut tag = Tag::new();
//         tag.set_title(title);
//         tag.set_artist(artist);
//         tag.set_album(album);
//         tag.set_year(year);
//         tag.write_to_path(&path, Version::Id3v24).unwrap();

//         let mut m = MusicFile::new(&path);
//         m.duration = Some(Duration::from_secs(duration)); // a different duration for each song (adapt the field name/type)
//         m
//     }

//     fn sample_catalog() -> Catalog {
//         let mut c = Catalog::default();
//         c.music.push(music("Bohemian Rhapsody", "Queen", "A Night at the Opera", 1975, 355));
//         c.music.push(music("Another One Bites the Dust", "Queen", "The Game", 1980, 215));
//         c.music.push(music("La Vie en rose", "Édith Piaf", "La Vie en rose", 1947, 185));
//         c
//     }



//     #[test]
//     fn several_results() {
//         let r = search(&sample_catalog(), "artist:Queen").unwrap();
//         assert_eq!(r.music.len(), 2);
//     }

//     #[test]
//     fn single_result() {
//         let r = search(&sample_catalog(), "title:Bohemian").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }

//     #[test]
//     fn no_match_gives_empty_catalog() {
//         let r = search(&sample_catalog(), "artist:Inconnu").unwrap();
//         assert!(r.music.is_empty());
//     }

//     #[test]
//     fn empty_catalog_gives_empty_result() {
//         let r = search(&Catalog::default(), "artist:Queen").unwrap();
//         assert!(r.music.is_empty());
//     }

//     #[test]
//     fn invalid_query_is_wrong_query() {
//         let r = search(&sample_catalog(), "((( ???");
//         assert!(matches!(r, Err(AppError::WrongQuery)));
//     }

//     #[test]
//     fn not_excludes_matches() {
//         let r = search(&sample_catalog(), "NOT artist:Queen").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }

//     #[test]
//     fn source_catalog_is_unchanged() {
//         let c = sample_catalog();
//         let _ = search(&c, "artist:Queen").unwrap();
//         assert_eq!(c.music.len(), 3);
//     }

//     #[test]
//     fn case_insensitive() {
//         let r = search(&sample_catalog(), "artist:queen").unwrap();
//         assert_eq!(r.music.len(), 2);
//     }

//     #[test]
//     fn accent_insensitive() {
//         let r = search(&sample_catalog(), "artist:edith").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }

//     // ---------- year ----------

//     #[test]
//     fn year_filter() {
//         let r = search(&sample_catalog(), "year:1975").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }

//     #[test]
//     fn year_no_match() {
//         let r = search(&sample_catalog(), "year:2020").unwrap();
//         assert!(r.music.is_empty());
//     }

//     #[test]
//     fn year_combined_with_artist() {
//         let r = search(&sample_catalog(), "artist:Queen AND year:1980").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }

//     // ---------- duration ----------

//     #[test]
//     fn duration_filter() {
//         // 355 s = 5:55
//         let r = search(&sample_catalog(), "duration:05:55").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }

//     #[test]
//     fn duration_no_match() {
//         let r = search(&sample_catalog(), "duration:09:59").unwrap();
//         assert!(r.music.is_empty());
//     }

//     #[test]
//     fn year_and_duration() {
//         // 215 s = 3:35
//         let r = search(&sample_catalog(), "year:1980 AND duration:03:35").unwrap();
//         assert_eq!(r.music.len(), 1);
//     }
// }