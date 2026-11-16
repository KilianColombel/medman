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

### Proposed TUI architecture

To create an interactive terminal user interface, the ideal would be to create something similar to what is done in usual graphical interfaces development. The MVC (model view controller) architecture, used in these cases, allows developers to separate an application into three main components:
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

    V e1@--> |1|  C
    C e2@--> |2|  M
    M e3@--> |5|  V
    M e4@--> |3| B
    B e5@--> |4| M

    e1@{ animation: fast }
    e2@{ animation: fast }
    e3@{ animation: fast }
    e4@{ animation: fast }
    e5@{ animation: fast }
```
[Ratatui](https://crates.io/crates/ratatui) uses [immediate mode rendering](https://ratatui.rs/concepts/rendering/), meaning that that the TUI keeps its state between events and draws the current page from that state on each render. The Ratatui [documentation](https://ratatui.rs/concepts/application-patterns/) describes three possible application patterns to implement the library with :
1. [Elm architecture](https://ratatui.rs/concepts/application-patterns/the-elm-architecture/) : it separates the application into three things : a model that holds its state; an update function that changes this state in response to events; and a view that displays the current state.
2. [Component architecture](https://ratatui.rs/concepts/application-patterns/component-architecture/) : it uses pre-made "components" (structs) to reuse them as elements for the UI. Each one of them implements traits to unify the code.
3. [Flux](https://ratatui.rs/concepts/application-patterns/flux-architecture/) : It uses a "dispatcher" that is useful in async event-driven architectures, which is out of scope here.

In our context, our goal is to combine an Elm architecture with reusable components. Here is the proposed interactive terminal architecture that is supposed to adapt to the current medman architecture.  

```mermaid
---
title: Elm + components architecture adapted for medman
config:
  layout: dagre
  flowchart:
    nodeSpacing: 60
    rankSpacing: 60
---
flowchart TD
    User[User]@{ shape: person }
    App["App::exec"]

    subgraph TUI["Termnial User Interface"]
        I[Input]
        U[Update]
        S["TUI state<br/>(cf. TuiState)"]
        V[View]
    end

    subgraph C["UI components (examples)"]
        direction TB
        R[ResultPage]
        F[FormPage]
        E[ErrorPage]
        L[ResultList]
        P[Page]
    end

    User -->|input::read| I
    I -->|Action| U
    U -->|"Commands"| App
    App -->|"Result"| U
    U -->|changes the state| S
    S ~~~ V
    V -->|reads the page| S
    V -->|displays| User
    V -->|renders if active| P
    R -->|uses| L
    F -->|uses| L
    P --> F
    P --> E
    P --> R
```

#### Page and component ownership

```mermaid
classDiagram
    direction TB
    class TuiState {
        current: Page
        shouldQuit: bool
        +update(action, app)
    }
    class Action {
        <<enum>>
        Quit
        Accept
        Up
        Down
        Backspace
        Character(char)
        Continue
    }
    class Page {
        <<enum>>
        Menu
        Form
        Result
        Error
    }
    class MenuPage {
        selected: usize
    }
    class FormPage {
        kind: FormKind
        fields: Vec~FormField~
        selectedField: usize
        queryRes: Option~QueryResult~
        +edit(action)
        +submit()
    }
    class FormKind {
        <<enum>>
        Scan
        Search
        Write2Md
        Write2M3u
        Write2Json
        Save
        Tag
        Scrap
    }
    class FormField {
        title: String
        value: FieldValue
        +edit(action)
    }
    class FieldValue {
        <<enum>>
        Text(String)
        Boolean(bool)
        Choice(Vec~String~, usize)
    }
    class ResultPage {
        summary: String
        result: Option~ResultList~
    }
    class ErrorPage{
        error: AppError
    }
    class ResultList {
        rows: Vec~String~
        selected: usize
        +from_catalog(catalog)
        +move_selection(action)
    }

    TuiState "1" *-- "1" Page : active page
    Page *-- MenuPage
    Page *-- FormPage
    Page *-- ResultPage
    Page *-- ErrorPage
    FormField *-- FieldValue
    FormPage *-- ResultList : ex. search preview
    ResultPage *-- ResultList : ex. results
    TuiState ..> Action : handles
    FormPage *-- FormKind : describes command
    FormPage *-- FormField
```
Let's break this down :
- TuiState : stores the current state of the interactive interface.
- Page : describes a type of page that our TUI can display (MainPage, FormPage, ResultPage, ErrorPage)
- FormPages : are used to let the user fill in the optional command arguments and options. It needs a FormField to get the right information which are stored in a FieldValue enum. There is a FormKind for every possible command of medman.
- ResultPage : will show the list of files that were returned by a given function.
- ErrorPage : displays an error.

#### First interactive flow

Start with one working flow. Select `scan` in the menu, enter an optional directory, confirm with Enter, then display the number of tracks found. An empty field scans the current directory. Esc returns to the menu from the form or result page and exits from the menu.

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

`save` is a command used as an alias for the user to call `write2json`. It write the catalog to the requested output path.

`load` is an internal function that reads the JSON catalog.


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
