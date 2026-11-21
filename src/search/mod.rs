pub mod lexer;
//pub mod parser;
pub mod types;
/*
Requête : artist:"Fleetwood Mac" AND title:"Dreams"
le but :
Elle comprend une requête écrite par l'utilisateur, comme artist:"Fleetwood Mac" AND title:"Dreams", 
et renvoie un nouveau catalogue avec seulement les morceaux qui correspondent.
*/
/*Comment elle marche. C’est une chaîne de trois outils :

Le lexer découpe le texte en petits morceaux (un champ, une chaîne, AND...).
Le parser les range dans un arbre, en respectant les priorités (NOT avant AND, AND avant OR).
L'évaluateur (matches_music) répond oui ou non pour un morceau en lisant cet arbre. 
search le répète sur tout le catalogue et garde les « oui ».
*/