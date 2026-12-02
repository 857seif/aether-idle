<div align="center">

# ARther IDE

**A next-generation code editor and IDE, written in pure Rust.**

Dark glass interface, GPU-rendered, no web views. Editor, terminal, search, Git, toolchains, insights and an AI assistant in one window.

`Version 1.0` | `Rust 2021` | `egui + glow` | `Windows and Linux`

</div>

---

## Table of contents

1. [Demo video](#demo-video)
2. [Why ARther](#why-arther)
3. [Screenshots](#screenshots)
4. [Highlights](#highlights)
5. [Keyboard shortcuts](#keyboard-shortcuts)
6. [Getting started](#getting-started)
7. [Command line](#command-line)
8. [Using the AI assistant](#using-the-ai-assistant)
9. [Configuration and settings](#configuration-and-settings)
10. [Building from source](#building-from-source)
11. [Project layout](#project-layout)
12. [Architecture notes](#architecture-notes)
13. [Roadmap](#roadmap)
14. [Contributing](#contributing)
15. [License](#license)

---

## Demo video

VIDEO 1

A short tour of the interface: welcome screen, editor, command palette, find and replace, workspace search, toolchains, insights and the AI panel.


https://github.com/user-attachments/assets/4f99de2e-36cb-4a74-9edd-b8ef61d26552


---

## Why ARther

- **Native and fast to start.** One Rust binary, immediate rendering with OpenGL through glow. A debug-profile build with optimizations measured a cold start of about 67 ms on a Linux test machine.
- **Everything in one window.** No plugins to hunt for: editor, terminal, search, Git, toolchain detection and insights are built in.
- **Your code stays local.** The editor works fully offline. Only the optional AI panel talks to the network, and only after you paste your own key.
- **Made to be read.** Hand-written syntax engine, spring-driven caret, smooth scrolling and a clean dark theme with ten accents.

---

## Screenshots

SCREENSHOTS

---

## Highlights


### Editor
- Hand-written syntax engine for 17 languages: Rust, TypeScript, JavaScript,
  Python, JSON, TOML, YAML, Markdown, HTML, CSS, Shell, Go, C, C++, Java,
  C#, Lua, and SQL.
- Spring-driven caret, smooth scrolling, bracket-pair completion, and
  auto-closing quotes.
- Code folding, jump to matching bracket, symbol outline, and a live minimap.
- Multiple cursors of power in a single file: duplicate line, move line,
  join lines, indent and dedent, comment toggling, and line selection.
- Line and case tools: sort ascending or descending, reverse, remove
  duplicates, remove blank lines, trim trailing whitespace, and transform to
  UPPERCASE, lowercase, Title Case, snake_case, or camelCase.
- Full Arabic text support with contextual shaping and bidi reordering.

### Find and replace
- Find in file (Ctrl F) with live match count, previous and next navigation,
  and automatic scrolling to the match.
- Replace and Replace All (Ctrl H), with undo support.
- Project-wide search in the sidebar (Ctrl Shift F).

### Command palette and navigation
- Command palette (Ctrl Shift P) with fuzzy search across every action.
- Quick open for files (Ctrl P) and go to symbol (Ctrl Shift O).
- Go to line (Ctrl G) and breadcrumbs for the active file.

### Terminal
- A persistent, fully interactive terminal docked under the editor, with
  streamed output, ANSI colors, and your choice of shell (CMD, PowerShell,
  Bash). Drag the panel edge to resize it, or move it above the editor.

### Git
- Source control panel with branch display, file status, and repository
  cloning built in (Projects menu).

### Languages and toolchains
- A toolchains panel that detects the compilers and runtimes on your machine
  across more than 25 tools, shows what your current project needs, and opens
  the official download page for anything missing.

### Workspace insights
- Live statistics for the open workspace: file count, lines of code, size,
  language breakdown, and a list of every TODO and FIXME marker with one-click
  jumps.

### AI assistant
- A built-in assistant panel powered by Google Gemini. Paste your own Google
  AI Studio key, press Start Chat, and it can read and edit files in the open
  project folder.

### Look and feel
- Ten accent themes, ambient particles, cinematic animations, and a GPU glow
  renderer with no web views.
- Layout your way: explorer on either side, terminal on top or bottom, and a
  minimap you can toggle.
- Mod Mode with music playback and overdrive particles.

---

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl P | Quick open file |
| Ctrl Shift P | Command palette |
| Ctrl Shift O | Go to symbol |
| Ctrl G | Go to line |
| Ctrl F | Find in file |
| Ctrl H | Replace in file |
| Ctrl Shift F | Search workspace |
| Ctrl B | Toggle sidebar |
| Ctrl Shift E | Explorer |
| Ctrl Shift G | Source control |
| Ctrl Shift X | Languages and toolchains |
| Ctrl Shift I | Workspace insights |
| Ctrl 1 | AI assistant |
| Ctrl ` | Toggle terminal |
| Ctrl , | Settings |
| Ctrl N | New file |
| Ctrl S | Save |
| Ctrl W | Close tab |
| Ctrl M | Toggle minimap |
| Ctrl Shift M | Mod Mode |
| Ctrl + / Ctrl - | Editor font size |
| F1 | Command palette |
| F11 | Fullscreen |

---

## Building from source

You need a Rust toolchain (https://rustup.rs).

```
cargo build --release
```

The executable is produced at `target/release/arther-ide` (on Windows,
`arther-ide.exe`).

On Windows the project builds with the `x86_64-pc-windows-gnu` toolchain.
The included `.cargo/config.toml` points the linker at the self-contained GCC
that ships with rustup; adjust the drive letter if your rustup lives elsewhere.

---

## Project layout

The source is organized by area, with large surfaces split into focused
modules:

```
src/
  main.rs            entry point and window setup
  app/               application shell
    mod.rs           shared state and constants
    core.rs          startup and the frame loop
    commands.rs      keyboard shortcuts and command dispatch
    palette_entries.rs the full command palette catalog
    findbar.rs       find and replace bar
    menu.rs          menu bar model
    chrome.rs        title bar, menu bar, status bar, central layout
    sidebar.rs       sidebar views
    tabs.rs          tab strip
    files.rs         file open, save, and workspace handling
    dialogs.rs       dialogs (new file, close confirmation, clone)
    settings.rs      preferences window
    welcome.rs       welcome screen
    music.rs         Mod Mode music
    terminal_panel.rs the docked terminal panel
  doc/               the text document
    mod.rs           document model and undo history
    edit.rs          text editing operations
    nav.rs           caret movement and selection
    actions.rs       line actions (fold, join, comment, move)
    io.rs            saving and bracket matching
    ops.rs           find, replace, sort, and case transforms
  editor/            the editor widget
    state.rs         editor state
    layout.rs        layout math
    draw.rs          painting
    input.rs         keyboard and mouse input
    paint.rs         text and caret painting
  highlight/         the syntax engine
    language.rs      language detection
    lexer.rs         the tokenizer
    classify.rs      token classification
    symbols.rs       symbol extraction for the outline
  terminal/          the embedded terminal
    shell.rs         process management
    ansi.rs          ANSI escape parsing
    model.rs         terminal state
    panel.rs         panel widget
  toolchains/        languages and toolchains panel
    catalog.rs       the tool catalog
    model.rs         panel state
    panel.rs         panel widget
    install.rs       detection helpers
  palette.rs         command palette widget
  search.rs          project search
  scm.rs             Git integration
  explorer.rs        file tree
  insights.rs        workspace statistics
  ai.rs              the AI assistant panel
  config.rs          settings and persistence
  platform.rs        OS integration
  theme.rs           colors and typography
  fx.rs              glass, shadows, particles, and motion
  widgets/           custom widgets, icons, and the ARther brand mark
  fonts.rs           font loading and Arabic shaping
assets/
  fonts/             Inter, JetBrains Mono, and Noto Sans Arabic
  icon/              the ARther icon
  logo/              per-language logos
docs/
  showcase.rs        a guided tour of the syntax engine
```

---

## Settings

Settings are stored per user:

- Windows: `%APPDATA%\arther-ide`
- Linux and macOS: `$XDG_CONFIG_HOME/arther-ide` or `~/.config/arther-ide`

---

## Video: build and first run

VIDEO 3

---

ARther Labs - crafted in Rust

---

## Getting started

1. Download or build `arther-ide` (see [Building from source](#building-from-source)).
2. Launch it. The welcome screen offers **Open Folder** and **New File**.
3. Open a project folder. The explorer, outline and insights fill in automatically.
4. Press `Ctrl Shift P` to open the command palette and discover every action.
5. Press `Ctrl Shift X` to see which compilers and runtimes are installed on your machine.

---

## Command line

```
arther [PATH]            open a folder or file
arther --open <PATH>     open a file or folder
arther --version         print version
arther --help            print this message
```

---

## Using the AI assistant

1. Create a free key at Google AI Studio (aistudio.google.com/app/apikey).
2. Open the assistant with `Ctrl 1`.
3. Paste the key and press **Start Chat**.
4. The assistant can read and edit files in the project folder that is currently open.

The key is yours. Use a project folder you are comfortable sharing with the assistant, and review its edits before you commit them.

---

## Configuration and settings

Open settings with `Ctrl ,`. You can change the accent theme, editor font size, explorer side, terminal position, minimap, native window frame and fullscreen. Settings are saved automatically and restored on the next launch, together with the last opened folder.

---

## Architecture notes

- **UI:** egui with eframe and the glow backend, so rendering is GPU accelerated without a web view.
- **Syntax engine:** a hand-written lexer and token classifier, with symbol extraction feeding the outline and go to symbol.
- **Terminal:** shell processes are managed by the app, output is streamed and parsed for ANSI colors.
- **Text:** documents have an undo history, and Arabic text is shaped and reordered for correct display.
- **Insights:** a workspace scan collects file count, lines, size, dependencies, language breakdown and TODO and FIXME markers.

---

## Roadmap

- More languages in the syntax engine
- Deeper Git integration
- Additional editor refactoring tools

---

## Contributing

Issues and pull requests are welcome. Keep changes focused, keep the code free of comments to match the project style, and make sure `cargo check` passes before you open a pull request.


---

<div align="center">

</div>
