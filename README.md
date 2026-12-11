# Medman

Medman est un gestionnaire de fichiers multimédias codé en Rust, utilisable en ligne de commande ou dans une interface interactive dans le terminal.

Il permet de scanner des dossiers, enregistrer une petite base de données en JSON, rechercher par métadonnées, gérer des tags  et exports JSON, Markdown, CSV et playlists M3U.

## Installation

Installation automatisée pour les environnements UNIX compatibles dans le dossier `.cargo` via le script shell fournit :

```sh
curl -fsSL https://raw.githubusercontent.com/KilianColombel/medman/main/install-medman.sh | sh
```

Sinon, essayer la commade suivante à la racine du projet :

```sh
cargo install --path .
```
Puis ajouter l'exécutable au PATH.

## Utilisation

```sh
medman                                       # interface interactive
medman --help
medman scan --path path/to/your/media        # crée et sauvegarde le catalogue
medman search <query>
medman tag add <query> <tag-name>
medman tag remove <query> <tag-name>
medman write2md <query> --output file-name.md
medman write2m3u <query> --output file-name.m3u
```

## Compilation

Via cargo : 

```sh
cargo run -- --help
```

## Le langage des requêtes

Largement inspiré de Apache LUCENE, voici les mots clés acceptés ainsi que des exemples de syntaxe acceptée :

| Mot clé   | Fonction                                                                  | Exemple           |
| ---       | ---                                                                       | ---               |
| `title:`  | Recherche dans le titre, et à défaut, utilise le nom du fichier           | `title:vacances`  |
| `tag:`    | Recherche parmi les tags                                                  | `tag:favori`      |
| `artist:` | Recherche dans l’artiste d’une musique                                    | `artist:Queen`    |
| `album:`  | Recherche dans l’album d’une musique.                                     | `album:Thriller`  |
| `year:`   | Recherche dans l’année d’une musique.                                     | `year:1982`       |
|`duration:`| Recherche dans la durée d’une musique, au format `mm:ss` ou `hh:mm:ss`.   | `duration:03:05`  |
| `!`       | Demande une égalité exacte après normalisation.                           | `tag:!rock`       |
| `*`       | Remplace un ou plusieurs caractères dans une valeur.                      | `artist:Que*`     |
| `TO`      | Sélectionne les valeurs comprises entre deux bornes incluses.             |`year:1980 TO 1990`|
| `AND`     | Et logique                                                                | `artist:Gojira AND tag:metal` |
| `OR`      | Ou logique                                                                | `tag:rock OR tag:favoris` |
| `NOT`     | Non logique                                                               | `NOT tag:rock`    |
| `( )`     | Regroupe des conditions                                                   | `(tag:rock OR tag:jazz) AND year:1980` |

```sh
medman search 'artist:"Fleetwood Mac" AND (title:"Only over You" OR title:Storms") OR album:Rumours'
```
