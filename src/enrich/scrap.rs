use crate::files::catalog::Catalog;

pub fn fill_none_fields(catalog:&mut Catalog){ 

    for m in catalog.music.iter_mut(){
        //if artist and album and year are all some(..)
        if m.artist.is_some() && m.album.is_some() && m.year.is_some(){
            continue;
        }
        //todo: answer=code that asks musicbrainz for the infos of the current music
        //todo: fill each field only if it is None and the answer has a value,
            //if it's not the case then leave it None  
        //todo: we have to wait 1 second because of musicbrainz rule
        // the for loop then moves to the next music automatically
    }
}
