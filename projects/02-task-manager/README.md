# Project: task manager

A command-line program that keeps a to-do list in a text file. It brings together stages 1 to 8: enums for the commands, a `Vec` of structs for the tasks, modules to separate responsibilities, and an error type of your own.

```text
$ tasks add buy milk
Added: buy milk
$ tasks add call Ana
Added: call Ana
$ tasks done 1
Done: buy milk
$ tasks list
1. [x] buy milk
2. [ ] call Ana
$ tasks remove 7
Error: there is no task 7
```

During development, call it through Cargo. Whatever comes after `--` goes to your program:

```bash
cargo run -p tasks -- add buy milk
```

## Requirements

**Commands**

1. `add <text>` creates a task at the end of the list. The text may have several words.
2. `list` shows the tasks numbered from 1, or `No tasks.`.
3. `done <number>` marks a task as finished.
4. `remove <number>` deletes a task, and the following ones move up.

**File**

5. The tasks go to `tasks.txt` in the current folder. If the `TASKS_FILE` environment variable exists, its value is used as the path. The tests depend on this.
6. Each line is a task: `[ ] buy milk` or `[x] buy milk`.
7. A file that doesn't exist is an empty list, not an error.

**Errors**

8. Every error goes to the error output, starting with `Error: `, and the program exits with code 1. It never panics.
9. These are errors: a missing or unknown command, `add` without text or with a line break in it, a number that is invalid or that no task has, a line in the file that doesn't follow the format, and any failure to read or write.
10. When there is an error, the file stays as it was.

## Where to start

The project comes with an empty `main.rs` and complete tests, which run your program from the outside. The internal organization is up to you.

```bash
cargo test -p tasks
cargo test -p tasks add   # only the tests with "add" in the name
```

One order that works:

1. A `Task` struct and the `add` and `list` commands, saving to the file and using `unwrap` for the errors.
2. `done` and `remove`.
3. An `Error` enum with `Display`, and `Result` in place of each `unwrap`.
4. Division into modules, once `main.rs` starts to get long.

## Hints

<details>
<summary>Reading the arguments</summary>

```rust
let args: Vec<String> = std::env::args().skip(1).collect();
```

`skip(1)` ignores the program's own name. `args[1..].join(" ")` puts the text of the task back together.

</details>

<details>
<summary>Exiting with code 1 without panicking</summary>

`main` can return `std::process::ExitCode`. Leave all the work to a function that returns `Result`, and let `main` only show the outcome:

```rust
use std::process::ExitCode;

fn run(args: &[String]) -> Result<String, Error> { /* ... */ }

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
```

</details>

<details>
<summary>Telling a missing file from another failure</summary>

The [Result](../../stages/08-errors/02-result.md#handling-by-type-of-error) note has an example with `ErrorKind::NotFound`.

</details>

<details>
<summary>Reading each line of the file</summary>

`line.strip_prefix("[x] ")` returns `Some` with the rest of the text if the line starts that way.

</details>

<details>
<summary>From the number typed to the index</summary>

The user counts from 1 and the `Vec` from 0. `0 - 1` in a `usize` overflows, so check for zero before subtracting, or use `checked_sub`.

</details>

## Going further

- `list --pending`, to show only the unfinished ones.
- Saving to a temporary file and then renaming it, so a power cut in the middle of the write doesn't lose the list.
- Priorities or due dates. How do you keep reading the old files?

The solution is in [solutions/projects/02-task-manager](../../solutions/projects/02-task-manager).
