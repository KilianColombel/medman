pub mod lexer;
pub mod parser;
pub mod types;
pub mod normalize;
pub mod matching;
pub fn search(catalog: &Catalog, text: &str) -> Result<Catalog, AppError> {
    // 1. Parse once. If the text is not a valid query, stop here with an error.
    let query = parser::parse(text).map_err(|_| AppError::WrongQuery)?;

    // 2. Walk through the catalog and keep the matching songs.
    let mut result = Catalog::new();
    for music in catalog.iter() {
        if matches_music(music, &query) {
            result.add(music.clone());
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