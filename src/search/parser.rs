use super::lexer::{tokenize, Token};
use super::types::{Query, Value};
pub struct Parser{
    tokens:Vec<Token>,
    pos:usize,
}
impl Parser{
    pub fn new(token:Vec<Token>)->Self{
        Parser{ tokens:token,pos:0}
    }
    
    /// Looks at the current token without moving.
    fn peek(&self)->Option<&Token>{
        self.tokens.get(self.pos)
    }
    /// Returns a copy of the current token and moves forward by one.
    /// At the end of the list: returns `None` and stays in place.
    fn advance(&mut self)->Option<Token>{
        let token=self.tokens.get(self.pos).cloned();
        if token.is_some(){
            self.pos+=1;
        }
        token
    }
    /// Reads the value that follows a field and builds a "Value"
    pub fn parse_value(&mut self)->Result<Value,String>{
        
        match self.advance(){  
            // Equal ___ field:!value
            Some(Token::Bang)=>match self.advance(){
                Some(Token::Word(word))=>Ok(Value::Equal(word)),
                Some(Token::Quoted(word))=>Ok(Value::Equal(word)),
                _=>Err("Expected a word after '!'".to_string()),

            } 
            // field:A TO B -> Range (only if the next token is TO)
            Some(Token::Word(a)) if self.peek() == Some(&Token::To) => {
                self.advance(); // consume TO
                match self.advance() {
                    Some(Token::Word(b)) => Ok(Value::Range {
                        start: Some(a),
                        end: Some(b),
                    }),
                    _ => Err("expected a bound after TO".to_string()),
                }
            }
            // field:word or field:"text" -> Joker if it contains '*', else Contains
            Some(Token::Word(word)) | Some(Token::Quoted(word)) => {
                if word.contains('*') {
                    Ok(Value::Joker(word))
                } else {
                    Ok(Value::Contains(word))
                }
            }
            Some(t) => Err(format!("unexpected token {:?}", t)),
            None => Err("missing value".to_string()),
        }
    }
    /// Builds a leaf: field + value .
    fn parse_atom(&mut self) -> Result<Query, String> {
        // error: () || ( , )
        match self.advance(){
            Some(Token::LParen)=>{ // ( 
               let after=self.parse_or()?;
               match self.advance(){
                Some(Token::RParen)=>Ok(after),
                _=>Err("unclosed parenthesis".to_string()),
               }

            }
            Some(Token::Field(field))=>{
                let value=self.parse_value()?;// ?: correct value or error
                Ok(Query::Filter{field,value})
            }
            Some(t) => Err(format!("unexpected token {:?}", t)),
            None => Err("unexpected end of query".to_string()),
        }

    }
    fn parse_not(&mut self) -> Result<Query, String> {
       // Look at the current token WITHOUT consuming it
       if self.peek()==Some(&Token::Not){ // Not ...
        self.advance();// consume NOT
        //Recursively parse what follows the NOT.
        let i=self.parse_not()?;
        //Box is required because Query is a recursive type: without
        // heap indirection, its size would be infinite at compile time.
        Ok(Query::Not(Box::new(i)))
       }else{ // without Not
        self.parse_atom()

       }
    }
    /// a & b & c-> And(And(a,b),c)
     fn parse_and(&mut self) -> Result<Query, String> {
        let mut left=self.parse_not()?; // first not
        while self.peek()==Some(&Token::And){
         self.advance();
         let right=self.parse_not()?;
         left=Query::And(Box::new(left), Box::new(right));
       }
       Ok(left)
    }
    /// a OR b OR c -> Or(Or(a, b), c)
    pub fn parse_or(&mut self) -> Result<Query, String> {
      let mut left = self.parse_and()?;
      while self.peek() == Some(&Token::Or) {
        self.advance(); // consume OR
        let right = self.parse_and()?;
        left = Query::Or(Box::new(left), Box::new(right));
      }
      Ok(left)
    }
}
    /// Turns the query text into a tree, or returns an error message.
pub fn parse(text: &str) -> Result<Query, String>{
       let token=tokenize(text)?;  // recup token
       let mut parser=Parser::new(token);
       let query=parser.parse_or()?; // it was : parse_atom
       if let Some(t)=parser.peek(){ // Check if there are any remaining tokens
          return Err(format!("unexpected token {:?}", t));
       }
      Ok(query) // // Return the parsed query
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::Field; 
    
    #[test]
     fn parse_simple_filter() {
     assert_eq!(
         parse(r#"artist:"Fleetwood Mac""#).unwrap(),
        Query::Filter {
            field: Field::Artist,
            value: Value::Contains("Fleetwood Mac".into())
        }
      );
     }


    #[test]
    fn parse_two_filters_without_operator_is_error() {
        assert!(parse(r#"artist:"a" title:"b""#).is_err());
    }
    /// last tests
    fn f(field: Field, text: &str) -> Query {
     Query::Filter { field, value: Value::Contains(text.to_string()) }
    }

      #[test]
      fn not_valid_cases() {
    
         assert_eq!(parse("artist:a"), Ok(f(Field::Artist, "a")));
         // NOT
          assert_eq!(
          parse("NOT artist:a"),
           Ok(Query::Not(Box::new(f(Field::Artist, "a"))))
          );
          //2 not
          assert_eq!(
          parse("NOT NOT artist:a"),
          Ok(Query::Not(Box::new(Query::Not(Box::new(f(Field::Artist, "a"))))))
         );

          // And(Not(a), b)
          assert_eq!(
         parse("NOT artist:a AND title:b"),
         Ok(Query::And(
            Box::new(Query::Not(Box::new(f(Field::Artist, "a")))),
            Box::new(f(Field::Title, "b")),
         ))
          );
       }

        #[test]
        fn not_error_cases() {
          assert!(parse("NOT").is_err());             
          assert!(parse("NOT NOT").is_err());          
          assert!(parse("NOT AND artist:a").is_err()); 
          assert!(parse("artist:a NOT").is_err());     
         } 
         // test parenthesis errors 
         #[test]
        fn parentheses_errors() {
           assert!(parse("()").is_err());
           assert!(parse(r#"(artist:"a""#).is_err());
           assert!(parse(r#"artist:"a")"#).is_err());
        }
         // complex test 
        #[test]
        fn example_7() {
         let c = parse(r#"NOT (artist:"a" OR title:"b") AND album:"c""#);
         assert_eq!(
          c,
         Ok(Query::And(
            Box::new(Query::Not(Box::new(Query::Or(
                Box::new(f(Field::Artist, "a")),
                Box::new(f(Field::Title, "b")),
            )))),
            Box::new(f(Field::Album, "c")),
         ))
         );
         } 
         //  quotes__test
        #[test]
        fn parentheses_without_quotes() {
            assert_eq!(parse("(artist:a)"), Ok(f(Field::Artist, "a")));

            assert_eq!(
                parse("NOT (artist:a AND title:b)"),
                Ok(Query::Not(Box::new(Query::And(
                    Box::new(f(Field::Artist, "a")),
                    Box::new(f(Field::Title, "b")),
                ))))
            );

            assert_eq!(parse("((artist:a))"), Ok(f(Field::Artist, "a")));
        } 
        #[test]
         fn year_complex_1() {
           // Or(And(artist, year range), Not(year equal))
          // AND est prioritaire sur OR, et NOT s'applique à l'atome qui le suit
           let q = parse(r#"artist:"Fleetwood Mac" AND year:1975 TO 1980 OR NOT year:!2000"#);
           assert_eq!(
                q,
           Ok(Query::Or(
            Box::new(Query::And(
                Box::new(f(Field::Artist, "Fleetwood Mac")),
                Box::new(Query::Filter {
                    field: Field::Year,
                    value: Value::Range {
                        start: Some("1975".to_string()),
                        end: Some("1980".to_string()),
                    },
                }),
            )),
            Box::new(Query::Not(Box::new(Query::Filter {
                field: Field::Year,
                value: Value::Equal("2000".to_string()),
            }))),
        ))
    );
    }

    #[test]
    fn year_complex_2() {
    // And(Not(Or(year joker, year range)), And(album, title))
    // les parenthèses forcent le OR à passer avant le AND
    let q = parse(r#"NOT (year:19* OR year:2000 TO 2010) AND album:"a" AND title:"b""#);
    assert_eq!(
        q,
        Ok(Query::And(
            Box::new(Query::And(
                Box::new(Query::Not(Box::new(Query::Or(
                    Box::new(Query::Filter {
                        field: Field::Year,
                        value: Value::Joker("19*".to_string()),
                    }),
                    Box::new(Query::Filter {
                        field: Field::Year,
                        value: Value::Range {
                            start: Some("2000".to_string()),
                            end: Some("2010".to_string()),
                        },
                    }),
                )))),
                Box::new(f(Field::Album, "a")),
            )),
            Box::new(f(Field::Title, "b")),
        ))
    );
    }
}
