use std::fmt;
use std::io;

#[derive(Debug)]
pub enum Error {
    MissingCommand,
    UnknownCommand(String),
    EmptyText,
    LineBreak,
    InvalidNumber(String),
    NoSuchTask(usize),
    BadLine(usize),
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::MissingCommand => write!(f, "missing command: use add, list, done or remove"),
            Error::UnknownCommand(name) => write!(f, "unknown command: {name}"),
            Error::EmptyText => write!(f, "the task needs a text"),
            Error::LineBreak => write!(f, "the task must fit on one line"),
            Error::InvalidNumber(text) => write!(f, "not a task number: {text:?}"),
            Error::NoSuchTask(number) => write!(f, "there is no task {number}"),
            Error::BadLine(line) => write!(f, "line {line} of the tasks file is invalid"),
            Error::Io(error) => write!(f, "couldn't access the tasks file: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}
