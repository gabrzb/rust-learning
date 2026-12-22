//! Starts the real program on a free port and talks to it through TCP.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const SITE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/site");

struct Server {
    process: Child,
    address: String,
}

impl Server {
    fn start() -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_httpserver"))
            .args([SITE, "127.0.0.1:0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();

        let mut line = String::new();
        let stdout = process.stdout.take().unwrap();
        BufReader::new(stdout).read_line(&mut line).unwrap();

        // Created before the check, so the process is ended even if it fails.
        let mut server = Self {
            process,
            address: String::new(),
        };
        server.address = line
            .trim()
            .strip_prefix("Listening on http://")
            .unwrap_or_else(|| panic!("unexpected first line: {line:?}"))
            .to_string();
        server
    }

    fn connect(&self) -> TcpStream {
        let stream = TcpStream::connect(&self.address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream
    }

    /// Send the text and return the head and the body of the response.
    fn send(&self, request: &str) -> (String, String) {
        let mut stream = self.connect();
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        (head.to_string(), body.to_string())
    }

    fn get(&self, target: &str) -> (String, String) {
        self.send(&format!("GET {target} HTTP/1.1\r\nHost: test\r\n\r\n"))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[test]
fn delivers_files() {
    let server = Server::start();

    let (head, body) = server.get("/");
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
    assert!(head.contains("\r\nContent-Type: text/html; charset=utf-8"));
    assert!(head.contains(&format!("\r\nContent-Length: {}", body.len())));
    assert_eq!(body, include_str!("../site/index.html"));

    let (head, body) = server.get("/style.css");
    assert!(head.contains("\r\nContent-Type: text/css; charset=utf-8"));
    assert_eq!(body, include_str!("../site/style.css"));
}

#[test]
fn answers_errors() {
    let server = Server::start();
    for target in ["/nothing", "/../Cargo.toml"] {
        let (head, _) = server.get(target);
        assert!(head.starts_with("HTTP/1.1 404 Not Found\r\n"), "{head}");
    }

    let (head, _) = server.send("DELETE / HTTP/1.1\r\nHost: test\r\n\r\n");
    assert!(
        head.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
        "{head}"
    );
    assert!(head.contains("\r\nAllow: GET"), "{head}");

    let (head, _) = server.send("what is this\r\n\r\n");
    assert!(head.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{head}");
}

#[test]
fn refuses_huge_headers() {
    let server = Server::start();
    let filler = "a".repeat(10 * 1024);
    let (head, _) = server.send(&format!("GET / HTTP/1.1\r\nX: {filler}\r\n\r\n"));
    assert!(head.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{head}");
}

#[test]
fn a_silent_client_does_not_stop_the_others() {
    let server = Server::start();
    let mut silent = server.connect();

    let start = Instant::now();
    let (head, _) = server.get("/");
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "the response waited for the silent client"
    );

    // It is disconnected in the end, with or without a response.
    let _ = silent.read_to_end(&mut Vec::new()).unwrap();
}

#[test]
fn survives_connections_that_fail() {
    let server = Server::start();
    for _ in 0..20 {
        let mut stream = server.connect();
        let _ = stream.write_all(b"GET / HT");
        let _ = stream.shutdown(Shutdown::Both);
        drop(server.connect());
    }
    let (head, _) = server.get("/");
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
}

#[test]
fn invalid_arguments() {
    for args in [
        &[][..],
        &["/this/folder/does/not/exist"],
        &[SITE, "not an address"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_httpserver"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}

// If the server starts, it is ended right away: this test never leaves a port
// open to the network.
#[test]
fn refuses_addresses_visible_to_the_network() {
    for address in ["0.0.0.0:0", "[::]:0", "192.168.0.1:0"] {
        let mut process = Command::new(env!("CARGO_BIN_EXE_httpserver"))
            .args([SITE, address])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();

        let mut line = String::new();
        let stdout = process.stdout.take().unwrap();
        BufReader::new(stdout).read_line(&mut line).unwrap();
        if !line.is_empty() {
            let _ = process.kill();
        }

        let status = process.wait().unwrap();
        assert_eq!(line, "", "{address} was accepted");
        assert_eq!(status.code(), Some(1), "{address}");
    }
}
