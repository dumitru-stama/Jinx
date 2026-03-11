#![allow(dead_code)]

use super::*;
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal as ct,
};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub static RESET_STYLE: &[u8] = "\x1b[0m".as_bytes();
pub static STYLE_01: &str = "\x1b[38;5;7m\x1b[48;5;236m"; // NORMAL_WHITE on NORMAL_BLACK
pub static STYLE_02: &str = "\x1b[38;5;8m\x1b[48;5;0m"; // BRIGHT_BLACK on NORMAL_BLACK
pub static STYLE_03: &str = "\x1b[38;5;0m\x1b[48;5;3m"; // NORMAL_BLACK on NORMAL_YELLOW
pub static STYLE_04: &str = "\x1b[38;5;0m\x1b[48;5;11m"; // NORMAL_BLACK on BRIGHT_YELLOW
pub static STYLE_05: &str = "\x1b[38;5;234m\x1b[48;5;0m"; // DARK_GREY on BLACK
pub static STYLE_06: &str = "\x1b[38;5;240m\x1b[48;5;0m"; // MEDIUM_GREY on BLACK
pub static STYLE_07: &str = "\x1b[38;5;243m\x1b[48;5;236m"; // LIGHT_GREY on BLACK
pub static STYLE_08: &str = "\x1b[38;5;15m\x1b[48;5;8m"; // LIGHT_GREY on BLACK

pub const NORMAL_BLACK: u8 = 0;
pub const NORMAL_RED: u8 = 1;
pub const NORMAL_GREEN: u8 = 2;
pub const NORMAL_YELLOW: u8 = 3;
pub const NORMAL_BLUE: u8 = 4;
pub const NORMAL_MAGENTA: u8 = 5;
pub const NORMAL_CYAN: u8 = 6;
pub const NORMAL_WHITE: u8 = 7;
pub const BRIGHT_BLACK: u8 = 8;
pub const BRIGHT_RED: u8 = 9;
pub const BRIGHT_GREEN: u8 = 10;
pub const BRIGHT_YELLOW: u8 = 11;
pub const BRIGHT_BLUE: u8 = 12;
pub const BRIGHT_MAGENTA: u8 = 13;
pub const BRIGHT_CYAN: u8 = 14;
pub const BRIGHT_WHITE: u8 = 15;

#[derive(Clone, Debug)]
pub enum Key {
    Letter(char),
    Number(char),
    Operator(char),
    Symbol(&'static str),
    Timeout,
}

pub struct Terminal {
    pub width:       usize,
    pub height:      usize,
    pub resize_flag: Arc<AtomicBool>,
}

impl Terminal {
    pub fn new() -> Self {
        Terminal {
            width:       0,
            height:      0,
            resize_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn setup_terminal(&mut self) -> Result<()> {
        ct::enable_raw_mode().map_err(|e| -> HexError {
            HexError { s: HexErrorType::ErrString(format!("enable_raw_mode: {}", e)) }
        })?;
        Self::enable_vt_processing();
        Ok(())
    }

    /// Enable ANSI/VT escape sequence processing on Windows stdout.
    /// Without this, cmd.exe prints raw escape codes as literal text.
    /// No-op on non-Windows platforms.
    #[cfg(windows)]
    fn enable_vt_processing() {
        use std::os::windows::io::AsRawHandle;
        const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
        extern "system" {
            fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
            fn SetConsoleMode(handle: *mut std::ffi::c_void, mode: u32) -> i32;
        }
        unsafe {
            let handle = io::stdout().as_raw_handle() as *mut std::ffi::c_void;
            let mut mode: u32 = 0;
            if GetConsoleMode(handle, &mut mode) != 0 {
                let _ = SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }

    #[cfg(not(windows))]
    fn enable_vt_processing() {}

    pub fn restore_terminal(&self) -> Result<()> {
        ct::disable_raw_mode().map_err(|e| -> HexError {
            HexError { s: HexErrorType::ErrString(format!("disable_raw_mode: {}", e)) }
        })?;
        Ok(())
    }

    pub fn cls(&self) -> Result<()> {
        io::stdout().write_all(b"\x1b[2J")?;
        self.flush()
    }

    pub fn show_cursor(&self) -> Result<()> {
        io::stdout().write_all(b"\x1b[?25h")?;
        io::stdout().flush()?;
        Ok(())
    }

    pub fn hide_cursor(&self) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[?25l");
        self.flush()
    }

    pub fn save_cursor(&self) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[s");
        Ok(())
    }

    pub fn restore_cursor(&self) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[u");
        Ok(())
    }

    pub fn one_line_down(&self) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[1B");
        Ok(())
    }

    pub fn move_cursor(&self, x: usize, y: usize) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[{};{}f", y + 1, x + 1);
        self.flush()
    }

    // Function to change the foreground color
    pub fn set_foreground_color(&self, color: u8) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[38;5;{}m", color);
        self.flush()
    }

    // Function to change the background color
    pub fn set_background_color(&self, color: u8) -> Result<()> {
        let _ = write!(io::stdout(), "\x1b[48;5;{}m", color);
        self.flush()
    }

    pub fn style(&self, s: &str) -> Result<()> {
        io::stdout().write_all(s.as_bytes())?;
        self.flush()
    }

    pub fn flush(&self) -> Result<()> {
        io::stdout().flush()?;
        Ok(())
    }

    pub fn get_screen_size(&mut self) {
        if let Ok((cols, rows)) = ct::size() {
            self.width = cols as usize;
            self.height = rows as usize;
        }
    }

    pub fn get_key(&mut self) -> Result<Vec<Key>> {
        if event::poll(Duration::from_millis(10)).unwrap_or(false) {
            match event::read() {
                Ok(Event::Key(ke)) if ke.kind == KeyEventKind::Press => {
                    if let Some(k) = self.translate_crossterm_key(ke) {
                        return Ok(vec![k]);
                    }
                    Ok(vec![Key::Timeout])
                }
                Ok(Event::Resize(w, h)) => {
                    self.width = w as usize;
                    self.height = h as usize;
                    self.resize_flag.store(true, Ordering::Relaxed);
                    Ok(vec![Key::Timeout])
                }
                Ok(_) => Ok(vec![Key::Timeout]),
                Err(_) => Err("Event read error".into()),
            }
        } else {
            Ok(vec![Key::Timeout])
        }
    }

    fn translate_crossterm_key(&self, ke: KeyEvent) -> Option<Key> {
        let mods = ke.modifiers;
        let ctrl = mods.contains(KeyModifiers::CONTROL);
        let shift = mods.contains(KeyModifiers::SHIFT);
        let alt = mods.contains(KeyModifiers::ALT);

        match ke.code {
            KeyCode::Char(c) if ctrl && !shift && !alt => {
                match c {
                    'e' => Some(Key::Symbol("CTRL+E")),
                    'r' => Some(Key::Symbol("CTRL+R")),
                    'y' => Some(Key::Symbol("CTRL+Y")),
                    _ => None,
                }
            }

            KeyCode::Char(c) if !ctrl && !alt => {
                // shift is implicit for uppercase letters and symbols like '!' etc.
                match c {
                    '0'..='9' => Some(Key::Number(c)),
                    'a'..='z' | 'A'..='Z' => Some(Key::Letter(c)),
                    _ => Some(Key::Operator(c)),
                }
            }

            KeyCode::Enter => Some(Key::Symbol("CR")),
            KeyCode::Tab => Some(Key::Symbol("TAB")),
            KeyCode::Esc => Some(Key::Symbol("ESC")),
            KeyCode::Backspace => Some(Key::Symbol("BACKSPACE")),
            KeyCode::Delete => Some(Key::Symbol("DEL")),

            KeyCode::Up if ctrl => Some(Key::Symbol("CTRL+UP")),
            KeyCode::Down if ctrl => Some(Key::Symbol("CTRL+DOWN")),
            KeyCode::Left if ctrl && shift => Some(Key::Symbol("CTRL+SHIFT+LEFT")),
            KeyCode::Right if ctrl && shift => Some(Key::Symbol("CTRL+SHIFT+RIGHT")),
            KeyCode::Left if ctrl => Some(Key::Symbol("CTRL+LEFT")),
            KeyCode::Right if ctrl => Some(Key::Symbol("CTRL+RIGHT")),

            KeyCode::Up if shift => Some(Key::Symbol("SHIFT+UP")),
            KeyCode::Down if shift => Some(Key::Symbol("SHIFT+DOWN")),
            KeyCode::Left if shift => Some(Key::Symbol("SHIFT+LEFT")),
            KeyCode::Right if shift => Some(Key::Symbol("SHIFT+RIGHT")),

            KeyCode::Up if alt => Some(Key::Symbol("ALT+UP")),
            KeyCode::Down if alt => Some(Key::Symbol("ALT+DOWN")),
            KeyCode::Left if alt => Some(Key::Symbol("ALT+LEFT")),
            KeyCode::Right if alt => Some(Key::Symbol("ALT+RIGHT")),

            KeyCode::Up => Some(Key::Symbol("UP")),
            KeyCode::Down => Some(Key::Symbol("DOWN")),
            KeyCode::Left => Some(Key::Symbol("LEFT")),
            KeyCode::Right => Some(Key::Symbol("RIGHT")),

            KeyCode::Home => Some(Key::Symbol("HOME")),
            KeyCode::End => Some(Key::Symbol("END")),
            KeyCode::PageUp => Some(Key::Symbol("PGUP")),
            KeyCode::PageDown => Some(Key::Symbol("PGDOWN")),

            _ => None,
        }
    }
}

pub fn setup(t: &mut Terminal) -> Result<()> {
    t.setup_terminal()?;
    t.get_screen_size();
    t.hide_cursor()?;
    t.cls()?;

    t.flush()?;
    Ok(())
}

pub fn cleanup(t: &mut Terminal) -> Result<()> {
    t.flush()?;
    t.restore_terminal()?;
    t.show_cursor()?;
    let _ = writeln!(io::stdout(), "\x1b[0m");
    Ok(())
}
