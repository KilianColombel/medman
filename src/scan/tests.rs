use std::path::PathBuf;

use super::*;

#[test]
fn should_not_panic_on_files_without_extension() {
    // create a file without extension in temp, scan must not add anything to catalog
    let path = PathBuf::from("file_without_extension");
    let path = std::env::temp_dir().join(path);
    std::fs::write(&path, "hello").expect("write failed");
    let catalog = scan(&path, false);
    std::fs::remove_file(path).expect("failed to remove the created file");
    assert_eq!(
        0,
        catalog
            .expect("scan failed on a file without extension")
            .music
            .len()
    );
}

#[test]
fn should_return_error_on_unreadable_path() {
    let catalog = scan(Path::new("this_folder_doesnt_exist"), false);
    assert_eq!(true, catalog.is_err());
}

#[test]
fn should_return_absolute_path_for_relative_path() {
    let path = PathBuf::from("my_first_test_music.mp3");
    std::fs::write(&path, "a sequence of bytes that makes no sense in an mp3")
        .expect("error i couldn't create the mp3 file");
    let catalog = scan(&path, false);
    std::fs::remove_file(path).expect("error i couldn't remove the mp3 file");
    assert_eq!(
        true,
        catalog.expect("scan failed on a relative path").music[0]
            .metadata
            .path
            .is_absolute()
    );
}


#[test]
fn should_put_png_files_in_images() {
    // the folder we gave to path contains 8 png files and no mp3
    let catalog = scan(Path::new("tests/media/images"), false).expect("scan return an error couldn't work ");
    assert_eq!(8, catalog.images.len());
    assert_eq!(0, catalog.music.len());
}
