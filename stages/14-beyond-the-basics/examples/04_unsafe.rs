fn halves(items: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let length = items.len();
    let middle = length / 2;
    let start = items.as_mut_ptr();
    // SAFETY: `middle <= length`, so both parts are inside the slice, and they
    // don't overlap. `items` stays borrowed while the result exists.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, middle),
            std::slice::from_raw_parts_mut(start.add(middle), length - middle),
        )
    }
}

unsafe extern "C" {
    safe fn sqrt(x: f64) -> f64;
}

fn main() {
    let mut numbers = [1, 2, 3, 4, 5];
    let (left, right) = halves(&mut numbers);
    left[0] = right[2];
    println!("{numbers:?}");

    let mut n = 1;
    let p = &raw mut n;
    // SAFETY: `p` points to `n`, which is alive and not used by anyone else.
    unsafe { *p += 1 };
    println!("{n}");

    println!("{}", sqrt(9.0));
}
