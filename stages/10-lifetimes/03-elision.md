# Elision

In stage 5 you wrote `fn first_word(text: &str) -> &str` without any annotation. The lifetime was there, and the compiler filled it in.

It follows three rules, known as **elision**:

1. Each parameter that is a reference gets its own lifetime.
2. If there is only one lifetime among the parameters, the result gets it.
3. If one of the parameters is `&self` or `&mut self`, the result gets the lifetime of `self`.

If the result is still undefined after that, error E0106 appears.

| You write | The compiler reads |
|---|---|
| `fn f(x: &str) -> &str` | `fn f<'a>(x: &'a str) -> &'a str` |
| `fn f(x: &str, y: &str)` | `fn f<'a, 'b>(x: &'a str, y: &'b str)` |
| `fn f(&self, x: &str) -> &str` | `fn f<'a, 'b>(&'a self, x: &'b str) -> &'a str` |
| `fn f(x: &str, y: &str) -> &str` | error: it can't choose |

These aren't guesses about the body. They are fixed rules applied to the signature.

## When the rule picks the wrong one

The third rule assumes that the result comes from `self`. If it comes from another parameter, you have to say so:

```rust
struct Dictionary {
    entries: Vec<(String, String)>,
}

impl Dictionary {
    // The result may be `word` itself, so elision doesn't work here.
    fn translate<'a>(&'a self, word: &'a str) -> &'a str {
        for (from, to) in &self.entries {
            if from == word {
                return to;
            }
        }
        word
    }
}

let entries = vec![(String::from("gato"), String::from("cat"))];
let dictionary = Dictionary { entries };
println!("{} {}", dictionary.translate("gato"), dictionary.translate("bus")); // cat bus
```

Without the annotations, the compiler answers `lifetime may not live long enough`: the signature promises something that comes from `self`, and the last line returns `word`.

Next: [Structs and 'static](04-structs-and-static.md)
