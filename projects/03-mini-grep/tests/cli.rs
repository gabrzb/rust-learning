//! Runs the program from the outside, as a user would.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// A file for each test, deleted at the end.
struct Sample(PathBuf);

impl Sample {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("minigrep-{}-{name}", std::process::id()));
        fs::write(&path, "Rust is fast\nlearning rust\nthe end\n").unwrap();
        Self(path)
    }

    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_minigrep"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn assert_error(args: &[&str]) {
    let (code, stdout, stderr) = run(args);
    assert_eq!(code, Some(2), "{args:?}: {stderr}");
    assert!(stderr.starts_with("Error: "), "{args:?}: {stderr}");
    assert_eq!(stdout, "", "{args:?}");
}

#[test]
fn shows_the_lines() {
    let sample = Sample::new("lines");
    let (code, stdout, _) = run(&["rust", sample.path()]);
    assert_eq!((code, stdout.as_str()), (Some(0), "learning rust\n"));
}

#[test]
fn options_in_any_order() {
    let sample = Sample::new("options");
    let expected = "1:Rust is fast\n2:learning rust\n";
    for options in [["-i", "-n"], ["-n", "-i"]] {
        let (code, stdout, _) = run(&[options[0], options[1], "RUST", sample.path()]);
        assert_eq!((code, stdout.as_str()), (Some(0), expected));
    }
}

#[test]
fn nothing_found_exits_with_1() {
    let sample = Sample::new("nothing");
    let (code, stdout, stderr) = run(&["java", sample.path()]);
    assert_eq!((code, stdout.as_str(), stderr.as_str()), (Some(1), "", ""));
}

#[test]
fn errors_exit_with_2() {
    let sample = Sample::new("errors");
    assert_error(&[]);
    assert_error(&["rust"]);
    assert_error(&["-x", "rust", sample.path()]);
    assert_error(&["rust", sample.path(), "extra"]);
    assert_error(&["rust", "/this/file/does/not/exist"]);
}
