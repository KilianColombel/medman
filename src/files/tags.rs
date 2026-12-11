use std::collections::BTreeSet;
use std::fmt;
use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

/// Unique, sorted media tags, serialized as a JSON array.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tags(BTreeSet<String>);

impl Tags {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Deref for Tags {
    type Target = BTreeSet<String>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Tags {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl fmt::Display for Tags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut tags = self.0.iter();
        if let Some(first) = tags.next() {
            write!(f, "{first}")?;
            for tag in tags {
                write!(f, "; {tag}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_json_round_trips_with_unique_sorted_tags() {
        let mut tags: Tags = serde_json::from_str(r#"["rock","favori","rock"]"#).unwrap();
        assert_eq!(tags.to_string(), "favori; rock");
        assert_eq!(serde_json::to_string(&tags).unwrap(), r#"["favori","rock"]"#);

        tags.remove("rock");
        tags.remove("favori");
        assert_eq!(tags.to_string(), "");
    }
}
