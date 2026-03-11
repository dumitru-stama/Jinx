use super::*;

fn hex_char_to_nibble(ch: char) -> Option<u8> {
    match ch {
        '0'..='9' => Some(ch as u8 - b'0'),
        'a'..='f' => Some(ch as u8 - b'a' + 10),
        'A'..='F' => Some(ch as u8 - b'A' + 10),
        _ => None,
    }
}

impl HexView {
    fn header_bar(&self) -> Vec<AttrTuple> {
        let mut header_bar = vec![];
        let fg = self.cfg.header_bar_fg;
        let bg = self.cfg.header_bar_bg;
        header_bar.push(AttrTuple(Attr::Color(fg, bg), self.cfg.header_bar_separator));
        for (i, t) in self.tabs.iter().enumerate() {
            header_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            if i == self.active_tab {
                header_bar.append(&mut t.tag.chars().map(|c| AttrTuple(Attr::Color(self.cfg.header_bar_active_fg, self.cfg.header_bar_active_bg), c)).collect());
            } else {
                header_bar.append(&mut t.tag.chars().map(|c| AttrTuple(Attr::Color(fg, bg), c)).collect());
            }
            header_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            header_bar.push(AttrTuple(Attr::Color(fg, bg), self.cfg.header_bar_separator));
        }
        if self.window.w > header_bar.len() {
            header_bar.append(&mut AttrTuple(Attr::Color(fg, bg), ' ').repeat(self.window.w - header_bar.len()));
        } else {
            header_bar = header_bar[0..self.window.w].to_vec();
        }
        header_bar
    }

    fn status_bar(&mut self) -> Vec<AttrTuple> {
        let mut status_bar = vec![];
        let fg = self.cfg.status_bar_fg;
        let bg = self.cfg.status_bar_bg;

        let current_addr = self.tabs[self.active_tab].offset + self.tabs[self.active_tab].cursor;
        status_bar.push(AttrTuple(Attr::Color(self.cfg.status_bar_ofs_fg, bg), ' '));
        status_bar.append(
            &mut self
                .format_offset_according_to_file_size(current_addr, self.tabs[self.active_tab].nr_of_bytes as u64)
                .chars()
                .map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_ofs_fg, bg), c))
                .collect(),
        );
        status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
        status_bar.push(AttrTuple(Attr::Color(fg, bg), 'Φ'));
        status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
        let mode_str = match self.mode {
            HexMode::Hex => {
                match self.edit_mode {
                    EditMode::Edit => "Hex EDIT",
                    EditMode::Insert => "Hex INSERT",
                    EditMode::Normal => "Hex mode",
                }
            }
            HexMode::Ascii => {
                match self.edit_mode {
                    EditMode::Edit => "Ascii EDIT",
                    EditMode::Insert => "Ascii INSERT",
                    EditMode::Normal => "Ascii mode",
                }
            }
        };
        status_bar.append(&mut mode_str.chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_mode_fg, bg), c)).collect());

        if let Some(n) = self.hex_nibble_buffer {
            let nibble_str = format!(" {:X}_", n);
            status_bar.append(&mut nibble_str.chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_timed_msg_fg, bg), c)).collect());
        }

        if let Some(s) = &self.tabs[self.active_tab].search {
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            status_bar.push(AttrTuple(Attr::Color(fg, bg), 'ʊ'));
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            match &s.typ {
                SearchType::Forward => {
                    status_bar.append(&mut "Search forward".chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_mode_fg, bg), c)).collect());
                }
                SearchType::Backward => {
                    status_bar.append(&mut "Search backward".chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_mode_fg, bg), c)).collect());
                }
            };
        };

        if let Some(sel) = &self.tabs[self.active_tab].selection {
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            status_bar.push(AttrTuple(Attr::Color(fg, bg), 'ɤ'));
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            let start_end = format!("{:X}:{:X}", sel.addr - sel.bytes_left, sel.addr + sel.bytes_right);
            status_bar.append(&mut start_end.chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_mode_fg, bg), c)).collect());
        }

        if !self.tabs[self.active_tab].changes.list.is_empty() {
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            status_bar.push(AttrTuple(Attr::Color(fg, bg), 'ʘ'));
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            let start_end = if self.tabs[self.active_tab].changes.list.len() == 1 {
                format!("{} change", self.tabs[self.active_tab].changes.list.len())
            } else {
                format!("{} changes", self.tabs[self.active_tab].changes.list.len())
            };
            status_bar.append(&mut start_end.chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_undo_fg, bg), c)).collect());
        }

        if !self.tabs[self.active_tab].changes.undo.is_empty() {
            if self.tabs[self.active_tab].changes.list.is_empty() {
                status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
                status_bar.push(AttrTuple(Attr::Color(fg, bg), 'ʘ'));
            } else {
                status_bar.push(AttrTuple(Attr::Color(fg, bg), ','));
            }
            status_bar.push(AttrTuple(Attr::Color(fg, bg), ' '));
            let undo = if self.tabs[self.active_tab].changes.undo.len() == 1 {
                format!("{} change to redo", self.tabs[self.active_tab].changes.undo.len())
            } else {
                format!("{} changes to redo", self.tabs[self.active_tab].changes.undo.len())
            };
            status_bar.append(&mut undo.chars().map(|c| AttrTuple(Attr::Color(fg, bg), c)).collect());
        }

        let mut msg = vec![];
        let mut width = self.window.w;
        if let Some(m) = &self.timedmessage {
            if m.timeout == 0 {
                self.timedmessage = None;
            } else {
                msg = m.s.chars().map(|c| AttrTuple(Attr::Color(self.cfg.status_bar_timed_msg_fg, bg), c)).collect();
                width -= msg.len();
            }
        }

        if width > status_bar.len() {
            status_bar.append(&mut AttrTuple(Attr::Color(fg, bg), ' ').repeat(width - status_bar.len()));
            // Add the timed message at the end if any
            if self.timedmessage.is_some() {
                status_bar.append(&mut msg);
            }
        } else {
            status_bar = status_bar[0..width].to_vec();
        }
        status_bar
    }
}

//--------------------------------------------------------------------------------------------
// Interactive trait implementation
//--------------------------------------------------------------------------------------------
impl Interactive for HexView {
    fn process_key(&mut self, _t: &mut Terminal, k: Key) {
        if self.window.active && self.window.h > 2 {
            let cursor_max = self.cursor_max();
            let cursor_max_hex = ((self.window.h - 2) * self.bytes_per_line) as i64;

            if self.g_wait_for_location {
                if matches!(k, Key::Timeout) {
                    // ignore
                } else if self.cfg.key_g_start.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_start();
                } else if self.cfg.key_g_top.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_top();
                } else if self.cfg.key_g_center.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_center();
                } else if self.cfg.key_g_bottom.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_bottom();
                } else if self.cfg.key_g_end.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_end();
                } else if self.cfg.key_g_line_start.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_line_start();
                } else if self.cfg.key_g_line_end.matches(&k) {
                    self.g_wait_for_location = false;
                    self.goto_line_end();
                } else {
                    self.g_wait_for_location = false;
                }
            } else if self.edit_mode == EditMode::Edit {
                match k {
                    _ if self.cfg.key_escape.matches(&k) => {
                        self.edit_mode = EditMode::Normal;
                        self.hex_nibble_buffer = None;
                        self.edit_group_id = None;
                        self.add_timed_message(" Normal ".to_string());
                    }
                    Key::Letter(ch) | Key::Number(ch) => {
                        match self.mode {
                            HexMode::Hex => {
                                if let Some(nibble) = hex_char_to_nibble(ch) {
                                    if let Some(high) = self.hex_nibble_buffer.take() {
                                        let byte = (high << 4) | nibble;
                                        self.edit_byte_at_cursor(byte);
                                        self.goto_right();
                                    } else {
                                        self.hex_nibble_buffer = Some(nibble);
                                        self.window.dirty = true;
                                    }
                                }
                            }
                            HexMode::Ascii => {
                                self.edit_byte_at_cursor(ch as u8);
                                self.goto_right();
                            }
                        }
                    }
                    Key::Operator(ch) => {
                        if let HexMode::Ascii = self.mode {
                            self.edit_byte_at_cursor(ch as u8);
                            self.goto_right();
                        }
                    }
                    _ => {}
                }
            } else if self.edit_mode == EditMode::Insert {
                match k {
                    _ if self.cfg.key_escape.matches(&k) => {
                        self.edit_mode = EditMode::Normal;
                        self.hex_nibble_buffer = None;
                        self.edit_group_id = None;
                        self.add_timed_message(" Normal ".to_string());
                    }
                    Key::Letter(ch) | Key::Number(ch) => {
                        match self.mode {
                            HexMode::Hex => {
                                if let Some(nibble) = hex_char_to_nibble(ch) {
                                    if let Some(high) = self.hex_nibble_buffer.take() {
                                        let byte = (high << 4) | nibble;
                                        self.insert_byte_at_cursor(byte);
                                        self.goto_right();
                                    } else {
                                        self.hex_nibble_buffer = Some(nibble);
                                        self.window.dirty = true;
                                    }
                                }
                            }
                            HexMode::Ascii => {
                                self.insert_byte_at_cursor(ch as u8);
                                self.goto_right();
                            }
                        }
                    }
                    Key::Operator(ch) => {
                        if let HexMode::Ascii = self.mode {
                            self.insert_byte_at_cursor(ch as u8);
                            self.goto_right();
                        }
                    }
                    _ => {}
                }
            } else if matches!(k, Key::Timeout) {
                // ignore
            } else if self.cfg.key_goto_end.matches(&k) {
                self.goto_end();
            } else if self.cfg.key_goto_mode.matches(&k) {
                self.g_wait_for_location = true;
                self.window.dirty = true;
            } else if self.cfg.key_move_left.matches(&k) || self.cfg.key_arrow_left.matches(&k) {
                self.goto_left();
            } else if self.cfg.key_move_right.matches(&k) || self.cfg.key_arrow_right.matches(&k) {
                self.goto_right();
            } else if self.cfg.key_move_down.matches(&k) || self.cfg.key_arrow_down.matches(&k) {
                self.goto_down();
            } else if self.cfg.key_move_up.matches(&k) || self.cfg.key_arrow_up.matches(&k) {
                self.goto_up();
            } else if self.cfg.key_goto_top.matches(&k) {
                self.goto_top();
            } else if self.cfg.key_goto_center.matches(&k) {
                self.goto_center();
            } else if self.cfg.key_goto_bottom.matches(&k) {
                self.goto_bottom();
            } else if self.cfg.key_undo.matches(&k) {
                self.undo_change();
            } else if self.cfg.key_redo.matches(&k) || self.cfg.key_redo_ctrl.matches(&k) {
                self.redo_change();
            } else if self.cfg.key_search_next.matches(&k) {
                self.search_next(true);
            } else if self.cfg.key_search_prev.matches(&k) {
                self.search_next(false);
            } else if self.cfg.key_fullscreen_console.matches(&k) {
                self.animation_mode = AnimationMode::Hide;
                self.window.active = false;
                self.window.dirty = true;
                {
                    let mut c = self.console.as_mut().unwrap().lock().unwrap();
                    c.mode = ConsoleMode::FullScreen;
                    c.window.active = true;
                    c.window.dirty = true;
                }
            } else if self.cfg.key_visual_select.matches(&k) {
                if self.v_selection_mode {
                    self.end_selection();
                } else {
                    self.start_selection();
                }
            } else if self.cfg.key_yank.matches(&k) {
                if self.tabs[self.active_tab].selection.is_some() {
                    if let Some(v) = self.get_selection() {
                        self.clipboard.contents = v.clone();
                        self.set_system_clipboard();
                        self.add_timed_message(" Yank ".to_string());
                    }
                }
            } else if self.cfg.key_paste.matches(&k) {
                self.paste_clipboard();
            } else if self.cfg.key_edit_mode.matches(&k) {
                let gid = self.new_group_id();
                self.edit_group_id = Some(gid);
                self.edit_mode = EditMode::Edit;
                self.hex_nibble_buffer = None;
                self.add_timed_message(" Edit ".to_string());
            } else if self.cfg.key_insert_mode.matches(&k) {
                let gid = self.new_group_id();
                self.edit_group_id = Some(gid);
                self.edit_mode = EditMode::Insert;
                self.hex_nibble_buffer = None;
                self.add_timed_message(" Insert ".to_string());
            } else if self.cfg.key_select_all.matches(&k) {
                self.goto_start();
                self.start_selection();
                self.goto_end();
                self.end_selection();
            } else if self.cfg.key_console.matches(&k) {
                self.edit_mode = EditMode::Normal;
                self.hex_nibble_buffer = None;
                self.window.active = false;
                self.window.dirty = true;
                {
                    let mut c = self.console.as_mut().unwrap().lock().unwrap();
                    c.mode = ConsoleMode::Normal;
                    c.window.active = true;
                    c.window.dirty = true;
                }
            } else if self.cfg.key_search_forward.matches(&k) {
                self.edit_mode = EditMode::Normal;
                self.hex_nibble_buffer = None;
                self.window.active = false;
                self.window.dirty = true;
                {
                    let mut c = self.console.as_mut().unwrap().lock().unwrap();
                    c.mode = ConsoleMode::Search;
                    c.window.active = true;
                    c.window.dirty = true;
                }
            } else if self.cfg.key_search_backward.matches(&k) {
                self.edit_mode = EditMode::Normal;
                self.hex_nibble_buffer = None;
                self.window.active = false;
                self.window.dirty = true;
                {
                    let mut c = self.console.as_mut().unwrap().lock().unwrap();
                    c.mode = ConsoleMode::ReverseSearch;
                    c.window.active = true;
                    c.window.dirty = true;
                }
            } else if self.cfg.key_width_increase.matches(&k) {
                match self.mode {
                    HexMode::Hex => self.bytes_per_line += 1,
                    HexMode::Ascii => self.ascii_per_line += 1,
                }
                self.window.dirty = true;
            } else if self.cfg.key_width_decrease.matches(&k) || self.cfg.key_width_decrease_alt.matches(&k) {
                let cursor = self.tabs[self.active_tab].cursor;
                let offset = self.tabs[self.active_tab].offset;
                let addr = offset + cursor;
                let lw = self.line_width();
                if lw > 1 {
                    match self.mode {
                        HexMode::Hex => self.bytes_per_line -= 1,
                        HexMode::Ascii => self.ascii_per_line -= 1,
                    }
                    if cursor > cursor_max {
                        let ofs = (addr - (cursor_max / 2)) & !0x0F_i64;
                        self.tabs[self.active_tab].offset = ofs;
                        self.tabs[self.active_tab].cursor = addr - ofs;
                    }
                }
                self.window.dirty = true;
            } else if self.cfg.key_scroll_right.matches(&k) {
                self.tabs[self.active_tab].offset -= 1;
                let cursor = self.tabs[self.active_tab].cursor;
                if cursor < cursor_max - 1 {
                    self.tabs[self.active_tab].cursor = cursor + 1;
                }
                self.window.dirty = true;
            } else if self.cfg.key_scroll_left.matches(&k) {
                self.tabs[self.active_tab].offset += 1;
                let cursor = self.tabs[self.active_tab].cursor;
                if cursor > 0 {
                    self.tabs[self.active_tab].cursor = cursor - 1;
                }
                self.window.dirty = true;
            } else if self.cfg.key_escape.matches(&k) {
                self.edit_mode = EditMode::Normal;
                self.hex_nibble_buffer = None;
                self.v_selection_mode = false;
                self.tabs[self.active_tab].selection = None;
                self.window.dirty = true;
            } else if self.cfg.key_toggle_mode.matches(&k) {
                self.edit_mode = EditMode::Normal;
                self.hex_nibble_buffer = None;
                match self.mode {
                    HexMode::Hex => self.mode = HexMode::Ascii,
                    HexMode::Ascii => {
                        self.mode = HexMode::Hex;
                        let cursor = self.tabs[self.active_tab].cursor;
                        let offset = self.tabs[self.active_tab].offset;
                        let addr = offset + cursor;
                        if cursor > cursor_max_hex {
                            let ofs = (addr - (cursor_max_hex / 2)) & !0x0F_i64;
                            self.tabs[self.active_tab].offset = ofs;
                            self.tabs[self.active_tab].cursor = addr - ofs;
                        }
                    }
                }
                self.v_selection_mode = false;
                self.tabs[self.active_tab].selection = None;
                self.window.dirty = true;
            } else if self.cfg.key_tab_prev.matches(&k) {
                if self.active_tab > 0 {
                    self.active_tab -= 1;
                    self.window.dirty = true;
                }
            } else if self.cfg.key_tab_next.matches(&k) {
                if self.active_tab + 1 < self.tabs.len() {
                    self.active_tab += 1;
                    self.window.dirty = true;
                }
            } else if self.cfg.key_screen_up.matches(&k) {
                self.move_screen_up();
            } else if self.cfg.key_screen_down.matches(&k) {
                self.move_screen_down();
            } else if self.cfg.key_page_up.matches(&k) {
                self.tabs[self.active_tab].offset -= self.cursor_max();
                self.window.dirty = true;
                self.compute_selection();
            } else if self.cfg.key_page_down.matches(&k) {
                self.tabs[self.active_tab].offset += self.cursor_max();
                self.window.dirty = true;
                self.compute_selection();
            } else if self.cfg.key_home.matches(&k) {
                self.goto_line_start();
            } else if self.cfg.key_end.matches(&k) {
                self.goto_line_end();
            }
        }
    }

    fn resize(&mut self, _t: &mut Terminal) {
        self.current_display_buffer = vec![vec![AttrTuple(Attr::Empty, ' '); self.window.w]; self.window.h];
        self.window.dirty = true;
    }

    fn redraw(&mut self, t: &mut Terminal) {
        if self.window.h < 2 {
            self.window.dirty = false;
            return;
        }

        let _ = t.style(self.window.default_style);
        let mut current_offset = self.tabs[self.active_tab].offset;
        if self.current_display_buffer.len() != self.window.h {
            self.resize(t);
        }
        let mut new_display_buffer = vec![];
        let active_indicator = if self.window.active { self.cfg.active_block } else { ' ' };

        // Header bar
        new_display_buffer.push(self.header_bar());

        if self.window.h > 2 {
            let (eff_data, eff_changed, eff_base) = self.build_effective_data();
            let eff_len = eff_data.len();
            let bpl = self.line_width();
            for visual_line in 1..self.window.h - 1 {
                let mut tmpvec: Vec<AttrTuple> = vec![];
                let _ = t.move_cursor(self.window.x, visual_line + self.window.y);
                tmpvec.push(AttrTuple(Attr::Color(COLOR_ACTIVE_INDICATOR, COLOR_HEX_BG), active_indicator));

                let s = self.format_offset_according_to_file_size(current_offset, self.effective_size() as u64);
                for c in s.chars() {
                    tmpvec.push(AttrTuple(Attr::Color(COLOR_OFFSET_FG, COLOR_HEX_BG), c));
                }
                tmpvec.push(AttrTuple(Attr::Color(COLOR_SEPARATOR, COLOR_HEX_BG), '┊'));

                let line_start_offset = current_offset;
                let mut cursor_at_offset = None;
                let mut charline = String::new();

                for i in 0..bpl {
                    let is_cursor = self.tabs[self.active_tab].cursor == current_offset - self.tabs[self.active_tab].offset;
                    let mut byte_bg_color = if is_cursor { cursor_at_offset = Some(i); COLOR_CURSOR_BG } else { COLOR_HEX_BG };
                    let mut byte_fg_color = if is_cursor { COLOR_CURSOR_FG } else { COLOR_HEX_FG };

                    if let Some(sel) = &self.tabs[self.active_tab].selection {
                        if (sel.addr - sel.bytes_left..=sel.addr + sel.bytes_right).contains(&current_offset) {
                            byte_bg_color = COLOR_SELECTION_BG;
                            byte_fg_color = COLOR_SELECTION_FG;
                        }
                    }

                    // Map file-offset to effective buffer index
                    let eff_idx = current_offset - eff_base;
                    let in_bounds = eff_idx >= 0 && (eff_idx as usize) < eff_len;

                    match self.mode {
                        HexMode::Hex => {
                            // Group separator every 8 bytes
                            if i % 8 == 0 && i > 0 {
                                tmpvec.push(AttrTuple(Attr::Color(COLOR_HEX_FG, COLOR_HEX_BG), ' '));
                            }

                            if in_bounds {
                                let idx = eff_idx as usize;
                                let b = eff_data[idx];
                                let v = get_cp437(b);
                                let is_changed = eff_changed[idx];
                                tmpvec.push(AttrTuple(Attr::Color(COLOR_HEX_FG, COLOR_HEX_BG), ' '));
                                let hex = format!("{:02X}", b);
                                if is_changed {
                                    let mut fg = COLOR_CHANGE_FG;
                                    let mut bg = COLOR_CHANGE_BG;
                                    if cursor_at_offset == Some(i) { fg = byte_fg_color; bg = byte_bg_color; }
                                    for c in hex.chars() { tmpvec.push(AttrTuple(Attr::Color(fg, bg), c)); }
                                } else {
                                    for c in hex.chars() { tmpvec.push(AttrTuple(Attr::Color(byte_fg_color, byte_bg_color), c)); }
                                }
                                charline.push(v);
                            } else {
                                tmpvec.push(AttrTuple(Attr::Color(COLOR_HEX_FG, COLOR_HEX_BG), ' '));
                                tmpvec.push(AttrTuple(Attr::Color(COLOR_EMPTY_BYTE, byte_bg_color), '-'));
                                tmpvec.push(AttrTuple(Attr::Color(COLOR_EMPTY_BYTE, byte_bg_color), '-'));
                                charline.push(' ');
                            }
                        }
                        HexMode::Ascii => {
                            if in_bounds {
                                let idx = eff_idx as usize;
                                let b = eff_data[idx];
                                let v = get_cp437(b);
                                let is_changed = eff_changed[idx];
                                if is_changed {
                                    let mut fg = COLOR_CHANGE_FG;
                                    let mut bg = COLOR_CHANGE_BG;
                                    if cursor_at_offset == Some(i) { fg = byte_fg_color; bg = byte_bg_color; }
                                    tmpvec.push(AttrTuple(Attr::Color(fg, bg), v));
                                } else {
                                    tmpvec.push(AttrTuple(Attr::Color(byte_fg_color, byte_bg_color), v));
                                }
                            } else {
                                tmpvec.push(AttrTuple(Attr::Color(byte_fg_color, byte_bg_color), ' '));
                            }
                        }
                    }
                    current_offset += 1;
                }

                // In hex mode, append the ASCII sidebar
                if let HexMode::Hex = self.mode {
                    tmpvec.push(AttrTuple(Attr::Color(COLOR_HEX_FG, COLOR_HEX_BG), ' '));
                    tmpvec.push(AttrTuple(Attr::Color(COLOR_SEPARATOR, COLOR_HEX_BG), '┊'));
                    for (i, c) in charline.chars().enumerate() {
                        let mut byte_bg_color = if cursor_at_offset == Some(i) { COLOR_CURSOR_BG } else { COLOR_HEX_BG };
                        let mut byte_fg_color = if cursor_at_offset == Some(i) { COLOR_CURSOR_FG } else { COLOR_HEX_FG };
                        if let Some(sel) = &self.tabs[self.active_tab].selection {
                            if (sel.addr - sel.bytes_left..=sel.addr + sel.bytes_right).contains(&(line_start_offset + i as i64)) {
                                byte_bg_color = COLOR_SELECTION_BG;
                                byte_fg_color = COLOR_SELECTION_FG;
                            }
                        }
                        tmpvec.push(AttrTuple(Attr::Color(byte_fg_color, byte_bg_color), c));
                    }
                }
                tmpvec.push(AttrTuple(Attr::Color(COLOR_SEPARATOR, COLOR_HEX_BG), '┊'));

                // Pad or crop line to window width
                new_display_buffer.push(if tmpvec.len() >= self.window.w {
                    tmpvec[0..self.window.w].to_vec()
                } else {
                    tmpvec.append(&mut AttrTuple(Attr::Color(COLOR_HEX_FG, COLOR_HEX_BG), ' ').repeat(self.window.w - tmpvec.len()));
                    tmpvec
                });
            }
        }

        // Footer status bar
        new_display_buffer.push(self.status_bar());

        // Diff and update display buffer
        for (i, new_line) in new_display_buffer.iter().enumerate().take(self.window.h) {
            if compare_and_print_attr_line(i, self.window.x, self.window.y, &self.current_display_buffer[i], new_line, t) {
                self.current_display_buffer[i] = new_line.clone();
            }
        }

        self.window.dirty = false;
    }

    fn tick(&mut self, t: &mut Terminal) {
        // process timed messages
        if let Some(m) = self.timedmessage.as_mut() {
            if m.timeout > 0 {
                self.timedmessage = Some(TimedMessage {
                    s: m.s.clone(), timeout: m.timeout - 1
                });
            } else {
                self.timedmessage = None;
                self.window.dirty = true;
            }
        }

        match self.animation_mode {
            AnimationMode::Hide => {
                if self.window.h > 2 {
                    self.window.h -= 1;
                    self.window.dirty = true;
                    {
                        let mut c = self.console.as_mut().unwrap().lock().unwrap();
                        c.resize(t);
                    }
                } else {
                    self.animation_mode = AnimationMode::None;
                }
            }
            AnimationMode::Show => {
                // separate scope
                let mut c = self.console.as_mut().unwrap().lock().unwrap();
                if self.window.h < t.height - c.cfg.console_lines {
                    self.window.h += 1;
                    self.window.dirty = true;
                    c.resize(t);
                } else {
                    self.animation_mode = AnimationMode::None;
                }
            }
            _ => {}
        }
    }
}
