use std::f64::consts::PI;

trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Square(f64);

impl Shape for Circle {
    fn name(&self) -> String {
        String::from("circle")
    }

    fn area(&self) -> f64 {
        PI * self.0 * self.0
    }
}

impl Shape for Square {
    fn name(&self) -> String {
        String::from("square")
    }

    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

// One version of this function for each type used.
fn print_static(shape: &impl Shape) {
    println!("{}: {:.2}", shape.name(), shape.area());
}

// A single version, which finds the methods in the vtable.
fn print_dynamic(shape: &dyn Shape) {
    println!("{}: {:.2}", shape.name(), shape.area());
}

fn main() {
    print_static(&Circle(1.0));
    print_dynamic(&Square(2.0));

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    for shape in &shapes {
        print_dynamic(shape.as_ref());
    }

    println!("&Circle takes    {} bytes", size_of::<&Circle>());
    println!("&dyn Shape takes {} bytes", size_of::<&dyn Shape>());
}
