use std::time::{Duration, Instant};

use matrices::Matrix;

fn main() {
    let mut times: Vec<Duration> = Vec::new();

    for i in 0..20 {
        let a: Matrix<f32> = Matrix::square(1000);
        let b: Matrix<f32> = Matrix::square(1000);

        let start = Instant::now();

        let _ = a * b;

        let end = Instant::now();

        let time = end - start;
        times.push(time);
        println!("Run {} completed in {}ms", i, time.as_micros());
    }
    println!("\nAll times done:\n");

    let l = times.len() as u128;
    let mean = times
        .iter()
        .fold(Duration::ZERO, |acc, d| acc + *d)
        .as_micros()
        / l;

    println!("Mean: {}ms", mean)
}
