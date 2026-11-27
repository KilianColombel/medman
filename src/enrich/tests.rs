use std::path::Path;

use super::tag::{add_tags, remove_tags};
use crate::files::catalog::Catalog;
use crate::files::musicfile::MusicFile;

// Test catalogue
fn test_cat() -> Catalog {
    let mut m1 = MusicFile::new(Path::new("music/dreams.mp3"));
    m1.title = Some("Dreams".to_string());
    m1.artist = Some("Fleetwood Mac".to_string());

    let mut m2 = MusicFile::new(Path::new("music/bohemian.mp3"));
    m2.title = Some("Bohemian Rhapsody".to_string());
    m2.artist = Some("Queen".to_string());

    let mut cat = Catalog::default();
    cat.music.push(m1);
    cat.music.push(m2);
    cat
}

#[test]
fn t_add_tags() {
    let mut cat = test_cat();

    // When the tag is added to the matching music
    add_tags(&mut cat, "artist:Queen", "rock").unwrap();

    // Test of the tag on the matching music only
    assert!(cat.music[1].tags.contains("rock"));
    assert!(!cat.music[0].tags.contains("rock"));
}

#[test]
fn t_add_tags_no_duplicate() {
    let mut cat = test_cat();

    // When the same tag is added twice
    add_tags(&mut cat, "artist:Queen", "rock").unwrap();
    add_tags(&mut cat, "artist:Queen", "rock").unwrap();

    // Test of the tag stored only once
    assert_eq!(1, cat.music[1].tags.len());
}

#[test]
fn t_remove_tags() {
    let mut cat = test_cat();
    add_tags(&mut cat, "artist:Queen", "rock").unwrap();

    // When the tag is removed
    remove_tags(&mut cat, "artist:Queen", "rock").unwrap();

    // Test of the tag removed
    assert!(!cat.music[1].tags.contains("rock"));
}