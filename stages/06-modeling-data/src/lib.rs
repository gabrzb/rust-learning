//! Data modeling exercises. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

/// Exercise 1: a bank account. The balance is private: only the methods of
/// `Account` can touch it.
#[derive(Debug, Default)]
pub struct Account {
    #[allow(dead_code)] // remove after solving
    balance: u32,
}

impl Account {
    pub fn balance(&self) -> u32 {
        todo!()
    }

    pub fn deposit(&mut self, amount: u32) {
        todo!()
    }

    /// Take out `amount` and return the new balance. If there isn't enough
    /// money, return `None` and change nothing.
    pub fn withdraw(&mut self, amount: u32) -> Option<u32> {
        todo!()
    }
}

/// Exercise 2: return the area of each shape. For the circle, use
/// `std::f64::consts::PI`.
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Square(f64),
}

impl Shape {
    pub fn area(&self) -> f64 {
        todo!()
    }
}

/// Exercise 3: green goes to yellow, yellow to red, and red to green.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Green,
    Yellow,
    Red,
}

impl Light {
    pub fn next(self) -> Self {
        todo!()
    }
}

/// Exercise 4: from 90 up, 'A'; from 80, 'B'; from 70, 'C'; below that, 'F'.
/// Above 100, `None`.
pub fn grade(score: u32) -> Option<char> {
    todo!()
}

/// Exercise 5: join the names with spaces. Not everyone has a middle name.
pub fn full_name(first: &str, middle: Option<&str>, last: &str) -> String {
    todo!()
}

/// Exercise 6: turn a line into a command.
///
/// - `list` becomes `List`
/// - `add buy milk` becomes `Add("buy milk")`
/// - `done 3` becomes `Done(3)`
///
/// Anything else is `None`, including `add` without text and `done` without a
/// valid number. `line.split_once(' ')` returns an `Option` with the two sides
/// of the first space, and `text.parse().ok()` turns the text into an
/// `Option` with the number.
#[derive(Debug, PartialEq)]
pub enum Command {
    List,
    Add(String),
    Done(usize),
}

impl Command {
    pub fn parse(line: &str) -> Option<Command> {
        todo!()
    }
}
