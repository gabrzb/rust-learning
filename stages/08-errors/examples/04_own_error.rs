use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingPort,
    BadPort(ParseIntError),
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

impl From<ParseIntError> for ConfigError {
    fn from(error: ParseIntError) -> Self {
        ConfigError::BadPort(error)
    }
}

fn read_port(line: &str) -> Result<u16, ConfigError> {
    let text = line.strip_prefix("port=").ok_or(ConfigError::MissingPort)?;
    Ok(text.parse()?)
}

fn main() {
    for line in ["port=8080", "host=x", "port=x", "port=70000"] {
        match read_port(line) {
            Ok(port) => println!("{line}: port {port}"),
            // Reacting to a specific failure is what the enum makes possible.
            Err(ConfigError::MissingPort) => println!("{line}: using the default, 3000"),
            Err(e) => println!("{line}: {e}"),
        }
    }
}
