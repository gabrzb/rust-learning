use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "v{}.{}", self.major, self.minor)
    }
}

impl From<(u32, u32)> for Version {
    fn from((major, minor): (u32, u32)) -> Self {
        Version { major, minor }
    }
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn main() {
    let mut versions = [(1, 9), (0, 12), (1, 2)].map(Version::from);
    versions.sort();
    for version in versions {
        println!("{version}");
    }

    let text: String = versions[0].to_string(); // comes from `Display`
    let version: Version = (2, 0).into(); // comes from `From`
    println!("{text} < {version}: {}", versions[0] < version);

    println!("{:?}", Point { x: 1, y: 2 } + Point { x: 10, y: 20 });

    let mut decimals = vec![2.5, -1.0, 0.3];
    decimals.sort_by(f64::total_cmp);
    println!("{decimals:?}");
}
