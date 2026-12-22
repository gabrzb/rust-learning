macro_rules! list {
    ($($item:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut items = Vec::new();
        $(items.push($item);)*
        items
    }};
}

macro_rules! square {
    ($x:expr) => {{
        let value = $x;
        value * value
    }};
}

macro_rules! describe {
    ($($t:ty),*) => {
        $(println!("{} takes {} bytes", stringify!($t), size_of::<$t>());)*
    };
}

fn main() {
    println!("{:?}", list!["a", "b"]);

    let value = 10; // not the same `value` as in the macro
    println!("{} {}", square!(value + 1), value);

    describe!(u8, u32, String);
}
