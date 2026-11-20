# Medman

### Architecture discussed on november 12
```mermaid
flowchart TD
    main["main.rs"]
    CLI["cli.rs"]
    TUI["tui.rs"]
    app["app.rs"]
    scan["scan.rs"]
    search["search.rs"]
    export["export.rs"]
    enrich["enrich.rs 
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

#### How the catalog works

 The catalog (Catalog) holds one list per file type: music, images. scan builds it from the folder and returns it; app saves it to JSON with write2json, and load rebuilds it from the JSON later, without scanning again. At first, scan only fills music and images stay empty (planned as a bonus)

#### Typical use cases in terminal

- `medman` opens interactive mode.
- `medman scan --path ...` scans recursively and replaces the JSON catalog after a successful write
- `medman search ...` loads the latest saved catalog and runs the query and runs `scan` again to pick up changes on disk
- `medman write2md --path "./here"` loads the catalog, run the supplied query, then export the matches

ma version : 

medman search ... loads the saved catalog and runs the query on it (no new scan).


### Proposed Rust interface

#### The commands that will be implemented
```rust
pub enum Command {
    Scan      { path : PathBuf },
    Search    { query: String },
    Write2Md  { query: String, output: PathBuf },
    Write2M3u { query: String, output: PathBuf },
    Save      { output: PathBuf },
    Tag       { tag: String, query: String },
    Scrap     { query: String },
}
```
The optional `tag` and `scrap` signatures are provisional.


#### The chosen file API to use across the program
```rust

pub trait Media {
    fn path(&self)      -> &Path;
    fn size(&self)      -> u64;
    fn extension(&self) -> Option<String>;
}

pub trait Music: Media {
    fn title(&self)    -> Option<&str>;
    fn artist(&self)   -> Option<&str>;
    fn album(&self)    -> Option<&str>;
    fn year(&self)     -> Option<i32>;
    fn duration(&self) -> Option<Duration>;
}

pub trait Image: Media {
    fn dimensions(&self) -> Option<(u32, u32)>;
}

pub struct FileMetadata { path, size_bytes }
pub struct MusicFile    { metadata, title, artist, album, year, duration }
pub struct ImageFile    { metadata, dimensions }
pub struct Catalog<T>   { data: Vec<T> }

```

`MusicFile` and `ImageFile` each implement `Media` and their respective `Music`, or `Image` trait.

### The app itself
<span style="color:gray">[Kilian Colombel]</span>

- `main.rs` parses arguments with clap and creates an `App` to call `App::run`
- `app.rs` owns the files catalog within `App`. The method `App::run` chooses the interface and `App::exec` runs the command

### Planned application command flow

#### CLI mode

```mermaid
sequenceDiagram
    participant main as main.rs
    participant App
    participant CLI as cli.rs

    main->>App: run(args)
    App->>CLI: cli::run(app, command)

        CLI->>App: exec(command)
        App-->>CLI: Result

    Note over CLI: print result
    CLI-->>App: exit code
    App-->>main: exit code
```

#### Interactive mode

```mermaid
sequenceDiagram
    participant main as main.rs
    participant App
    participant TUI as tui.rs

    main->>App: run(args)
    App->>TUI: tui::run(app)

        loop until the user quits
            TUI->>TUI: display TUI & read input
            TUI->>App: exec(command)
            App-->>TUI: Result
        end

    TUI-->>App: exit code
    App-->>main: exit code
```

cf. [mermaid sequence diagrams](https://mermaid.js.org/syntax/sequenceDiagram.html)

### The user interfaces
<span style="color:gray">[Kilian Colombel]</span>

Planned files : 
- `cli.rs` : manages the terminal inputs directely as arguments of the binary file
- `tui.rs` : manages the display of an interactive interface in the terminal


### The scan engine
<span style="color:gray">[Amel Talbi]</span>

Planned files : `scan.rs`, `musicfile.rs`, `media.rs`

- `media.rs` : the shared types (`Media`, `Music`, `Image`, `Catalog`), written first because every part uses them.
- `musicfile.rs` : `MusicFile` and its constructor `new`, implementing `Media` and `Music`.
- `scan.rs` : `scan` walks the directory recursively and returns a `Result<Catalog, AppError>` (no `unwrap()`). It skips unsupported files (e.g. `LICENSE`) and reads the ID3 tags. The application passes the `Catalog` to `write2json`.
- Duration : computed at the end, `None` until then.

### The search engine
<span style="color:gray">[Anies Ouali]</span>

The application loads the JSON catalog and calls `search`, which parses the query and returns a filtered `Catalog`. Music records are checked with `matches_music(file: &impl Music, query: &Query) -> bool`. The filter `artist:"Fleetwood Mac"` requires a matching artist tag.

We aim to create a syntax that understands the following tokens :
| token       | usage                                |
| ---         | ---                                  |
| `title:`    | music title                          |
| `artist:`   | music artist                         |
| `album:`    | music album                          |
| `duration:` | file duration with format `HH:MM:SS` |
| `AND`       | and                                  |
| `OR`        | or                                   |
| `NOT`       | negation                             |
| `(` & `)`   | priorities                           |
| `TO`        | alphabetical list                    |
| `*`         | joker                                |
| `!`         | exact string                         |
| `"..."`     | a string                             |

An example of query : `artist:"Fleetwood Mac" AND title:"Dreams"`

### The export engine
<span style="color:gray">[Alban Vautier]</span>

Planned functions : `write2md`, `write2m3u`, `write2json`, `save`, `load`

`load` is an internal function that reads the JSON catalog.

#### Planned `save` command :

`save` writes the current catalog to a file. Without option, it is saved as JSON in the user data directory (catalog.json). With `--format`, it is exported as Markdown, M3U or JSON in the current directory, or to the path given with `--output`. By default new content is added to the existing file; `--hard` replaces it. save playlist [name] exports a playlist with the same options.

```mermaid
flowchart TB
    S[medman save] --> S0["(no option)<br/>user/catalog.json"]
    S --> SF["--format [fmt]<br/>./auto_name.fmt"]
    S --> SO["--output [path]<br/>path/to/new/file.*"]
    S --> SP["playlist [name]<br/>exports the playlist<br/>(--format, --output, --hard)"]
    S -.-> SH["--hard<br/>replaces the file<br/>(otherwise appends)"]
```

#### Planned `playlist` command :

`playlist` manages playlists stored as JSON catalogs in the user data directory (`playlists/`). `playlist list` (or `playlist` alone) shows all saved playlists. `playlist new [name]` creates a playlist from the current catalog; it fails if the name already exists. `playlist add [name] [query]` runs the query and adds the matching music to the playlist; without a query, the TUI adds the current catalog and the CLI returns an error. `playlist delete [name]` removes the playlist without confirmation. To play a playlist in an external player, export it with `save playlist [name] --format m3u`.

```mermaid
flowchart TB
    P[medman playlist] --> PL["list (or nothing)<br/>shows all playlists"]
    P --> PN["new [name]<br/>write2json of the current catalog<br/>into user/playlists/<br/>error if it already exists"]
    P --> PA["add [name]<br/>error if it does not exist"]
    PA --> PA1["no query<br/>TUI: current catalog<br/>CLI: error"]
    PA --> PA2["[query]<br/>runs search then adds"]
    P --> PD["delete [name]<br/>deletes the playlist<br/>no confirmation"]
```

#### Proposed interfaces between modules

| signature                                                                           |
| ---                                                                                 |
| `scan(path: &Path) -> Result<Catalog, AppError>`                                    |
| `search(catalog: &Catalog, query: &str) -> Result<Catalog, AppError>`               |
| `write2md(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`    |
| `write2m3u(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`   |
| `write2json(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`  |
| `save(catalog: &Catalog, output: &Path, hard: bool) -> Result<(), AppError>`        |
| `load(path: &Path) -> Result<Catalog, AppError>`                                    |
| `tag(catalog: &Catalog, query: &str, tag: &str) -> Result<(), AppError>`            |
| `scrap(catalog: &Catalog, query: &str) -> Result<(), AppError>`                     |
