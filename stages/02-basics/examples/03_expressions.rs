fn area(width: f64, height: f64) -> f64 {
    width * height
}

fn shipping(total: u32) -> u32 {
    if total >= 100 {
        return 0;
    }

    15
}

fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y = {y}");

    println!("area = {}", area(2.0, 3.5));
    println!("shipping: {} and {}", shipping(40), shipping(150));
}
