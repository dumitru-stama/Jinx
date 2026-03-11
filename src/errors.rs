use std::fmt;

pub type Result<T> = std::result::Result<T, HexError>;

#[derive(Debug, Clone)]
pub enum HexErrorType {
    ErrString(String),
}

#[derive(Debug, Clone)]
pub struct HexError {
    pub s: HexErrorType,
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[HexError] - {:?}", self.s)
    }
}

impl From<std::io::Error> for HexError {
    fn from(e: std::io::Error) -> Self {
        HexError {
            s: HexErrorType::ErrString(format!("std::io::Error: {}", e)),
        }
    }
}

impl From<&str> for HexError {
    fn from(e: &str) -> Self {
        HexError {
            s: HexErrorType::ErrString(format!("{:#?}", e))
        }
    }
}
