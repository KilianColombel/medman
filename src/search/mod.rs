pub mod lexer;
pub mod parser;
pub mod types;
use crate::files::media::duration_to_string;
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

}


pub fn tag_value<M: Music>(music: &M, tag: &str) -> Option<String> {
    match tag {
        "artist" => music.artist().map(str::to_string),
        "title" => music.title().map(str::to_string),
        "album" => music.album().map(str::to_string),
        "year" => music.year().map(|y| y.to_string()),
        "duration" => music.duration().map(|d| {
            //duration_to_strigit rm --cached test_format.mdng(duration: Option<Duration>)
            //format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
            todo!()
        }),
        _ => None,
    }
}





#[cfg(test)]
mod tests {
    use super::*;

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
}