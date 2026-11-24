/// Tokenizer
use super::types::Field;

// The lexer splits the query text into small pieces (tokens).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Field(Field),   // title, artist, album, duration (the ':' is consumed)
    Quoted(String), // text between double quotes, without the quotes
    Word(String),   // text with no whitespace, '(', ')', '!' or '"' that is not a keyword
    And,
    Or, 
    Not,
    To,     // for ranges (ex: duration:00:03:00 TO 00:05:00)
    LParen, // (
    RParen, // )
    Bang,   // !
    // \ ignoer et l'apostophe
    // title:'Dam That River (2022 Remaster)'
}

/// Reads a quoted string starting at the opening quote.
/// Returns the text inside the quotes and the index just after the closing quote.
pub fn quoted_string(chars: &[char], start: usize) -> Result<(String, usize), String> {
    let mut i = start + 1; // skip the opening quote
    let mut result = String::new();
    while i < chars.len() && chars[i] != '"' {
        result.push(chars[i]);
        i += 1;
    }
    if i >= chars.len() {
        return Err("unclosed quote".to_string());
    }
    Ok((result, i + 1)) // i + 1 skips the closing quote
}

/// Reads a bare word (no quotes).
/// Returns the word and the index of the character that follows it.
pub fn read_word(chars: &[char], start: usize) -> Result<(String, usize), String> {
    let mut i = start;
    let mut result = String::new();
    while i < chars.len()
        && !chars[i].is_whitespace()
        && chars[i] != '('
        && chars[i] != ')'
        && chars[i] != '!'
        && chars[i] != '"'
    {
        result.push(chars[i]);
        i += 1;
    }
    Ok((result, i))
}

/// Turns AND / OR / NOT / TO into their token, anything else into a Word.
pub fn keyword_or_word(word: &str) -> Token {
    match word {
        "AND" => Token::And,
        "OR" => Token::Or,
        "NOT" => Token::Not,
        "TO" => Token::To,
        _ => Token::Word(word.to_string()),
    }
}

/// If the word looks like "field:value" with a known field, returns the field
/// and what follows the first ':' (possibly empty). Otherwise returns None.
pub fn split_field(word: &str) -> Option<(Field, &str)> {
    let (field_name, value) = word.split_once(':')?;
    let field = match field_name {
        "title" => Some(Field::Title),
        "artist" => Some(Field::Artist),
        "album" => Some(Field::Album),
        "duration" => Some(Field::Duration),
        "year"=> Some(Field::Year),
        _ => None,
    }?;
    Some((field, value))
}

/// Splits the input text into tokens, or returns an error message.
pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    // work on a Vec<char> so we can index characters directly
    let chars: Vec<char> = input.chars().collect();

    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            '!' => {
                tokens.push(Token::Bang);
                i += 1;
            }
            '"' => {
                // content = text between the quotes, next = index after the closing quote
                let (content, next) = quoted_string(&chars, i)?;
                tokens.push(Token::Quoted(content));
                i = next;
            }
            _ if c.is_whitespace() => {
                i += 1;
            }
            _ => {
                let (word, next) = read_word(&chars, i)?;
                if let Some((field, value)) = split_field(&word) {
                    tokens.push(Token::Field(field));
                    if !value.is_empty() {
                        tokens.push(Token::Word(value.to_string()));
                    }
                } else {
                    tokens.push(keyword_or_word(&word));
                }
                i = next;
            }
        }
    }
    Ok(tokens)
}

// &str  = a read-only reference to a string (we do not own it)
// String = an owned string (can be modified if declared with mut)

#[cfg(test)] // compiled only with "cargo test"
mod tests {
    use super::*;

    #[test]
    fn empty_string() {
        assert_eq!(tokenize(""), Ok(vec![]));
    }

    #[test]
    fn left_paren() {
        assert_eq!(tokenize("("), Ok(vec![Token::LParen]));
    }

    #[test]
    fn right_paren() {
        assert_eq!(tokenize(")"), Ok(vec![Token::RParen]));
    }

    #[test]
    fn bang() {
        assert_eq!(tokenize("!"), Ok(vec![Token::Bang]));
    }

    #[test]
    fn extra_spaces() {
        assert_eq!(tokenize("  (   )  "), Ok(vec![Token::LParen, Token::RParen]));
    }

    #[test]
    fn quoted_alone() {
        assert_eq!(
            tokenize("\"Fleetwood Mac\""),
            Ok(vec![Token::Quoted("Fleetwood Mac".to_string())])
        );
    }

    #[test]
    fn unclosed_quote_alone() {
        assert!(tokenize("\"Dreams").is_err());
    }

    #[test]
    fn word_alone() {
        assert_eq!(tokenize("Dreams"), Ok(vec![Token::Word("Dreams".to_string())]));
    }

    #[test]
    fn word_with_wildcard_alone() {
        assert_eq!(tokenize("Fleet*"), Ok(vec![Token::Word("Fleet*".to_string())]));
    }

    #[test]
    fn word_between_parens() {
        assert_eq!(
            tokenize("(Dreams)"),
            Ok(vec![
                Token::LParen,
                Token::Word("Dreams".to_string()),
                Token::RParen
            ])
        );
    }

    #[test]
    fn keywords() {
        assert_eq!(keyword_or_word("AND"), Token::And);
        assert_eq!(keyword_or_word("OR"), Token::Or);
        assert_eq!(keyword_or_word("NOT"), Token::Not);
        assert_eq!(keyword_or_word("TO"), Token::To);
        assert_eq!(keyword_or_word("Dreams"), Token::Word("Dreams".to_string()));
    }

    #[test]
    fn split_field_known_and_unknown() {
        assert_eq!(split_field("title:Dreams"), Some((Field::Title, "Dreams")));
        assert_eq!(split_field("duration:00:03:00"), Some((Field::Duration, "00:03:00")));
        assert_eq!(split_field("foo:bar"), None);
        assert_eq!(split_field("Dreams"), None);
    }

    #[test]
    fn field_and_simple_word() {
        assert_eq!(
            tokenize("title:Dreams"),
            Ok(vec![
                Token::Field(Field::Title),
                Token::Word("Dreams".to_string()),
            ])
        );
    }

    #[test]
    fn field_and_quoted() {
        assert_eq!(
            tokenize("artist:\"Fleetwood Mac\""),
            Ok(vec![
                Token::Field(Field::Artist),
                Token::Quoted("Fleetwood Mac".to_string()),
            ])
        );
    }

    #[test]
    fn field_and_duration() {
        assert_eq!(
            tokenize("duration:00:03:00"),
            Ok(vec![
                Token::Field(Field::Duration),
                Token::Word("00:03:00".to_string()),
            ])
        );
    }

    #[test]
    fn field_bang_and_quoted() {
        assert_eq!(
            tokenize("title:!\"Dreams\""),
            Ok(vec![
                Token::Field(Field::Title),
                Token::Bang,
                Token::Quoted("Dreams".to_string()),
            ])
        );
    }

    #[test]
    fn two_fields_joined_by_and() {
        assert_eq!(
            tokenize("artist:\"Fleetwood Mac\" AND title:\"Dreams\""),
            Ok(vec![
                Token::Field(Field::Artist),
                Token::Quoted("Fleetwood Mac".to_string()),
                Token::And,
                Token::Field(Field::Title),
                Token::Quoted("Dreams".to_string()),
            ])
        );
    }

    #[test]
    fn field_with_wildcard_word() {
        assert_eq!(
            tokenize("artist:Fleet*"),
            Ok(vec![
                Token::Field(Field::Artist),
                Token::Word("Fleet*".to_string()),
            ])
        );
    }

    #[test]
    fn duration_range() {
        assert_eq!(
            tokenize("duration:00:03:00 TO 00:05:00"),
            Ok(vec![
                Token::Field(Field::Duration),
                Token::Word("00:03:00".to_string()),
                Token::To,
                Token::Word("00:05:00".to_string()),
            ])
        );
    }

    #[test]
    fn complex_query() {
        assert_eq!(
            tokenize("NOT (title:a OR artist:b)"),
            Ok(vec![
                Token::Not,
                Token::LParen,
                Token::Field(Field::Title),
                Token::Word("a".to_string()),
                Token::Or,
                Token::Field(Field::Artist),
                Token::Word("b".to_string()),
                Token::RParen,
            ])
        );
    }

    #[test]
    fn unclosed_quote_after_field() {
        assert!(tokenize("artist:\"Fleetwood Mac").is_err());
    }
    #[test]
     fn field_and_year() {
     assert_eq!(
        tokenize("year:2022"),
        Ok(vec![
            Token::Field(Field::Year),
            Token::Word("2022".to_string()),
        ])
     );
     }

    #[test]
     fn year_range() {
     assert_eq!(
        tokenize("year:2000 TO 2010"),
        Ok(vec![
            Token::Field(Field::Year),
            Token::Word("2000".to_string()),
            Token::To,
            Token::Word("2010".to_string()),
        ])
     );
     }  
}
