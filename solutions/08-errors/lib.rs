//! Solutions for stage 8.

use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::path::Path;

// `checked_div` returns `None` in both cases, so zero is separated first.
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("division by zero"));
    }
    a.checked_div(b)
        .ok_or_else(|| String::from("the result doesn't fit"))
}

pub fn parse_point(text: &str) -> Result<(i32, i32), String> {
    let (x, y) = text.split_once(',').ok_or("missing comma")?;
    Ok((parse_number(x)?, parse_number(y)?))
}

// The `ok_or` above gives a `&str`, and `?` turns it into a `String` because
// the standard library has that `From`.
fn parse_number(text: &str) -> Result<i32, String> {
    let text = text.trim();
    text.parse().map_err(|_| format!("invalid number: {text}"))
}

pub fn sum_lines(text: &str) -> Result<i32, ParseIntError> {
    let mut sum = 0;
    for line in text.lines() {
        let line = line.trim();
        if !line.is_empty() {
            sum += line.parse::<i32>()?;
        }
    }
    Ok(sum)
}

#[derive(Debug, PartialEq)]
pub enum PortError {
    Invalid(ParseIntError),
    Reserved(u16),
}

impl From<ParseIntError> for PortError {
    fn from(error: ParseIntError) -> Self {
        PortError::Invalid(error)
    }
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PortError::Invalid(e) => write!(f, "invalid port: {e}"),
            PortError::Reserved(port) => write!(f, "port {port} is reserved"),
        }
    }
}

impl std::error::Error for PortError {}

pub fn parse_port(text: &str) -> Result<u16, PortError> {
    let port = text.parse()?;
    if port < 1024 {
        return Err(PortError::Reserved(port));
    }
    Ok(port)
}

#[derive(Debug)]
pub enum TotalError {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for TotalError {
    fn from(error: io::Error) -> Self {
        TotalError::Io(error)
    }
}

impl From<ParseIntError> for TotalError {
    fn from(error: ParseIntError) -> Self {
        TotalError::Parse(error)
    }
}

// Each `?` uses one of the conversions.
pub fn read_total(path: &Path) -> Result<i32, TotalError> {
    let text = fs::read_to_string(path)?;
    Ok(sum_lines(&text)?)
}
