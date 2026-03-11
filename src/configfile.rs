use crate::*;

// Define an enum to store different types of configuration values
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    Int(i64),
    String(String),
    Char(char),
}

// Helper accessors for reading typed values from the config map
fn cfg_int(config: &HashMap<String, ConfigValue>, key: &str) -> Option<i64> {
    if let Some(ConfigValue::Int(v)) = config.get(key) { Some(*v) } else { None }
}

fn cfg_char(config: &HashMap<String, ConfigValue>, key: &str) -> Option<char> {
    if let Some(ConfigValue::Char(v)) = config.get(key) { Some(*v) } else { None }
}

fn cfg_string(config: &HashMap<String, ConfigValue>, key: &str) -> Option<String> {
    if let Some(ConfigValue::String(v)) = config.get(key) { Some(v.clone()) } else { None }
}

// Function to parse a line and return a key-value pair
fn parse_line(line: &str) -> Option<(String, ConfigValue)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with(';') || trimmed.starts_with('#') {
        return None;
    }

    let parts: Vec<&str> = trimmed.splitn(2, '=').map(|part| part.trim()).collect();
    if parts.len() != 2 {
        return None;
    }
    let key = parts[0].to_lowercase();
    let value_str = parts[1];
    let value = if value_str.starts_with('"') && value_str.ends_with('"') {
        Some(ConfigValue::String(value_str.trim_matches('"').to_string()))
    } else if value_str.starts_with('\'') && value_str.ends_with('\'') && value_str.chars().count() == 3 {
        value_str.chars().nth(1).map(ConfigValue::Char)
    } else if value_str.starts_with("0z") || value_str.starts_with("0Z") {
        value_str.trim_start_matches("0z").trim_start_matches("0Z").parse::<i64>().map(ConfigValue::Int).ok()
    } else if value_str.starts_with("0x") || value_str.starts_with("0X") {
        i64::from_str_radix(value_str.trim_start_matches("0x").trim_start_matches("0X"), 16).map(ConfigValue::Int).ok()
    } else if value_str.starts_with("0b") || value_str.starts_with("0B") {
        i64::from_str_radix(value_str.trim_start_matches("0b").trim_start_matches("0B"), 2).map(ConfigValue::Int).ok()
    } else {
        // Try decimal first, fall back to hex for bare values like FF, A0, etc.
        value_str.parse::<i64>().map(ConfigValue::Int).ok()
            .or_else(|| i64::from_str_radix(value_str, 16).map(ConfigValue::Int).ok())
    };

    value.map(|v| (key, v))
}

// Function to read and parse the configuration file
pub fn read_config_file() -> Result<HashMap<String, ConfigValue>> {
    let cwd = env::current_dir().unwrap_or_default();
    let home_dir = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_default();

    let paths = vec![
        cwd.join("jinx.cfg"),
        PathBuf::from(&home_dir).join(".config/jinx/jinx.cfg"),
        PathBuf::from(&home_dir).join("jinx.cfg"),
    ];

    let valid_path = paths.into_iter().find(|path| path.exists());

    match valid_path {
        Some(path) => {
            let file = File::open(path)?;
            let buf = io::BufReader::new(file);
            let mut config_map = HashMap::new();

            for line in buf.lines() {
                let line = line?;
                if let Some((key, value)) = parse_line(&line) {
                    config_map.insert(key, value);
                }
            }

            Ok(config_map)
        }
        None => {
            Err("No valid config file found".into())
        }
    }
}

//--------------------------------------------------------------
// KeyBind: an owned representation of a key binding that can be
// compared against the terminal layer's Key enum.
//--------------------------------------------------------------
#[derive(Debug, Clone, PartialEq)]
pub enum KeyBind {
    Letter(char),
    Number(char),
    Operator(char),
    Symbol(String),
}

impl KeyBind {
    pub fn matches(&self, key: &Key) -> bool {
        match (self, key) {
            (KeyBind::Letter(a), Key::Letter(b)) => *a == *b,
            (KeyBind::Number(a), Key::Number(b)) => *a == *b,
            (KeyBind::Operator(a), Key::Operator(b)) => *a == *b,
            (KeyBind::Symbol(a), Key::Symbol(b)) => a.as_str() == *b,
            _ => false,
        }
    }
}

fn parse_keybind(s: &str) -> Option<KeyBind> {
    if s.is_empty() {
        return None;
    }
    // Single character: classify as Letter / Number / Operator (same logic as terminal layer)
    if s.chars().count() == 1 {
        let ch = s.chars().next().unwrap();
        return Some(match ch {
            'a'..='z' | 'A'..='Z' => KeyBind::Letter(ch),
            '0'..='9' => KeyBind::Number(ch),
            _ => KeyBind::Operator(ch),
        });
    }
    // Multi-character: treat as a Symbol name, uppercased to match terminal layer constants
    Some(KeyBind::Symbol(s.to_uppercase()))
}

fn cfg_keybind(config: &HashMap<String, ConfigValue>, key: &str, default: KeyBind) -> KeyBind {
    cfg_string(config, key).and_then(|s| parse_keybind(&s)).unwrap_or(default)
}

//--------------------------------------------------------------
pub struct HexviewConfig {
    pub active_block: char,
    pub header_bar_separator: char,
    pub header_bar_fg: u8,
    pub header_bar_bg: u8,
    pub header_bar_active_fg: u8,
    pub header_bar_active_bg: u8,
    pub status_bar_fg: u8,
    pub status_bar_bg: u8,
    pub status_bar_ofs_fg: u8,
    pub status_bar_mode_fg: u8,
    pub status_bar_undo_fg: u8,
    pub status_bar_timed_msg_fg: u8,

    // Keybindings — main mode
    pub key_move_left: KeyBind,
    pub key_move_right: KeyBind,
    pub key_move_up: KeyBind,
    pub key_move_down: KeyBind,
    pub key_goto_end: KeyBind,
    pub key_goto_mode: KeyBind,
    pub key_goto_top: KeyBind,
    pub key_goto_center: KeyBind,
    pub key_goto_bottom: KeyBind,
    pub key_undo: KeyBind,
    pub key_redo: KeyBind,
    pub key_redo_ctrl: KeyBind,
    pub key_search_next: KeyBind,
    pub key_search_prev: KeyBind,
    pub key_fullscreen_console: KeyBind,
    pub key_visual_select: KeyBind,
    pub key_yank: KeyBind,
    pub key_select_all: KeyBind,
    pub key_console: KeyBind,
    pub key_search_forward: KeyBind,
    pub key_search_backward: KeyBind,
    pub key_width_increase: KeyBind,
    pub key_width_decrease: KeyBind,
    pub key_width_decrease_alt: KeyBind,
    pub key_scroll_right: KeyBind,
    pub key_scroll_left: KeyBind,
    pub key_escape: KeyBind,
    pub key_toggle_mode: KeyBind,
    pub key_tab_prev: KeyBind,
    pub key_tab_next: KeyBind,
    pub key_screen_up: KeyBind,
    pub key_screen_down: KeyBind,
    pub key_page_up: KeyBind,
    pub key_page_down: KeyBind,
    pub key_home: KeyBind,
    pub key_end: KeyBind,
    pub key_arrow_left: KeyBind,
    pub key_arrow_right: KeyBind,
    pub key_arrow_up: KeyBind,
    pub key_arrow_down: KeyBind,
    pub key_edit_mode: KeyBind,
    pub key_insert_mode: KeyBind,
    pub key_paste: KeyBind,

    // Keybindings — g-location sub-mode
    pub key_g_start: KeyBind,
    pub key_g_top: KeyBind,
    pub key_g_center: KeyBind,
    pub key_g_bottom: KeyBind,
    pub key_g_end: KeyBind,
    pub key_g_line_start: KeyBind,
    pub key_g_line_end: KeyBind,
}
impl HexviewConfig {
    pub fn default() -> Self {
        HexviewConfig {
            active_block: '▌',
            header_bar_separator: '|',
            header_bar_fg: 15,
            header_bar_bg: 237,
            header_bar_active_fg: 11,
            header_bar_active_bg: 235,
            status_bar_fg: 8,
            status_bar_bg: 237,
            status_bar_ofs_fg: 6,
            status_bar_mode_fg: 7,
            status_bar_undo_fg: 196,
            status_bar_timed_msg_fg: 7,

            // Main mode defaults
            key_move_left:          KeyBind::Letter('h'),
            key_move_right:         KeyBind::Letter('l'),
            key_move_up:            KeyBind::Letter('k'),
            key_move_down:          KeyBind::Letter('j'),
            key_goto_end:           KeyBind::Letter('G'),
            key_goto_mode:          KeyBind::Letter('g'),
            key_goto_top:           KeyBind::Letter('H'),
            key_goto_center:        KeyBind::Letter('M'),
            key_goto_bottom:        KeyBind::Letter('L'),
            key_undo:               KeyBind::Letter('u'),
            key_redo:               KeyBind::Letter('U'),
            key_redo_ctrl:          KeyBind::Symbol("CTRL+R".to_string()),
            key_search_next:        KeyBind::Letter('n'),
            key_search_prev:        KeyBind::Letter('N'),
            key_fullscreen_console: KeyBind::Letter('Q'),
            key_visual_select:      KeyBind::Letter('v'),
            key_yank:               KeyBind::Letter('y'),
            key_select_all:         KeyBind::Operator('%'),
            key_console:            KeyBind::Operator(':'),
            key_search_forward:     KeyBind::Operator('/'),
            key_search_backward:    KeyBind::Operator('?'),
            key_width_increase:     KeyBind::Operator('+'),
            key_width_decrease:     KeyBind::Operator('-'),
            key_width_decrease_alt: KeyBind::Operator('_'),
            key_scroll_right:       KeyBind::Operator('>'),
            key_scroll_left:        KeyBind::Operator('<'),
            key_escape:             KeyBind::Symbol("ESC".to_string()),
            key_toggle_mode:        KeyBind::Symbol("TAB".to_string()),
            key_tab_prev:           KeyBind::Symbol("CTRL+SHIFT+LEFT".to_string()),
            key_tab_next:           KeyBind::Symbol("CTRL+SHIFT+RIGHT".to_string()),
            key_screen_up:          KeyBind::Symbol("CTRL+E".to_string()),
            key_screen_down:        KeyBind::Symbol("CTRL+Y".to_string()),
            key_page_up:            KeyBind::Symbol("PGUP".to_string()),
            key_page_down:          KeyBind::Symbol("PGDOWN".to_string()),
            key_home:               KeyBind::Symbol("HOME".to_string()),
            key_end:                KeyBind::Symbol("END".to_string()),
            key_arrow_left:         KeyBind::Symbol("LEFT".to_string()),
            key_arrow_right:        KeyBind::Symbol("RIGHT".to_string()),
            key_arrow_up:           KeyBind::Symbol("UP".to_string()),
            key_arrow_down:         KeyBind::Symbol("DOWN".to_string()),
            key_edit_mode:          KeyBind::Letter('i'),
            key_insert_mode:        KeyBind::Letter('I'),
            key_paste:              KeyBind::Letter('p'),

            // g-location sub-mode defaults
            key_g_start:      KeyBind::Letter('g'),
            key_g_top:        KeyBind::Letter('t'),
            key_g_center:     KeyBind::Letter('c'),
            key_g_bottom:     KeyBind::Letter('b'),
            key_g_end:        KeyBind::Letter('e'),
            key_g_line_start: KeyBind::Letter('h'),
            key_g_line_end:   KeyBind::Letter('l'),
        }
    }

    pub fn from_config(config: &HashMap<String, ConfigValue>) -> Self {
        let mut c = HexviewConfig::default();

        // "hexview_active_block" takes priority, "active_block" is a backward-compatible fallback
        if let Some(v) = cfg_char(config, "hexview_active_block").or_else(|| cfg_char(config, "active_block")) { c.active_block = v; }
        if let Some(v) = cfg_char(config, "header_bar_separator")   { c.header_bar_separator = v; }
        if let Some(v) = cfg_int(config, "header_bar_fg")           { c.header_bar_fg = v as u8; }
        if let Some(v) = cfg_int(config, "header_bar_bg")           { c.header_bar_bg = v as u8; }
        if let Some(v) = cfg_int(config, "header_bar_active_fg")    { c.header_bar_active_fg = v as u8; }
        if let Some(v) = cfg_int(config, "header_bar_active_bg")    { c.header_bar_active_bg = v as u8; }
        if let Some(v) = cfg_int(config, "status_bar_fg")           { c.status_bar_fg = v as u8; }
        if let Some(v) = cfg_int(config, "status_bar_bg")           { c.status_bar_bg = v as u8; }
        if let Some(v) = cfg_int(config, "status_bar_ofs_fg")       { c.status_bar_ofs_fg = v as u8; }
        if let Some(v) = cfg_int(config, "status_bar_mode_fg")      { c.status_bar_mode_fg = v as u8; }
        if let Some(v) = cfg_int(config, "status_bar_undo_fg")      { c.status_bar_undo_fg = v as u8; }
        if let Some(v) = cfg_int(config, "status_bar_timed_msg_fg") { c.status_bar_timed_msg_fg = v as u8; }

        // Keybindings — main mode
        c.key_move_left          = cfg_keybind(config, "key_move_left",          c.key_move_left);
        c.key_move_right         = cfg_keybind(config, "key_move_right",         c.key_move_right);
        c.key_move_up            = cfg_keybind(config, "key_move_up",            c.key_move_up);
        c.key_move_down          = cfg_keybind(config, "key_move_down",          c.key_move_down);
        c.key_goto_end           = cfg_keybind(config, "key_goto_end",           c.key_goto_end);
        c.key_goto_mode          = cfg_keybind(config, "key_goto_mode",          c.key_goto_mode);
        c.key_goto_top           = cfg_keybind(config, "key_goto_top",           c.key_goto_top);
        c.key_goto_center        = cfg_keybind(config, "key_goto_center",        c.key_goto_center);
        c.key_goto_bottom        = cfg_keybind(config, "key_goto_bottom",        c.key_goto_bottom);
        c.key_undo               = cfg_keybind(config, "key_undo",               c.key_undo);
        c.key_redo               = cfg_keybind(config, "key_redo",               c.key_redo);
        c.key_redo_ctrl          = cfg_keybind(config, "key_redo_ctrl",          c.key_redo_ctrl);
        c.key_search_next        = cfg_keybind(config, "key_search_next",        c.key_search_next);
        c.key_search_prev        = cfg_keybind(config, "key_search_prev",        c.key_search_prev);
        c.key_fullscreen_console = cfg_keybind(config, "key_fullscreen_console", c.key_fullscreen_console);
        c.key_visual_select      = cfg_keybind(config, "key_visual_select",      c.key_visual_select);
        c.key_yank               = cfg_keybind(config, "key_yank",               c.key_yank);
        c.key_select_all         = cfg_keybind(config, "key_select_all",         c.key_select_all);
        c.key_console            = cfg_keybind(config, "key_console",            c.key_console);
        c.key_search_forward     = cfg_keybind(config, "key_search_forward",     c.key_search_forward);
        c.key_search_backward    = cfg_keybind(config, "key_search_backward",    c.key_search_backward);
        c.key_width_increase     = cfg_keybind(config, "key_width_increase",     c.key_width_increase);
        c.key_width_decrease     = cfg_keybind(config, "key_width_decrease",     c.key_width_decrease);
        c.key_width_decrease_alt = cfg_keybind(config, "key_width_decrease_alt", c.key_width_decrease_alt);
        c.key_scroll_right       = cfg_keybind(config, "key_scroll_right",       c.key_scroll_right);
        c.key_scroll_left        = cfg_keybind(config, "key_scroll_left",        c.key_scroll_left);
        c.key_escape             = cfg_keybind(config, "key_escape",             c.key_escape);
        c.key_toggle_mode        = cfg_keybind(config, "key_toggle_mode",        c.key_toggle_mode);
        c.key_tab_prev           = cfg_keybind(config, "key_tab_prev",           c.key_tab_prev);
        c.key_tab_next           = cfg_keybind(config, "key_tab_next",           c.key_tab_next);
        c.key_screen_up          = cfg_keybind(config, "key_screen_up",          c.key_screen_up);
        c.key_screen_down        = cfg_keybind(config, "key_screen_down",        c.key_screen_down);
        c.key_page_up            = cfg_keybind(config, "key_page_up",            c.key_page_up);
        c.key_page_down          = cfg_keybind(config, "key_page_down",          c.key_page_down);
        c.key_home               = cfg_keybind(config, "key_home",               c.key_home);
        c.key_end                = cfg_keybind(config, "key_end",                c.key_end);
        c.key_arrow_left         = cfg_keybind(config, "key_arrow_left",         c.key_arrow_left);
        c.key_arrow_right        = cfg_keybind(config, "key_arrow_right",        c.key_arrow_right);
        c.key_arrow_up           = cfg_keybind(config, "key_arrow_up",           c.key_arrow_up);
        c.key_arrow_down         = cfg_keybind(config, "key_arrow_down",         c.key_arrow_down);
        c.key_edit_mode          = cfg_keybind(config, "key_edit_mode",          c.key_edit_mode);
        c.key_insert_mode        = cfg_keybind(config, "key_insert_mode",        c.key_insert_mode);
        c.key_paste              = cfg_keybind(config, "key_paste",              c.key_paste);

        // Keybindings — g-location sub-mode
        c.key_g_start      = cfg_keybind(config, "key_g_start",      c.key_g_start);
        c.key_g_top        = cfg_keybind(config, "key_g_top",        c.key_g_top);
        c.key_g_center     = cfg_keybind(config, "key_g_center",     c.key_g_center);
        c.key_g_bottom     = cfg_keybind(config, "key_g_bottom",     c.key_g_bottom);
        c.key_g_end        = cfg_keybind(config, "key_g_end",        c.key_g_end);
        c.key_g_line_start = cfg_keybind(config, "key_g_line_start", c.key_g_line_start);
        c.key_g_line_end   = cfg_keybind(config, "key_g_line_end",   c.key_g_line_end);

        c
    }
}

//-------------------------------------------------------------
pub struct ConsoleConfig {
    pub cursor_ticks: usize,
    pub prompt: String,
    pub prompt_search: String,
    pub prompt_reverse_search: String,
    pub active_block: char,
    pub console_lines: usize,

    // Keybindings
    pub key_console_history_up: KeyBind,
    pub key_console_history_down: KeyBind,
    pub key_console_backspace: KeyBind,
    pub key_console_delete: KeyBind,
    pub key_console_left: KeyBind,
    pub key_console_right: KeyBind,
    pub key_console_home: KeyBind,
    pub key_console_end: KeyBind,
    pub key_console_escape: KeyBind,
}
impl ConsoleConfig {
    pub fn default() -> Self {
        ConsoleConfig {
            cursor_ticks: 30,
            prompt: ":".to_string(),
            prompt_search: "/".to_string(),
            prompt_reverse_search: "?".to_string(),
            active_block: '▌',
            console_lines: 5,

            key_console_history_up:   KeyBind::Symbol("UP".to_string()),
            key_console_history_down: KeyBind::Symbol("DOWN".to_string()),
            key_console_backspace:    KeyBind::Symbol("BACKSPACE".to_string()),
            key_console_delete:       KeyBind::Symbol("DEL".to_string()),
            key_console_left:         KeyBind::Symbol("LEFT".to_string()),
            key_console_right:        KeyBind::Symbol("RIGHT".to_string()),
            key_console_home:         KeyBind::Symbol("HOME".to_string()),
            key_console_end:          KeyBind::Symbol("END".to_string()),
            key_console_escape:       KeyBind::Symbol("ESC".to_string()),
        }
    }

    pub fn from_config(config: &HashMap<String, ConfigValue>) -> Self {
        let mut c = ConsoleConfig::default();

        if let Some(v) = cfg_int(config, "cursor_ticks")                 { c.cursor_ticks = v as usize; }
        if let Some(v) = cfg_int(config, "console_lines")               { c.console_lines = v as usize; }
        if let Some(v) = cfg_string(config, "prompt")                    { c.prompt = v; }
        if let Some(v) = cfg_string(config, "prompt_search")             { c.prompt_search = v; }
        if let Some(v) = cfg_string(config, "prompt_reverse_search")     { c.prompt_reverse_search = v; }
        // "console_active_block" takes priority, "active_block" is a backward-compatible fallback
        if let Some(v) = cfg_char(config, "console_active_block").or_else(|| cfg_char(config, "active_block")) { c.active_block = v; }

        // Keybindings
        c.key_console_history_up   = cfg_keybind(config, "key_console_history_up",   c.key_console_history_up);
        c.key_console_history_down = cfg_keybind(config, "key_console_history_down", c.key_console_history_down);
        c.key_console_backspace    = cfg_keybind(config, "key_console_backspace",    c.key_console_backspace);
        c.key_console_delete       = cfg_keybind(config, "key_console_delete",       c.key_console_delete);
        c.key_console_left         = cfg_keybind(config, "key_console_left",         c.key_console_left);
        c.key_console_right        = cfg_keybind(config, "key_console_right",        c.key_console_right);
        c.key_console_home         = cfg_keybind(config, "key_console_home",         c.key_console_home);
        c.key_console_end          = cfg_keybind(config, "key_console_end",          c.key_console_end);
        c.key_console_escape       = cfg_keybind(config, "key_console_escape",       c.key_console_escape);

        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line() {
        assert_eq!(parse_line("foo=bar"), None); // "bar" not quoted/typed
        assert_eq!(parse_line("foo=\"bar\""), Some(("foo".to_string(), ConfigValue::String("bar".to_string()))));
        assert_eq!(parse_line("val=123"), Some(("val".to_string(), ConfigValue::Int(123))));
        assert_eq!(parse_line("hex=0xFF"), Some(("hex".to_string(), ConfigValue::Int(255))));
        assert_eq!(parse_line("char='x'"), Some(("char".to_string(), ConfigValue::Char('x'))));
        assert_eq!(parse_line("// comment"), None);
    }

    #[test]
    fn test_parse_keybind() {
        assert_eq!(parse_keybind("a"), Some(KeyBind::Letter('a')));
        assert_eq!(parse_keybind("1"), Some(KeyBind::Number('1')));
        assert_eq!(parse_keybind("+"), Some(KeyBind::Operator('+')));
        assert_eq!(parse_keybind("ESC"), Some(KeyBind::Symbol("ESC".to_string())));
        assert_eq!(parse_keybind("Ctrl+C"), Some(KeyBind::Symbol("CTRL+C".to_string())));
    }
}