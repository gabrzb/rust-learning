#![allow(unused_variables)] // the parameters are only used once you solve them

use std::path::{Path, PathBuf};

/// A fixed group of threads that run jobs from a queue.
///
/// Dropping the pool waits for all the jobs already accepted. If a job panics,
/// its thread goes on to the next one.
pub struct ThreadPool {
    // Choose the fields.
}

impl ThreadPool {
    /// Start `size` threads.
    ///
    /// # Panics
    ///
    /// If `size` is zero.
    pub fn new(size: usize) -> Self {
        todo!()
    }

    /// Put a job in the queue and return right away.
    pub fn execute(&self, job: impl FnOnce() + Send + 'static) {
        todo!()
    }
}

/// The first line of a request.
#[derive(Debug, PartialEq)]
pub struct Request<'a> {
    pub method: &'a str,
    pub target: &'a str,
}

impl<'a> Request<'a> {
    /// Read a line such as `GET /page HTTP/1.1`, without the line break.
    ///
    /// There must be exactly three parts separated by one space. The method
    /// can't be empty, the target starts with `/`, and the version is
    /// `HTTP/1.0` or `HTTP/1.1`. Anything else is `None`.
    pub fn parse(line: &'a str) -> Option<Self> {
        todo!()
    }
}

/// Find the file that answers a target, or `None` if there isn't one.
///
/// - whatever comes after `?` is ignored;
/// - a target that ends in `/` means the `index.html` of that folder;
/// - the result is always a file inside `root`, even with `..` or symbolic
///   links on the way.
pub fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    todo!()
}

/// Choose the `Content-Type` by the extension: `html`, `css`, `js` and `txt`
/// give `text/html`, `text/css`, `text/javascript` and `text/plain`, all of
/// them followed by `; charset=utf-8`. `png` and `svg` give `image/png` and
/// `image/svg+xml`. Any other is `application/octet-stream`.
pub fn content_type(path: &Path) -> &'static str {
    todo!()
}
