use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark; 

pub fn normalize(text: &str) -> String {

    text.to_lowercase() // Converts all uppercase letters to lowercase

        .nfd() // Decomposes accented characters: é becomes e + accent

        .filter(|c| !is_combining_mark(*c))
        // Removes accents (combining marks)
        // *c dereferences the character from its reference
        // ! means NOT: we keep characters that are not accents

        .collect() // Reconstructs a String from the kept characters
}
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    // Work on chars (not bytes) so accented characters are handled correctly
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();

    // dp[i][j] = true if the first i chars of the pattern
    // match the first j chars of the text
    let mut dp = vec![vec![false; t.len() + 1]; p.len() + 1];

    // An empty pattern matches an empty text
    dp[0][0] = true;

    // Fill the table row by row (i = pattern position)
    for i in 1..=p.len() {
        // Column by column (j = text position)
        for j in 1..=t.len() {
            dp[i][j] = if p[i - 1] == '*' {
                // '*' consumes at least 1 character. Two possibilities:
                // - dp[i - 1][j - 1]: '*' consumes exactly one char (t[j - 1])
                // - dp[i][j - 1]: '*' already matched some chars and takes one more
                dp[i - 1][j - 1] || dp[i][j - 1]
            } else {
                // Normal character: it must be equal to the text character
                // AND everything before it must already match
                p[i - 1] == t[j - 1] && dp[i - 1][j - 1]
            };
        }
    }

    // The answer is the whole pattern against the whole text
    dp[p.len()][t.len()]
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
        // both sides get normalized in matches_value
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
        assert!(wildcard_match("a*b*c", "ajbpc"));
        assert!(!wildcard_match("a*b*c", "acb"));
        assert!(!wildcard_match("story*love", "love story"));
        assert!(!wildcard_match("a*a", "a")); 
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
        assert!(wildcard_match("a*b*b*c", "axobxobxoc"));
    }
}