fn main() {
    let n: u8 = 250;
    println!("wrapping:   {}", n.wrapping_add(10));
    println!("saturating: {}", n.saturating_add(10));
    println!("checked:    {:?}", n.checked_add(10));

    let small: i32 = 7;
    let large: i64 = 10;
    println!("i64::from:  {}", i64::from(small) + large);
    println!("1000 as u8: {}", 1000_i32 as u8);

    let point = (3, 4.5);
    let (x, y) = point;
    println!("x = {x}, y = {y}");

    let days = [31, 28, 31];
    println!("{} months, the first has {} days", days.len(), days[0]);

    println!("largest i32: {}, largest u64: {}", i32::MAX, u64::MAX);
}
