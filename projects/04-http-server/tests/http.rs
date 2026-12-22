use httpserver::{Request, content_type, resolve};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn parses_the_request_line() {
    let request = Request::parse("GET /a/b?c=d HTTP/1.1");
    assert_eq!(
        request,
        Some(Request {
            method: "GET",
            target: "/a/b?c=d"
        })
    );
    assert_eq!(Request::parse("POST / HTTP/1.0").unwrap().method, "POST");

    for invalid in [
        "",
        "GET",
        "GET /",
        " / HTTP/1.1",
        "GET / HTTP/2",
        "GET page HTTP/1.1",
        "GET  / HTTP/1.1",
        "GET / HTTP/1.1 more",
    ] {
        assert_eq!(Request::parse(invalid), None, "line: {invalid:?}");
    }
}

#[test]
fn chooses_the_content_type() {
    let of = |name: &str| content_type(Path::new(name));
    assert_eq!(of("a/index.html"), "text/html; charset=utf-8");
    assert_eq!(of("style.css"), "text/css; charset=utf-8");
    assert_eq!(of("app.js"), "text/javascript; charset=utf-8");
    assert_eq!(of("notes.txt"), "text/plain; charset=utf-8");
    assert_eq!(of("logo.png"), "image/png");
    assert_eq!(of("logo.svg"), "image/svg+xml");
    assert_eq!(of("data.bin"), "application/octet-stream");
    assert_eq!(of("no-extension"), "application/octet-stream");
}

/// `base/site` is served, and `base/secret.txt` must stay out of reach.
struct Site(PathBuf);

impl Site {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!("httpserver-{}-{name}", std::process::id()));
        fs::create_dir_all(base.join("site/docs")).unwrap();
        fs::write(base.join("secret.txt"), "secret").unwrap();
        fs::write(base.join("site/index.html"), "home").unwrap();
        fs::write(base.join("site/docs/index.html"), "docs").unwrap();
        fs::write(base.join("site/docs/a.txt"), "a").unwrap();
        Self(base)
    }

    fn content(&self, target: &str) -> Option<String> {
        resolve(&self.0.join("site"), target).map(|path| fs::read_to_string(path).unwrap())
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn finds_files() {
    let site = Site::new("files");
    assert_eq!(site.content("/").as_deref(), Some("home"));
    assert_eq!(site.content("/?a=b/").as_deref(), Some("home"));
    assert_eq!(site.content("/index.html").as_deref(), Some("home"));
    assert_eq!(site.content("/docs/").as_deref(), Some("docs"));
    assert_eq!(site.content("/docs/a.txt?v=2").as_deref(), Some("a"));
    assert_eq!(site.content("/docs/../index.html").as_deref(), Some("home"));

    assert_eq!(site.content("/nothing"), None);
    assert_eq!(site.content("/docs"), None, "a folder isn't a file");
}

#[test]
fn never_leaves_the_folder() {
    let site = Site::new("escape");
    let absolute = format!("/{}", site.0.join("secret.txt").display());
    for target in [
        "/../secret.txt",
        "/docs/../../secret.txt",
        "/../site/../secret.txt",
        &absolute,
    ] {
        assert_eq!(site.content(target), None, "target: {target}");
    }
}

#[cfg(unix)]
#[test]
fn symbolic_links_do_not_escape() {
    let site = Site::new("link");
    std::os::unix::fs::symlink(site.0.join("secret.txt"), site.0.join("site/link.txt")).unwrap();
    assert_eq!(site.content("/link.txt"), None);
}
