use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::search::search;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub fn add_tags(catalog: &mut Catalog, query: &str, tag: &str) -> Result<(), AppError> {
    let matches = search(catalog, query)?;
    let mut path_matches : BTreeSet<PathBuf>;
    path_matches = matches.music.iter().map(|x| x.metadata.path.clone()).collect();
    path_matches.extend(matches.images.iter().map(|x| x.metadata.path.clone())); 

    for m in &mut catalog.music {
        if path_matches.contains(&m.metadata.path) {
            m.tags.insert(tag.to_string());
        }
    }
    for i in &mut catalog.images {
        if path_matches.contains(&i.metadata.path) {
            i.tags.insert(tag.to_string());
        }
    }
    return Ok(())
}

pub fn remove_tags(catalog: &mut Catalog, query: &str, tag: &str) -> Result<(), AppError> {
    todo!()
}