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
    //we don't always find a date in the info of releases so just in case we put none
    date:Option<String>,
}
/// Fills missing metadata; `quiet` suppresses request failure messages.
pub fn fill_none_fields(catalog: &mut Catalog, quiet: bool) {
    let api="https://musicbrainz.org/ws/2/";
    let url=format!("{}recording",api);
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
        let mut tries = 0;
        let response = loop {
            tries += 1;
            let r = ureq::get(&url).header("User-Agent","medman/0.1 ( https://github.com/uvsq-pef2627/pef-medman-group-6 )").query("query", &search).query("fmt", "json").call();
            //we have to wait between queries because of musicbrainz rule
            let one_second = std::time::Duration::from_secs(1);
            std::thread::sleep(one_second);
            match r {
                Ok(resp) => break Ok(resp),
                Err(e) => {
                    //after 3 tries we give up and keep the error
                    if tries >= 3 {
                        break Err(e);
                    }
                    //otherwise the loop sends the query again
                }   
            }
        };
        //here after the sleep of 1 second we can start 
        //now json it's the body of the response of musicbrainz turned into a string format for example 
        //{"created":"...","count":3,"recordings":[{"id":"...","title":"Billie Jean",...}]}
        //the next step is to turn this string to a json format so we can use directly the field recordings
        let text_json = match response {
            Ok(mut r)=>match r.body_mut().read_to_string(){
                                        Ok(s)=>s,
                                        Err(_) => continue,
            },
            Err(e) => {
                if !quiet { eprintln!("MusicBrainz request failed for {title}: {e}"); }
                continue;
            }
    };

        //serde will fill the structures we created automaticlly using the text we got 
        let strmbz:MusicBrainZResponse =match serde_json::from_str(&text_json)   {
            Ok(enfin)=>enfin,
            Err(_)=>continue,
        };
        //we get the first recording of the list because it's the closest response for our query musicbrainz found for us 
        let first_recording = match  strmbz.recordings.first()  {
            Some(premier_record)=>premier_record,
            None=>continue,
        };
        if m.artist.is_none() {
            if let Some(first_artist)= first_recording.artist_credit.first(){
                //we give a copy of the name we should not move it because first give as a refernece on it's value  
                m.artist=Some(first_artist.name.clone());
            }; 
        }
        //same like artist we change only if it's none for the current music 
        if m.album.is_none() {
            if let Some(first_release)=  first_recording.releases.first()  {
                m.album=Some(first_release.title.clone());
            }
        }   
        //same also for year just we have date not year directly 
        //so we need to get the first 4 caracters if it's possible 
        //then we fill only if the music m her field year is empty 
        if m.year.is_none() {
            if let Some(first_release)= first_recording.releases.first() {
                if let Some(date)= &first_release.date {
                   if let Some(year_txt) = date.get(0..4)  {
                       if let Ok(y) = year_txt.parse::<i32>()  {
                           m.year=Some(y);
                       }
                   }
                }
            }
        }
    }
}
