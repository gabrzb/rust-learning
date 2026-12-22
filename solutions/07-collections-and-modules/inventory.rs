use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Inventory {
    items: HashMap<String, u32>,
}

impl Inventory {
    pub fn add(&mut self, product: &str, quantity: u32) {
        if quantity > 0 {
            *self.items.entry(product.to_string()).or_insert(0) += quantity;
        }
    }

    // `get` returns `Option<&u32>`, and `copied` turns it into `Option<u32>`.
    pub fn quantity(&self, product: &str) -> u32 {
        self.items.get(product).copied().unwrap_or(0)
    }

    pub fn remove(&mut self, product: &str, quantity: u32) -> bool {
        let current = self.quantity(product);
        if quantity > current {
            return false;
        }

        if quantity == current {
            self.items.remove(product);
        } else {
            self.items.insert(product.to_string(), current - quantity);
        }
        true
    }

    pub fn product_count(&self) -> usize {
        self.items.len()
    }
}
