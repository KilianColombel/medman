use ureq::http::response;

use crate::files::catalog::Catalog;

//todo: structs with the same shape as the musicbrainz JSON (derive Deserialize)

pub fn fill_none_fields(catalog: &mut Catalog) {
    for m in catalog.music.iter_mut() {
        if m.artist.is_some() && m.album.is_some() && m.year.is_some() {
            continue;
        }
        let title= match &m.title {
            Some(t) => t.clone(),
            None =>continue,//todo : else use the file name without extension if the title is none,
        };
        let mut search=format!("recording:\"{}\"",title); 
        if let Some(a) = &m.artist {
            search = format!("{} AND artist:\"{}\"", search, a);
        }
        let api="https://musicbrainz.org/ws/2/";
        let url=format!("{}recording",api);
        let response = ureq::get(url).header("User-Agent","medman/0.1").query("query", &search).query("fmt", "json").call() ;
        let one_second=std::time::Duration::from_secs(1);
        std::thread::sleep(one_second);
        let mut response = match response {
            Ok(r)=>r,
            Err(_) =>continue,
        };
        //todo: get the answer as text (JSON)
        //todo: we turn the text (JSON) into our musicbrainz structs with serde_json::from_str
            //if it fails (the text is not what we expected) we continue to the next music
        //todo: we take the first recording of the answer
            //the answer has a list of recordings because one title can match many songs:
            //the original, live versions, covers by other artists, or other songs with the same title
            //musicbrainz sorts them by relevance so the first one is the closest to our query
            //(that's why adding the artist in the query helps to get the right version)
            //if the list is empty (no result) we continue to the next music
        //todo: if artist is None and the recording has an artist-credit name, we fill it
            //else we leave it None
        //todo: if album is None and the recording has a release title, we fill it
            //we take the first release because a song can be on many albums
            //else we leave it None
        //todo: if year is None and the release has a date, we fill it
            //the date looks like "2008-11-11" so we keep only the 4 first characters "2008"
            //then we turn them into a number (i32) because year is an Option<i32>
            //if it fails we leave it None
        //the for loop then moves to the next music automatically
    }
}