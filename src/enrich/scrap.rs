use crate::files::catalog::Catalog;
use serde::Deserialize;

#[derive(Deserialize)]
struct MusicBrainZResponse{
    recordings:Vec<MusicBrainZRecording>,
}    
#[derive(Deserialize)]
struct MusicBrainZRecording{
    //once serde found artist-credit in the texte he will replace it by this following name and also if there is no artist the vector will be empty by default 
    #[serde(rename="artist-credit",default)]
    artist_credit:Vec<MusicBrainZArtist>,
    //if there is no realeases for a music it's set to an empty vector 
    #[serde(default)]
    releases:Vec<MusicBrainZAlbumInfo>,
}    
#[derive(Deserialize)]
struct MusicBrainZArtist{
    name:String,
}     
#[derive(Deserialize)]
struct MusicBrainZAlbumInfo{
    title:String,
    date:Option<String>,
}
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
        //we have to wait 1 minute after sending a query because of musicbrainZ rule
        //so after directly getting the response we sleep for only one second 
        let one_second=std::time::Duration::from_secs(1);
        std::thread::sleep(one_second);
        //here after the sleep of 1 second we can start 
        //now json it's the body of the response of musicbrainz turned into a string format for example 
        //{"created":"...","count":3,"recordings":[{"id":"...","title":"Billie Jean",...}]}
        //the next step is to turn this string to a json format so we can use directly the field recordings
        let text_json = match response {
            Ok(mut r)=>match r.body_mut().read_to_string(){
                                        Ok(s)=>s,
                                        Err(_) => continue,
                                },
            Err(_) =>continue,
        };
        let strmbz:MusicBrainZResponse =match serde_json::from_str(&text_json)   {
            Ok(enfin)=>enfin,
            Err(_)=>continue,
        };
        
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
    }
}