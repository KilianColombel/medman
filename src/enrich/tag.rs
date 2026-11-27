use crate::error::AppError;
use crate::files::catalog::Catalog;
use crate::search::search;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Returns the paths of the media matching `query`.
fn matching_paths(catalog: &Catalog, query: &str) -> Result<BTreeSet<PathBuf>, AppError> {
    let matches = search(catalog, query)?;
    let mut path_matches : BTreeSet<PathBuf>;
    path_matches = matches.music.iter().map(|x| x.metadata.path.clone()).collect();
    path_matches.extend(matches.images.iter().map(|x| x.metadata.path.clone()));
    return Ok(path_matches);
}

/// Adds `tag` to every media of `catalog` matching `query`.
///
/// A media that already has the tag is left unchanged, so a tag is never
/// stored twice.
///
/// # Errors
///
/// Returns [`AppError::WrongQuery`] if the query is not valid.
///
/// # Examples
///
/// ```no_run
/// use medman::enrich::tag::add_tags;
/// use medman::files::catalog::Catalog;
///
/// let mut catalog = Catalog::default();
/// add_tags(&mut catalog, "artist:Queen", "rock").unwrap();
/// ```
pub fn add_tags(catalog: &mut Catalog, query: &str, tag: &str) -> Result<(), AppError> {
    let path_matches = matching_paths(catalog, query)?; 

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

/// Removes `tag` from every media of `catalog` matching `query`.
///
/// A media that does not have the tag is left unchanged.
///
/// # Errors
///
/// Returns [`AppError::WrongQuery`] if the query is not valid.
///
/// # Examples
///
/// ```no_run
/// use medman::enrich::tag::remove_tags;
/// use medman::files::catalog::Catalog;
///
/// let mut catalog = Catalog::default();
/// remove_tags(&mut catalog, "artist:Queen", "rock").unwrap();
/// ```
pub fn remove_tags(catalog: &mut Catalog, query: &str, tag: &str) -> Result<(), AppError> {
    let path_matches = matching_paths(catalog, query)?;

    for m in &mut catalog.music {
        if path_matches.contains(&m.metadata.path) {
            m.tags.remove(tag);
        }
    }
    for i in &mut catalog.images {
        if path_matches.contains(&i.metadata.path) {
            i.tags.remove(tag);
        }
    }
    return Ok(())
}