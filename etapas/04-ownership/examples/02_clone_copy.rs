#[derive(Clone, Copy, Debug)]
struct Ponto {
    x: i32,
    y: i32,
}

fn main() {
    let a = String::from("rust");
    let mut b = a.clone();
    b.push_str("acean");
    println!("{a} / {b}");

    let x = 5;
    let mut y = x;
    y += 1;
    println!("{x} / {y}");

    let p = Ponto { x: 1, y: 2 };
    let mut q = p;
    q.x = 10;
    println!("{p:?} / {q:?}, soma de q: {}", q.x + q.y);
}
