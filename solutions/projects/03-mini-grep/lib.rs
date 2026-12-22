/// A line that contains the pattern.
#[derive(Debug, PartialEq)]
pub struct Match<'a> {
    /// Position in the text, starting from 1.
    pub number: usize,
    pub line: &'a str,
}

/// Find the lines of `text` that contain `pattern`.
pub fn search<'a>(pattern: &str, text: &'a str, ignore_case: bool) -> Vec<Match<'a>> {
    let lowercase = pattern.to_lowercase();
    let fits = |line: &str| {
        if ignore_case {
            line.to_lowercase().contains(&lowercase)
        } else {
            line.contains(pattern)
        }
    };

    text.lines()
        .enumerate()
        .filter(|(_, line)| fits(line))
        .map(|(i, line)| Match {
            number: i + 1,
            line,
        })
        .collect()
}
