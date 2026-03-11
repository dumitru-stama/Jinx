use super::*;

impl HexView {
    pub fn goto(&mut self, addr: i64) {
        let offset = self.tabs[self.active_tab].offset;
        let cursor_max = self.cursor_max();

        if addr >= offset && addr - offset < cursor_max {
            self.tabs[self.active_tab].cursor = addr - offset;
        } else {
            let ofs = (addr - (cursor_max / 2)) & !0x0F_i64;
            self.tabs[self.active_tab].offset = ofs;
            self.tabs[self.active_tab].cursor = addr - ofs;
        }
        self.compute_selection();
        self.add_timed_message(format!("goto 0x{:X}", addr));
        self.window.dirty = true;
    }

    pub fn goto_start(&mut self) {
        self.tabs[self.active_tab].offset = 0;
        self.tabs[self.active_tab].cursor = 0;
        self.compute_selection();
        self.add_timed_message(" goto beginning ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_end(&mut self) {
        let cursor_max = self.cursor_max();
        let b = self.effective_size() as i64;
        if b - self.tabs[self.active_tab].offset <= cursor_max {
            self.tabs[self.active_tab].cursor = b - self.tabs[self.active_tab].offset - 1;
        } else {
            let ofs = (b - cursor_max / 2) & !0x00FF_i64;
            self.tabs[self.active_tab].offset = ofs;
            self.tabs[self.active_tab].cursor = b - ofs - 1;
        }
        self.compute_selection();
        self.add_timed_message(" goto end ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_line_start(&mut self) {
        let bpl = self.line_width() as i64;
        let mut c = self.tabs[self.active_tab].cursor;
        c -= c % bpl;
        self.tabs[self.active_tab].cursor = c;
        self.compute_selection();
        self.add_timed_message(" goto line start ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_line_end(&mut self) {
        let bpl = self.line_width() as i64;
        let c = self.tabs[self.active_tab].cursor;
        let home = c - c % bpl;
        self.tabs[self.active_tab].cursor = home + bpl - 1;
        self.compute_selection();
        self.add_timed_message(" goto line end ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_right(&mut self) {
        let cursor_max = self.cursor_max();
        let bpl = self.line_width() as i64;
        let mut c = self.tabs[self.active_tab].cursor;
        let mut offset = self.tabs[self.active_tab].offset;
        c += 1;
        if c >= cursor_max {
            c = cursor_max - bpl;
            offset += bpl;
        }
        self.tabs[self.active_tab].cursor = c;
        self.tabs[self.active_tab].offset = offset;
        self.compute_selection();
        self.add_timed_message(" Right ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_left(&mut self) {
        let bpl = self.line_width() as i64;
        let mut c = self.tabs[self.active_tab].cursor;
        let mut offset = self.tabs[self.active_tab].offset;
        c -= 1;
        if c < 0 {
            c = bpl - 1;
            offset -= bpl;
        }
        self.tabs[self.active_tab].cursor = c;
        self.tabs[self.active_tab].offset = offset;
        self.compute_selection();
        self.add_timed_message(" Left ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_up(&mut self) {
        let bpl = self.line_width() as i64;
        let mut c = self.tabs[self.active_tab].cursor;
        let mut offset = self.tabs[self.active_tab].offset;
        c -= bpl;
        if c < 0 {
            c += bpl;
            offset -= bpl;
        }
        self.tabs[self.active_tab].cursor = c;
        self.tabs[self.active_tab].offset = offset;
        self.compute_selection();
        self.add_timed_message(" Up ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_down(&mut self) {
        let cursor_max = self.cursor_max();
        let bpl = self.line_width() as i64;
        let mut c = self.tabs[self.active_tab].cursor;
        let mut offset = self.tabs[self.active_tab].offset;
        c += bpl;
        if c >= cursor_max {
            c -= bpl;
            offset += bpl;
        }
        self.tabs[self.active_tab].cursor = c;
        self.tabs[self.active_tab].offset = offset;
        self.compute_selection();
        self.add_timed_message(" Down ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_top(&mut self) {
        self.tabs[self.active_tab].cursor = 0;
        self.compute_selection();
        self.add_timed_message(" goto top ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_center(&mut self) {
        let cursor_max = self.cursor_max();
        let bpl = self.line_width() as i64;
        self.tabs[self.active_tab].cursor = ((cursor_max / bpl) / 2) * bpl;
        self.compute_selection();
        self.add_timed_message(" goto center ".to_string());
        self.window.dirty = true;
    }

    pub fn goto_bottom(&mut self) {
        let cursor_max = self.cursor_max();
        let bpl = self.line_width() as i64;
        self.tabs[self.active_tab].cursor = cursor_max - bpl;
        self.compute_selection();
        self.add_timed_message(" goto bottom ".to_string());
        self.window.dirty = true;
    }

    pub fn move_screen_up(&mut self) {
        let bpl = self.line_width();
        let cursor = self.tabs[self.active_tab].cursor;
        if cursor - bpl as i64 >= 0 {
            self.tabs[self.active_tab].offset += bpl as i64;
            self.tabs[self.active_tab].cursor -= bpl as i64;
            self.window.dirty = true;
            self.add_timed_message(" move up ".to_string());
            self.window.dirty = true;
        }
    }

    pub fn move_screen_down(&mut self) {
        let cursor_max = self.cursor_max();
        let bpl = self.line_width();
        let cursor = self.tabs[self.active_tab].cursor;
        if (cursor + bpl as i64) < cursor_max {
            self.tabs[self.active_tab].offset -= bpl as i64;
            self.tabs[self.active_tab].cursor += bpl as i64;
            self.window.dirty = true;
            self.add_timed_message(" move down ".to_string());
            self.window.dirty = true;
        }
    }
}
