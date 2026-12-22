//! Error handling exercises. Replace each `todo!()` with your solution.
//! Bad input should become an `Err`, never a panic.
#![allow(unused_variables)] // the parameters are only used once you solve them

use std::fmt;
use std::io;
use std::num::ParseIntError;
use std::path::Path;

/// Exercise 1: divide `a` by `b`. The possible errors are `division by zero`
/// and `the result doesn't fit`. The second one happens in a single case:
/// `i32::MIN / -1`.
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    todo!()
}

/// Exercise 2: turn `"3,4"` into `(3, 4)`, accepting spaces around the
/// numbers. The errors are `missing comma` and `invalid number: <text>`, with
/// the text already without the spaces.
pub fn parse_point(text: &str) -> Result<(i32, i32), String> {
    todo!()
}

/// Exercise 3: add up the numbers, one per line. Skip empty lines, and return
/// the first error if there is one. Assume the sum fits in an `i32`.
pub fn sum_lines(text: &str) -> Result<i32, ParseIntError> {
    todo!()
}

/// Exercise 4: read a port. From 0 to 1023 they are `Reserved`. Write the
/// conversion, the messages and the function.
#[derive(Debug, PartialEq)]
pub enum PortError {
    Invalid(ParseIntError),
    Reserved(u16),
}

impl From<ParseIntError> for PortError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

/// `invalid port: <original error>` or `port <number> is reserved`.
impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for PortError {}

pub fn parse_port(text: &str) -> Result<u16, PortError> {
    todo!()
}

/// Exercise 5: read a file and add up its lines with `sum_lines`. With the two
/// conversions ready, `?` takes care of both kinds of error.
#[derive(Debug)]
pub enum TotalError {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for TotalError {
    fn from(error: io::Error) -> Self {
        todo!()
    }
}

impl From<ParseIntError> for TotalError {
    fn from(error: ParseIntError) -> Self {
        todo!()
    }
}

pub fn read_total(path: &Path) -> Result<i32, TotalError> {
    todo!()
}
