use crate::*;

#[derive(Debug, Clone)]
pub struct Config {
    pub input:   Vec<String>,
    pub stdin:   Option<Vec<u8>>,
    pub output:  Option<String>,
    pub verbose: bool,
}

fn print_help() {
    println!("Usage: {} [OPTIONS] files", env!("CARGO_PKG_NAME"));
    println!("Options:");
    println!("  -h, --help        Print this help message and exit");
    println!("  -V, --version     Print version information and exit");
    println!("  -v                Enable verbose mode");
    println!("  -s, --stdin       Receive data from stdin");
    println!("  -o <file>         Set output file");
    println!("  --output=<file>   Set output file");
}

pub fn process_cmdline_params() -> Option<Config> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        return None;
    }

    let mut cfg = Config {
        input:   vec![],
        stdin:   None,
        output:  None,
        verbose: false,
    };
    let mut parsing_options = true;
    let mut help = false;

    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if parsing_options {
            match arg.as_str() {
                "-v" => cfg.verbose = true,
                "-h" | "--help" => {
                    help = true;
                    break;
                }
                "-V" | "--version" => {
                    println!("{} hex editor version {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
                    return None;
                }
                "-s" | "--stdin" => {
                    let mut input = Vec::new();
                    if let Ok(_n) = io::stdin().read_to_end(&mut input) {
                        cfg.stdin = Some(input);
                    };
                }
                "-o" => {
                    if let Some(o) = iter.next() {
                        cfg.output = Some(o.clone());
                    } else {
                        eprintln!("Error: '-o' requires an argument.");
                        return None;
                    }
                }
                "--output" => {
                    if let Some(o) = arg.split('=').nth(1) {
                        cfg.output = Some(o.to_string());
                    } else {
                        eprintln!("Error: '--output' requires an argument.");
                        return None;
                    }
                }
                _ => {
                    parsing_options = false;
                    cfg.input.push(arg.clone());
                }
            }
        } else {
            cfg.input.push(arg.clone());
        }
    }

    if help {
        print_help();
        return None;
    }

    if cfg.input.is_empty() && cfg.stdin.is_none() {
        eprintln!("Error: No input files or streams provided");
        return None;
    }

    Some(cfg)
}
