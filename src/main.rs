use std::{
    cmp,
    collections::{HashMap, VecDeque},
    env,
    fs::{read, File},
    io::{self, BufRead, Read, Write},
    path::PathBuf,
    sync::{atomic::Ordering, Arc, Mutex},
};
mod cmdline;
use cmdline::*;
mod configfile;
use configfile::*;
mod databank;
use databank::*;
mod terminal;
use terminal::*;
mod errors;
use errors::*;
mod window;
use window::*;
mod console;
use console::*;
mod hexview;
use hexview::*;

//-----------------------------------------------------------------------
fn main() {
    // Process command line parameters
    let cfg = process_cmdline_params();
    if cfg.is_none() {
        return;
    }
    // Try to find a configuration file and parse it
    let config = read_config_file().unwrap_or_default();

    let console_config = ConsoleConfig::from_config(&config);
    let hexview_config = HexviewConfig::from_config(&config);

    // Read the data from all the input sources and construct Tab structures
    let mut tabs = vec![];
    let mut db = DataBank { source: vec![] };
    if let Some(bytes) = cfg.clone().unwrap().stdin {
        let nr_of_bytes = bytes.len();
        db.source.push(bytes);
        tabs.push(Tab::new("stdin".to_string(), 0, nr_of_bytes));
    }
    if !cfg.clone().unwrap().input.is_empty() {
        for f in cfg.unwrap().input {
            if let Ok(data) = read(f.clone()) {
                let nr_of_bytes = data.len();
                db.source.push(data);
                tabs.push(Tab::new(f, db.source.len() - 1, nr_of_bytes));
            } else {
                eprintln!("Could not read from file: {}", f);
                std::process::exit(1);
            }
        }
    }
    let db = Arc::new(Mutex::new(db));

    let mut t = Terminal::new();
    if let Err(e) = setup(&mut t) {
        let _ = cleanup(&mut t);
        match e.s {
            HexErrorType::ErrString(s) => {
                eprintln!("Error setting up the terminal: {}", s);
            }
        }
        std::process::exit(2);
    }

    if t.width < 5 || t.height < 5 {
        let _ = cleanup(&mut t);
        let _ = t.cls();
        eprintln!("Terminal is too small, makes no sense to use a hex editor in these conditions ({}, {}).", t.width, t.height);
        std::process::exit(3);
    }

    let console_lines = console_config.console_lines;
    let console = Arc::new(Mutex::new(Console::new(console_config, t.width, t.height)));
    let hexview = Arc::new(Mutex::new(HexView::new(
        hexview_config,
        tabs,
        db,
        Some(console.clone()),
        t.width,
        t.height - console_lines,
    )));

    // Set the back-reference from Console to HexView
    console.lock().unwrap().hexview = Some(hexview.clone());

    let mut wm = Manager {
        console,
        hexview,
    };
    // Issue the first resize to build the empty display buffers
    wm.resize(&mut t);

    wm.console.lock().unwrap().redraw(&mut t);
    wm.hexview.lock().unwrap().redraw(&mut t);
    let _ = t.flush();

    loop {
        // If there was a resize we have to adjust windows
        if t.resize_flag.compare_exchange(true, false, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
            let (w, h) = (t.width, t.height);
            t.get_screen_size();
            // if the old coords changed and the new ones are larger then 5 then try to resize the windows
            if (w, h) != (t.width, t.height) && t.width >= 5 && t.height >= 5 {
                wm.resize(&mut t);
            }
        }

        // Process keys
        if let Ok(kv) = t.get_key() {
            for k in kv {
                wm.process_key(&mut t, k.clone());
            }
        }

        // Check if quit was requested
        if wm.console.lock().unwrap().quit_requested {
            let _ = cleanup(&mut t);
            let _ = t.cls();
            break;
        }

        // Tick time for each window
        wm.tick(&mut t);

        // Redraw windows;
        wm.redraw(&mut t);
    }
}

//-----------------------------------------------------------
