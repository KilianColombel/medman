use crate::files::catalog::Catalog;

//todo: structs with the same shape as the musicbrainz JSON (derive Deserialize)

pub fn fill_none_fields(catalog: &mut Catalog) {
    for m in catalog.music.iter_mut() {
        //if artist and album and year are all Some(..)
        if m.artist.is_some() && m.album.is_some() && m.year.is_some() {
            continue;
        }
        let title= match &m.title {
            Some(t) => t.clone(),
            None =>continue,//todo : else use the file name without extension,
        };
        let mut query=format!("recording:\"{}\"",title); 
        if let Some(a) = &m.artist {
            query = format!("{} AND artist:\"{}\"", query, a);
        }
        //todo: build the url: musicbrainz API address + query + fmt=json
        //todo: send the request with ureq, with a User-Agent
        //todo: we wait 1 second because of musicbrainz rule
            //we wait here, right after the request, so we never skip it with a continue
        //todo: if the request failed (no network...), continue to the next music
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