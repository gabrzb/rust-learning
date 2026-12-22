//! Exercise 6: a stock of products. Nobody outside this module can see how it
//! is stored, so the rule "no product is left with zero units" only has to be
//! guaranteed here.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Inventory {
    #[allow(dead_code)] // remove after solving
    items: HashMap<String, u32>,
}

impl Inventory {
    /// Add `quantity` units of a product. Adding zero changes nothing.
    pub fn add(&mut self, product: &str, quantity: u32) {
        todo!()
    }

    /// How many units there are. A product that doesn't exist has zero.
    pub fn quantity(&self, product: &str) -> u32 {
        todo!()
    }

    /// Remove units and return `true`. If there aren't enough, return `false`
    /// and change nothing. A product that reaches zero leaves the map.
    pub fn remove(&mut self, product: &str, quantity: u32) -> bool {
        todo!()
    }

    /// How many different products there are.
    pub fn product_count(&self) -> usize {
        todo!()
    }
}
