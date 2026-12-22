//! Solutions for stage 6.

#[derive(Debug, Default)]
pub struct Account {
    balance: u32,
}

impl Account {
    pub fn balance(&self) -> u32 {
        self.balance
    }

    pub fn deposit(&mut self, amount: u32) {
        self.balance += amount;
    }

    // `self.balance.checked_sub(amount)` does the check and the subtraction
    // together, and is another good answer.
    pub fn withdraw(&mut self, amount: u32) -> Option<u32> {
        if amount > self.balance {
            return None;
        }
        self.balance -= amount;
        Some(self.balance)
    }
}

pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Square(f64),
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Square(side) => side * side,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Green,
    Yellow,
    Red,
}

impl Light {
    pub fn next(self) -> Self {
        match self {
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
            Light::Red => Light::Green,
        }
    }
}

// The order of the arms doesn't matter here, because the ranges don't overlap.
pub fn grade(score: u32) -> Option<char> {
    match score {
        90..=100 => Some('A'),
        80..=89 => Some('B'),
        70..=79 => Some('C'),
        0..=69 => Some('F'),
        _ => None,
    }
}

pub fn full_name(first: &str, middle: Option<&str>, last: &str) -> String {
    match middle {
        Some(middle) => format!("{first} {middle} {last}"),
        None => format!("{first} {last}"),
    }
}

#[derive(Debug, PartialEq)]
pub enum Command {
    List,
    Add(String),
    Done(usize),
}

impl Command {
    pub fn parse(line: &str) -> Option<Command> {
        if line == "list" {
            return Some(Command::List);
        }

        // Short for `let Some((name, rest)) = ... else { return None; };`.
        // Stage 8 explains the `?`.
        let (name, rest) = line.split_once(' ')?;

        match name {
            "add" if !rest.is_empty() => Some(Command::Add(rest.to_string())),
            // `map` receives the variant itself, which works as a function.
            "done" => rest.parse().ok().map(Command::Done),
            _ => None,
        }
    }
}
