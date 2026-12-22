fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut largest = &items[0];
    for item in items {
        if item > largest {
            largest = item;
        }
    }
    largest
}

#[derive(Debug)]
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A, B> {
    fn swap(self) -> Pair<B, A> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// This method only exists when both are `f64`.
impl Pair<f64, f64> {
    fn sum(&self) -> f64 {
        self.first + self.second
    }
}

fn main() {
    println!("{}", largest(&[3, 8, 5]));
    println!("{}", largest(&[1.5, 0.5]));
    println!("{}", largest(&["b", "c", "a"]));

    let pair = Pair {
        first: 1,
        second: "one",
    };
    println!("{:?}", pair.swap());

    let numbers = Pair {
        first: 1.5,
        second: 2.0,
    };
    println!("{}", numbers.sum());
}
