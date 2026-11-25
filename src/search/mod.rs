pub mod lexer;
pub mod parser;
pub mod types;
use self::types::{Field, Query, Value};
use crate::files::musicfile::Music;
// Allows using Unicode normalization (NFD, NFC, etc.)
use unicode_normalization::UnicodeNormalization;
// Allows detecting accents and other combining marks
use unicode_normalization::char::is_combining_mark;
// Function that normalizes a string
pub fn normalize(text: &str) -> String {

    text.to_lowercase() // Converts all uppercase letters to lowercase

        .nfd() // Decomposes accented characters: é becomes e + accent

        .filter(|c| !is_combining_mark(*c))
        // Removes accents (combining marks)
        // *c dereferences the character from its reference
        // ! means NOT: we keep characters that are not accents

        .collect() // Reconstructs a String from the kept characters
}
 /// pattern = l* , text=love
pub fn wildcard_match(pattern: &str, text: &str) -> bool{ 

   let parts:Vec<&str>=pattern.split('*').collect(); // split pattern into parts with *
   let t=parts.len();
   if t==1{ // without *
    return text==pattern;
   }
   let first=parts[0];
   let last=parts[t-1];

   if text.len()<first.len()+last.len(){return false;}
   // str::starts_with -> return bool
   if !text.starts_with(first){ return false;}
   if !text.ends_with(last){ return false;}
   // positions 
    let mut pos=first.len(); 
    let end=text.len()-last.len();
                   
     /*
     text:   a x b x c x d
     index:  0 1 2 3 4 5 6
     slice:    x b x c x       (text[1..6])
     slice index: 0 1 2 3 4
     find("b") on the slice → Some(1)      (relative)
     real position          → pos + i = 2  (absolute)
     */
     /*
      pattern : a * b * c * d
      parts : ["a", "b", "c", "d"]
                │   └──┬──┘    │
             first    for     last
         (starts_with)     (ends_with)

     */
    
    for part in &parts[1..t-1]{
        // find return Option<usize> __Some(pos_part) in text[pos..end]
       match text[pos..end].find(part){
          Some(i)=> pos+=i+part.len(),
          None=>return false,
       }
    }
    return true

}// fix :  hh:mm:ss 
fn format_duration(total: u64) -> String {
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}
/// Reads the requested field of a song and converts it to text.
/// Returns `Some(text)` if the song has this tag, `None` otherwise.
/// The duration is formatted as HH:MM:SS (fixed length) so that
/// comparing strings gives the same order as comparing durations.
pub fn tag_value<M: Music>(music: &M, tag:Field ) -> Option<String> {
   match tag {
        Field::Title => music.title().map(str::to_string),
        Field::Artist => music.artist().map(str::to_string),
        Field::Album => music.album().map(str::to_string),
        // return Some("2020".to_string()) for exemple 
        Field::Year => music.year().map(|y| y.to_string()),
        // as_sec()____convert to seconds 
        Field::Duration => music.duration().map(|d| format_duration(d.as_secs())),        _ => None,
    }
}
    /*
        And
       /   \
     Not   Filter(album, "c")
      |
     Filter(artist, "a")
   */
/// Returns true if the song matches the query tree.
/// Follows the shape of the tree: Filter checks one tag,
/// And / Or combine two results, Not inverts one.
pub fn matches_music<M: Music>(music: &M, query: &Query) -> bool {
    match query {
        // Leaf of the tree: the only place where we actually look at the song
        Query::Filter { field, value } => {
            // 1. Read the tag as text and normalize it (lowercase, no accents).
            // Missing tag -> Filter is false; it is Not that turns it into true.
            let tag = match tag_value(music, *field) {
                Some(t) => normalize(&t),
                None => return false,
            };

            // 2. Compare with the query value. The query side is normalized too,
            // so both sides are in the same form (the parser keeps the raw text).
            match value {
                // The tag contains the text
                Value::Contains(x) => tag.contains(&normalize(x)),
                // The tag is exactly the text
                Value::Equal(x) => tag == normalize(x),
                // The tag matches the pattern with '*' wildcards
                Value::Joker(p) => wildcard_match(&normalize(p), &tag),
                // start <= tag <= end (lexicographic order)
                Value::Range { start, end } => {
                    // No lower bound -> no limit on that side
                    let after_start = match start {
                        Some(a) => normalize(a) <= tag,
                        None => true,
                    };
                    // No upper bound -> no limit on that side
                    let before_end = match end {
                        Some(b) => tag <= normalize(b),
                        None => true,
                    };
                    after_start && before_end
                }
            }
        }
        // Both sides must match
        Query::And(l, r) => matches_music(music, l) && matches_music(music, r),
        // At least one side must match
        Query::Or(l, r) => matches_music(music, l) || matches_music(music, r),
        // The opposite of the sub-query
        Query::Not(q) => !matches_music(music, q),
    }
}

/* __________first version________________________

/// Parses the query text once, then keeps only the songs that match.
/// Returns a new catalog containing clones of the matching songs.
/// Invalid query -> AppError::WrongQuery (no panic).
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
    */ 

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::musicfile::MusicFile;
    use std::path::Path;
    use std::time::Duration;


    #[test]
    fn normalize_cases() {
        // uppercase -> lowercase
        assert_eq!(normalize("Love Story"), "love story");

        // accents removed
        
        assert_eq!(normalize("Beyoncé"), "beyonce");
        
        // accented uppercase
        assert_eq!(normalize("ÉCOLE"), "ecole");

        // cedilla, diaeresis, circumflex
        assert_eq!(normalize("Français"), "francais");
        assert_eq!(normalize("Noël"), "noel");
        assert_eq!(normalize("Forêt"), "foret");

        // already normalized text stays unchanged
        assert_eq!(normalize("abc 123"), "abc 123");

        // empty string
        assert_eq!(normalize(""), "");

        // punctuation and spaces are kept
        assert_eq!(normalize("Rock'n'Roll - Été!"), "rock'n'roll - ete!");
    }

    #[test]
    fn normalize_makes_comparison_insensitive() {
        // both sides get normalized in matches_music
        assert_eq!(normalize("ÉTÉ"), normalize("été"));
        assert_eq!(normalize("Cafe"), normalize("Café"));
    }

    #[test]
    fn normalize_with_wildcard() {
        // normalization and wildcard together
        let tag = normalize("Été Indien");
        let pattern = normalize("ETE*");
        assert!(wildcard_match(&pattern, &tag));
    }

    #[test]
    fn wildcard_cases() {
        assert!(wildcard_match("love*", "love story"));
        assert!(wildcard_match("*story", "love story"));
        assert!(wildcard_match("l*y", "love story"));
        assert!(wildcard_match("*", "anything"));
        assert!(!wildcard_match("love", "love story"));
        assert!(wildcard_match("a*b*c", "abc"));
        assert!(!wildcard_match("a*b*c", "acb"));
        assert!(!wildcard_match("story*love", "love story"));
        assert!(!wildcard_match("a*a", "a")); // prefix and suffix overlap
    }

    #[test]
    fn wildcard_middle_parts() {
        // several middle parts, with gaps absorbed by the '*'
        assert!(wildcard_match("a*b*c*d", "axbxcxd"));
        // middle parts in the wrong order
        assert!(!wildcard_match("a*c*b*d", "axbxcxd"));
        // the same 'b' must not be used twice
        assert!(!wildcard_match("a*b*b*c", "abc"));
        // two distinct 'b' are present
        assert!(wildcard_match("a*b*b*c", "abbc"));
    }
    // test  format_duration()
     #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(0), "00:00:00");
        assert_eq!(format_duration(59), "00:00:59");
        assert_eq!(format_duration(61), "00:01:01");
        assert_eq!(format_duration(3661), "01:01:01");
    }

// test_matches_music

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

    #[test]
    fn matches_music_all_filters() {
        let m = song("Été Indien", "Joe Dassin", "Best of");

        // Contains (case and accents ignored)
        assert!(matches_music(&m, &contains(Field::Title, "ete")));
        assert!(matches_music(&m, &contains(Field::Title, "INDIEN")));
        assert!(!matches_music(&m, &contains(Field::Title, "hiver")));
        assert!(matches_music(&m, &contains(Field::Artist, "dassin")));
        assert!(matches_music(&m, &contains(Field::Album, "best")));
        assert!(matches_music(&m, &contains(Field::Year, "20")));

        // Equal (exact match after normalization)
        assert!(matches_music(&m, &equal(Field::Title, "ETE INDIEN")));
        assert!(!matches_music(&m, &equal(Field::Title, "ete")));
        assert!(matches_music(&m, &equal(Field::Year, "2020")));
        assert!(matches_music(&m, &equal(Field::Duration, "00:03:05")));

        // Wildcard (joker)
        assert!(matches_music(&m, &joker(Field::Title, "ETE*")));
        assert!(matches_music(&m, &joker(Field::Title, "*indien")));
        assert!(matches_music(&m, &joker(Field::Artist, "j*n")));
        assert!(matches_music(&m, &joker(Field::Album, "*")));
        assert!(!matches_music(&m, &joker(Field::Album, "*story")));

        // Range (inclusive bounds, optional bounds)
        assert!(matches_music(&m, &range(Field::Title, Some("a"), Some("f"))));
        assert!(!matches_music(&m, &range(Field::Title, Some("m"), Some("z"))));
        assert!(matches_music(&m, &range(Field::Title, None, Some("f")))); // no lower bound
        assert!(matches_music(&m, &range(Field::Title, Some("a"), None))); // no upper bound
        assert!(matches_music(&m, &range(Field::Title, None, None)));      // no bounds at all
        assert!(matches_music(&m, &range(Field::Year, Some("2020"), Some("2020")))); // inclusive
        assert!(matches_music(&m, &range(Field::Year, Some("2010"), Some("2025"))));
        assert!(!matches_music(&m, &range(Field::Year, Some("2021"), None)));
        assert!(matches_music(&m, &range(Field::Duration, Some("00:03:00"), Some("00:04:00"))));
        assert!(!matches_music(&m, &range(Field::Duration, Some("00:04:00"), None)));

        // Missing tag: every Filter is false
        let mut no_album = song("x", "y", "z");
        no_album.album = None;
        assert!(!matches_music(&no_album, &contains(Field::Album, "")));
        assert!(!matches_music(&no_album, &equal(Field::Album, "z")));
        assert!(!matches_music(&no_album, &joker(Field::Album, "*")));
        assert!(!matches_music(&no_album, &range(Field::Album, None, None)));
    }
      // ---------- Test 2: And / Or / Not ----------

    #[test]
    fn matches_music_all_combinations() {
        let m = song("Love Story", "Taylor Swift", "Fearless");
        let t = || contains(Field::Title, "love"); // always true for this song
        let f = || contains(Field::Title, "xyz");  // always false for this song

        // And: truth table
        assert!(matches_music(&m, &Query::And(b(t()), b(t()))));
        assert!(!matches_music(&m, &Query::And(b(t()), b(f()))));
        assert!(!matches_music(&m, &Query::And(b(f()), b(t()))));
        assert!(!matches_music(&m, &Query::And(b(f()), b(f()))));

        // Or: truth table
        assert!(matches_music(&m, &Query::Or(b(t()), b(t()))));
        assert!(matches_music(&m, &Query::Or(b(t()), b(f()))));
        assert!(matches_music(&m, &Query::Or(b(f()), b(t()))));
        assert!(!matches_music(&m, &Query::Or(b(f()), b(f()))));

        // Not (and double negation)
        assert!(matches_music(&m, &Query::Not(b(f()))));
        assert!(!matches_music(&m, &Query::Not(b(t()))));
        assert!(matches_music(&m, &Query::Not(b(Query::Not(b(t()))))));

        // Tree from the diagram: And( Not(artist:"a"), album:"c" )
        let q = Query::And(
            b(Query::Not(b(contains(Field::Artist, "a")))),
            b(contains(Field::Album, "c")),
        );
        assert!(matches_music(&song("t", "bob", "disc"), &q));    // no "a" in artist, "c" in album
        assert!(!matches_music(&song("t", "alice", "disc"), &q)); // artist contains "a"
        assert!(!matches_music(&song("t", "bob", "xyz"), &q));    // album has no "c"

        // Mix of different Filter kinds inside Or / And
        let mix = Query::Or(
            b(Query::And(
                b(joker(Field::Title, "love*")),
                b(range(Field::Year, Some("2010"), Some("2025"))),
            )),
            b(equal(Field::Artist, "inconnu")),
        );
        assert!(matches_music(&m, &mix));

        // Missing tag: the Filter is false, Not turns it into true
        let mut no_album = song("x", "y", "z");
        no_album.album = None;
        let missing = || contains(Field::Album, "a");
        assert!(!matches_music(&no_album, &missing()));
        assert!(matches_music(&no_album, &Query::Not(b(missing()))));
        assert!(matches_music(&no_album, &Query::Or(b(missing()), b(contains(Field::Title, "x")))));
        assert!(!matches_music(&no_album, &Query::And(b(missing()), b(contains(Field::Title, "x")))));
    }
}
    
    