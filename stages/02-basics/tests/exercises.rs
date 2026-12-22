use s02_basics::*;

#[test]
fn ex1_to_fahrenheit() {
    assert_eq!(to_fahrenheit(0.0), 32.0);
    assert_eq!(to_fahrenheit(100.0), 212.0);
    assert_eq!(to_fahrenheit(-40.0), -40.0);
}

#[test]
fn ex2_average() {
    assert_eq!(average(10, 20), 15);
    assert_eq!(average(1, 2), 1);
    assert_eq!(average(3, 5), 4);
    assert_eq!(average(250, 254), 252);
    assert_eq!(average(255, 255), 255);
}

#[test]
fn ex3_is_leap_year() {
    assert!(is_leap_year(2024));
    assert!(is_leap_year(2000));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2023));
}

#[test]
fn ex4_digit_sum() {
    assert_eq!(digit_sum(0), 0);
    assert_eq!(digit_sum(507), 12);
    assert_eq!(digit_sum(u32::MAX), 57);
}

#[test]
fn ex5_collatz_steps() {
    assert_eq!(collatz_steps(1), 0);
    assert_eq!(collatz_steps(2), 1);
    assert_eq!(collatz_steps(6), 8);
    assert_eq!(collatz_steps(27), 111);
}

#[test]
fn ex6_find_factors() {
    assert_eq!(find_factors(12, 10), (2, 6));
    assert_eq!(find_factors(12, 12), (1, 12));
    assert_eq!(find_factors(49, 10), (7, 7));
    assert_eq!(find_factors(13, 10), (0, 0));
}
