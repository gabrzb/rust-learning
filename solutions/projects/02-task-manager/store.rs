//! Reading and writing the tasks file.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::Error;

pub struct Task {
    pub text: String,
    pub done: bool,
}

/// The format of a line in the file, also used by `list`.
impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mark = if self.done { 'x' } else { ' ' };
        write!(f, "[{mark}] {}", self.text)
    }
}

impl Task {
    fn parse(line: &str) -> Option<Self> {
        let (done, text) = if let Some(text) = line.strip_prefix("[ ] ") {
            (false, text)
        } else {
            (true, line.strip_prefix("[x] ")?)
        };
        Some(Self {
            text: text.to_string(),
            done,
        })
    }
}

pub fn load(path: &Path) -> Result<Vec<Task>, Error> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };

    let mut tasks = Vec::new();
    for (i, line) in content.lines().enumerate() {
        tasks.push(Task::parse(line).ok_or(Error::BadLine(i + 1))?);
    }
    Ok(tasks)
}

// shortcut: a power cut during the write can lose the list, write to a
// temporary file and rename it when that matters.
pub fn save(path: &Path, tasks: &[Task]) -> Result<(), Error> {
    let mut content = String::new();
    for task in tasks {
        content.push_str(&format!("{task}\n"));
    }
    fs::write(path, content)?;
    Ok(())
}
