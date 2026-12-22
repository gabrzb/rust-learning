struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn first_sentence(source: &'a str) -> Self {
        let end = source.find('.').unwrap_or(source.len());
        Self {
            text: &source[..end],
        }
    }

    // Try it with `-> &str` and see what happens to `sentence` in `main`.
    fn text(&self) -> &'a str {
        self.text
    }
}

fn main() {
    let book = String::from("Call me Ishmael. Some years ago...");

    let sentence;
    {
        let excerpt = Excerpt::first_sentence(&book);
        sentence = excerpt.text();
    }

    println!("{sentence}");
    println!("same address: {}", sentence.as_ptr() == book.as_ptr());
}
