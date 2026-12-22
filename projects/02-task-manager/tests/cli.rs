//! Runs the program from the outside, as a user would.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// An isolated tasks file for each test, deleted at the end.
struct Cli {
    dir: PathBuf,
}

struct Output {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Cli {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tasks-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    fn file(&self) -> PathBuf {
        self.dir.join("tasks.txt")
    }

    fn content(&self) -> String {
        fs::read_to_string(self.file()).unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        let output = Command::new(env!("CARGO_BIN_EXE_tasks"))
            .args(args)
            .env("TASKS_FILE", self.file())
            .output()
            .unwrap();
        Output {
            code: output.status.code(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert_eq!(output.code, Some(0), "{args:?} failed: {}", output.stderr);
        output.stdout.trim_end().to_string()
    }

    fn fails(&self, args: &[&str]) {
        let output = self.run(args);
        assert_eq!(output.code, Some(1), "{args:?}: {}", output.stderr);
        assert!(
            output.stderr.starts_with("Error: "),
            "{args:?}: {}",
            output.stderr
        );
    }
}

impl Drop for Cli {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn list_without_a_file() {
    let cli = Cli::new("empty");
    assert_eq!(cli.ok(&["list"]), "No tasks.");
}

#[test]
fn add_saves_to_the_file() {
    let cli = Cli::new("add");
    assert_eq!(cli.ok(&["add", "buy", "milk"]), "Added: buy milk");
    assert_eq!(cli.ok(&["add", "call Ana"]), "Added: call Ana");

    assert_eq!(cli.content().trim_end(), "[ ] buy milk\n[ ] call Ana");
    assert_eq!(cli.ok(&["list"]), "1. [ ] buy milk\n2. [ ] call Ana");
}

#[test]
fn done_marks_only_one() {
    let cli = Cli::new("done");
    fs::write(cli.file(), "[ ] a\n[ ] b\n").unwrap();

    assert_eq!(cli.ok(&["done", "2"]), "Done: b");
    assert_eq!(cli.ok(&["list"]), "1. [ ] a\n2. [x] b");
}

#[test]
fn remove_renumbers() {
    let cli = Cli::new("remove");
    fs::write(cli.file(), "[ ] a\n[x] b\n[ ] c\n").unwrap();

    assert_eq!(cli.ok(&["remove", "1"]), "Removed: a");
    assert_eq!(cli.ok(&["list"]), "1. [x] b\n2. [ ] c");
}

#[test]
fn removing_the_last_one_leaves_an_empty_list() {
    let cli = Cli::new("remove-last");
    cli.ok(&["add", "a"]);
    cli.ok(&["remove", "1"]);
    assert_eq!(cli.ok(&["list"]), "No tasks.");
}

#[test]
fn invalid_commands() {
    let cli = Cli::new("invalid");
    cli.fails(&[]);
    cli.fails(&["fly"]);
    cli.fails(&["add"]);
    cli.fails(&["add", "  "]);
    cli.fails(&["add", "two\nlines"]);
    assert!(!cli.file().exists(), "an invalid command created the file");
}

#[test]
fn invalid_numbers_change_nothing() {
    let cli = Cli::new("numbers");
    let content = "[ ] a\n[ ] b\n";
    fs::write(cli.file(), content).unwrap();

    for command in ["done", "remove"] {
        cli.fails(&[command]);
        for number in ["0", "3", "-1", "x"] {
            cli.fails(&[command, number]);
        }
    }
    assert_eq!(cli.content(), content);
}

#[test]
fn corrupted_file_is_preserved() {
    let cli = Cli::new("corrupted");
    let content = "[ ] a\nsomething else\n";
    fs::write(cli.file(), content).unwrap();

    cli.fails(&["list"]);
    cli.fails(&["add", "b"]);
    assert_eq!(cli.content(), content);
}

#[test]
fn unreadable_file() {
    let cli = Cli::new("unreadable");
    // A folder in place of the file makes reading fail.
    fs::create_dir(cli.file()).unwrap();
    cli.fails(&["list"]);
}
