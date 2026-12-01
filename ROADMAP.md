# Medman

---

## Global modules architecture
```mermaid
---
config:
    layout: dagre
---
flowchart TD
    main["main"]
    CLI["cli"]
    TUI["tui"]
    app["app"]
    scan["scan"]
    search["search"]
    export["export"]
    enrich["enrich 
            (scrap & tag)"]

    main -->|with arguments| CLI
    main -->|without arguments| TUI
    CLI --> app
    TUI --> app
    app --> scan
    app --> search
    app --> export
    app --> enrich
```

#### The catalog

 The catalog (`Catalog`) is a struct that holds and represents the files in the library. It has one list per file type : music, images, etc. The scan modules allows the program to build it from a directory and return it. The export module saves it to JSON and a `load` function deserializes the JSON to store it in memory, without scanning any directories again.

#### Typical use cases in terminal

- `medman` opens interactive mode.
- `medman scan --path ./media` scans the directory recursively. It creates the default JSON catalog (`<data_dir>/medman/catalog.json`) if needed, or adds newly found music and images without replacing existing entries.
- `medman search 'title:*'` loads the default JSON catalog and runs the query without rescanning the directory.
- `medman save --output ./catalog.json --hard` copies the default catalog to the current directory, replacing `./catalog.json` if it already exists.
- `medman write2md 'title:*' --from ./catalog.json --output ./music.md` reads that copy and exports the matches to Markdown. In CLI mode, `write2md` does not load the default catalog automatically.

---

## Our shared API
#### The clap commands implemented in medman

```rust
pub enum Commands {
    Scan       { path: Option<PathBuf>, scrap: bool },
    Search     { query: String, scrap: bool },
    Write2Md   { query: String, from: Option<PathBuf>, output: PathBuf, hard: bool },
    Write2M3u  { query: String, from: Option<PathBuf>, output: PathBuf, hard: bool },
    Write2Json { query: String, from: Option<PathBuf>, output: PathBuf, hard: bool },
    Write2Csv  { query: String, from: Option<PathBuf>, output: PathBuf, hard: bool },
    Save {
        query:  Option<String>,
        from:   Option<PathBuf>,
        format: Option<ExportFormat>,
        output: Option<PathBuf>,
        hard:   bool,
    },
    Tag        { action: TagAction, from: Option<PathBuf> },
}

pub enum TagAction {
    Add    { query: String, tag: String },
    Remove { query: String, tag: String },
}
```

#### The shared file API

```rust
pub trait Media {
    fn path(&self)        -> &Path;
    fn size_bytes(&self)  -> Option<u64>;
    fn modified_at(&self) -> Option<DateTime<Local>>;
    fn tags(&self)        -> Option<&BTreeSet<String>>;
    fn extension(&self)   -> Option<&std::ffi::OsStr>;
}

pub trait Music: Media {
    fn title(&self)    -> Option<&str>;
    fn artist(&self)   -> Option<&str>;
    fn album(&self)    -> Option<&str>;
    fn year(&self)     -> Option<i32>;
    fn duration(&self) -> Option<Duration>;
}

pub trait Image: Media {
    fn dimensions(&self)  -> Option<(u32, u32)>;
    fn taken_at(&self)    -> Option<&str>;
}
```

#### Interfaces between modules

```rust
fn scan(path: &Path)                                        -> Result<Catalog, AppError>;
fn search(catalog: &Catalog, text: &str)                    -> Result<Catalog, AppError>;
fn write2md(catalog: &Catalog, output: &Path, hard: bool)   -> Result<(), AppError>;
fn write2m3u(catalog: &Catalog, output: &Path, hard: bool)  -> Result<(), AppError>;
fn write2json(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>;
fn write2csv(catalog: &Catalog, output: &Path, hard: bool)  -> Result<(), AppError>;
fn load(path: &Path)                                        -> Result<Catalog, AppError>;
fn add_tags(catalog: &mut Catalog, query: &str, tag: &str)  -> Result<(), AppError>
```

#### Shared application errors

```rust
pub enum AppError {
    IoError(io::Error),            // An IO operation failed
    WrongQuery,                    // The given query is invalid
    NoCommand,                     // No command was selected
    NotImplemented,                // The requested command is not implemented
    JsonError(serde_json::Error),  // Reading or writing JSON failed
    NoCatalog,                     // No catalog is loaded
    NoDataDir,                     // The user data directory could not be found
    CsvError(csv::Error),          // Writing CSV failed
    InvalidMarkdown,               // The Markdown file cannot be extended
}
// The I/O, JSON and CSV error variants wrap the underlying errors 
// so these operations can use "?" in functions that return AppError.
```


---

## The medman app itself <span style="color:gray">[Kilian Colombel]</span>
#### Core architecture

My main goal was to create a unified place to run all the commands. The chart below shows how a given command will flow through the program to use the other functions made in separate modules written elsewhere in the program. This place will be `App::exec` which calls functions from the other modules and returns the result, wrapped in a `Result<Option<&Catalog>, AppError>` to use with the cli or tui.

```mermaid
---
title: Application core
config:
    layout: dagre
---
flowchart TB
    Main["main()"]
    subgraph App["App"]
        direction TB
        Run["App::run"]
        CLI["cli::run"]
        TUI["tui::run"]
        Exec["App::exec"]
    end
    subgraph Modules["other modules"]
        direction LR
        Scan["scan()"]
        Search["search()"]
        Other["..."]
    end
    Catalog[("catalog.json")]

    Main --> Run
    Run -->|provides command| CLI
    Run -->|no command| TUI
    CLI --> Exec
    TUI --> Exec
    Exec <-.-> |loads/saves| Catalog
    Exec -->|calls| Modules
    Scan ~~~ Search
    Search ~~~ Other
```

This system can be implemented using an object oriented programming approach. Here, `App` would own the catalog throughout the program lifetime, and its method `App::exec` will edit that catalog instead of giving a mutable reference around the program. This way, in the interactive interface, the user will be able to run a scan, then search the new stored library in the catalog, then save a playlist, etc. without ever leaving the program. 

### Communicating with the user
#### The MVC architecture

To create an interactive user interface, the ideal would be to create something similar to what is done in usual graphical interfaces development. The MVC (model view controller) architecture, used in these cases, allows developers to separate an application into three main components:
1. the view, which represents what the user sees on the screen
2. the controller, which handles user interactions between the model and the view.
3. the model, which manages the app's logic and communicates with the backend.
```mermaid
---
title: MVC architecture
config:
  layout: dagre
---

flowchart LR
    subgraph frontend
        V[View]@{ shape: browser }
        C[Controller]
        M[Model]
    end
    B[Backend]

    V --> C
    C --> M
    M --> V
    M --> B
    B --> M
```

#### How Ratatui works

[Ratatui](https://crates.io/crates/ratatui) uses [immediate mode rendering](https://ratatui.rs/concepts/rendering/), meaning that that the TUI keeps its state between events and draws the current page from that state on each render. The Ratatui [documentation](https://ratatui.rs/concepts/application-patterns/) describes three possible application patterns to implement the library with :
1. [Elm architecture](https://ratatui.rs/concepts/application-patterns/the-elm-architecture/) : it separates the application into three things : a model that holds its state; an update function that changes this state in response to events; and a view that displays the current state.
2. [Component architecture](https://ratatui.rs/concepts/application-patterns/component-architecture/) : it uses pre-made "components" (structs) to reuse them as elements for the UI. Each one of them implements traits to unify the code.
3. [Flux](https://ratatui.rs/concepts/application-patterns/flux-architecture/) : It uses a "dispatcher" that is useful in async event-driven architectures, which is out of scope here.

We will use a combination of the Elm and component architectures. The TUI will handle everything through a main loop that reads user input on each iteration. The `Action` returned by `input::read` is first passed to the current page through Page::update which then applies the changes and delegates the local actions to its components, so that the application state is fully up to date before anything is rendered. 

The loop then calls `Page::render`, which receives the Ratatui frame. Since widgets are not retained between frames, the page rebuilds them from the current state at every iteration and passes to each component its own area of the screen, and every component (as well as the page itself) draws its widgets onto the frame with `render_widget` (or `render_stateful_widget`). 

Only then Ratatui handles the render to the terminal, and the loop starts over by waiting for the next input.

Here is a diagram of how the calls are being made :

```mermaid
---
title: How an action reaches the widgets
---
sequenceDiagram
    autonumber
    actor U as User
    participant L as TUI loop
    participant P as Page
    participant S as Page components
    participant F as Ratatui Frame

    U->>L: Inputs
    L->>L: input::read() returns an Action

    rect
        Note over L,S: Update
        L->>P: update(action)
        P->>S: update(action)
        S-->>P: returns
        P-->>L: returns
    end

    rect
        Note over L,F: Render
        L->>F: render_widget(...)
        L->>P: render(frame)
        P->>S: render(frame, area)
        S->>F: render_widget(...)
        P-->>L: returns
    end
    
```

#### Final TUI architecture

With that in mind, we can plan out the entire architecture in an class diagram :

```mermaid
classDiagram
    direction TB
    class Page {
        <<enum>>
        +update(action, app) bool
        +render(frame, area, catalog)
    }
    namespace Menu {
        class MenuPageState {
            +update(action)
            +render(frame, area)
        }
        class ListState
    }
    namespace Form {
        class FormPage {
            usize active
            String path
            String query
            String tag
            bool scrap
            bool remove_tag
            bool overwrite
            bool confirm_exit
            ExportFormat format
            +update(action)
            +render(frame, area)
            fields()
            render_fields(frame, area)
            +submit(app)
        }
        class FormKind {
            <<enum>>
            Scan
            Search
            Tag
            Save
            Load
            Exit
        }
        class Field {
            <<enum>>
            Text
            Checkbox
            Format
            +update(action)
            +render(active) Paragraph
        }
        class FormOutcome {
            <<enum>>
            Results
            Stay
            Exit
        }
    }
    namespace Results {
        class ResultPageState {
            +update(action)
            +render(frame, area, catalog)
            active_table_state()
        }
        class ResultTab {
            <<enum>>
            Music
            Images
            Videos
            next() ResultTab
            previous() ResultTab
            render(frame, area)
        }
        class TableState
    }
    MenuPageState *-- ListState : list
    ResultPageState *-- "3" TableState : music, images, videos
    FormPage *-- FormKind : kind
    FormPage ..> Field : creates in display order
    FormPage ..> FormOutcome : returns on success
    Page *-- MenuPageState : Menu
    Page *-- FormPage : Form
    Page *-- ResultPageState : Result
    ResultPageState *-- ResultTab : tab
    App *-- Catalog : owns
    ResultPageState ..> Catalog : borrows during render
```

---

## The scan module <span style="color:gray">[Amel Talbi]</span>


Files : `src/scan/mod.rs`, `src/scan/tests.rs`, `src/files/media.rs`, `src/files/musicfile.rs`, `src/files/imagefile.rs`, `src/files/catalog.rs`

- `media.rs` : `FileMetadata` (path, size, modification date) and the `Media` trait shared by every file type. `FileMetadata::new` reads the size and date from the disk and sets them to `None` if it can't. It also has `duration_to_string`, which displays a duration as `mm:ss`, `hh:mm:ss` or `NA`.
- `musicfile.rs` : the `Music` trait and `MusicFile`, built with `MusicFile::new(path)`. It reads the ID3 tags (title, artist, album, year) with the `id3` crate and the duration with `mp3-duration`. `MusicFile` implements `Display`.
- `imagefile.rs` : Kilian created the `ImageFile` struct for the TUI image tab, with `dimensions` always set to `None`. I completed `ImageFile::new` : it now reads the dimensions (width and height in pixels) with the `image` crate. I also added `taken_at`, the date the photo was taken (`DateTimeOriginal`), read from the EXIF data with the `kamadak-exif` crate. I also added the `Image` trait (`dimensions()`, `taken_at()`), used by the export part.
- `catalog.rs` : Kilian added the `images` list to `Catalog`, and `scan` now fills it.
- `scan/mod.rs` : `scan` walks the directory recursively and returns a `Result<Catalog, AppError>`. It sorts the files by extension : `.mp3` go to `catalog.music`, `.png` and `.jpg` go to `catalog.images`, the others (e.g. `LICENSE`) are skipped. After the scan, the catalog is saved automatically to `catalog.json` in the user data directory (`medman/catalog.json`). With `--scrap`, the missing music tags are filled first (see the enrich module).
- One bad file never stops the scan : an unreadable entry is skipped with a message on stderr, and a value that can't be read (no ID3 tag, no EXIF, unknown duration...) simply stays `None`.
- `scan/tests.rs` : tests run on `tests/media` (files without extension, unreadable path, absolute paths, `.png` files stored in `catalog.images` and not in `catalog.music`).

#### Progress

| feature                                        | status              |
| ---                                            | ---                 |
| recursive walk + `canonicalize`                | done                |
| music : ID3 tags + duration                    | done                |
| images : dimensions + EXIF date                | done                |
| sort files by extension into the catalog lists | done                |
| `scrap` : fetch the missing tags online        | done but with some limits  |

#### How scan works
```mermaid
---
title: How scan builds the catalog
config:
  flowchart:
    curve: step
---
flowchart LR
    start(["scan(path)"])
    abs["canonicalize(path)"]
    err[["Err(AppError)"]]
    walk{{"WalkDir : next entry"}}
    ext{"extension ?"}
    img["ImageFile::new<br>size, dimensions, EXIF date"]
    mus["MusicFile::new<br>size, ID3 tags, duration"]
    cat[("Catalog<br>images, music")]
    done(["Ok(catalog)"])

    start --> abs
    abs -->|not found| err
    abs --> walk
    walk -->|entry| ext
    ext -->|".png / .jpg"| img
    ext -->|".mp3"| mus
    ext -->|other| walk
    img -->|images.push| cat
    mus -->|music.push| cat
    cat -.->|next entry| walk
    walk -->|no more entries| done
```

`canonicalize` turns the given path into an absolute one (it also resolves `.`, `..` and symbolic links). So the same file always gets the same path, wherever medman is run from: paths stored in the JSON catalog stay valid, and comparing two paths is a simple `==`. If the path does not exist, it fails right away and `scan` returns `Err(AppError)`.

#### The file types built by scan

```mermaid
classDiagram
    direction LR
    class Media {
        <<trait>>
        +path() &Path
        +size_bytes() Option~u64~
        +modified_at() Option~SystemTime~
        +extension() Option~&OsStr~
    }
    class Music {
        <<trait>>
        +title() Option~&str~
        +artist() Option~&str~
        +album() Option~&str~
        +year() Option~i32~
        +duration() Option~Duration~
    }
    class Image {
        <<trait>>
        +dimensions() Option~u32 u32~
        +taken_at() Option~&str~
    }
    class FileMetadata {
        path: PathBuf
        size_bytes: Option~u64~
        modified_at: Option~SystemTime~
    }
    class MusicFile {
        metadata: FileMetadata
        title: Option~String~
        artist: Option~String~
        album: Option~String~
        year: Option~i32~
        duration: Option~Duration~
    }
    class ImageFile {
        metadata: FileMetadata
        dimensions: Option~u32 u32~
        taken_at: Option~String~
    }
    class Catalog {
        music: Vec~MusicFile~
        images: Vec~ImageFile~
    }

    Media <|-- Music : extends
    Music <|.. MusicFile : implements
    Media <|-- Image : extends
    Image <|.. ImageFile : implements
    MusicFile *-- FileMetadata
    ImageFile *-- FileMetadata
    Catalog o-- MusicFile : music
    Catalog o-- ImageFile : images
```
## The search module <span style="color:gray">[Anies Ouali]</span>

`search(catalog, text)` parses a query string and returns a **new** `Catalog` that contains only the songs matching the query. The source catalog is never modified.

| file           | role                                                                  |
| ---            | ---                                                                   |
| `mod.rs`       | entry point: `search`, parses once, filters the catalog               |
| `types.rs`     | data types: `Token`, `Field`, `Value`, `Query`                        |
| `lexer.rs`     | `tokenize`: text → `Vec<Token>`                                       |
| `parser.rs`    | recursive descent parser: `Vec<Token>` → `Query` tree                 |
| `matching.rs`  | `matches_music(file: &impl Music, query: &Query) -> bool`, `tag_value` |
| `normalize.rs` | `normalize` (lowercase, no accents) and `wildcard_match`              |

### Quick start

```bash
medman scan --path media                                   # build or refresh the catalog
medman search 'artist:"Fleetwood Mac" AND title:Dreams'    # query it
```

`search` reads the **saved catalog**, not the folder. Songs added or deleted after the last `scan` are not seen until `scan` is run again. Always put the whole query between single quotes, otherwise the shell removes the double quotes.

### Query syntax

| token       | usage                                                    |
| ---         | ---                                                      |
| `title:`    | music title                                              |
| `artist:`   | music artist                                             |
| `album:`    | music album                                              |
| `year:`     | release year (ex: `year:1975`)                           |
| `duration:` | file duration as `mm:ss` (ex: `duration:03:05`)          |
| `AND`       | and                                                      |
| `OR`        | or                                                       |
| `NOT`       | negation                                                 |
| `(` & `)`   | priorities                                               |
| `A TO B`    | inclusive range (ex: `duration:00:01 TO 00:18`)          |
| `*`         | wildcard: one or more characters (ex: `artist:Fleet*`)   |
| `!`         | exact value (ex: `title:!"Dreams"`)                      |

**Matching rules**

- Without `!` or `*`, `field:text` means "the tag **contains** the text".
- `!` means the whole tag must be equal to the value. `*` means the whole tag must match the pattern.
- `*` replaces **at least one** character: `love*` matches `loves` but not `love`.
- Case and accents are ignored: `artist:edith` finds `Édith Piaf`.
- A song without the requested tag never matches a filter. Only `NOT` can turn that into a match.
- A value with spaces must be quoted: `artist:"Fleetwood Mac"`.
- Priority: `OR` < `AND` < `NOT`. Use parentheses to change it.

**Examples**

| query                                                      | meaning                                                         |
| ---                                                        | ---                                                             |
| `artist:"karol g"`                                         | artist contains "karol g", whatever the case                    |
| `artist:!"ween"`                                           | artist is exactly "ween"                                        |
| `artist:"*a*"`                                             | artist has an `a` with at least one character on each side      |
| `title:"Ocean Mán"`                                        | the accent is ignored, finds `Ocean Man`                        |
| `NOT artist:gojira`                                        | every song that is not by Gojira, including songs with no artist |
| `artist:gojira OR artist:ween`                             | songs by one or the other                                       |
| `artist:ween OR artist:gojira AND year:1980 TO 1985`       | `ween OR (gojira AND year 1980-1985)`: `AND` is stronger        |
| `NOT (artist:k* AND artist:*g) AND artist:*k*`             | parentheses group before `NOT`                                  |
| `duration:00:01 TO 00:18`                                  | duration between 1 and 18 seconds, bounds included              |

**Invalid queries** return `Err(AppError::WrongQuery)`, displayed as `Invalid query`:

| query                                    | why                               |
| ---                                      | ---                               |
| `artist:gojira title:"to sirius"`        | no operator between two filters   |
| `artist:Fleetwood Mac`                   | space without quotes: `Mac` is a loose word |
| `artist:"karol g`                        | unclosed quote (error in the lexer) |
| `(artist:gojira`                         | unclosed parenthesis              |

### How search works

```mermaid
flowchart LR
    Q["query text"] --> L["lexer.rs<br>tokenize"]
    L --> P["parser.rs<br>parse"]
    P --> T[("Query tree")]
    C[("Catalog")] --> M["matching.rs<br>matches_music"]
    T --> M
    M --> R["new Catalog<br>clones of the matches"]
    L -.->|unclosed quote| E[["Err WrongQuery"]]
    P -.->|syntax error| E
```

The query is parsed **once**, then the same tree is reused for every song.

### The query types (`types.rs`)

A query is a tree. The leaves are simple conditions (`Filter`), and the other nodes combine them. `Box` is needed because `Query` contains itself: without it, its size would be infinite at compile time.

```mermaid
classDiagram
    direction LR
    class Token {
        <<enum>>
        Field(Field)
        Quoted(String)
        Word(String)
        And
        Or
        Not
        To
        LParen
        RParen
        Bang
    }
    class Field {
        <<enum>>
        Title
        Artist
        Album
        Year
        Duration
    }
    class Value {
        <<enum>>
        Contains(String)
        Equal(String)
        Joker(String)
        Range(start, end)
    }
    class Query {
        <<enum>>
        Filter(field, value)
        And(Box~Query~, Box~Query~)
        Or(Box~Query~, Box~Query~)
        Not(Box~Query~)
    }
    Query *-- Field
    Query *-- Value
    Query o-- Query : Box
```

### The lexer (`lexer.rs`)

`tokenize` walks once through a `Vec<char>` and decides from the current character:

| current character          | action                                                              |
| ---                        | ---                                                                 |
| `(` `)` `!`                | `LParen`, `RParen`, `Bang`                                          |
| `"`                        | `quoted_string` gives `Quoted`, or `unclosed quote` error           |
| space                      | skipped                                                             |
| anything else              | `read_word`, then `split_field`, then `Field` (+ `Word`) or `keyword_or_word` |

- `read_word` stops at a space, `(`, `)`, `!` or `"`.
- `split_field` recognizes `field:value` for a known field and splits on the **first** `:` only (`duration:00:03` gives `00:03`).
- `keyword_or_word` turns `AND`, `OR`, `NOT`, `TO` into their token, anything else into a `Word`.

Example: `duration:00:03 TO 00:05` becomes `Field(Duration)`, `Word("00:03")`, `To`, `Word("00:05")`.

### The parser (`parser.rs`)

One function per priority level, from the weakest operator to the strongest. This gives the precedence **`OR` < `AND` < `NOT` < atom**.

```
or    := and ( "OR" and )*
and   := not ( "AND" not )*
not   := "NOT" not | atom
atom  := "(" or ")" | FIELD value
value := "!" (WORD | QUOTED)  |  WORD "TO" WORD  |  WORD | QUOTED
```

`parse_value` decides the kind of `Value`:

| tokens after the field             | result                                    |
| ---                                | ---                                       |
| `! word` or `! "text"`             | `Value::Equal`                            |
| `word TO word`                     | `Value::Range { start: Some, end: Some }` |
| `word` or `"text"` containing `*`  | `Value::Joker`                            |
| `word` or `"text"`                 | `Value::Contains`                         |

`parse` calls `parse_or` and then checks that **no token is left**. This is why two filters without operator, or an extra `)`, are errors.

Example: `NOT (artist:"a" OR title:"b") AND album:"c"`

```mermaid
flowchart TD
    A["And"] --> B["Not"]
    A --> C["Filter<br>Album, Contains c"]
    B --> D["Or"]
    D --> E["Filter<br>Artist, Contains a"]
    D --> F["Filter<br>Title, Contains b"]
```

### Matching (`matching.rs` and `normalize.rs`)

`matches_music` follows the shape of the tree. Only the `Filter` leaves look at the song, the other nodes combine booleans.

```mermaid
flowchart TD
    m{{"matches_music(music, query)"}}
    m -->|And| a["left && right"]
    m -->|Or| o["left || right"]
    m -->|Not| n["!inner"]
    m -->|Filter| tv["tag_value"]
    a -.->|recursive| m
    o -.->|recursive| m
    n -.->|recursive| m
    tv -->|None| no(["false"])
    tv -->|Some| nz["normalize the tag<br>and the query value"]
    nz --> cmp{"Value ?"}
    cmp --> c["Contains<br>tag.contains(x)"]
    cmp --> e["Equal<br>tag == x"]
    cmp --> j["Joker<br>wildcard_match"]
    cmp --> r["Range<br>start <= tag <= end"]
    c --> res(["bool"])
    e --> res
    j --> res
    r --> res
```

- `tag_value` reads the requested field and converts it to text. The year uses `to_string`, and the duration uses `duration_to_string`, so the text has the display format (`03:05` for 185 seconds).
- `normalize` lowercases the text and removes accents: `nfd` decomposes `é` into `e` + accent, then the combining marks are filtered out. The tag **and** the query value are normalized, so both sides have the same form.
- `Range` compares **text** in alphabetical order. This is correct for years (4 digits) and durations because their text has a fixed length. A missing bound (`None`) means no limit on that side.

#### `wildcard_match` (dynamic programming)

`dp[i][j]` is `true` when the first `i` characters of the pattern match the first `j` characters of the text. The answer is `dp[pattern.len()][text.len()]`.

| current pattern character | `dp[i][j]`                                                     |
| ---                       | ---                                                            |
| `*`                       | `dp[i-1][j-1] \|\| dp[i][j-1]`: consumes one character, or one more than before |
| any other                 | `p[i-1] == t[j-1] && dp[i-1][j-1]`                             |

Base case: `dp[0][0] = true` (empty pattern, empty text). The rest of row 0 and column 0 stays `false`, so `*` **cannot** match an empty text: it consumes at least one character.

Example: pattern `a*c` against text `abc`.

|        | `""` | `a` | `ab` | `abc` |
| ---    | ---  | --- | ---  | ---   |
| `""`   | T    | F   | F    | F     |
| `a`    | F    | T   | F    | F     |
| `a*`   | F    | F   | T    | T     |
| `a*c`  | F    | F   | F    | **T** |

The code works on `Vec<char>`, not on bytes, so accented characters count as one. Time and memory are both proportional to `pattern.len() * text.len()`.

| pattern   | text     | result                                        |
| ---       | ---      | ---                                           |
| `love*`   | `loves`  | match                                         |
| `love*`   | `love`   | no match: `*` needs one character             |
| `a*b*c`   | `ajbpc`  | match                                         |
| `a*b*c`   | `abc`    | no match: nothing between `a` and `b`         |
| `a*a`     | `a`      | no match: the same `a` is not used twice      |

### Tests

Run them with `cargo test search`.

| file           | what is tested                                                                                                 |
| ---            | ---                                                                                                            |
| `lexer.rs`     | each token alone, spaces, quotes (closed and unclosed), fields, `year`, `duration`, ranges, complex queries    |
| `parser.rs`    | simple filter, missing operator, `NOT` (valid and invalid), parentheses errors, precedence, `year` queries     |
| `normalize.rs` | accents, uppercase, empty text, `wildcard_match` (first, middle and last parts, order, no reuse, at least one character per `*`) |
| `matching.rs`  | every `Value` kind, missing tag, truth tables of `And` / `Or` / `Not`, mixed trees                             |
| `mod.rs`       | `search` on a real catalog: several / one / no result, invalid query, source unchanged, case, accents, `year`, `duration` |
## The export module <span style="color:gray">[Alban Vautier]</span>

#### How *enum*  ExportFormat works :
The `ExportFormat` enum gathers every output format in one place. The rest of the program only handles an `ExportFormat` and calls its methods, without knowing which writing function is used behind as hinted by the subject. This way, adding a new format only means adding a variant and its match arms.


```rust
pub enum ExportFormat { Markdown, M3u, Json, Csv }

impl ExportFormat {
    /// Writes the catalog to `output` with the matching write2* function.
    pub fn write(&self, catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>;

    /// Returns the file extension of the format, without the dot ("md", "m3u", "json", "csv").
    pub fn extension(&self) -> &'static str;
}
```

```mermaid
flowchart LR
    FMT["ExportFormat<br/>.write()<br/>.extension()"]

    subgraph MOD [mod.rs]
        subgraph TOL [tools.rs]
        MD
        M3U
        JSON
        CSV
    end
        FMT -->|Markdown| MD[write2md]
        FMT -->|M3u| M3U[write2m3u]
        FMT -->|Json| JSON[write2json]
        FMT -->|Csv| CSV[write2csv]
    end

    MD --> F1[(.md)]
    M3U --> F2[(.m3u)]
    JSON --> F3[(.json)]
    CSV --> F4[(.csv)]
```
#### How `save` command works :

`save` is a command that saves a catalog to a file by calling the `write()` method.

- **Catalog used:** either `self.catalog`, or the catalog given with the `--from` argument.
- **Content:** it can be filtered by an optional `query`, which calls `search`.
- **Location:** by default, the file is stored in the user data directory (`<data_dir>/medman/catalog.<extension>`), or at the path given by `--output` if its folder exists; otherwise, an error is returned.
- **Format:** `--format` lets you choose the type of the saved file. The default is JSON.
- **Overwrite:** by default, the content is added to the existing file; `--hard` replaces it.

```mermaid
flowchart LR
    S[save] --> C{catalog?}
    C -->|--from| L[load file]
    C -->|otherwise| MEM[self.catalog]
    MEM -->|not_exist| Err[AppError]
    L --> Q{query?}
    MEM -->|exist| Q
    Q -->|yes| SR[search]
    Q -->|no| CO
    SR --> CO["choose_output<br/>(--format, --output)"]
    CO --> W["ExportFormat::write<br/>(--hard)"]
    W --> F[(file)]
```

## The enrich module : tags [Alban Vautier] scrap [Amel Talbi]

#### Tag :

`tag` adds or removes a tag on tracks matched by a query. Tags appear in the results table and are stored in JSON catalogs. Queries currently match music metadata fields.

- **Actions:** `tag add <query> <tag>` adds the tag, `tag remove <query> <tag>` removes it.
  Both the tag name and the query are required.
- **Target:** only the media matching the query are modified.
- **CLI:** `medman tag --from <catalog.json> add <query> <tag>` updates that JSON file.
  Without `--from`, the CLI updates the catalog saved by `scan`.
- **TUI:** the Tag form adds a tag by default. Select Remove tag to remove it.
  A JSON path saves the change directly to that file. An empty path updates the session catalog
  if one is open, or saves the change to the default JSON catalog otherwise.
  To save that session catalog, use Save with a new JSON path or enable Overwrite to replace an existing catalog.
- **Duplicates:** a media never holds the same tag twice (tags are stored in a `BTreeSet`).

#### Scrap :

`medman scan --path <folder> --scrap` fills the missing music tags (artist, album, year) with data from MusicBrainz.
`medman search <query> --scrap` fills those fields on the tracks selected by the query and displays the enriched result.
Both options are also available through the Scrap checkbox in the Scan and Search forms.
Both commands call `fill_none_fields(catalog: &mut Catalog)` in `src/enrich/scrap.rs`.

- **Which music:** only the music with a title and at least one missing field (artist, album or year).
- **Request:** one request per music to the MusicBrainz API, with the title (and the artist if known), sent with `ureq`.
  We wait 1 second between requests, as MusicBrainz asks.
- **Answer:** the JSON is read with `serde` into small structs that keep only the needed fields
  (`recordings`, `artist-credit`, `releases`, `title`, `date`).
- **Filling:** we take the first recording of the answer. The artist comes from its first artist, the album from its first release,
  the year from the first 4 characters of that release's date. A field is filled only if it was `None`, so the tags of the file are never replaced.
- **Errors:** if a request fails, it is sent again, up to 3 tries. If it still fails or the answer can't be read, the music is skipped (with a message on stderr) and the scan goes on.

**Limits :**
- The year is often wrong : the first release is often a compilation or a reissue, not the original album. Test on `media/music` (2026-11-27) :

| Music              | Year found | Real year |
|--------------------|------------|-----------|
| BBY WOW            | 2026       | 2026      |
| Thnks fr th Mmrs   | 2008       | 2007      |
| Man in the Box     | 1995       | 1990      |
| Ocean Man          | 2018       | 1997      |
| Billie Jean        | 2013       | 1982      |

- Sometimes no year is found, because the chosen release has no date (e.g. *To Sirius*, *Falling Snow*).
- The first recording can be a live version, so the original album is not found (e.g. *Billie Jean*).
- MusicBrainz answers `503` when its server is busy. Even with 3 tries, a music can stay incomplete.
- Music without a title are skipped.

**Possible improvements :** keep the oldest release date, add the album to the query when it is known.
#### Write2* functions :

The `write2*` commands export the media matching a query. The catalog comes from `--from`,
otherwise from `self.catalog`. With `--hard` the output file is replaced, otherwise the new content is added to it.

- `write2json`: the whole catalog, reloadable with `load`; without `--hard`, media already present are skipped.
- `write2md`: a music table and an image table; new rows go at the end of each table.
- `write2m3u`: a playlist of the music for players like VLC.
- `write2csv`: one line per music, with a single header.

Missing fields are written as `N/A` in Markdown and left empty in CSV and M3U.
The duration is written as `HH:MM:SS` (in seconds in M3U, or `-1` if unknown).
`write2md` returns `InvalidMarkdown` if the existing file has no `## Images` section.

`load` reads a JSON catalog written by `write2json`; it is used by `--from` in every command.

#### Errors added in export part :
- `JsonError` / `CsvError`: a JSON or CSV file could not be read or written.
- `NoCatalog`: no catalog in memory and no `--from` given.
- `NoDataDir`: the user data directory could not be found.
- `InvalidMarkdown`: appending to a Markdown file that was not created by medman.

#### Proposed interfaces between modules

| signature                                                                           |
| ---                                                                                 |
| `scan(path: &Path) -> Result<Catalog, AppError>`                                    |
| `search(catalog: &Catalog, query: &str) -> Result<Catalog, AppError>`               |
| `write2md(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`    |
| `write2m3u(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`   |
| `write2json(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`  |
| `write2csv(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`|
| `choose_output(format: Option<ExportFormat>, output: Option<&Path>) -> Result<(PathBuf, ExportFormat),AppError>`|
| `load(path: &Path) -> Result<Catalog, AppError>`                                    |
| `fill_none_fields(catalog: &mut Catalog)`                     |
|`add_tags(catalog: &mut Catalog, query: &str, tag: &str) -> Result<(), AppError>`|
|`remove_tags(catalog: &mut Catalog, query: &str, tag: &str) -> Result<(), AppError>`|
