//! Prints how many seconds a fixed piece of work takes, so that test-times.py can allow for the
//! machine's speed: hashing and float arithmetic, which is most of what the slow tests do.
use std::collections::HashMap;
use std::time::Instant;

fn main() {
    let start = Instant::now();
    let mut squares: HashMap<u32, f32> = HashMap::new();
    let (mut n, mut sum) = (1u32, 0.0f32);
    for i in 0..24_000_000u32 {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let height = squares.entry(n >> 18).or_insert(0.0);
        *height = (*height * 0.5 + (i as f32).sqrt()).sin();
        sum += *height;
    }
    assert!(sum.is_finite());
    println!("{:.4}", start.elapsed().as_secs_f64());
}
