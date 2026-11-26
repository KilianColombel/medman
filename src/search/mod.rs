use crate::files::catalog::Catalog;
use crate::error::AppError;
pub mod lexer;
pub mod parser;
pub mod types;
pub mod normalize;
pub mod matching;
use matching::matches_music;
pub fn search(catalog: &Catalog, text: &str) -> Result<Catalog, AppError> {
    // 1. Parse once. If the text is not a valid query, stop here with an error.
    let query = parser::parse(text).map_err(|_| AppError::WrongQuery)?;

    // 2. Walk through the catalog and keep the matching songs.
    let mut result = Catalog::default();
    for music in catalog.music.iter() {
        if matches_music(music, &query) {
            result.music.push(music.clone());
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::musicfile::MusicFile;
    use std::path::Path;
    use std::time::Duration;
    


}