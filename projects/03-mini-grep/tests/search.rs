use minigrep::{Match, search};

const TEXT: &str = "Rust is fast\nlearning rust\n\nÉpoque\n";

fn numbers(pattern: &str, ignore_case: bool) -> Vec<usize> {
    let matches = search(pattern, TEXT, ignore_case);
    matches.iter().map(|m| m.number).collect()
}

#[test]
fn finds_line_and_number() {
    assert_eq!(
        search("rust", TEXT, false),
        [Match {
            number: 2,
            line: "learning rust"
        }]
    );
}

#[test]
fn ignores_case_and_keeps_the_original_line() {
    assert_eq!(numbers("RUST", true), [1, 2]);
    assert_eq!(search("RUST", TEXT, true)[0].line, "Rust is fast");
    assert_eq!(numbers("époque", true), [4]);
}

#[test]
fn nothing_found() {
    assert!(numbers("java", true).is_empty());
    assert!(search("a", "", false).is_empty());
}

#[test]
fn empty_pattern_fits_every_line() {
    assert_eq!(numbers("", false), [1, 2, 3, 4]);
}

#[test]
fn result_outlives_the_pattern() {
    let matches = {
        let pattern = String::from("fast");
        search(&pattern, TEXT, false)
    };
    assert_eq!(matches[0].line, "Rust is fast");
}
