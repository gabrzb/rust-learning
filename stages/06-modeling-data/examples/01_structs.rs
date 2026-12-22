#[derive(Debug, Clone, PartialEq, Default)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(side: u32) -> Self {
        Self {
            width: side,
            height: side,
        }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn widen(&mut self, extra: u32) {
        self.width += extra;
    }

    fn into_sides(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

struct Meters(f64);
struct Seconds(f64);

fn speed(distance: Meters, time: Seconds) -> f64 {
    distance.0 / time.0
}

fn main() {
    let mut tile = Rectangle::square(3);
    let original = tile.clone();
    tile.widen(2);
    println!("{tile:?} has area {}", tile.area());
    println!("same as before? {}", tile == original);
    println!("sides: {:?}", tile.into_sides());

    let default = Rectangle {
        height: 7,
        ..Rectangle::default()
    };
    println!("{default:#?}");

    println!("{:.2} m/s", speed(Meters(100.0), Seconds(9.58)));
}
