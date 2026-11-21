//il faut choisir un type de valauer fixe(enum) pour la requête
// à fin d'éviter les errreurs de frappe et gérer chaque champ correctement
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field { // les seuls champs autorisés (les tags)
    Title,
    Artist,
    Album,
    Duration,
}
// les façons pour comparer les valeurs(dans les tags des fichiers avec la requete)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Contains(String), // contient la val
    Equal(String),// est égal à la val (!)
    Joker(String),// correspond à la val avec des jokers *(***string***)
    Range { // la durée est dans l'intervalle (start,end)
        start: Option<String>,
        end: Option<String>,
    },
}

/// Arbre logique de la requête : une condition simple (`Filter`) ou une combinaison (`And`, `Or`, `Not`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    Filter { // champ:valeur
        field: Field,
        value: Value,
    },
    And(Box<Query>, Box<Query>), // (query1 && query2)
    Or(Box<Query>, Box<Query>), // (query1 || query2)
    Not(Box<Query>), // (!query)
}
/*
Sans Box, Rust essaie de calculer la taille en mémoire de Query en ajoutant la taille d'une Query
 à l'intérieur d'elle-meme -> taille infinie, le compilateur refuse de compiler.
 donc avec box :
 on range  Query sur le tas derriére un pointeur (taille:8 octets sur 64 bits) et on peut donc compiler.
*/