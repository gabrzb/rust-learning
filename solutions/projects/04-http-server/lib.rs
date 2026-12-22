use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

/// A fixed group of threads that run jobs from a queue.
///
/// Dropping the pool waits for all the jobs already accepted. If a job panics,
/// its thread goes on to the next one.
pub struct ThreadPool {
    // An `Option` so that `drop` can take it out.
    sender: Option<mpsc::Sender<Job>>,
    workers: Vec<JoinHandle<()>>,
}

impl ThreadPool {
    /// Start `size` threads.
    ///
    /// # Panics
    ///
    /// If `size` is zero.
    pub fn new(size: usize) -> Self {
        assert!(size > 0, "a pool needs at least one thread");

        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                thread::spawn(move || work(&receiver))
            })
            .collect();

        Self {
            sender: Some(sender),
            workers,
        }
    }

    /// Put a job in the queue and return right away.
    pub fn execute(&self, job: impl FnOnce() + Send + 'static) {
        self.sender
            .as_ref()
            .expect("the sender only leaves in drop")
            .send(Box::new(job))
            .expect("the threads live as long as the pool");
    }
}

fn work(receiver: &Mutex<mpsc::Receiver<Job>>) {
    loop {
        // The guard ends on this line, before the job runs.
        let job = receiver.lock().unwrap().recv();
        match job {
            // The job was moved in here and nobody uses it after a panic.
            Ok(job) => drop(panic::catch_unwind(AssertUnwindSafe(job))),
            Err(_) => return,
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // Without a sender, the threads empty the queue and end.
        drop(self.sender.take());
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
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
    pub fn parse(line: &'a str) -> Option<Self> {
        let parts: Vec<&str> = line.split(' ').collect();
        match parts[..] {
            [method, target, "HTTP/1.0" | "HTTP/1.1"]
                if !method.is_empty() && target.starts_with('/') =>
            {
                Some(Self { method, target })
            }
            _ => None,
        }
    }
}

/// Find the file that answers a target, or `None` if there isn't one.
pub fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    let path = target.split('?').next()?;

    // Without the leading `/`, or `join` would ignore the root.
    let mut file = root.join(path.trim_start_matches('/'));
    if path.ends_with('/') {
        file.push("index.html");
    }

    // The real paths, without `..` or links. Only now is it safe to compare.
    let root = root.canonicalize().ok()?;
    let file = file.canonicalize().ok()?;
    (file.starts_with(root) && file.is_file()).then_some(file)
}

/// Choose the `Content-Type` by the extension.
pub fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}
