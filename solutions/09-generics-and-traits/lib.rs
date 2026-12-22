//! Solutions for stage 9.

use std::fmt;
use std::ops::Add;

// `first()?` deals with the empty list and gives the starting point.
pub fn smallest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut smallest = items.first()?;
    for item in items {
        if item < smallest {
            smallest = item;
        }
    }
    Some(smallest)
}

pub fn join<T: fmt::Display>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}

#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

// No bound is needed: storing and returning works with any type.
impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }
}

pub trait Character {
    fn name(&self) -> String;

    fn introduce(&self) -> String {
        format!("I am {}", self.name())
    }
}

pub struct Human {
    pub name: String,
}

pub struct Robot {
    pub id: u32,
}

impl Character for Human {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Character for Robot {
    fn name(&self) -> String {
        format!("robot-{}", self.id)
    }

    fn introduce(&self) -> String {
        format!("UNIT {} ONLINE", self.id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money {
    pub cents: u64,
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money {
            cents: self.cents + other.cents,
        }
    }
}

// `:02` fills with zeros up to two digits.
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "${}.{:02}", self.cents / 100, self.cents % 100)
    }
}

pub fn roll_call(characters: &[Box<dyn Character>]) -> Vec<String> {
    let mut introductions = Vec::new();
    for character in characters {
        introductions.push(character.introduce());
    }
    introductions
}
