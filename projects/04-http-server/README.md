# Final project: HTTP server

A server that delivers the files of a folder to a browser, using only the standard library. It brings together almost the whole path: ownership across threads, channels, `Mutex`, `Drop`, traits, closures, error handling and tests.

```text
$ httpserver site
Listening on http://127.0.0.1:7878
```

Open the address, and the page in `site/` should appear.

**It is for learning and must not be exposed to the web.** It has no encryption, no authentication and little defense against abuse. That is why it only accepts addresses of your own machine (requirement 11). Don't get around this with a proxy, a tunnel or port forwarding.

## The parts

![Connections enter a queue, and a fixed number of threads takes care of them](diagrams/thread-pool.excalidraw.svg)

One thread accepts the connections and hands each one to a **thread pool**: a fixed group of threads that take jobs from a queue. Creating a thread per connection would be simpler, but anyone could bring the machine down by opening thousands of them.

An HTTP request is text. The first line has the method, the target and the version. Headers follow, one per line, until an empty line. Each line ends with `\r\n`:

```text
GET /style.css HTTP/1.1
Host: 127.0.0.1:7878

```

The response has the same shape, with the content after the empty line:

```text
HTTP/1.1 200 OK
Content-Type: text/css; charset=utf-8
Content-Length: 77
Connection: close

body { ... }
```

## Requirements

**Library**, in [src/lib.rs](src/lib.rs). The comments describe each function:

1. `ThreadPool` runs jobs on a fixed number of threads. Dropping it waits for the jobs already accepted, and a job that panics doesn't take a thread away from the pool.
2. `Request::parse` understands the first line of the request.
3. `resolve` finds the file for a target and **never** leaves the folder being served.
4. `content_type` chooses the type by the extension.

**Program**, in [src/main.rs](src/main.rs):

5. Use: `httpserver <folder> [address]`. The default address is `127.0.0.1:7878`.
6. When it is ready, it prints `Listening on http://<address>` with the real port. With port 0, the system picks a free one, and the tests depend on this.
7. `GET` for an existing file gets `200 OK`, with `Content-Type` and `Content-Length`.
8. A file that doesn't exist gets `404 Not Found`. Another method gets `405 Method Not Allowed`, with the header `Allow: GET`. Something that isn't HTTP gets `400 Bad Request`.
9. A client that connects and sends nothing doesn't stop the others, and is disconnected after 5 seconds. A request with more than 8 KB of headers gets 400.
10. A connection that fails doesn't bring the server down. An invalid folder or address ends the program with code 1 and an error message.
11. Only a loopback address is accepted, such as `127.0.0.1` or `[::1]`. Any other, including `0.0.0.0`, which means "every network of this machine", is an error like those of item 10. Check it **before** opening the port.

## Where to start

```bash
cargo test -p httpserver --test pool
cargo test -p httpserver --test http
cargo test -p httpserver --test server
cargo run -p httpserver -- projects/04-http-server/site
```

1. `Request::parse` and `content_type`, which are small.
2. `resolve`, with special care for `..`.
3. A server with a single thread that answers one connection at a time. See it work in the browser.
4. `ThreadPool`, and only then the server using it.

## Hints

<details>
<summary>The type of a job</summary>

The queue holds closures of different types, which run once and in another thread:

```rust
type Job = Box<dyn FnOnce() + Send + 'static>;
```

</details>

<details>
<summary>A single receiver for several threads</summary>

The receiver of a channel can't be cloned. Share it with `Arc<Mutex<Receiver<Job>>>`. Mind the guard: if it stays alive while the job runs, only one thread works at a time.

```rust
let job = receiver.lock().unwrap().recv(); // the guard ends on this line
```

In a `while let Ok(job) = receiver.lock().unwrap().recv() { ... }`, it lasts until the end of the block.

</details>

<details>
<summary>Ending the threads in drop</summary>

`recv` returns `Err` when the sender is gone. In `drop`, you only have `&mut self`, so keep the sender in an `Option` and use `take()` to drop it before the `join`s.

</details>

<details>
<summary>Surviving a panic</summary>

`std::panic::catch_unwind` runs a closure and returns `Err` if it panics. It requires a guarantee that the closure doesn't leave broken data behind, and `std::panic::AssertUnwindSafe(job)` gives it.

</details>

<details>
<summary>Never leaving the folder</summary>

Looking for `..` in the text isn't enough, because a symbolic link can also lead outside. `Path::canonicalize` returns the real path, without `..` and without links, and fails if it doesn't exist. Apply it to the folder and to the file, and compare with `starts_with`.

Remember also that `folder.join("/etc/passwd")` ignores the folder, since the second path is absolute.

</details>

<details>
<summary>Recognizing a loopback address</summary>

Turn the text into a `std::net::SocketAddr` with `parse`. Its `ip()` has the method `is_loopback()`.

</details>

<details>
<summary>Reading the request</summary>

`BufReader::new(&stream).take(8 * 1024)` reads line by line and stops at the limit. `stream.set_read_timeout` avoids waiting forever.

You need to read all the headers, even without using them. If the connection is closed with data still to be read, the system may discard the response on its way.

</details>

## Checking it

Besides the tests, open the page in the browser and try with `curl`:

```bash
curl -i http://127.0.0.1:7878/
curl -i --path-as-is http://127.0.0.1:7878/../Cargo.toml   # must be 404
curl -i -X DELETE http://127.0.0.1:7878/                   # must be 405
```

## Going further

- Answer `HEAD` requests.
- Decode addresses such as `/my%20file.txt`. Where does this need to happen, in relation to the check in `resolve`?
- Send the file in pieces with `io::copy`, without loading it into memory.
- Keep the connection open for more than one request (`keep-alive`).
- Limit the total time of a request, and not only of each read.
- Rewrite it with Tokio and compare the two versions with thousands of connections.

The solution is in [solutions/projects/04-http-server](../../solutions/projects/04-http-server).
