# Result

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

It works like `Option`, with one addition: when there is no value, there is an explanation of type `E`.

```rust
use std::fs;

match fs::read_to_string("notes.txt") {
    Ok(text) => println!("{} bytes", text.len()),
    Err(error) => println!("couldn't read it: {error}"),
}
```

If the file doesn't exist, it prints `couldn't read it: No such file or directory (os error 2)`.

## Returning a Result

```rust
fn withdraw(balance: u32, amount: u32) -> Result<u32, String> {
    if amount > balance {
        return Err(format!("{} short", amount - balance));
    }
    Ok(balance - amount)
}

println!("{:?}", withdraw(100, 30));  // Ok(70)
println!("{:?}", withdraw(100, 130)); // Err("30 short")
```

A `String` as the error is enough for small programs. Its limit is that whoever receives it can only show it, since there is no safe way to tell one failure from another. The last note solves that.

## Ignoring it takes effort

Calling a function that returns `Result` and doing nothing with it produces a warning: `unused Result that must be used`. If ignoring is a decision, write it: `let _ = fs::remove_file("cache.tmp");`.

## Useful methods

Those of `Option` exist here too: `map`, `unwrap_or`, `is_ok`. A few are specific to handling errors:

```rust
let good: Result<i32, _> = "42".parse::<i32>();
let bad = "4x2".parse::<i32>();

// changes the error and keeps the value
println!("{:?}", bad.clone().map_err(|e| format!("bad number: {e}")));

// Result -> Option: throws the error away
println!("{:?} {:?}", good.ok(), bad.ok());

// Option -> Result: gives an explanation to what is missing
let first = "".chars().next().ok_or("empty text");
println!("{first:?}");
```

```text
Err("bad number: invalid digit found in string")
Some(42) None
Err("empty text")
```

## Handling by type of error

The error is a value, so `match` can look inside it:

```rust
use std::{fs, io::ErrorKind};

let text = match fs::read_to_string("notes.txt") {
    Ok(text) => text,
    Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
    Err(e) => panic!("disk problem: {e}"),
};
println!("{text:?}");
```

Here a missing file is normal and becomes an empty text. Any other failure still shows up.

```bash
cargo run -p s08-errors --example 02_result
```

Next: [The ? operator](03-question-mark.md)
