use super::lexer::{tokenize, Token};
use super::types::{Field,Query, Value};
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
    /// Builds a leaf: field + value (parentheses will come later).
    fn parse_atom(&mut self) -> Result<Query, String> {
        match self.advance(){
            Some(Token::Field(field))=>{
                let value=self.parse_value()?;// ?: correct value or error
                Ok(Query::Filter{field,value})
            }
            Some(t) => Err(format!("unexpected token {:?}", t)),
            None => Err("unexpected end of query".to_string()),
        }

    }
    /// Turns the query text into a tree, or returns an error message.
    pub fn parse(text: &str) -> Result<Query, String>{
       let token=tokenize(text)?;  // recup token
       let mut parser=Parser::new(token);
       let query=parser.parse_atom()?; //  Parse a simple condition (leaf)
       if let Some(t)=parser.peek(){ // Check if there are any remaining tokens
          return Err(format!("unexpected token {:?}", t));
       }
      Ok(query) // // Return the parsed query
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_parser_is_loaded() {
    assert_eq!(2 + 2, 4);
      }
    #[test]
    fn parse_simple_filter() {
        assert_eq!(
            Parser::parse(r#"artist:"Fleetwood Mac""#),
            Query::Filter {
                field: Field::Artist,
                value: Value::Contains("Fleetwood Mac".into())
            }
        );
    }

    #[test]
    fn parse_two_filters_without_operator_is_error() {
        assert!(Parser::parse(r#"artist:"a" title:"b""#).is_err());
    }
}