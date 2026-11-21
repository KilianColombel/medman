pub mod lexer;
pub mod parser;
pub mod types;

/*
Query: artist:"Fleetwood Mac" AND title:"Dreams"

Purpose:
It takes a query written by the user, such as
artist:"Fleetwood Mac" AND title:"Dreams",
and returns a new catalogue containing only the tracks that match the query.
*/

/*
How it works:

It consists of three tools working together:

The lexer splits the text into small tokens (a field, a string, AND, etc.).

The parser organizes these tokens into a tree, while respecting operator precedence
(NOT before AND, AND before OR).

The evaluator (matches_music) returns true or false for a track
by evaluating this tree.

The search function repeats this process for the entire catalogue
and keeps only the tracks that return true.
*/
