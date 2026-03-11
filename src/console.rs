use crate::*;

// Console color scheme
const COLOR_CONSOLE_FG: u8 = 249;
const COLOR_CONSOLE_BG: u8 = 236;
const COLOR_CONSOLE_OUTPUT_FG: u8 = 243;
const COLOR_CONSOLE_ACTIVE_INDICATOR: u8 = 3;

//------------------------------------------------------------------------------
#[derive(PartialEq, Clone)]
enum TokenType {
    Number(i64),
    String,
    Ident,
    Operator,
    Invalid,
}

#[derive(Clone)]
struct Token {
    ttype: TokenType,
    s:     String,
}

#[derive(Clone)]
pub enum ConsoleMode {
    Normal,
    Search,
    ReverseSearch,
    FullScreen,
}

pub struct Cursor {
    pub offset:    usize,
    pub on:        bool,
    pub nr_ticks:  usize,
}

#[derive(PartialEq)]
pub enum HistoryType {
    Command,
    Output,
}

pub struct History {
    t: HistoryType,
    m: ConsoleMode,
    s: String,
}

// It has a current line char vector to store the current line being inputted
// The history is a list of commands with their output.
pub struct Console {
    pub cfg:                    ConsoleConfig,
    pub window:                 Window,
    pub mode:                   ConsoleMode,
    pub line:                   String,
    pub scroll_offset:          usize,
    pub cursor:                 Cursor,
    pub history:                Vec<History>,
    pub recall_history_index:   usize,
    pub recall_saved_line:      String,
    pub recall_saved_scroll:    usize,
    pub recall_saved_mode:      ConsoleMode,
    pub hexview:                Option<Arc<Mutex<HexView>>>,
    pub current_display_buffer: Vec<Vec<AttrTuple>>,
    pub quit_requested:         bool,
}

impl Console {
    pub fn new(cfg: ConsoleConfig, width: usize, height: usize) -> Self {
        Console {
            cfg,
            window: Window {
                x: 0,
                y: 0,
                w: width,
                h: height,
                default_style: STYLE_07,
                active: false,
                dirty: false,
            },
            mode: ConsoleMode::Normal,
            line: String::new(),
            scroll_offset: 0,
            cursor: Cursor {
                offset: 0,
                on: true,
                nr_ticks: 0,
            },
            history: Vec::new(),
            recall_history_index: 0,
            recall_saved_line: String::new(),
            recall_saved_scroll: 0,
            recall_saved_mode: ConsoleMode::Normal,
            hexview: None,
            current_display_buffer: vec![],
            quit_requested: false,
        }
    }

    fn visible_width(&self) -> usize {
        self.window.w.saturating_sub(1 + self.cfg.prompt.len())
    }

    fn adjust_viewport(&mut self) {
        let vw = self.visible_width();
        if self.cursor.offset < self.scroll_offset {
            self.scroll_offset = self.cursor.offset;
        } else if self.cursor.offset > self.scroll_offset + vw {
            self.scroll_offset = self.cursor.offset - vw;
        }
    }

    fn reset_cursor_blink(&mut self) {
        self.cursor.on = true;
        self.cursor.nr_ticks = self.cfg.cursor_ticks / 4;
    }

    fn clear_line(&mut self) {
        self.line.clear();
        self.cursor.offset = 0;
        self.scroll_offset = 0;
    }

    fn insert_char(&mut self, ch: char) {
        self.line.insert(self.cursor.offset, ch);
        self.cursor.offset += 1;
        self.adjust_viewport();
        self.reset_cursor_blink();
        self.window.dirty = true;
    }
}

impl Interactive for Console {
    fn process_key(&mut self, t: &mut Terminal, k: Key) {
        if self.window.active {
            match k {
                Key::Letter(ch) | Key::Number(ch) | Key::Operator(ch) => {
                    self.insert_char(ch);
                }
                Key::Symbol(sym) => {
                    if sym == "CR" || sym == "LF" {
                        self.recall_history_index = 0;
                        let prompt = match &self.mode {
                            ConsoleMode::Search => (self.cfg.prompt_search.clone(), self.cfg.prompt_search.len()),
                            ConsoleMode::ReverseSearch => (self.cfg.prompt_reverse_search.clone(), self.cfg.prompt_reverse_search.len()),
                            _ => ("".to_string(), 0),
                        };

                        if !self.line.is_empty() {
                            let output = match &self.mode {
                                ConsoleMode::Normal | ConsoleMode::FullScreen => self.process_normal_command(t, self.line.clone()),
                                ConsoleMode::Search => self.process_search_command(t, self.line.clone()),
                                ConsoleMode::ReverseSearch => self.process_reverse_search_command(t, self.line.clone()),
                            };

                            let mut cmd = prompt.0;
                            cmd.push_str(self.line.trim());
                            self.history.push(History {
                                t: HistoryType::Command, m: self.mode.clone(), s: cmd
                            });
                            for s in output {
                                self.history.push(History {
                                    t: HistoryType::Output,
                                    m: self.mode.clone(),
                                    s: s.clone(),
                                });
                            }
                            self.clear_line();
                            self.window.dirty = true;
                        }
                        match self.mode {
                            ConsoleMode::FullScreen => {}
                            _ => {
                                {
                                    let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
                                    h.window.active = true;
                                    h.window.dirty = true;
                                }
                                self.window.active = false;
                            }
                        }
                    } else if self.cfg.key_console_history_up.matches(&k) {
                        if self.recall_history_index == 0 {
                            self.recall_saved_line = self.line.clone();
                            self.recall_saved_scroll = self.scroll_offset;
                            self.recall_saved_mode = self.mode.clone();
                        }
                        let recalled = self.history.iter().rev()
                            .filter(|x| x.t == HistoryType::Command)
                            .nth(self.recall_history_index)
                            .map(|item| (item.s.clone().trim_start_matches(['/', '?']).to_string(), item.m.clone()));
                        if let Some((text, mode)) = recalled {
                            self.line = text;
                            self.cursor.offset = self.line.len();
                            self.scroll_offset = 0;
                            self.adjust_viewport();
                            self.mode = mode;
                            self.window.dirty = true;
                            self.recall_history_index += 1;
                        }
                    } else if self.cfg.key_console_history_down.matches(&k) {
                        if self.recall_history_index > 0 {
                            self.recall_history_index -= 1;
                            if self.recall_history_index == 0 {
                                self.line = self.recall_saved_line.clone();
                                self.scroll_offset = self.recall_saved_scroll;
                                self.mode = self.recall_saved_mode.clone();
                                self.cursor.offset = self.line.len();
                                self.adjust_viewport();
                            } else {
                                let recalled = self.history.iter().rev()
                                    .filter(|x| x.t == HistoryType::Command)
                                    .nth(self.recall_history_index - 1)
                                    .map(|item| (item.s.clone().trim_start_matches(['/', '?']).to_string(), item.m.clone()));
                                if let Some((text, mode)) = recalled {
                                    self.line = text;
                                    self.cursor.offset = self.line.len();
                                    self.scroll_offset = 0;
                                    self.adjust_viewport();
                                    self.mode = mode;
                                }
                            }
                            self.window.dirty = true;
                        }
                    } else if self.cfg.key_console_backspace.matches(&k) {
                        if self.cursor.offset > 0 {
                            self.cursor.offset -= 1;
                            self.line.remove(self.cursor.offset);
                            self.adjust_viewport();
                        }
                    } else if self.cfg.key_console_delete.matches(&k) {
                        if self.cursor.offset < self.line.len() {
                            self.line.remove(self.cursor.offset);
                        }
                    } else if self.cfg.key_console_left.matches(&k) {
                        if self.cursor.offset > 0 {
                            self.cursor.offset -= 1;
                            self.adjust_viewport();
                        }
                    } else if self.cfg.key_console_right.matches(&k) {
                        if self.cursor.offset < self.line.len() {
                            self.cursor.offset += 1;
                            self.adjust_viewport();
                        }
                    } else if self.cfg.key_console_home.matches(&k) {
                        self.cursor.offset = 0;
                        self.scroll_offset = 0;
                    } else if self.cfg.key_console_end.matches(&k) {
                        self.cursor.offset = self.line.len();
                        self.adjust_viewport();
                    } else if self.cfg.key_console_escape.matches(&k) {
                        self.recall_history_index = 0;
                        self.mode = ConsoleMode::Normal;
                        self.window.active = false;
                        self.window.dirty = true;
                        self.clear_line();
                        {
                            let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
                            h.animation_mode = AnimationMode::Show;
                            h.window.active = true;
                            h.window.dirty = true;
                        }
                    }
                    self.reset_cursor_blink();
                    self.window.dirty = true;
                }

                Key::Timeout => {}
            }
        }
    }

    fn resize(&mut self, _t: &mut Terminal) {
        self.current_display_buffer = vec![vec![AttrTuple(Attr::Empty, ' '); self.window.w]; self.window.h];
        self.window.dirty = true;
    }

    fn redraw(&mut self, t: &mut Terminal) {
        // we only draw the content if we have at least 1 line for the command line
        if self.window.h > 0 {
            if self.window.h.checked_sub(2).is_none() {
                return;
            }
            // resize quickly to invalidate the display buffer in case the height doesn't match the buffer len
            if self.current_display_buffer.len() != self.window.h {
                self.resize(t);
            }

            // we create a local scratchpad for the new values
            let mut local_display_buffer: Vec<Vec<AttrTuple>> = vec![];
            let _ = t.style(self.window.default_style);

            let active_bar = if self.window.active { self.cfg.active_block } else { ' ' };
            for h in self.history.iter() {
                match h.t {
                    HistoryType::Command => {
                        let adjusted_line = if h.s.len() > self.window.w - 2 {
                            // truncate the line
                            h.s[0..self.window.w - 2].to_string()
                        } else {
                            // fill it with spaces
                            // result_line[0..self.window.w].to_string()
                            let mut spaces: String = format!(">{}", h.s);
                            spaces.push_str(" ".repeat(self.window.w - 2 - h.s.len()).as_str());
                            spaces
                        };
                        // draw the line contents in the display buffer with attributes
                        let mut tmpvec: Vec<AttrTuple> = adjusted_line.chars().map(|c| AttrTuple(Attr::Color(COLOR_CONSOLE_FG, COLOR_CONSOLE_BG), c)).collect();
                        tmpvec.insert(0, AttrTuple(Attr::Color(COLOR_CONSOLE_ACTIVE_INDICATOR, COLOR_CONSOLE_BG), active_bar));
                        local_display_buffer.push(tmpvec);
                    }
                    HistoryType::Output => {
                        let adjusted_line = if h.s.len() > self.window.w - 1 {
                            // truncate the line
                            h.s[0..self.window.w - 1].to_string()
                        } else {
                            // fill it with spaces
                            let mut spaces = h.s.clone();
                            spaces.push_str(" ".repeat(self.window.w - 1 - h.s.len()).as_str());
                            spaces
                        };
                        // draw the line contents in the display buffer with attributes
                        let mut tmpvec: Vec<AttrTuple> = adjusted_line.chars().map(|c| AttrTuple(Attr::Color(COLOR_CONSOLE_OUTPUT_FG, COLOR_CONSOLE_BG), c)).collect();
                        tmpvec.insert(0, AttrTuple(Attr::Color(COLOR_CONSOLE_ACTIVE_INDICATOR, COLOR_CONSOLE_BG), active_bar));
                        local_display_buffer.push(tmpvec);
                    }
                }
            }

            // now let's fill the buffer with empty lines, skipping command line
            if local_display_buffer.len() < self.window.h - 1 {
                for _i in 0..self.window.h - 1 - local_display_buffer.len() {
                    let mut tmpvec = AttrTuple(Attr::Color(COLOR_CONSOLE_OUTPUT_FG, COLOR_CONSOLE_BG), ' ').repeat(self.window.w - 1);
                    tmpvec.insert(0, AttrTuple(Attr::Color(COLOR_CONSOLE_ACTIVE_INDICATOR, COLOR_CONSOLE_BG), active_bar));
                    local_display_buffer.insert(0, tmpvec);
                }
            }

            let mut line_number = self.hexview.as_mut().unwrap().lock().unwrap().window.h;

            // command line is not part of the buffer. If the terminal has 10 lines, this buffer will have 9 lines
            for v in &local_display_buffer[local_display_buffer.len() - (self.window.h - 1 - line_number)..] {
                if compare_and_print_attr_line(line_number, self.window.x, self.window.y, &self.current_display_buffer[line_number], v, t) {
                    // if the data was different then update the current buffer
                    self.current_display_buffer[line_number] = v.clone();
                }
                line_number += 1;
            }
            self.draw_command_line(t);
        }

        self.window.dirty = false;
        self.hexview.as_mut().unwrap().lock().unwrap().window.dirty = true;
    }

    fn tick(&mut self, t: &mut Terminal) {
        if self.window.active {
            self.cursor.nr_ticks += 1;
            // Time to switch cursor
            if self.cursor.nr_ticks > self.cfg.cursor_ticks {
                self.cursor.nr_ticks = 0;
                self.cursor.on = !self.cursor.on;
            }
            let _ = t.move_cursor(self.window.x + self.cursor.offset - self.scroll_offset + 1, self.window.h - 1 + self.window.y);
            if self.cursor.on {
                let _ = t.set_foreground_color(236);
                let _ = t.set_background_color(7);
                let _ = write!(io::stdout(), "{}", self.line.chars().nth(self.cursor.offset).unwrap_or(' '));
            } else {
                let _ = t.set_foreground_color(7);
                let _ = t.set_background_color(236);
                let _ = write!(io::stdout(), "{}", self.line.chars().nth(self.cursor.offset).unwrap_or(' '));
            }
        }
    }
}

impl Console {
    pub fn draw_command_line(&mut self, t: &mut Terminal) {
        let prompt = match self.mode {
            ConsoleMode::Search => (self.cfg.prompt_search.as_str(), self.cfg.prompt_search.len()),
            ConsoleMode::ReverseSearch => (self.cfg.prompt_reverse_search.as_str(), self.cfg.prompt_reverse_search.len()),
            _ => (self.cfg.prompt.as_str(), self.cfg.prompt.len()),
        };
        // Only draw the command line if we have enough space for at least 2 characters
        if self.window.w > 1 {
            let _ = t.style(STYLE_01);
            let local_y = self.window.h - 1;
            let _ = t.move_cursor(self.window.x, local_y + self.window.y);

            let prompt_string = if self.window.active { prompt.0.to_string() } else { " ".repeat(prompt.1) };
            let vw = self.visible_width();
            if self.line.len() > vw {
                let end_index = cmp::min(self.scroll_offset + vw, self.line.len());
                let substring = match (self.line.char_indices().nth(self.scroll_offset), self.line.char_indices().nth(end_index - 1)) {
                    (Some((start_idx, _)), Some((end_idx, _))) => &self.line[start_idx..=end_idx],
                    _ => "......................",
                };
                let _ = write!(io::stdout(), "{}{} ", prompt_string, substring);
                fill_with_space(&self.window, substring.len() + 1 + prompt.1);
            } else {
                let _ = write!(io::stdout(), "{}{} ", prompt_string, self.line);
                fill_with_space(&self.window, self.line.len() + 1 + prompt.1);
            }
        }
    }

    fn tokenize(&mut self, cmd: String) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut input = cmd.chars().peekable();

        while let Some(c) = input.peek() {
            match c {
                '0'..='9' | 'a'..='f' | 'A'..='F' => tokens.push(self.tokenize_number(&mut input)),
                '"' => tokens.push(self.tokenize_string(&mut input)),
                'g'..='z' | 'G'..='Z' | '_' | '.' | '/' => tokens.push(self.tokenize_identifier(&mut input)),
                '-' | '+' | '=' | '(' | ')' | '*' | '&' | '^' | '%' | '$' | '#' | '@' | '!' | '~' | ',' | '?' | ':' | ';' | '\\' | '|' | '<' | '>' | '[' | ']' | '{' | '}' => tokens.push(Token {
                    ttype: TokenType::Operator,
                    s:     input.next().unwrap().to_string(),
                }),
                ' ' => {
                    input.next();
                } // Skip spaces more efficiently
                _ => {
                    tokens.push(Token {
                        ttype: TokenType::Invalid,
                        s:     input.next().unwrap().to_string(),
                    });
                    break;
                }
            }
        }
        tokens
    }

    // By default all numbers are expressed in hexadecimal
    fn tokenize_number<I: Iterator<Item = char>>(&self, input: &mut std::iter::Peekable<I>) -> Token {
        let mut s = String::new();
        let mut base = 16; // Default base is hex

        // Check for '0' at the start for special cases
        if input.peek() == Some(&'0') {
            s.push(input.next().unwrap()); // Consume '0'

            // Check for 'x', 'X', 'z', 'Z', 'b', or 'B' indicating hex or binary
            match input.peek() {
                Some('x') | Some('X') => {
                    s.push(input.next().unwrap()); // Consume 'd' or 'D'
                    base = 16; // Set base to hex; a bit useless since it's already 16 by default
                }
                Some('z') | Some('Z') => {
                    s.push(input.next().unwrap()); // Consume 'z' or 'Z'
                    base = 10; // Set base to dec
                }
                Some('b') | Some('B') => {
                    s.push(input.next().unwrap()); // Consume 'b' or 'B'
                    base = 2; // Set base to binary
                }
                _ => {} // Leave as decimal for now, might adjust below
            }
        }

        // it could be an ident starting with hex digits a..f
        let mut is_it_an_ident = false;

        // Consume digits or hex characters based on the detected base
        while let Some(&next_char) = input.peek() {
            match base {
                2 => {
                    if next_char == '0' || next_char == '1' {
                        s.push(input.next().unwrap());
                    } else {
                        break;
                    }
                }
                10 | 16 => match next_char {
                    '0'..='9' | 'a'..='f' | 'A'..='F' => {
                        s.push(input.next().unwrap());
                    }
                    'g'..='z' | 'G'..='Z' | '_' | '.' | '/' => {
                        s.push(input.next().unwrap());
                        is_it_an_ident = true;
                    }
                    _ => {
                        break;
                    }
                },
                _ => unreachable!(),
            }
        }

        if is_it_an_ident {
            Token {
                ttype: TokenType::Ident,
                s,
            }
        } else {
            // Parse the number according to the base
            let n = i64::from_str_radix(s.trim_start_matches("0z").trim_start_matches("0Z").trim_start_matches("0x").trim_start_matches("0X").trim_start_matches("0b").trim_start_matches("0B"), base).unwrap_or(0);

            // Return the token
            Token {
                ttype: TokenType::Number(n),
                s,
            }
        }
    }

    fn tokenize_string<I: Iterator<Item = char>>(&self, input: &mut std::iter::Peekable<I>) -> Token {
        let mut s = String::new();

        // Assume the current character is the opening quote and consume it
        s.push(input.next().unwrap()); // Consume the '"'

        // Capture everything until the next quote
        while let Some(&next_char) = input.peek() {
            // Check for escape character
            if next_char == '\\' {
                s.push(input.next().unwrap()); // Consume the '\'
                if let Some(_escaped_char) = input.peek() {
                    s.push(input.next().unwrap()); // Consume and add the escaped character
                }
                continue;
            }

            let c = input.next().unwrap();
            s.push(c);

            if c == '"' {
                break;
            }
        }

        // Return the token
        Token {
            ttype: TokenType::String,
            s,
        }
    }

    fn tokenize_identifier<I: Iterator<Item = char>>(&self, input: &mut std::iter::Peekable<I>) -> Token {
        let mut s = String::new();

        // Consume the first character, which has already been checked to be valid for an identifier start
        s.push(input.next().unwrap());

        // Continue consuming characters as long as they are valid for an identifier
        while let Some(&next_char) = input.peek() {
            match next_char {
                'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '.' | '/' => {
                    s.push(input.next().unwrap()); // Consume and add the character to the identifier
                }
                // Break the loop if the next character is not valid for an identifier
                _ => break,
            }
        }

        // Return the token
        Token {
            ttype: TokenType::Ident,
            s,
        }
    }

    #[allow(dead_code)]
    fn debug_tokens(&self, tv: &[Token]) -> String {
        let mut result = String::new();
        for tt in tv.iter() {
            match tt.ttype {
                TokenType::Number(n) => {
                    result.push_str(&format!("Number[{}: ", n));
                }
                TokenType::Ident => {
                    result.push_str("Ident[");
                }
                TokenType::Operator => {
                    result.push_str("Operator[");
                }
                TokenType::String => {
                    result.push_str("String[");
                }
                TokenType::Invalid => {
                    result.push_str("Invalid[");
                }
            }
            result.push_str(&tt.s);
            result.push_str("] ");
        }
        result
    }

    fn convert_search_tokens_to_hex(&self, tv: Vec<Token>) -> (Vec<u8>, Vec<String>) {
        let mut token_list = VecDeque::from(tv);
        let mut bytes_vector = vec![];
        while let Some(ftk) = token_list.pop_front() {
            match ftk.ttype {
                TokenType::Number(n) => {
                    if (n as u64) & !0xFF_u64 != 0 {
                        return (vec![], vec![format!("{} won't fit into a byte", ftk.s)]);
                    }
                    bytes_vector.push(n as u8);
                }
                TokenType::String => {
                    for c in ftk.s.trim_matches('"').as_bytes() {
                        bytes_vector.push(*c);
                    }
                }
                TokenType::Ident => {
                    for c in ftk.s.as_bytes() {
                        bytes_vector.push(*c);
                    }
                }
                TokenType::Operator => {
                    for c in ftk.s.as_bytes() {
                        bytes_vector.push(*c);
                    }
                }
                _ => {
                    return (vec![], vec![format!("Invalid byte: {}", ftk.s)]);
                }
            }
        }
        (bytes_vector, vec![])
    }

    fn process_search_command(&mut self, _t: &mut Terminal, cmd: String) -> Vec<String> {
        let tokens = self.tokenize(cmd);
        if !tokens.is_empty() {
            let (bytes_vector, error_string) = self.convert_search_tokens_to_hex(tokens.clone());
            if !error_string.is_empty() {
                return error_string;
            }
            {
                let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
                let ofs = h.tabs[h.active_tab].offset;
                let cur = h.tabs[h.active_tab].cursor;
                if let Some(i) = h.search_forward(ofs + cur, bytes_vector) {
                    return vec![format!("Found first occurence at offset: 0x{:X}", i)];
                }
                return vec!["Not found".to_string()];
            }
        }
        vec!["Unknown search command".to_string()]
    }

    fn process_reverse_search_command(&mut self, _t: &mut Terminal, cmd: String) -> Vec<String> {
        let tokens = self.tokenize(cmd);
        if !tokens.is_empty() {
            let (bytes_vector, error_string) = self.convert_search_tokens_to_hex(tokens.clone());
            if !error_string.is_empty() {
                return error_string;
            }
            {
                let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
                let ofs = h.tabs[h.active_tab].offset;
                let cur = h.tabs[h.active_tab].cursor;
                if let Some(i) = h.search_backward(ofs + cur, bytes_vector) {
                    return vec![format!("Found first occurence at offset: 0x{:X}", i)];
                }
                return vec!["Not found".to_string()];
            }
        }
        vec!["Unknown reverse search command".to_string()]
    }

    fn cmd_edit(&mut self, token_list: VecDeque<Token>) -> Vec<String> {
        if token_list.is_empty() {
            return vec!["Usage: e <bytes> (e.g. e FF AA \"str\")".to_string()];
        }
        let remaining: Vec<Token> = token_list.into_iter().collect();
        let (bytes_vector, error_string) = self.convert_search_tokens_to_hex(remaining);
        if !error_string.is_empty() {
            return error_string;
        }
        {
            let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
            let ofs = h.tabs[h.active_tab].offset;
            let cur = h.tabs[h.active_tab].cursor;
            h.add_change(ofs + cur, ChangeType::Bytes(bytes_vector));
        }
        vec!["Bytes edited".to_string()]
    }

    fn cmd_insert(&mut self, token_list: VecDeque<Token>) -> Vec<String> {
        if token_list.is_empty() {
            return vec!["Usage: i <bytes> (e.g. i FF AA \"str\")".to_string()];
        }
        let remaining: Vec<Token> = token_list.into_iter().collect();
        let (bytes_vector, error_string) = self.convert_search_tokens_to_hex(remaining);
        if !error_string.is_empty() {
            return error_string;
        }
        {
            let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
            let ofs = h.tabs[h.active_tab].offset;
            let cur = h.tabs[h.active_tab].cursor;
            h.add_change(ofs + cur, ChangeType::Insert(bytes_vector));
        }
        vec!["Bytes inserted".to_string()]
    }

    fn cmd_insert_at_offset(&mut self, mut token_list: VecDeque<Token>) -> Vec<String> {
        if let Some(ofst) = token_list.pop_front() {
            match ofst.ttype {
                TokenType::Number(new_ofs) => {
                    let remaining: Vec<Token> = token_list.into_iter().collect();
                    let (bytes_vector, error_string) = self.convert_search_tokens_to_hex(remaining);
                    if !error_string.is_empty() {
                        return error_string;
                    }
                    self.hexview.as_mut().unwrap().lock().unwrap().add_change(new_ofs, ChangeType::Insert(bytes_vector));
                    return vec!["Bytes inserted".to_string()];
                }
                _ => {
                    return vec![format!("Invalid offset: {}", ofst.s)];
                }
            }
        }
        vec!["Usage: io <offset> <bytes> (e.g. io 0x1000 FF AA)".to_string()]
    }

    fn cmd_edit_at_offset(&mut self, mut token_list: VecDeque<Token>) -> Vec<String> {
        if let Some(ofst) = token_list.pop_front() {
            match ofst.ttype {
                TokenType::Number(new_ofs) => {
                    let remaining: Vec<Token> = token_list.into_iter().collect();
                    let (bytes_vector, error_string) = self.convert_search_tokens_to_hex(remaining);
                    if !error_string.is_empty() {
                        return error_string;
                    }
                    self.hexview.as_mut().unwrap().lock().unwrap().add_change(new_ofs, ChangeType::Bytes(bytes_vector));
                    return vec!["Bytes edited".to_string()];
                }
                _ => {
                    return vec![format!("Invalid offset: {}", ofst.s)];
                }
            }
        }
        vec!["Usage: eo <offset> <bytes> (e.g. eo 0x1000 FF AA)".to_string()]
    }

    fn cmd_write(&mut self, mut token_list: VecDeque<Token>) -> Vec<String> {
        let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
        let new_filename = if h.tabs[h.active_tab].tag.starts_with("stdin") {
            if let Some(fln) = token_list.pop_front() {
                fln.s
            } else {
                return vec!["Cannot save stdin data if no output file is given!".to_string()];
            }
        } else if let Some(fln) = token_list.pop_front() {
            fln.s
        } else {
            h.tabs[h.active_tab].tag.clone()
        };
        let mut all_bytes = h.databank.lock().unwrap().source[h.tabs[h.active_tab].active_source].clone();
        h.apply_changes_extend(&mut all_bytes);

        let mut file = match File::create(new_filename.clone()) {
            Ok(file) => file,
            Err(e) => {
                return vec![format!("Failed to create file {}: {}", new_filename, e)];
            }
        };

        if let Err(e) = file.write_all(&all_bytes) {
            return vec![format!("Failed to write to file {}: {}", new_filename, e)];
        }

        vec![format!("{} bytes written to {}", all_bytes.len(), new_filename)]
    }

    fn cmd_write_quit(&mut self, mut token_list: VecDeque<Token>) -> Vec<String> {
        let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
        let new_filename = if h.tabs[h.active_tab].tag.starts_with("stdin") {
            if let Some(fln) = token_list.pop_front() {
                fln.s
            } else {
                return vec!["Cannot save stdin data if no output file is given!".to_string()];
            }
        } else if let Some(fln) = token_list.pop_front() {
            fln.s
        } else {
            h.tabs[h.active_tab].tag.clone()
        };
        let mut all_bytes = h.databank.lock().unwrap().source[h.tabs[h.active_tab].active_source].clone();
        h.apply_changes_extend(&mut all_bytes);

        let mut file = match File::create(new_filename.clone()) {
            Ok(file) => file,
            Err(e) => {
                return vec![format!("Failed to create file {}: {}", new_filename, e)];
            }
        };

        if let Err(e) = file.write_all(&all_bytes) {
            return vec![format!("Failed to write to file {}: {}", new_filename, e)];
        }

        let active_tab = h.active_tab;
        let tab = h.tabs.remove(active_tab);
        if h.tabs.is_empty() {
            self.quit_requested = true;
            return vec!["quit".to_string()];
        }
        if h.active_tab >= h.tabs.len() {
            h.active_tab = h.tabs.len() - 1;
        }
        vec![format!("Closed file {}", tab.tag)]
    }

    fn cmd_quit(&mut self, mut token_list: VecDeque<Token>) -> Vec<String> {
        // If it's forced quit just quit immediately, don't check for unsaved changes
        if let Some(fln) = token_list.pop_front() {
            if fln.s == "!" {
                self.quit_requested = true;
                return vec!["quit".to_string()];
            }
        };
        let mut hv = self.hexview.as_mut().unwrap().lock().unwrap();
        let current_tag = hv.tabs[hv.active_tab].tag.clone();
        hv.tabs.retain(|x| !x.changes.list.is_empty());
        if hv.tabs.is_empty() {
            self.quit_requested = true;
            return vec!["quit".to_string()];
        }
        // Try to stay on the same tab; fall back to last tab if it was removed
        hv.active_tab = hv.tabs.iter().position(|t| t.tag == current_tag)
            .unwrap_or_else(|| hv.tabs.len() - 1);
        vec!["Closed unchanged files".to_string()]
    }

    fn cmd_get_selection(&mut self) -> Vec<String> {
        let mut hv = self.hexview.as_mut().unwrap().lock().unwrap();
        let mut s = String::new();
        if let Some(v) = hv.get_selection() {
            s.push_str(&format!("{} bytes: ", v.len()));
            for b in v {
                s.push_str(&format!("{:02X} ", b));
            }
        }
        vec![s]
    }

    fn cmd_get_clipboard(&mut self) -> Vec<String> {
        let mut hv = self.hexview.as_mut().unwrap().lock().unwrap();
        let mut s = String::new();
        if let Some(v) = hv.get_clipboard() {
            s.push_str(&format!("{} bytes: ", v.len()));
            for b in v {
                s.push_str(&format!("{:02X} ", b));
            }
        }
        vec![s]
    }

    fn cmd_help(&self) -> Vec<String> {
        vec![
            "number            : Go to the number hex offset (AA000)".to_string(),
            "get_selection, gs : Get selected hex bytes".to_string(),
            "get_clipboard, gc : Get the clipboard hex contents".to_string(),
            "e                 : Edit at cursor (e FF FF \"str with spaces here\" string_without_spaces 55 AA)".to_string(),
            "eo                : Edit at offset (eo 0x8888 CC 90 \"test\" CC)".to_string(),
            "i                 : Insert at cursor (i FF AA \"str\") - shifts data forward".to_string(),
            "io                : Insert at offset (io 0x1000 FF AA) - shifts data forward".to_string(),
            "w [filename]      : Overwrite or write to filename".to_string(),
            "wq [filename]     : Overwrite or write to filename and then do what q does".to_string(),
            "q                 : Close all unchanged files and Quit if no changed files".to_string(),
            "q!                : Forced Quit".to_string(),
            "pp                : Paste system clipboard at cursor".to_string(),
            "s/find/replace/   : Replace first occurrence from cursor".to_string(),
            "s/find/replace/g  : Replace all occurrences from cursor".to_string(),
        ]
    }

    fn cmd_ping(&self) -> Vec<String> {
        vec!["pong".to_string(), "badabong".to_string()]
    }

    fn cmd_paste_system(&mut self) -> Vec<String> {
        let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
        match h.read_system_clipboard() {
            Some(bytes) => {
                let len = bytes.len();
                let ofs = h.tabs[h.active_tab].offset;
                let cur = h.tabs[h.active_tab].cursor;
                h.add_change(ofs + cur, ChangeType::Bytes(bytes));
                vec![format!("Pasted {} bytes from system clipboard", len)]
            }
            None => vec!["System clipboard is empty or not available".to_string()],
        }
    }

    fn cmd_replace(&mut self, raw: &str) -> Vec<String> {
        // Parse /find/replace/[g]
        let parts: Vec<&str> = raw.splitn(4, '/').collect();
        if parts.len() < 3 {
            return vec!["Usage: s/find/replace/[g]".to_string()];
        }
        let find_str = parts[1];
        let replace_str = parts[2];
        let flags = if parts.len() > 3 { parts[3] } else { "" };
        let replace_all = flags.contains('g');

        let find_tokens = self.tokenize(find_str.to_string());
        let replace_tokens = self.tokenize(replace_str.to_string());

        let (find_bytes, err) = self.convert_search_tokens_to_hex(find_tokens);
        if !err.is_empty() { return err; }
        if find_bytes.is_empty() {
            return vec!["Empty search pattern".to_string()];
        }

        let (replace_bytes, err) = self.convert_search_tokens_to_hex(replace_tokens);
        if !err.is_empty() { return err; }

        if find_bytes.len() != replace_bytes.len() {
            return vec!["Find and replace must be the same length (overwrite mode only)".to_string()];
        }

        let mut h = self.hexview.as_mut().unwrap().lock().unwrap();
        let ofs = h.tabs[h.active_tab].offset;
        let cur = h.tabs[h.active_tab].cursor;
        let start = ofs + cur;

        // Search in the effective buffer (includes pending edits + inserts)
        let (eff_data, _, base_offset) = h.build_effective_data();
        let find_len = find_bytes.len();

        if replace_all {
            let mut matches = vec![];
            let mut search_idx = (start - base_offset).max(0) as usize;
            while search_idx + find_len <= eff_data.len() {
                if eff_data[search_idx..search_idx + find_len] == find_bytes[..] {
                    matches.push(search_idx as i64 + base_offset);
                    search_idx += find_len; // skip past match
                } else {
                    search_idx += 1;
                }
            }
            let count = matches.len();
            let gid = h.new_group_id();
            for offset in matches {
                h.add_grouped_change(offset, ChangeType::Bytes(replace_bytes.clone()), gid);
            }
            vec![format!("Replaced {} occurrence{}", count, if count != 1 { "s" } else { "" })]
        } else {
            let search_idx = (start - base_offset).max(0) as usize;
            let found = if search_idx + find_len <= eff_data.len() {
                eff_data[search_idx..].windows(find_len)
                    .position(|w| w == &find_bytes[..])
                    .map(|pos| (pos + search_idx) as i64 + base_offset)
            } else {
                None
            };
            match found {
                Some(found_at) => {
                    h.add_change(found_at, ChangeType::Bytes(replace_bytes.clone()));
                    h.goto(found_at);
                    vec!["Replaced 1 occurrence".to_string()]
                }
                None => {
                    vec!["Pattern not found".to_string()]
                }
            }
        }
    }

    fn process_normal_command(&mut self, _t: &mut Terminal, cmd: String) -> Vec<String> {
        // Check for s/ replace command before tokenizing (tokenizer would mangle the / chars)
        let raw_trimmed = cmd.trim_start_matches(':').trim_start();
        if raw_trimmed.starts_with("s/") {
            return self.cmd_replace(&raw_trimmed[1..]);
        }

        let tokens = self.tokenize(cmd);
        if tokens.is_empty() {
            return vec!["Empty command".to_string()];
        }

        let mut token_list = VecDeque::from(tokens);

        // Skip leading colons
        while token_list.front().is_some_and(|t| t.ttype == TokenType::Operator && t.s == ":") {
            token_list.pop_front();
        }

        let Some(first) = token_list.pop_front() else {
            return vec!["Empty command".to_string()];
        };

        let cmd_name = first.s.as_str().trim_start_matches(':');

        match cmd_name {
            "e"                      => self.cmd_edit(token_list),
            "eo"                     => self.cmd_edit_at_offset(token_list),
            "i"                      => self.cmd_insert(token_list),
            "io"                     => self.cmd_insert_at_offset(token_list),
            "w"                      => self.cmd_write(token_list),
            "wq"                     => self.cmd_write_quit(token_list),
            "q" | "Q"                => self.cmd_quit(token_list),
            "gs" | "get_selection"   => self.cmd_get_selection(),
            "gc" | "get_clipboard"   => self.cmd_get_clipboard(),
            "pp"                     => self.cmd_paste_system(),
            "help" | "h"             => self.cmd_help(),
            "ping"                   => self.cmd_ping(),
            _ => {
                // Bare number -> goto offset
                if let TokenType::Number(n) = first.ttype {
                    if token_list.is_empty() {
                        self.hexview.as_mut().unwrap().lock().unwrap().goto(n);
                        return vec!["Ok".to_string()];
                    }
                }
                if first.s.starts_with('/') || first.s.starts_with('?') {
                    return vec!["Cannot search in normal console mode".to_string()];
                }
                vec![format!("Unknown command: {}", first.s)]
            }
        }
    }
}
