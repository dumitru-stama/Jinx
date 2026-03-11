use crate::*;

// Hex view color scheme
const COLOR_CURSOR_FG: u8 = 8;
const COLOR_CURSOR_BG: u8 = 228;
const COLOR_SELECTION_FG: u8 = 15;
const COLOR_SELECTION_BG: u8 = 209;
const COLOR_CHANGE_FG: u8 = 15;
const COLOR_CHANGE_BG: u8 = 196;
const COLOR_HEX_FG: u8 = 15;
const COLOR_HEX_BG: u8 = 8;
const COLOR_OFFSET_FG: u8 = 247;
const COLOR_SEPARATOR: u8 = 243;
const COLOR_ACTIVE_INDICATOR: u8 = 3;
const COLOR_EMPTY_BYTE: u8 = 243;

#[derive(PartialEq, Clone)]
pub enum SearchType {
    Forward,
    Backward,
}

#[derive(Clone)]
pub struct Search {
    typ:   SearchType,
    val:   Vec<u8>,
    found: Option<i64>,
}

//---------------------------------------------------------------------------

pub enum ChangeType {
    Bytes(Vec<u8>),
    Insert(Vec<u8>),
}

pub struct Change {
    pub ofs:   i64,
    pub data:  ChangeType,
    pub group: Option<u64>,
}

pub struct ChangeList {
    pub list: Vec<Change>,
    pub undo: Vec<Change>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Attr {
    Color(u8, u8),
    Empty,
}

#[derive(Clone, Debug)]
pub struct AttrTuple(pub Attr, pub char);

impl PartialEq<AttrTuple> for AttrTuple {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1 == other.1
    }
}

impl AttrTuple {
    pub fn repeat(&self, n: usize) -> Vec<AttrTuple> {
        let mut tmpvec = vec![];
        for _i in 0..n {
            tmpvec.push(self.clone());
        }
        tmpvec
    }
}

pub struct Clipboard {
    pub contents: Vec<u8>,
}

pub struct TimedMessage {
    s:       String,
    timeout: usize,
}

#[derive(Clone, Debug)]
pub struct Selection {
    pub addr:        i64,
    pub bytes_right: i64,
    pub bytes_left:  i64,
}

pub struct Tab {
    pub tag:           String,
    pub active_source: usize,
    pub nr_of_bytes:   usize,
    pub offset:        i64,
    pub cursor:        i64,
    pub selection:     Option<Selection>,
    pub changes:       ChangeList,
    pub search:        Option<Search>,
}

impl Tab {
    pub fn new(tag: String, active_source: usize, nr_of_bytes: usize) -> Self {
        Tab {
            tag,
            active_source,
            nr_of_bytes,
            offset: 0,
            cursor: 0,
            selection: None,
            changes: ChangeList { list: vec![], undo: vec![] },
            search: None,
        }
    }
}

pub enum HexMode {
    Hex,
    Ascii,
}

#[derive(PartialEq)]
pub enum EditMode {
    Normal,
    Edit,
    Insert,
}

pub enum AnimationMode {
    None,
    Hide,
    Show,
}

pub struct HexView {
    pub cfg:                    HexviewConfig,
    pub window:                 Window,
    pub mode:                   HexMode,
    pub animation_mode:         AnimationMode,
    pub console:                Option<Arc<Mutex<Console>>>,
    pub databank:               Arc<Mutex<DataBank>>,
    pub tabs:                   Vec<Tab>,
    pub active_tab:             usize,
    pub bytes_per_line:         usize,
    pub ascii_per_line:         usize,
    pub current_display_buffer: Vec<Vec<AttrTuple>>,
    pub clipboard:              Clipboard,
    pub timedmessage:           Option<TimedMessage>,
    pub g_wait_for_location:    bool,
    pub v_selection_mode:       bool,
    pub edit_mode:              EditMode,
    pub hex_nibble_buffer:      Option<u8>,
    pub next_group_id:          u64,
    pub edit_group_id:          Option<u64>,
}
impl HexView {
    pub fn new(cfg: HexviewConfig, tabs: Vec<Tab>, databank: Arc<Mutex<DataBank>>, console: Option<Arc<Mutex<Console>>>, width: usize, height: usize) -> Self {
        HexView {
            cfg,
            window: Window {
                x: 0,
                y: 0,
                w: width,
                h: height,
                default_style: STYLE_08,
                active: true,
                dirty: false,
            },
            mode: HexMode::Hex,
            animation_mode: AnimationMode::None,
            console,
            databank,
            tabs,
            active_tab: 0,
            bytes_per_line: 32,
            ascii_per_line: 128,
            current_display_buffer: vec![],
            clipboard: Clipboard { contents: vec![] },
            timedmessage: None,
            g_wait_for_location: false,
            v_selection_mode: false,
            edit_mode: EditMode::Normal,
            hex_nibble_buffer: None,
            next_group_id: 1,
            edit_group_id: None,
        }
    }

    fn line_width(&self) -> usize {
        match self.mode {
            HexMode::Hex => self.bytes_per_line,
            HexMode::Ascii => self.ascii_per_line,
        }
    }

    fn cursor_max(&self) -> i64 {
        ((self.window.h - 2) * self.line_width()) as i64
    }

    fn format_offset_according_to_file_size(&self, offset: i64, _data_size: u64) -> String {
        let sign = if offset < 0 { '-' } else { ' ' };
        let ofs = offset.abs();
        format!("{}{:08X}", sign, ofs)
    }

    pub fn compute_selection(&mut self) {
        // if we are in selection mode then process the selection size
        if self.v_selection_mode {
            let mut sel = self.tabs[self.active_tab].selection.clone().unwrap();
            let ofs = self.tabs[self.active_tab].offset;
            let cur = self.tabs[self.active_tab].cursor;
            if cur + ofs - sel.addr < 0 {
                sel.bytes_left = if (cur + ofs) < 0 { sel.addr } else { sel.addr - (cur + ofs) };
                sel.bytes_right = 0;
            } else {
                let nb = self.effective_size() as i64;
                sel.bytes_right = if (cur + ofs) > nb { nb - sel.addr - 1 } else { (cur + ofs) - sel.addr };
                sel.bytes_left = 0;
            }
            self.tabs[self.active_tab].selection = Some(sel);
        // if we are not in selection mode, invalidate any remains
        } else {
            self.tabs[self.active_tab].selection = None;
        }
    }

    pub fn new_group_id(&mut self) -> u64 {
        let id = self.next_group_id;
        self.next_group_id += 1;
        id
    }

    pub fn add_timed_message(&mut self, s: String) {
        self.timedmessage = Some(TimedMessage {
            s,
            timeout: 100,
        });
        self.window.dirty = true;
    }
}

mod navigation;
mod editing;
mod search;
mod interactive;
