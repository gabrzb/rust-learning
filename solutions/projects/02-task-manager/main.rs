mod error;
mod store;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use error::Error;
use store::Task;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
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

fn run(args: &[String]) -> Result<String, Error> {
    let command = Command::parse(args)?;
    let path = PathBuf::from(env::var_os("TASKS_FILE").unwrap_or("tasks.txt".into()));
    let mut tasks = store::load(&path)?;

    // Every check happens before `save`, so an error never changes the file.
    let message = match command {
        Command::List => return Ok(format_list(&tasks)),
        Command::Add(text) => {
            let message = format!("Added: {text}");
            tasks.push(Task { text, done: false });
            message
        }
        Command::Done(number) => {
            let index = index_of(number, &tasks)?;
            tasks[index].done = true;
            format!("Done: {}", tasks[index].text)
        }
        Command::Remove(number) => {
            let index = index_of(number, &tasks)?;
            format!("Removed: {}", tasks.remove(index).text)
        }
    };

    store::save(&path, &tasks)?;
    Ok(message)
}

enum Command {
    List,
    Add(String),
    Done(usize),
    Remove(usize),
}

impl Command {
    fn parse(args: &[String]) -> Result<Self, Error> {
        let name = args.first().ok_or(Error::MissingCommand)?;
        let rest = args[1..].join(" ");

        match name.as_str() {
            "list" => Ok(Command::List),
            "add" => {
                let text = rest.trim();
                if text.is_empty() {
                    return Err(Error::EmptyText);
                }
                // A line break would turn one task into two in the file.
                if text.contains(['\n', '\r']) {
                    return Err(Error::LineBreak);
                }
                Ok(Command::Add(text.to_string()))
            }
            "done" => Ok(Command::Done(parse_number(&rest)?)),
            "remove" => Ok(Command::Remove(parse_number(&rest)?)),
            _ => Err(Error::UnknownCommand(name.clone())),
        }
    }
}

fn parse_number(text: &str) -> Result<usize, Error> {
    text.parse()
        .map_err(|_| Error::InvalidNumber(text.to_string()))
}

/// The user counts from 1, and the `Vec` from 0.
fn index_of(number: usize, tasks: &[Task]) -> Result<usize, Error> {
    if number == 0 || number > tasks.len() {
        return Err(Error::NoSuchTask(number));
    }
    Ok(number - 1)
}

fn format_list(tasks: &[Task]) -> String {
    if tasks.is_empty() {
        return String::from("No tasks.");
    }

    let mut lines = Vec::new();
    for (i, task) in tasks.iter().enumerate() {
        lines.push(format!("{}. {task}", i + 1));
    }
    lines.join("\n")
}
