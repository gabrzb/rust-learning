struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

fn main() {
    let numbers = [10, 20];
    let mut iter = numbers.iter();
    println!("{:?} {:?} {:?}", iter.next(), iter.next(), iter.next());

    let result: Vec<i32> = [1, 2, 3, 4]
        .iter()
        .map(|n| {
            print!("map({n}) ");
            n * n
        })
        .filter(|n| {
            print!("filter({n}) ");
            n % 2 == 0
        })
        .collect();
    println!("{result:?}");

    for n in Countdown(3) {
        println!("{n}...");
    }
    println!("sum: {}", Countdown(4).sum::<u32>());
}
