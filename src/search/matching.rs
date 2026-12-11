use super::normalize::{normalize, wildcard_match};
use super::searchable::Searchable;
use super::types::{Field, Query, Value};

/// Evaluates a query using common media properties and specialized fields.
pub fn matches<M: Searchable + ?Sized>(media: &M, query: &Query) -> bool {
    match query {
        Query::Filter { field, value } => match field {
            Field::Title => media.title()
                .or_else(|| media.path().file_stem().and_then(|name| name.to_str()))
                .is_some_and(|title| matches_value(title, value)),
            Field::Tag => media.tags().iter().any(|tag| matches_value(tag, value)),
            _ => media.field_value(*field).is_some_and(|text| matches_value(&text, value)),
        },
        Query::And(l, r) => matches(media, l) && matches(media, r),
        Query::Or(l, r) => matches(media, l) || matches(media, r),
        Query::Not(q) => !matches(media, q),
    }
}

/// Compares one field value or one tag using the same normalization rules.
fn matches_value(text: &str, value: &Value) -> bool {
    let text = normalize(text);
    match value {
        Value::Contains(x) => text.contains(&normalize(x)),
        Value::Equal(x) => text == normalize(x),
        Value::Joker(pattern) => wildcard_match(&normalize(pattern), &text),
        Value::Range { start, end } => {
            let after_start = start.as_ref().is_none_or(|a| normalize(a) <= text);
            let before_end = end.as_ref().is_none_or(|b| text <= normalize(b));
            after_start && before_end
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::musicfile::MusicFile;
    use std::path::Path;
    use std::time::Duration;
    /// In-memory MusicFile (year 2020, duration 00:03:05).
    /// The file does not exist, so `MusicFile::new` gives all `None`,
    /// then we fill in the fields we need.
    fn song(title: &str, artist: &str, album: &str) -> MusicFile {
        let mut m = MusicFile::new(Path::new("fake.mp3"));
        m.title = Some(title.to_string());
        m.artist = Some(artist.to_string());
        m.album = Some(album.to_string());
        m.year = Some(2020);
        m.duration = Some(Duration::from_secs(185));
        m
    }
    #[test]
     fn field_value_duration() {
       let m = song("Test", "Artist", "Album");

       let result = m.field_value(Field::Duration);


      assert_eq!(result, Some("03:05".to_string()));
      }

    /// Builds a leaf of the query tree.
    fn filter(field: Field, value: Value) -> Query {
        Query::Filter { field, value }
    }
    fn contains(field: Field, s: &str) -> Query {
        filter(field, Value::Contains(s.to_string()))
    }
    fn equal(field: Field, s: &str) -> Query {
        filter(field, Value::Equal(s.to_string()))
    }
    fn joker(field: Field, s: &str) -> Query {
        filter(field, Value::Joker(s.to_string()))
    }
    fn range(field: Field, a: Option<&str>, b: Option<&str>) -> Query {
        filter(
            field,
            Value::Range {
                start: a.map(str::to_string),
                end: b.map(str::to_string),
            },
        )
    }
    /// Shortcut to box a query (And / Or / Not take boxed sub-queries).
    fn b(q: Query) -> Box<Query> {
        Box::new(q)
    }
    // ---------- Test 1: every kind of Filter ----------
        
      // test_matches
    #[test]
    fn matches_all_filters() {
        let m = song("Été Indien", "Joe Dassin", "Best of");

        // Contains (case and accents ignored)
        assert!(matches(&m, &contains(Field::Title, "ete")));
        assert!(matches(&m, &contains(Field::Title, "INDIEN")));
        assert!(!matches(&m, &contains(Field::Title, "hiver")));
        assert!(matches(&m, &contains(Field::Artist, "dassin")));
        assert!(matches(&m, &contains(Field::Album, "best")));
        assert!(matches(&m, &contains(Field::Year, "20")));

        // Equal (exact match after normalization)
        assert!(matches(&m, &equal(Field::Title, "ETE INDIEN")));
        assert!(!matches(&m, &equal(Field::Title, "ete")));
        assert!(matches(&m, &equal(Field::Year, "2020")));
        assert!(matches(&m, &equal(Field::Duration, "03:05")));

        // Wildcard (joker)
        assert!(matches(&m, &joker(Field::Title, "ETE*")));
        assert!(matches(&m, &joker(Field::Title, "*indien")));
        assert!(matches(&m, &joker(Field::Artist, "j*n")));
        assert!(matches(&m, &joker(Field::Album, "*")));
        assert!(!matches(&m, &joker(Field::Album, "*story")));

        // Range (inclusive bounds, optional bounds)
        assert!(matches(&m, &range(Field::Title, Some("a"), Some("f"))));
        assert!(!matches(&m, &range(Field::Title, Some("m"), Some("z"))));
        assert!(matches(&m, &range(Field::Title, None, Some("f")))); // no lower bound
        assert!(matches(&m, &range(Field::Title, Some("a"), None))); // no upper bound
        assert!(matches(&m, &range(Field::Title, None, None)));      // no bounds at all
        assert!(matches(&m, &range(Field::Year, Some("2020"), Some("2020")))); // inclusive
        assert!(matches(&m, &range(Field::Year, Some("2010"), Some("2025"))));
        assert!(!matches(&m, &range(Field::Year, Some("2021"), None)));
        assert!(matches(&m, &range(Field::Duration, Some("03:00"), Some("04:00"))));
        assert!(!matches(&m, &range(Field::Duration, Some("04:00"), None)));

        // Missing tag: every Filter is false
        let mut no_album = song("x", "y", "z");
        no_album.album = None;
        assert!(!matches(&no_album, &contains(Field::Album, "")));
        assert!(!matches(&no_album, &equal(Field::Album, "z")));
        assert!(!matches(&no_album, &joker(Field::Album, "*")));
        assert!(!matches(&no_album, &range(Field::Album, None, None)));
    }
      // ---------- Test 2: And / Or / Not ----------

    #[test]
    fn matches_all_combinations() {
        let m = song("Love Story", "Taylor Swift", "Fearless");
        let t = || contains(Field::Title, "love"); // always true for this song
        let f = || contains(Field::Title, "xyz");  // always false for this song

        // And: truth table
        assert!(matches(&m, &Query::And(b(t()), b(t()))));
        assert!(!matches(&m, &Query::And(b(t()), b(f()))));
        assert!(!matches(&m, &Query::And(b(f()), b(t()))));
        assert!(!matches(&m, &Query::And(b(f()), b(f()))));

        // Or: truth table
        assert!(matches(&m, &Query::Or(b(t()), b(t()))));
        assert!(matches(&m, &Query::Or(b(t()), b(f()))));
        assert!(matches(&m, &Query::Or(b(f()), b(t()))));
        assert!(!matches(&m, &Query::Or(b(f()), b(f()))));

        // Not (and double negation)
        assert!(matches(&m, &Query::Not(b(f()))));
        assert!(!matches(&m, &Query::Not(b(t()))));
        assert!(matches(&m, &Query::Not(b(Query::Not(b(t()))))));

        // Tree from the diagram: And( Not(artist:"a"), album:"c" )
        let q = Query::And(
            b(Query::Not(b(contains(Field::Artist, "a")))),
            b(contains(Field::Album, "c")),
        );
        assert!(matches(&song("t", "bob", "disc"), &q));    // no "a" in artist, "c" in album
        assert!(!matches(&song("t", "alice", "disc"), &q)); // artist contains "a"
        assert!(!matches(&song("t", "bob", "xyz"), &q));    // album has no "c"

        // Mix of different Filter kinds inside Or / And
        let mix = Query::Or(
            b(Query::And(
                b(joker(Field::Title, "love*")),
                b(range(Field::Year, Some("2010"), Some("2025"))),
            )),
            b(equal(Field::Artist, "inconnu")),
        );
        assert!(matches(&m, &mix));

        // Missing tag: the Filter is false, Not turns it into true
        let mut no_album = song("x", "y", "z");
        no_album.album = None;
        let missing = || contains(Field::Album, "a");
        assert!(!matches(&no_album, &missing()));
        assert!(matches(&no_album, &Query::Not(b(missing()))));
        assert!(matches(&no_album, &Query::Or(b(missing()), b(contains(Field::Title, "x")))));
        assert!(!matches(&no_album, &Query::And(b(missing()), b(contains(Field::Title, "x")))));
    }
}