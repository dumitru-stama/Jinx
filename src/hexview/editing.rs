use super::*;

impl HexView {
    pub fn start_selection(&mut self) {
        let addr = self.tabs[self.active_tab].offset + self.tabs[self.active_tab].cursor;
        // don't start selecting if the cursor is outside the file
        if addr >= 0 && addr < self.effective_size() as i64 {
            self.v_selection_mode = true;
            self.tabs[self.active_tab].selection = Some(Selection {
                addr,
                bytes_left: 0,
                bytes_right: 0,
            });
            self.add_timed_message(" Selection start ".to_string());
            self.window.dirty = true;
        }
    }

    pub fn end_selection(&mut self) {
        self.v_selection_mode = false;
        self.add_timed_message(" Selection end ".to_string());
        self.window.dirty = true;
    }

    pub fn get_selection(&mut self) -> Option<Vec<u8>> {
        if let Some(sel) = &self.tabs[self.active_tab].selection {
            let (eff_data, _, base_offset) = self.build_effective_data();
            let start = (sel.addr - sel.bytes_left - base_offset) as usize;
            let end = (sel.addr + sel.bytes_right - base_offset) as usize;
            if end < eff_data.len() {
                self.add_timed_message(" get_selection ".to_string());
                return Some(eff_data[start..=end].to_vec());
            }
            return None;
        }
        None
    }

    pub fn get_clipboard(&mut self) -> Option<Vec<u8>> {
        if !self.clipboard.contents.is_empty() {
            self.add_timed_message(" get_clipboard ".to_string());
            return Some(self.clipboard.contents.clone());
        }
        None
    }

    pub fn add_change(&mut self, ofs: i64, c: ChangeType) {
        self.tabs[self.active_tab].changes.list.push(Change {
            ofs,
            data: c,
            group: None,
        });
        self.tabs[self.active_tab].changes.undo.clear();
        self.add_timed_message(" edit data ".to_string());
        self.window.dirty = true;
    }

    pub fn add_grouped_change(&mut self, ofs: i64, c: ChangeType, group: u64) {
        self.tabs[self.active_tab].changes.list.push(Change {
            ofs,
            data: c,
            group: Some(group),
        });
        self.tabs[self.active_tab].changes.undo.clear();
        self.window.dirty = true;
    }

    pub fn undo_change(&mut self) {
        let changes = &mut self.tabs[self.active_tab].changes;
        if let Some(last) = changes.list.last() {
            let group = last.group;
            if let Some(gid) = group {
                while changes.list.last().map(|c| c.group) == Some(Some(gid)) {
                    if let Some(c) = changes.list.pop() {
                        changes.undo.push(c);
                    }
                }
            } else if let Some(c) = changes.list.pop() {
                    changes.undo.push(c);
                }
            self.add_timed_message(" undo ".to_string());
            self.window.dirty = true;
        }
    }

    pub fn redo_change(&mut self) {
        let changes = &mut self.tabs[self.active_tab].changes;
        if let Some(last) = changes.undo.last() {
            let group = last.group;
            if let Some(gid) = group {
                while changes.undo.last().map(|c| c.group) == Some(Some(gid)) {
                    if let Some(c) = changes.undo.pop() {
                        changes.list.push(c);
                    }
                }
            } else if let Some(c) = changes.undo.pop() {
                    changes.list.push(c);
                }
            self.add_timed_message(" redo ".to_string());
            self.window.dirty = true;
        }
    }

    pub fn set_system_clipboard(&mut self) {
        let mut output = String::new();
        // add to system clipboard either hex bytes or chars depending on the mode we are in
        if let Some(v) = self.get_clipboard() {
            match self.mode {
                HexMode::Hex => {
                    for b in v {
                        output.push_str(&format!("{:02X} ", b));
                    }
                }
                HexMode::Ascii => {
                    for b in v {
                        output.push(get_cp437(b));
                    }
                }
            }
        }
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            let _ = clipboard.set_text(output);
        }
    }

    pub fn edit_byte_at_cursor(&mut self, byte: u8) {
        let ofs = self.tabs[self.active_tab].offset;
        let cur = self.tabs[self.active_tab].cursor;
        if let Some(gid) = self.edit_group_id {
            self.add_grouped_change(ofs + cur, ChangeType::Bytes(vec![byte]), gid);
        } else {
            self.add_change(ofs + cur, ChangeType::Bytes(vec![byte]));
        }
    }

    pub fn paste_clipboard(&mut self) {
        if self.clipboard.contents.is_empty() {
            self.add_timed_message(" clipboard empty ".to_string());
            return;
        }
        let ofs = self.tabs[self.active_tab].offset;
        let cur = self.tabs[self.active_tab].cursor;
        self.add_change(ofs + cur, ChangeType::Bytes(self.clipboard.contents.clone()));
        self.add_timed_message(format!(" pasted {} bytes ", self.clipboard.contents.len()));
    }

    pub fn read_system_clipboard(&mut self) -> Option<Vec<u8>> {
        let mut clipboard = arboard::Clipboard::new().ok()?;
        let text = clipboard.get_text().ok()?;
        if text.is_empty() {
            None
        } else {
            Some(text.into_bytes())
        }
    }

    pub fn apply_changes_extend(&mut self, buffer: &mut Vec<u8>) {
        let mut min_offset: i64 = 0;

        // Determine the minimum offset to check if we need to prepend zeros to the buffer
        // Only consider Bytes changes for pre-sizing; Inserts grow the buffer via splice
        for change in &self.tabs[self.active_tab].changes.list {
            if let ChangeType::Bytes(_) = &change.data {
                if change.ofs < min_offset {
                    min_offset = change.ofs;
                }
            }
        }

        // If there are changes that occur before the start, adjust buffer and offsets accordingly
        if min_offset < 0 {
            let pad_size = (-min_offset) as usize;
            let mut padding = vec![0; pad_size];
            padding.extend_from_slice(&buffer[..]);
            *buffer = padding;
        }

        // Now, find the maximum offset to potentially extend the buffer size (Bytes only)
        let mut max_size = buffer.len();
        for change in &self.tabs[self.active_tab].changes.list {
            if let ChangeType::Bytes(data) = &change.data {
                let potential_end = (change.ofs - min_offset) as usize + data.len();
                if potential_end > max_size {
                    max_size = potential_end;
                }
            }
        }

        // Ensure the buffer is at least as large as the max_size
        if max_size > buffer.len() {
            buffer.resize(max_size, 0);
        }

        // Apply each change — compute adjusted offset in i64 before casting to usize
        for change in &self.tabs[self.active_tab].changes.list {
            match &change.data {
                ChangeType::Bytes(data) => {
                    let start = (change.ofs - min_offset) as usize;
                    for (i, &byte) in data.iter().enumerate() {
                        if start + i < buffer.len() {
                            buffer[start + i] = byte;
                        }
                    }
                }
                ChangeType::Insert(data) => {
                    let pos = ((change.ofs - min_offset) as usize).min(buffer.len());
                    buffer.splice(pos..pos, data.iter().cloned());
                }
            }
        }
    }

    /// Returns (data, changed_flags, base_offset).
    /// `base_offset` is the file-offset that buffer index 0 corresponds to.
    /// To map a file-offset to a buffer index: `(offset - base_offset) as usize`.
    pub fn build_effective_data(&self) -> (Vec<u8>, Vec<bool>, i64) {
        let db = self.databank.lock().unwrap();
        let mut buffer = db.source[self.tabs[self.active_tab].active_source].clone();
        let mut changed = vec![false; buffer.len()];

        // Determine minimum offset (may be negative) for Bytes changes
        let mut min_offset: i64 = 0;
        for change in &self.tabs[self.active_tab].changes.list {
            if let ChangeType::Bytes(_) = &change.data {
                if change.ofs < min_offset {
                    min_offset = change.ofs;
                }
            }
        }

        // Prepend zeros if there are negative-offset changes
        if min_offset < 0 {
            let pad_size = (-min_offset) as usize;
            let mut padding = vec![0u8; pad_size];
            let mut pad_changed = vec![false; pad_size];
            padding.extend_from_slice(&buffer);
            pad_changed.extend_from_slice(&changed);
            buffer = padding;
            changed = pad_changed;
        }

        for change in &self.tabs[self.active_tab].changes.list {
            match &change.data {
                ChangeType::Bytes(data) => {
                    let start = (change.ofs - min_offset) as usize;
                    for (i, &byte) in data.iter().enumerate() {
                        while start + i >= buffer.len() {
                            buffer.push(0);
                            changed.push(false);
                        }
                        buffer[start + i] = byte;
                        changed[start + i] = true;
                    }
                }
                ChangeType::Insert(data) => {
                    let pos = ((change.ofs - min_offset) as usize).min(buffer.len());
                    buffer.splice(pos..pos, data.iter().cloned());
                    changed.splice(pos..pos, vec![true; data.len()]);
                }
            }
        }
        (buffer, changed, min_offset)
    }

    pub fn effective_size(&self) -> usize {
        let mut min_offset: i64 = 0;
        let mut max_end: i64 = self.tabs[self.active_tab].nr_of_bytes as i64;
        let mut insert_total: usize = 0;
        for change in &self.tabs[self.active_tab].changes.list {
            match &change.data {
                ChangeType::Insert(data) => { insert_total += data.len(); }
                ChangeType::Bytes(data) => {
                    if change.ofs < min_offset {
                        min_offset = change.ofs;
                    }
                    let end = change.ofs + data.len() as i64;
                    if end > max_end { max_end = end; }
                }
            }
        }
        (max_end - min_offset) as usize + insert_total
    }

    pub fn insert_byte_at_cursor(&mut self, byte: u8) {
        let ofs = self.tabs[self.active_tab].offset;
        let cur = self.tabs[self.active_tab].cursor;
        if let Some(gid) = self.edit_group_id {
            self.add_grouped_change(ofs + cur, ChangeType::Insert(vec![byte]), gid);
        } else {
            self.add_change(ofs + cur, ChangeType::Insert(vec![byte]));
        }
    }
}
