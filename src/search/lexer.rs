use super::types::Field;
// ici je découpe la requête en petits morceaux (tokens) 
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Field(Field), // title, artist, album, duration
    Quoted(String),  // une suite de caractères entre guillemets " "
    Word(String),//une suite de caractères qui ne contient ni espace, ni (, ), !, ", et qui n'est pas un mot-clé.
    And, 
    Or, 
    Not, 
    To, // pour les intervalles de durée (ex: duration:1:00 TO 2:00)
    LParen, // (
    RParen, // )
    Bang,// !
}
pub fn quoted_string(chars:&[char],debut:usize)->Result<(String,usize), String>{ // renvoie la chaîne entre guillemets et l'index de fin
    let mut i=debut+1; // on saute le guillemet ouvrant
    let mut result=String::new();
    while i<chars.len() && chars[i]!='"'{
        result.push(chars[i]);
        i+=1;
    }
    if i>=chars.len(){
        return Err("guillemet non fermé ".to_string());
    }
    Ok((result, i+1)) // on retourne la chaîne et l'index du guillemet fermant
}
pub fn lire_mot(chars:&[char],debut:usize)->Result<(String,usize), String>{ // renvoie le mot et l'index de fin
    let mut i=debut;
    let mut result=String::new();
    while i<chars.len() && !chars[i].is_whitespace() && chars[i]!='(' && chars[i]!=')' && chars[i]!='!' && chars[i]!='"'{
        result.push(chars[i]);
        i+=1;
    }
    Ok((result, i)) // on retourne le mot et l'index du caractère suivant
}
pub fn mot_cle(mot: &str) -> Token {
    match mot {
        "AND" => Token::And,
        "OR" => Token::Or,
        "NOT" => Token::Not,
        "TO" => Token::To,
        _ => Token::Word(mot.to_string()),
    }
      
    
    
}
pub fn is_field(mot: &str) -> Option<(Field,&str)> {
    // option -> present ou non 
    let(nom_champ,valeur)=mot.split_once(':')?;
    let champ=match nom_champ {
        "title" => Some(Field::Title),
        "artist" => Some(Field::Artist),
        "album" => Some(Field::Album),
        "duration" => Some(Field::Duration),
        _ =>None,
    }?;
    Some((champ,valeur))
}
 //Result<Vec<Token>, String> : soit Ok avec la liste des tokens, soit Err avec un message d'erreur
pub fn lexer(input: &str) -> Result<Vec<Token>, String> {
     // rendre input indexable avec char() et puis les mettre dans un vecteur de char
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
                //contenu (string)= le texte entre guillemets, suivant(usize)= l'index du guillemet fermant
                let (contenu, suivant) = quoted_string(&chars, i)?;
                tokens.push(Token::Quoted(contenu));
                i = suivant;
            }
            _ if c.is_whitespace() => { // garantit qu'un mot ne contient pas d'espaces
                i += 1;
            }
            _ => {
                let(mot,suivant)=lire_mot(&chars,i)?;

                if let Some((champ,valeur))=is_field(&mot){
                    tokens.push(Token::Field(champ));
                    if !valeur.is_empty(){
                        tokens.push(Token::Word(valeur.to_string()));
                    }
                }else{
                    tokens.push(mot_cle(&mot));
                // i=suivant;
                }

                i=suivant;
            }
        }
    }
    Ok(tokens)
}
// &str=une référence vers une chaîne de caractères (droit de lecture seule sans etre propriétaire, pas &mut)
//  String=une chaîne de caractères possédée (on peut la modifie si déclarer avec mut)
#[cfg(test)] // pour compiler qu'avec "cargo test"
mod tests {
    use super::*;  // pour utiliser les types et fonctions du module parent
    use crate::search::types::Field; // pour utiliser le type Field défini dans le fichier query
    #[test]
    fn chaine_vide(){
        assert_eq!(lexer(""),Ok(vec![]));
    }
    #[test]
    fn lparen(){
        assert_eq!(lexer("("),Ok(vec![Token::LParen]));
    }
    #[test]
    fn rparen(){
        assert_eq!(lexer(")"),Ok(vec![Token::RParen]));
    }
    #[test]
    fn bang(){
        assert_eq!(lexer("!"),Ok(vec![Token::Bang]));
    }
    #[test]
    fn espaces_en_trop() {
    assert_eq!(lexer("  (   )  "), Ok(vec![Token::LParen, Token::RParen]));
     }
     #[test]
fn chaine_seule() {
    assert_eq!(
        lexer("\"Fleetwood Mac\""),
        Ok(vec![Token::Quoted("Fleetwood Mac".to_string())])
    );
}

#[test]
fn chaine_non_fermee_seule() {
    assert!(lexer("\"Dreams").is_err());
}


    #[test]
fn mot_seul() {
    assert_eq!(lexer("Dreams"), Ok(vec![Token::Word("Dreams".to_string())]));
}

#[test]
fn mot_avec_joker_seul() {
    assert_eq!(lexer("Fleet*"), Ok(vec![Token::Word("Fleet*".to_string())]));
}

#[test]
fn mot_entre_parentheses() {
    assert_eq!(
        lexer("(Dreams)"),
        Ok(vec![Token::LParen, Token::Word("Dreams".to_string()), Token::RParen])
    );
}



#[test]
    fn test_mot_cle() {
        fn test_mot_cle() {
        assert_eq!(mot_cle("AND"), Token::And);
        assert_eq!(mot_cle("OR"), Token::Or);
        assert_eq!(mot_cle("NOT"), Token::Not);
        assert_eq!(mot_cle("TO"), Token::To);
        assert_eq!(mot_cle("Dreams"), Token::Word("Dreams".to_string()));
    
    }
    // les derniers tests
    #[test]
    fn test1() {
        assert_eq!(
            lexer("title:Dreams"),
            Ok(vec![
                Token::Field(Field::Title),
                Token::Word("Dreams".to_string()),
            ])
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            lexer("artist:\"Fleetwood Mac\""),
            Ok(vec![
                Token::Field(Field::Artist),
                Token::Quoted("Fleetwood Mac".to_string()),
            ])
        );
    }

    #[test]
    fn test3() {
        assert_eq!(
            lexer("duration:00:03:00"),
            Ok(vec![
                Token::Field(Field::Duration),
                Token::Word("00:03:00".to_string()),
            ])
        );
    }

    #[test]
    fn test4() {
        assert_eq!(
            lexer("title:!\"Dreams\""),
            Ok(vec![
                Token::Field(Field::Title),
                Token::Bang,
                Token::Quoted("Dreams".to_string()),
            ])
        );
    }
    // test complexe
    #[test]
    #[test]
    fn chaine_entre_guillemets(){
        assert_eq!(lexer("artist:\"Fleetwood Mac\""),
         Ok(
            vec![Token::Field(Field::Artist), Token::Quoted("Fleetwood Mac".to_string())]
           )
           );
    }

    #[test]
fn deux_champs_relies_par_and() {
    assert_eq!(
        lexer("artist:\"Fleetwood Mac\" AND title:\"Dreams\""),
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
fn champ_et_mot_simple() {
    assert_eq!(
        lexer("title:Dreams"),
        Ok(vec![
            Token::Field(Field::Title),
            Token::Word("Dreams".to_string()),
        ])
    );
}

#[test]
fn champ_bang_et_chaine() {
    assert_eq!(
        lexer("title:!\"Dreams\""),
        Ok(vec![
            Token::Field(Field::Title),
            Token::Bang,
            Token::Quoted("Dreams".to_string()),
        ])
    );
}

#[test]
fn mot_avec_joker() {
    assert_eq!(
        lexer("artist:Fleet*"),
        Ok(vec![
            Token::Field(Field::Artist),
            Token::Word("Fleet*".to_string()),
        ])
    );
}

#[test]
fn intervalle_de_duree() {
    assert_eq!(
        lexer("duration:00:03:00 TO 00:05:00"),
        Ok(vec![
            Token::Field(Field::Duration),
            Token::Word("00:03:00".to_string()),
            Token::To,
            Token::Word("00:05:00".to_string()),
        ])
    );
}
#[test]
fn complexe(){
    assert_eq!(
        lexer("NOT (title:a OR artist:b)"),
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
    )
}
#[test]
fn guillemets_pas_ferme(){
    assert_eq!(
        lexer("artist:\"Fleetwood Mac").is_err(),
        true);
}

}
}