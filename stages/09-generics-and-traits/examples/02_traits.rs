trait Summary {
    fn title(&self) -> String;

    fn summary(&self) -> String {
        format!("{}...", self.title())
    }
}

struct Article {
    headline: String,
}

struct Message {
    from: String,
    text: String,
}

impl Summary for Article {
    fn title(&self) -> String {
        self.headline.clone()
    }
}

impl Summary for Message {
    fn title(&self) -> String {
        format!("Message from {}", self.from)
    }

    fn summary(&self) -> String {
        format!("{}: {}", self.from, self.text)
    }
}

fn notify<T: Summary>(item: &T) {
    println!("NEW: {} ({})", item.title(), item.summary());
}

fn main() {
    notify(&Article {
        headline: String::from("Rust 1.0"),
    });
    notify(&Message {
        from: String::from("Ana"),
        text: String::from("hi"),
    });
}
