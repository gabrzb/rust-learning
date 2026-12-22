# Project: mini grep

A program that searches for text in a file and shows the lines where it appears, like the `grep` in your terminal. It uses lifetimes to return parts of the file without copying them, and iterators to search and to read the options.

```text
$ minigrep -n rust notes.txt
3:learning rust
8:rust has no null
$ minigrep -i RUST notes.txt
learning rust
Rust 1.0 came out in 2015
rust has no null
```

## Requirements

**Use:** `minigrep [-i] [-n] <pattern> <file>`

1. Show, in the order of the file, each line that contains the pattern.
2. `-i` ignores the difference between upper and lower case, including accented letters.
3. `-n` puts the number of the line in front, starting from 1 and followed by `:`.
4. The options come before the pattern, in any order.
5. An option that doesn't exist, a missing pattern or file, too many arguments, or a file that can't be read are errors. The message goes to the error output and starts with `Error: `.
6. The exit code follows the real `grep`: 0 if it found something, 1 if it found nothing, and 2 if there was an error.

The search is in the library, in a function that knows nothing about the terminal or files:

```rust
pub fn search<'a>(pattern: &str, text: &'a str, ignore_case: bool) -> Vec<Match<'a>>
```

## Where to start

1. Solve `search` in [src/lib.rs](src/lib.rs) with a `for`, until the tests in `tests/search.rs` pass.
2. Rewrite it as an iterator chain. The tests tell you if something broke.
3. Write the options and the output in [src/main.rs](src/main.rs), until the tests in `tests/cli.rs` pass.

```bash
cargo test -p minigrep --test search
cargo test -p minigrep --test cli
cargo run -p minigrep -- -n fn projects/03-mini-grep/src/main.rs
```

## Hints

<details>
<summary>Why only text has 'a</summary>

Each `Match` holds a line that belongs to `text`. The pattern is only used during the search. [Stage 10](../../stages/10-lifetimes/02-annotations-in-functions.md#annotate-only-what-is-related) has a similar case.

</details>

<details>
<summary>Ignoring case without copying the file for good</summary>

`line.to_lowercase()` creates a temporary `String`, which is fine for comparing. What goes into the `Match` is still the original `line`. The pattern only needs to be converted once, before the loop.

</details>

<details>
<summary>Reading the options</summary>

`std::env::args().skip(1)` is an iterator. One way is to keep the options in a struct with two `bool`s, and use a `match` on each argument:

```rust
for arg in args {
    match arg.as_str() {
        "-i" => { /* ... */ }
        "-n" => { /* ... */ }
        option if option.starts_with('-') => { /* error */ }
        _ => { /* pattern or file */ }
    }
}
```

</details>

<details>
<summary>Exit codes other than 0 and 1</summary>

`std::process::ExitCode::from(2)`.

</details>

## Going further

- Accept several files, showing the name of each one before the line.
- `-v`, to show the lines that do **not** contain the pattern, and `-c`, to only count.
- Accept `-in` as `-i -n`, and `--` to end the options, so you can search for a text that starts with a hyphen.
- Read from the standard input when there is no file, so it works after a `|`.
- Read the file line by line with `BufReader`, without loading it whole. What changes in the signature of `search`?

The solution is in [solutions/projects/03-mini-grep](../../solutions/projects/03-mini-grep).
