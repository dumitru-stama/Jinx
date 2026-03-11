# Jinx - Terminal Hex Editor

A fast, lightweight terminal hex editor written in Rust with vim/helix-style keyboard shortcuts. No TUI framework dependencies -- all terminal handling is hand-rolled POSIX + ANSI for full control and minimal overhead.

```
┌──────────────────────────────────────────────────────┐
│ | file1.bin | file2.bin |              (tab bar)     │
├──────────────────────────────────────────────────────┤
│ ▌ 00000000┊ 7F 45 4C 46 02 01 01 00  ┊ .ELF....   │
│ ▌ 00000008┊ 00 00 00 00 00 00 00 00  ┊ ........   │
│ ▌ 00000010┊ 03 00 3E 00 01 00 00 00  ┊ ..>.....   │
│                   (hex view)                         │
│ ▌ OFFSET  ┊ MODE ┊ SEARCH ┊ UNDO      (status bar) │
├──────────────────────────────────────────────────────┤
│ ▌ :                                    (console)    │
└──────────────────────────────────────────────────────┘
```

## Features

- **Dual-pane view** -- hex dump on the left, ASCII (CP437) on the right
- **Multi-file tabs** -- open and switch between multiple files
- **Overwrite editing** (`i`) -- edit bytes in place with hex or ASCII input
- **Insert mode** (`I`) -- insert bytes at cursor, shifting existing data forward
- **Visual selection** (`v`) -- select byte ranges, yank (`y`), paste (`p`)
- **Search** (`/`, `?`, `n`, `N`) -- forward and backward byte/string search across edited data
- **Search & replace** (`s/find/replace/[g]`) -- with support for pending edits
- **Undo/redo** (`u`, `Ctrl+R`) -- grouped undo for edit sessions
- **Console commands** -- `:w`, `:q`, `:e`, `:i`, `:eo`, `:io`, `:h` and more
- **Configurable** -- colors, keybindings, and layout via config file
- **Smart rendering** -- double-buffered diff rendering, only redraws changed cells
- **Minimal dependencies** -- only 3 crates (`libc`, `nix`, `signal-hook`)

## Installation

**Requirements:** Rust 1.70+ and a Linux or macOS terminal.

```bash
git clone <repo-url> jinx
cd jinx
cargo build --release
# Binary is at target/release/jinx
```

## Usage

```bash
jinx <file1> [file2] [file3] ...    # Open one or more files
jinx -s < data.bin                   # Read from stdin
jinx -o output.bin -s < data.bin     # Stdin with output file
jinx -V                              # Print version
jinx -h                              # Print help
```

## Keyboard Shortcuts

All keybindings are configurable via the config file. Defaults follow vim/helix conventions.

### Navigation

| Key | Action |
|-----|--------|
| `h` / `j` / `k` / `l` | Move left / down / up / right |
| Arrow keys | Move left / down / up / right |
| `g` then `g` | Go to start of file |
| `g` then `e` | Go to end of file |
| `G` | Go to end of file |
| `g` then `t` / `c` / `b` | Go to top / center / bottom of screen |
| `g` then `h` / `l` | Go to start / end of line |
| `Ctrl+E` / `Ctrl+Y` | Scroll screen up / down |
| `Page Up` / `Page Down` | Page navigation |
| `Home` / `End` | Line start / end |
| `Tab` | Toggle between Hex and ASCII mode |
| `+` / `-` | Increase / decrease bytes per line |
| `<` / `>` | Scroll view left / right |
| `Ctrl+Shift+Left/Right` | Previous / next tab |

### Editing

| Key | Action |
|-----|--------|
| `i` | Enter overwrite edit mode |
| `I` | Enter insert mode (shifts data forward) |
| `Escape` | Return to normal mode |
| `u` | Undo |
| `U` or `Ctrl+R` | Redo |
| `p` | Paste clipboard at cursor |

In **hex mode**, type two hex nibbles (e.g. `4` `1`) to write a byte. In **ASCII mode**, type any character directly.

### Selection

| Key | Action |
|-----|--------|
| `v` | Start / end visual selection |
| `y` | Yank (copy) selection to clipboard |
| `%` | Select all |
| `Escape` | Cancel selection |

### Other

| Key | Action |
|-----|--------|
| `:` | Open console for commands |
| `/` | Search forward |
| `?` | Search backward |
| `n` / `N` | Next / previous search result |
| `Q` | Fullscreen console mode |

## Console Commands

Enter command mode by pressing `:`.

| Command | Description |
|---------|-------------|
| `:h` | Show help |
| `:w [file]` | Save (optionally to a different file) |
| `:wq [file]` | Save and close tab |
| `:q` | Close unchanged tabs; quit if none remain |
| `:q!` | Force quit |
| `:e FF AA "str"` | Overwrite bytes at cursor |
| `:eo 0x1000 FF AA` | Overwrite bytes at offset |
| `:i FF AA "str"` | Insert bytes at cursor (shifts data forward) |
| `:io 0x1000 FF AA` | Insert bytes at offset (shifts data forward) |
| `:gs` | Display current selection |
| `:gc` | Display clipboard contents |
| `:pp` | Paste system clipboard at cursor |
| `s/find/replace/` | Replace first occurrence from cursor |
| `s/find/replace/g` | Replace all occurrences from cursor |
| `0xABCD` | Go to hex offset |
| `0z1234` | Go to decimal offset |
| `0b1010` | Go to binary offset |

Byte arguments accept hex values (`FF`, `0x1A`), decimal (`0z26`), binary (`0b11010`), quoted strings (`"hello"`), and bare identifiers.

## Configuration

Jinx looks for a config file in this order:

1. `./jinx.cfg`
2. `~/.config/jinx/jinx.cfg`
3. `~/jinx.cfg`

Comment styles: `//`, `;`, `#`

### Example Config

```ini
# Colors (0-255 terminal palette)
header_bar_fg = 15
header_bar_bg = 237
header_bar_active_fg = 11
header_bar_active_bg = 235
status_bar_fg = 8
status_bar_bg = 237
status_bar_ofs_fg = 6
status_bar_mode_fg = 7
status_bar_undo_fg = 196
status_bar_timed_msg_fg = 7

# Layout
header_bar_separator = '|'
active_block = '▌'
console_lines = 5
cursor_ticks = 30
prompt = ":"
prompt_search = "/"
prompt_reverse_search = "?"

# Keybindings (single char or symbol name like "CTRL+R", "ESC", "TAB")
key_move_left = "h"
key_move_right = "l"
key_move_up = "k"
key_move_down = "j"
key_edit_mode = "i"
key_insert_mode = "I"
key_undo = "u"
key_visual_select = "v"
key_yank = "y"
key_paste = "p"
key_escape = "ESC"
key_toggle_mode = "TAB"
```

See `src/configfile.rs` for the full list of configurable keybindings.

## How It Works

- **Overlay editing** -- original file data is never mutated in memory. All edits (overwrites and inserts) are stored as a chronological `ChangeList` per tab. An "effective buffer" is built on demand by replaying changes over the original data.
- **Insert support** -- `ChangeType::Insert` splices bytes into the effective buffer, shifting subsequent data forward. All operations (rendering, search, save) use the effective buffer so inserts are handled consistently.
- **Smart rendering** -- each frame builds an `AttrTuple` grid (character + foreground/background color), diffs it against the previous frame, and only emits ANSI escape sequences for cells that changed.
- **Multi-tab isolation** -- each tab has its own cursor, viewport, change list, and search state. The shared `DataBank` holds immutable original file data via `Arc<Mutex<>>`.

## License

Author: Dumitru Stama
