use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use httpserver::{Request, ThreadPool, content_type, resolve};

const THREADS: usize = 8;
const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_HEAD: u64 = 8 * 1024;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let folder = args.next().ok_or("usage: httpserver <folder> [address]")?;
    let address: SocketAddr = args
        .next()
        .unwrap_or("127.0.0.1:7878".to_string())
        .parse()?;

    // This server is for learning and has no protection against strangers.
    if !address.ip().is_loopback() {
        return Err(format!("{address} is visible to the network, use 127.0.0.1").into());
    }

    let root = PathBuf::from(&folder);
    if !root.is_dir() {
        return Err(format!("{folder} isn't a folder").into());
    }

    let listener = TcpListener::bind(address)?;
    println!("Listening on http://{}", listener.local_addr()?);

    let root = Arc::new(root);
    let pool = ThreadPool::new(THREADS);
    for stream in listener.incoming() {
        // Here and inside the job, an error affects only that connection.
        let Ok(stream) = stream else { continue };
        let root = Arc::clone(&root);
        pool.execute(move || {
            if let Err(error) = handle(&stream, &root) {
                eprintln!("connection failed: {error}");
            }
        });
    }
    Ok(())
}

struct Response {
    status: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
}

impl Response {
    /// An error response, whose text is the status itself.
    fn error(status: &'static str) -> Self {
        Self {
            status,
            content_type: "text/plain; charset=utf-8",
            body: status.into(),
        }
    }
}

fn handle(mut stream: &TcpStream, root: &Path) -> io::Result<()> {
    // shortcut: the limit is for each read and write, so a client that sends
    // one byte at a time holds a thread for longer. Limit the total time
    // before exposing the server to strangers.
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;

    let response = match read_head(stream)? {
        Some(line) => respond(&line, root),
        None => Response::error("400 Bad Request"),
    };

    let mut head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        response.status,
        response.content_type,
        response.body.len()
    );
    if response.status.starts_with("405") {
        head.push_str("Allow: GET\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(&response.body)?;

    // Closing with data still to be read could discard the response on its
    // way. Say that we are done and read what is left, up to a limit.
    stream.shutdown(Shutdown::Write)?;
    let _ = io::copy(&mut stream.take(64 * 1024), &mut io::sink());
    Ok(())
}

/// Read up to the empty line and return the first line. `None` if the request
/// is too long, was cut or isn't text.
fn read_head(stream: &TcpStream) -> io::Result<Option<String>> {
    let mut reader = BufReader::new(stream.take(MAX_HEAD));
    let mut first = None;
    loop {
        let mut line = Vec::new();
        reader.read_until(b'\n', &mut line)?;
        // Without a line break at the end, the limit or the data ran out.
        if line.pop() != Some(b'\n') {
            return Ok(None);
        }
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        if line.is_empty() {
            return Ok(first);
        }
        if first.is_none() {
            let Ok(text) = String::from_utf8(line) else {
                return Ok(None);
            };
            first = Some(text);
        }
    }
}

fn respond(line: &str, root: &Path) -> Response {
    let Some(request) = Request::parse(line) else {
        return Response::error("400 Bad Request");
    };
    if request.method != "GET" {
        return Response::error("405 Method Not Allowed");
    }
    let Some(path) = resolve(root, request.target) else {
        return Response::error("404 Not Found");
    };

    match fs::read(&path) {
        Ok(body) => Response {
            status: "200 OK",
            content_type: content_type(&path),
            body,
        },
        // It exists, but it can't be read.
        Err(_) => Response::error("500 Internal Server Error"),
    }
}
