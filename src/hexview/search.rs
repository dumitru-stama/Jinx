use super::*;

impl HexView {
    /// Search forward in the effective buffer starting from file-offset `start`.
    /// Returns the file-offset of the first match, or None.
    fn eff_search_forward(&self, eff_data: &[u8], base_offset: i64, start: i64, v: &[u8]) -> Option<i64> {
        if v.is_empty() || eff_data.len() < v.len() {
            return None;
        }
        let idx = (start - base_offset).max(0) as usize;
        if idx >= eff_data.len() {
            return None;
        }
        eff_data[idx..].windows(v.len())
            .position(|w| w == v)
            .map(|pos| (pos + idx) as i64 + base_offset)
    }

    /// Search backward in the effective buffer starting from file-offset `start`.
    /// Returns the file-offset of the last match at or before `start`, or None.
    fn eff_search_backward(&self, eff_data: &[u8], base_offset: i64, start: i64, v: &[u8]) -> Option<i64> {
        if v.is_empty() || eff_data.len() < v.len() {
            return None;
        }
        let idx = (start - base_offset).max(0) as usize;
        let end = idx.min(eff_data.len() - 1);
        if v.len() > end + 1 {
            return None;
        }
        eff_data[..=end].windows(v.len())
            .rposition(|w| w == v)
            .map(|pos| pos as i64 + base_offset)
    }

    pub fn search_forward(&mut self, start: i64, v: Vec<u8>) -> Option<i64> {
        let (eff_data, _, base_offset) = self.build_effective_data();
        let occurence_offset = self.eff_search_forward(&eff_data, base_offset, start, &v)?;
        self.goto(occurence_offset);
        self.tabs[self.active_tab].search = Some(Search {
            typ:   SearchType::Forward,
            found: Some(occurence_offset),
            val:   v.clone(),
        });
        self.tabs[self.active_tab].selection = Some(Selection {
            addr:        occurence_offset,
            bytes_right: (v.len() - 1) as i64,
            bytes_left:  0,
        });
        self.add_timed_message(" search forward ".to_string());
        Some(occurence_offset)
    }

    pub fn search_backward(&mut self, start: i64, v: Vec<u8>) -> Option<i64> {
        let (eff_data, _, base_offset) = self.build_effective_data();
        let occurence_offset = self.eff_search_backward(&eff_data, base_offset, start, &v)?;
        self.goto(occurence_offset);
        self.tabs[self.active_tab].search = Some(Search {
            typ:   SearchType::Backward,
            found: Some(occurence_offset),
            val:   v.clone(),
        });
        self.tabs[self.active_tab].selection = Some(Selection {
            addr:        occurence_offset,
            bytes_right: (v.len() - 1) as i64,
            bytes_left:  0,
        });
        self.add_timed_message(" search backward ".to_string());
        Some(occurence_offset)
    }

    pub fn search_next(&mut self, invert: bool) -> Option<i64> {
        let s = match self.tabs[self.active_tab].search.clone() {
            Some(s) => s,
            None => {
                self.add_timed_message(" no previous search ".to_string());
                return None;
            }
        };

        let tab = &self.tabs[self.active_tab];
        let cursor_offset = tab.cursor + tab.offset;

        // If we're sitting on the last result, nudge start by 1 to avoid re-finding it
        let start = s.found
            .filter(|&i| i == cursor_offset)
            .map(|i| {
                let is_forward = (s.typ == SearchType::Forward) == invert;
                if is_forward { i + 1 } else { i - 1 }
            })
            .unwrap_or(cursor_offset);

        // Determine effective search direction: invert flips the stored direction
        let search_forward = (s.typ == SearchType::Forward) == invert;

        let (eff_data, _, base_offset) = self.build_effective_data();
        let occurence_offset = if search_forward {
            self.eff_search_forward(&eff_data, base_offset, start, &s.val)
        } else {
            self.eff_search_backward(&eff_data, base_offset, start, &s.val)
        };

        match occurence_offset {
            None => {
                self.add_timed_message(" no more occurences ".to_string());
                None
            }
            Some(oofs) => {
                self.goto(oofs);
                self.tabs[self.active_tab].search = Some(Search {
                    typ:   s.typ.clone(),
                    val:   s.val.clone(),
                    found: Some(oofs),
                });
                self.tabs[self.active_tab].selection = Some(Selection {
                    addr:        oofs,
                    bytes_right: (s.val.len() - 1) as i64,
                    bytes_left:  0,
                });
                let direction = if s.typ == SearchType::Forward { "forward" } else { "backward" };
                self.add_timed_message(format!(" next search {} ", direction));
                Some(oofs)
            }
        }
    }
}
