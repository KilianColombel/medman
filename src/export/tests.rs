#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::musicfile::MusicFile;
    use crate::files::imagefile::ImageFile;

    // Test catalogue
    fn test_cat() -> Catalog {
        let mut m1 = MusicFile::new(Path::new("music/dreams.mp3"));
        m1.title = Some("Dreams".to_string());
        m1.artist = Some("Fleetwood Mac".to_string());
        m1.album = Some("Rumours".to_string());
        m1.year = Some(1977);

        let mut m2 = MusicFile::new(Path::new("music/bohemian.mp3"));
        m2.title = Some("Bohemian Rhapsody".to_string());
        m2.artist = Some("Queen".to_string());
        m2.album = Some("A Night at the Opera".to_string());
        m2.year = Some(1975);

        let i1 = ImageFile::new(Path::new("photos/plage.jpg"));

        let mut cat = Catalog::default();
        cat.music.push(m1);
        cat.music.push(m2);
        cat.images.push(i1);
        cat
    }


    #[test]
    fn t_w2json() {
        let mut cat = test_cat();
        let path = Path::new("test_merge.json");

        // When hard == true
        write2json(&cat, path, true).unwrap();

        // When hard == false
        let mut m1 = MusicFile::new(Path::new("music/dreams.mp3"));
        m1.title = Some("Dreams".to_string());
        m1.artist = Some("Fleetwood Mac".to_string());
        m1.album = Some("Rumours".to_string());
        m1.year = Some(1977);
        cat.music.push(m1);

        // Add the same music
        write2json(&cat, path, false).unwrap();
        let relu1 = load(path).unwrap();
        assert_eq!(2, relu1.music.len());

        let mut m3 = MusicFile::new(Path::new("music/hotel_california.mp3"));
        m3.title = Some("Hotel California".to_string());
        m3.artist = Some("Eagles".to_string());
        m3.album = Some("Hotel California".to_string());
        m3.year = Some(1976);
        cat.music.push(m3);

        // Add new music
        write2json(&cat, path, false).unwrap();
        let relu2 = load(path).unwrap();
        assert_eq!(3, relu2.music.len());
    }   

    #[test]
    fn t_load() {
        let cat = test_cat();
        write2json(&cat, Path::new("test4.json"), true).unwrap();
        let ld = load(Path::new("test4.json")).unwrap();

        // Test of the same number of music
        assert_eq!(cat.music.len(), ld.music.len());
        // Test of the first piece of title
        assert_eq!(cat.music[0].title, ld.music[0].title);
    }

    #[test]
    fn t_format_duration() {
        // Test of the format HH:MM:SS
        assert_eq!("01:02:05", format_duration(&Duration::from_secs(3725)));
        // Test of a zero duration
        assert_eq!("00:00:00", format_duration(&Duration::from_secs(0)));
    }

    #[test]
    fn t_w2md() {
        let cat = test_cat();
        let path = Path::new("test_md.md");

        // When hard == true
        write2md(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the 2 sections, 2 music and 1 image
        assert_eq!(10, content.lines().count());
        assert!(content.contains("Dreams"));
        assert!(content.contains("photos/plage.jpg"));

        // When hard == false
        write2md(&cat, path, false).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the new rows added in the same tables
        assert_eq!(13, content.lines().count());
        assert_eq!(1, content.matches("## Music").count());
    }
    
    #[test]
    fn t_w2m3u() {
        let cat = test_cat();
        let path = Path::new("test_m3u.m3u");

        // When hard == true
        write2m3u(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the header and 2 lines per music
        assert_eq!(5, content.lines().count());
        // Test of the first music with an unknown duration
        assert!(content.contains("#EXTINF:-1,Fleetwood Mac - Dreams"));
        // Test of the first path
        assert!(content.contains("music/dreams.mp3"));

        // When hard == false
        write2m3u(&cat, path, false).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the 2 new music added at the end
        assert_eq!(9, content.lines().count());
    }

    #[test]
    fn t_export_format() {
        let cat = test_cat();

        // When format == Markdown
        let name = format!("test_format.{}", ExportFormat::Markdown.extension());
        let path = Path::new(&name);
        ExportFormat::Markdown.write(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the markdown header
        assert!(content.contains("| Title |"));

        // When format == M3u
        let name = format!("test_format.{}", ExportFormat::M3u.extension());
        let path = Path::new(&name);
        ExportFormat::M3u.write(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the m3u header
        assert!(content.starts_with("#EXTM3U"));

        // When format == Json
        let name = format!("test_format.{}", ExportFormat::Json.extension());
        let path = Path::new(&name);
        ExportFormat::Json.write(&cat, path, true).unwrap();
        let ld = load(path).unwrap();

        // Test of the same number of music
        assert_eq!(cat.music.len(), ld.music.len());
        // Test of the json extension
        assert_eq!("json", ExportFormat::Json.extension());
    }
    
    #[test]
    fn t_choose_output() {
        // When no format and no output
        let (path, format) = choose_output(None, None).unwrap();
        assert!(path.ends_with("medman/catalog.json"));
        assert_eq!(format.extension(), "json");

        // When a format and an output
        let (path, format) = choose_output(Some(ExportFormat::Markdown), Some(Path::new("music.md"))).unwrap();
        assert_eq!(path, PathBuf::from("music.md"));
        assert_eq!(format.extension(), "md");
    }
    
    #[test]
    fn t_w2csv() {
        let cat = test_cat();
        let path = Path::new("test_csv.csv");

        // When hard == true
        write2csv(&cat, path, true).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the header and the 2 music
        assert_eq!(3, content.lines().count());
        // Test of the first music
        assert!(content.contains("Dreams,Fleetwood Mac,Rumours,1977"));

        // When hard == false
        write2csv(&cat, path, false).unwrap();
        let content = std::fs::read_to_string(path).unwrap();

        // Test of the 2 new music added without a new header
        assert_eq!(5, content.lines().count());
    }
}