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
    layout: dagre
---
flowchart TD
    start(["scan(path)"])
    abs["canonicalize(path)"]
    err[["Err(AppError)"]]
    walk{{"WalkDir : next entry"}}
    skip["eprintln! and skip"]
    ext{"is_supported?<br>which extension?"}
    done(["Ok(catalog)"])

    subgraph image["ImageFile::new in imagefile.rs"]
        i_meta["FileMetadata::new<br>size + modified date"]
        i_dim["dimensions with image<br>width and height"]
        i_exif["taken_at with kamadak-exif<br>DateTimeOriginal"]
        i_meta --> i_dim --> i_exif
    end

    subgraph music["MusicFile::new in musicfile.rs"]
        m_meta["FileMetadata::new<br>size + modified date"]
        m_tag["ID3 tags with id3<br>title, artist, album, year"]
        m_dur["duration with<br>mp3-duration"]
        m_meta --> m_tag --> m_dur
    end

    catalog[("Catalog<br>music, images")]

    start --> abs
    abs -->|path not found| err
    abs -->|absolute path| walk
    walk -->|Err : unreadable| skip --> walk
    walk -->|Ok entry| ext
    ext e2@-->|".png / .jpg"| i_meta
    ext e1@-->|".mp3"| m_meta
    ext -->|"other, e.g. LICENSE"| walk
    i_exif e4@-->|catalog.images.push| catalog
    m_dur e3@-->|catalog.music.push| catalog
    catalog -.->|next entry| walk
    walk ==>|no more entries| done

    e1@{ animation: fast }
    e2@{ animation: fast }
    e3@{ animation: fast }
    e4@{ animation: fast }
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

Files : `src/search/mod.rs`, `src/search/types.rs`, `src/search/lexer.rs`, `src/search/parser.rs`, `src/search/matching.rs`, `src/search/normalize.rs`

The application loads the JSON catalog and calls `search`, which parses the query and returns a filtered `Catalog`. Music records are checked with `matches_music(file: &impl Music, query: &Query) -> bool`. The filter `artist:"Fleetwood Mac"` requires a matching artist tag.

An example of query : `artist:"Fleetwood Mac" AND title:"Dreams"`

#### Supported syntax

| token       | usage                                                  |
| ---         | ---                                                    |
| `title:`    | music title                                            |
| `artist:`   | music artist                                           |
| `album:`    | music album                                            |
| `year:`     | release year (ex: `year:1975`)                         |
| `duration:` | file duration as `mm:ss` (ex: `duration:03:05`)        |
| `AND`       | and                                                    |
| `OR`        | or                                                     |
| `NOT`       | negation                                               |
| `(` & `)`   | priorities                                             |
| `A TO B`    | range, alphabetical order (ex: `year:2000 TO 2010`)    |
| `*`         | joker (ex: `artist:Fleet*`)                            |
| `!`         | exact string (ex: `title:!"Dreams"`)                   |

Without `!` or `*`, `field:text` means "the tag **contains** the text". The search ignores case and accents (`artist:edith` finds `Édith Piaf`). A song that does not have the requested tag never matches a filter; only `NOT` can turn that into a match.

#### How search works
```mermaid
---
title: How search filters the catalog
config:
    layout: dagre
---
flowchart TD
    start(["search(catalog, text)"])
    err[["Err(AppError::WrongQuery)"]]
    tree[("Query tree")]
    loop{{"next music of the catalog"}}
    push["result.music.push(music.clone())"]
    done(["Ok(result)"])

    subgraph LEX["lexer.rs : tokenize"]
        direction TB
        l1["Vec of char"]
        l2["quoted_string<br>read_word"]
        l3["split_field<br>keyword_or_word"]
        l4["Vec of Token"]
        l1 --> l2 --> l3 --> l4
    end

    subgraph PAR["parser.rs : recursive descent"]
        direction TB
        p1["parse_or"]
        p2["parse_and"]
        p3["parse_not"]
        p4["parse_atom"]
        p5["parse_value<br>Equal, Range, Joker, Contains"]
        p1 --> p2 --> p3 --> p4 --> p5
        p4 -.->|open paren| p1
    end

    subgraph MAT["matching.rs : matches_music"]
        direction TB
        m1["tag_value<br>tag as text"]
        m2["normalize<br>lowercase, no accents"]
        m3{"Value ?"}
        m4["Contains, Equal, Range<br>wildcard_match for Joker"]
        m1 -->|None gives false| m2
        m2 --> m3 --> m4
    end

    start --> l1
    l4 e1@--> p1
    l1 -->|unclosed quote| err
    p5 -->|syntax error| err
    p5 e2@-->|Ok| tree
    tree e3@--> loop
    loop e4@-->|Some music| m1
    m4 -->|true| push
    push --> loop
    m4 -->|false| loop
    loop ==>|no more music| done

    e1@{ animation: fast }
    e2@{ animation: fast }
    e3@{ animation: fast }
    e4@{ animation: fast }
```

The query is parsed only once, then reused for every song. The source catalog is never modified : `search` builds a new `Catalog` with clones of the matching songs.

#### The query types (`types.rs`)

A query is a tree. The leaves are simple conditions (`Filter`), and the other nodes combine them. `Box` is needed because `Query` contains itself : without it, its size would be infinite at compile time.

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
    class Parser {
        tokens: Vec~Token~
        pos: usize
        -peek() Option~Token~
        -advance() Option~Token~
        +parse_value() Value
        -parse_atom() Query
        -parse_not() Query
        -parse_and() Query
        +parse_or() Query
    }

    Token *-- Field
    Parser o-- Token : reads
    Parser ..> Query : builds
    Parser ..> Value : builds
    Query *-- Field
    Query *-- Value
    Query o-- Query : Box
```

#### The lexer (`lexer.rs`)

`tokenize` works on a `Vec<char>` and walks through it once. Small helper functions do the work :

- `quoted_string` : reads the text between two `"` (error `unclosed quote` if the closing one is missing).
- `read_word` : reads a word until a space, `(`, `)`, `!` or `"`.
- `split_field` : if the word looks like `field:value` with a known field, it returns the field and the rest after the first `:` (so `duration:00:03:00` gives `00:03:00`).
- `keyword_or_word` : turns `AND`, `OR`, `NOT`, `TO` into their token, anything else into a `Word`.

```mermaid
---
title: How tokenize reads a character
config:
    layout: dagre
---
flowchart TD
    c{{"current character"}}
    lp["LParen"]
    rp["RParen"]
    bang["Bang"]
    q["quoted_string<br>gives Quoted"]
    sp["skip whitespace"]
    rw["read_word"]
    sf{"split_field<br>known field ?"}
    f["Field<br>+ Word if the value is not empty"]
    kw["keyword_or_word<br>And, Or, Not, To or Word"]
    err[["Err unclosed quote"]]
    out[("Vec of Token")]

    c e1@-->|open paren| lp
    c e2@-->|close paren| rp
    c e3@-->|exclamation mark| bang
    c e4@-->|double quote| q
    c -->|space| sp
    c e5@-->|other| rw
    q -->|no closing quote| err
    rw --> sf
    sf -->|Some| f
    sf -->|None| kw
    lp --> out
    rp --> out
    bang --> out
    q --> out
    f --> out
    kw --> out
    sp -.->|next character| c
    out -.->|next character| c

    e1@{ animation: fast }
    e2@{ animation: fast }
    e3@{ animation: fast }
    e4@{ animation: fast }
    e5@{ animation: fast }
```

Example : `duration:00:03:00 TO 00:05:00` becomes `Field(Duration)`, `Word("00:03:00")`, `To`, `Word("00:05:00")`.

#### The parser (`parser.rs`)

The parser is a *recursive descent* parser. There is one function per priority level, from the weakest operator to the strongest. This is what gives the precedence **`OR` < `AND` < `NOT` < atom**.

```
or    := and ( "OR" and )*
and   := not ( "AND" not )*
not   := "NOT" not | atom
atom  := "(" or ")" | FIELD value
value := "!" (WORD | QUOTED)  |  WORD "TO" WORD  |  WORD | QUOTED
```

```mermaid
---
title: Priority levels of the parser
config:
    layout: dagre
---
flowchart TD
    po["parse_or<br>a OR b OR c gives Or(Or(a, b), c)"]
    pa["parse_and<br>a AND b AND c gives And(And(a, b), c)"]
    pn["parse_not<br>NOT x gives Not(x)"]
    pat["parse_atom"]
    pv["parse_value"]
    filt[("Query::Filter")]
    end1(["parse: no token left ?"])

    po e1@--> pa
    pa e2@--> pn
    pn -->|NOT: consume and recurse| pn
    pn e3@-->|no NOT| pat
    pat -.->|open paren: consume, then recurse| po
    pat e4@-->|Field| pv
    pv --> filt
    po ==>|parse_or done| end1

    e1@{ animation: fast }
    e2@{ animation: fast }
    e3@{ animation: fast }
    e4@{ animation: fast }
```

`parse_value` decides the kind of `Value` :

| tokens after the field             | result                                    |
| ---                                | ---                                       |
| `! word` or `! "text"`             | `Value::Equal`                            |
| `word TO word`                     | `Value::Range { start: Some, end: Some }` |
| `word` or `"text"` containing `*`  | `Value::Joker`                            |
| `word` or `"text"`                 | `Value::Contains`                         |

The `parse` function calls `parse_or` and then checks that no token is left : this is why `artist:"a" title:"b"` (two filters without operator) or `artist:"a")` are errors.

Example : `NOT (artist:"a" OR title:"b") AND album:"c"`

```mermaid
flowchart TD
    A["And"] --> B["Not"]
    A --> C["Filter<br>Album, Contains c"]
    B --> D["Or"]
    D --> E["Filter<br>Artist, Contains a"]
    D --> F["Filter<br>Title, Contains b"]
```

#### Matching (`matching.rs` and `normalize.rs`)

`matches_music` follows the shape of the tree. Only the `Filter` leaves look at the song, the other nodes combine booleans.

```mermaid
---
title: How matches_music walks the tree
config:
    layout: dagre
---
flowchart TD
    m{{"matches_music(music, query)"}}
    a["And : left && right"]
    o["Or : left || right"]
    n["Not : !query"]
    res(["bool"])

    subgraph FIL["Filter leaf"]
        direction TB
        tv["tag_value<br>tag as text"]
        none[["None gives false"]]
        norm["normalize<br>the tag and the query value"]
        cmp{"Value ?"}
        c["Contains<br>tag.contains(x)"]
        e["Equal<br>tag == x"]
        j["Joker<br>wildcard_match(pattern, tag)"]
        r["Range<br>start <= tag <= end"]
        tv -->|None| none
        tv -->|Some| norm --> cmp
        cmp --> c
        cmp --> e
        cmp --> j
        cmp --> r
    end

    m e1@-->|Filter| tv
    m -->|And| a
    m -->|Or| o
    m -->|Not| n
    a -.->|recursive| m
    o -.->|recursive| m
    n -.->|recursive| m
    c --> res
    e --> res
    j --> res
    r --> res
    none --> res

    e1@{ animation: fast }
```

- `tag_value` reads the requested field of a `Music` and converts it to text. The year uses `to_string`, and the duration uses `duration_to_string` (from `media.rs`), so the text format is the one of the display (`03:05` for 185 seconds).
- `normalize` puts the text in lowercase and removes the accents (decomposition `nfd`, then the combining marks are removed). Both the tag and the query value are normalized, so both sides have the same form.
- `wildcard_match` splits the pattern on `*`. The first part must be a prefix, the last part a suffix, and the middle parts must appear in order between them, without reusing the same characters (`a*b*b*c` does not match `abc`, but matches `abbc`).
- `Range` compares **text**, in alphabetical order. This works for the years (4 digits) and for the durations because their text has a fixed length. A missing bound (`None`) means no limit on that side.

#### Tests

| file           | what is tested                                                                                              |
| ---            | ---                                                                                                         |
| `lexer.rs`     | each token alone, spaces, quotes (closed and unclosed), fields, `year`, `duration`, ranges, complex queries |
| `parser.rs`    | simple filter, missing operator, `NOT` (valid and invalid), parentheses errors, precedence, `year` queries  |
| `normalize.rs` | accents, uppercase, empty text, wildcards (first, last and middle parts, order, no reuse)                   |
| `matching.rs`  | every `Value` kind, missing tag, truth tables of `And` / `Or` / `Not`, mixed trees                          |
| `mod.rs`       | `search` on a real catalog : several / one / no result, invalid query, source catalog unchanged, case and accents, `year`, `duration` |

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
