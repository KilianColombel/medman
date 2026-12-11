
// Use a fixed enum type for query fields
// to prevent typos and handle each field correctly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    // The only allowed fields (tags).
    Title,
    Artist,
    Album,
    Year,
    Duration,

    Tag,
}

// Different ways to compare values
// (file tags with the query values).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Contains(String), // Contains the value, regardless of letter order.
    Equal(String),    // Exactly matches the value (!).
    Joker(String),    // Matches a value using wildcards (***string***); order matters.
    Range {            // The duration is within an interval (start TO end).
        start: Option<String>,
        end: Option<String>,
    },
}

/// Logical query tree: a simple condition (`Filter`)
// or a combination of conditions (`And`, `Or`, `Not`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    Filter {
        field: Field,
        value: Value,
    },
    And(Box<Query>, Box<Query>), // (query1 && query2)
    Or(Box<Query>, Box<Query>),  // (query1 || query2)
    Not(Box<Query>),             // (!query)
}

/*
Without Box, Rust would try to calculate the size of Query
by including another Query inside itself, resulting in an infinite size.
The compiler would reject this.

With Box:
Query is stored on the heap, behind a pointer
(8 bytes on a 64-bit system), giving it a finite size
and allowing the code to compile.
*/
