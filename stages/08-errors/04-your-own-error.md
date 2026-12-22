# Your own error type

If the caller needs to react differently to each failure, the error should be an enum:

```rust
#[derive(Debug)]
enum ConfigError {
    MissingPort,
    BadPort(std::num::ParseIntError),
}
```

Each variant is a way to fail and carries what explains it.

## Converting with From

A function that returns `ConfigError` can't use `?` on a `parse` yet:

```text
error[E0277]: `?` couldn't convert the error to `ConfigError`
 --> no_from.rs:7:35
  |
6 | fn port(text: &str) -> Result<u16, ConfigError> {
  |                        ------------------------ expected `ConfigError` because of this
7 |     let port = text.parse::<u16>()?;
  |                     --------------^ the trait `From<ParseIntError>` is not implemented for `ConfigError`
  |                     |
  |                     this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
```

The message names the missing piece. `?` converts the error through the `From` trait, and you need to say how:

```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingPort,
    BadPort(ParseIntError),
}

impl From<ParseIntError> for ConfigError {
    fn from(error: ParseIntError) -> Self {
        ConfigError::BadPort(error)
    }
}

fn read_port(line: &str) -> Result<u16, ConfigError> {
    let text = line.strip_prefix("port=").ok_or(ConfigError::MissingPort)?;
    Ok(text.parse()?)
}

println!("{:?}", read_port("port=8080")); // Ok(8080)
println!("{:?}", read_port("host=x"));    // Err(MissingPort)
println!("{}", read_port("port=x").is_err()); // true
```

`From` suits cases where the same original error always becomes the same variant. If the meaning depends on where it happened, use `map_err` at each point.

## A message for people

`Debug` is for whoever programs. The text for the user comes from `Display`, the trait behind `{}`:

```rust
use std::fmt;

#[derive(Debug)]
enum ConfigError {
    MissingPort,
    BadPort(std::num::ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::MissingPort => write!(f, "the port is missing"),
            ConfigError::BadPort(e) => write!(f, "invalid port: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

println!("{}", ConfigError::MissingPort); // the port is missing
```

`impl Error` has an empty body because its methods already come with a default. With it, your type fits in a `Box<dyn Error>` and works with the rest of the ecosystem.

## Which one to use

| Situation | Error |
|---|---|
| experiment or script | `Box<dyn Error>` |
| the caller will only show it | `String` or `Box<dyn Error>` |
| the caller will react to it, or it is a library | your own enum |

Two crates are common in real projects: `thiserror` writes the `Display` and `From` above for you, and `anyhow` offers a more complete `Box<dyn Error>`. It is worth writing them by hand a few times first to know what they do.

```bash
cargo run -p s08-errors --example 04_own_error
```

Now, the [exercises](README.md#exercises).
