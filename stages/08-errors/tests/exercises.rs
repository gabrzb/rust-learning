use s08_errors::*;
use std::fs;
use std::io::ErrorKind;

#[test]
fn ex1_divide() {
    assert_eq!(divide(7, 2), Ok(3));
    assert_eq!(divide(1, 0), Err("division by zero".into()));
    assert_eq!(divide(i32::MIN, -1), Err("the result doesn't fit".into()));
}

#[test]
fn ex2_parse_point() {
    assert_eq!(parse_point("3,4"), Ok((3, 4)));
    assert_eq!(parse_point(" -1 , 20 "), Ok((-1, 20)));
    assert_eq!(parse_point("34"), Err("missing comma".into()));
    assert_eq!(parse_point("3, x"), Err("invalid number: x".into()));
    assert_eq!(parse_point("a,b"), Err("invalid number: a".into()));
}

#[test]
fn ex3_sum_lines() {
    assert_eq!(sum_lines("1\n2\n\n  \n3\n"), Ok(6));
    assert_eq!(sum_lines(""), Ok(0));
    assert_eq!(sum_lines("1\nx\n3"), Err("x".parse::<i32>().unwrap_err()));
}

#[test]
fn ex4_parse_port() {
    assert_eq!(parse_port("8080"), Ok(8080));
    assert_eq!(parse_port("1024"), Ok(1024));
    assert_eq!(parse_port("80"), Err(PortError::Reserved(80)));
    assert!(matches!(parse_port("70000"), Err(PortError::Invalid(_))));

    assert_eq!(PortError::Reserved(80).to_string(), "port 80 is reserved");
    assert_eq!(
        parse_port("x").unwrap_err().to_string(),
        "invalid port: invalid digit found in string"
    );
}

#[test]
fn ex5_read_total() {
    let file = std::env::temp_dir().join(format!("s08-{}.txt", std::process::id()));

    fs::write(&file, "10\n20\n").unwrap();
    let good = read_total(&file);
    fs::write(&file, "10\nten\n").unwrap();
    let bad = read_total(&file);
    fs::remove_file(&file).unwrap();
    let missing = read_total(&file);

    assert!(matches!(good, Ok(30)), "{good:?}");
    assert!(matches!(bad, Err(TotalError::Parse(_))), "{bad:?}");
    match missing {
        Err(TotalError::Io(e)) => assert_eq!(e.kind(), ErrorKind::NotFound),
        other => panic!("expected an Io error, got {other:?}"),
    }
}
