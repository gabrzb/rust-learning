use std::env;
use std::fs;
use std::process::ExitCode;

use minigrep::search;

const USAGE: &str = "usage: minigrep [-i] [-n] <pattern> <file>";

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::from(2)
        }
    }
}

struct Config {
    pattern: String,
    file: String,
    ignore_case: bool,
    show_numbers: bool,
}

impl Config {
    // Receiving any iterator of `String` lets this work without a real
    // command line.
    fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut ignore_case = false;
        let mut show_numbers = false;
        let mut others = Vec::new();

        for arg in args {
            match arg.as_str() {
                // After the pattern, a hyphen is just part of the file name.
                _ if !others.is_empty() => others.push(arg),
                "-i" => ignore_case = true,
                "-n" => show_numbers = true,
                option if option.starts_with('-') => {
                    return Err(format!("unknown option {option}\n{USAGE}"));
                }
                _ => others.push(arg),
            }
        }

        // Turning the `Vec` into an array only works if the size is exact.
        let [pattern, file] = others.try_into().map_err(|_| USAGE.to_string())?;
        Ok(Self {
            pattern,
            file,
            ignore_case,
            show_numbers,
        })
    }
}

/// Returns whether anything was found. All the errors here are only shown to
/// the user, so a `String` is enough.
fn run(args: impl Iterator<Item = String>) -> Result<bool, String> {
    let config = Config::parse(args)?;
    let text = fs::read_to_string(&config.file)
        .map_err(|error| format!("couldn't read {}: {error}", config.file))?;

    let matches = search(&config.pattern, &text, config.ignore_case);
    // shortcut: `println!` panics if the reader closes early, as in `| head -1`,
    // use `writeln!` and handle the error when that matters.
    for found in &matches {
        if config.show_numbers {
            println!("{}:{}", found.number, found.line);
        } else {
            println!("{}", found.line);
        }
    }

    Ok(!matches.is_empty())
}
