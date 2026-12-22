//! Exercises on generics and traits. Replace each `todo!()` with your solution.
#![allow(unused_variables)] // the parameters are only used once you solve them

use std::fmt;
use std::ops::Add;

/// Exercise 1: return the smallest item, or `None` if the list is empty.
/// On a tie, the first one wins. The signature is missing a bound.
pub fn smallest<T>(items: &[T]) -> Option<&T> {
    todo!()
}

/// Exercise 2: join the items as text, with `separator` between them.
/// The signature is missing a bound.
pub fn join<T>(items: &[T], separator: &str) -> String {
    todo!()
}

/// Exercise 3: a stack, where the last one in is the first one out.
#[derive(Debug, Default)]
pub struct Stack<T> {
    #[allow(dead_code)] // remove after solving
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn push(&mut self, item: T) {
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// Look at the top without taking it out.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
}

/// Exercise 4: `introduce` has a default, `I am <name>`. The robot replaces it
/// with `UNIT <id> ONLINE`, and its name is `robot-<id>`.
pub trait Character {
    fn name(&self) -> String;

    fn introduce(&self) -> String {
        todo!()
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
        todo!()
    }
}

// The replacement for `introduce` is missing here.
impl Character for Robot {
    fn name(&self) -> String {
        todo!()
    }
}

/// Exercise 5: amounts of money in cents. Adding results in another `Money`,
/// and 1205 cents are shown as `$12.05`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money {
    pub cents: u64,
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        todo!()
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

/// Exercise 6: gather the introductions of all the characters, in order.
pub fn roll_call(characters: &[Box<dyn Character>]) -> Vec<String> {
    todo!()
}
