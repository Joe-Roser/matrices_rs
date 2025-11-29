use std::time::{Duration, Instant};

use matrices::Matrix;
use rand;

fn main() {
    let mean = time_mults(20, &mut [0i16; 500 * 500], 500);
    println!("Average of 20 trials: {}", mean);
}

fn time_mults(num: usize, v: &mut [i16], size: usize) -> f32 {
    let mut times: Vec<Duration> = Vec::with_capacity(num);

    for i in 0..num {
        rand::fill(v);
        let a = Matrix::try_from_vec(v.iter().map(|a| *a as i64).collect(), size, size).unwrap();

        rand::fill(v);
        let b = Matrix::try_from_vec(v.iter().map(|a| *a as i64).collect(), size, size).unwrap();

        let start = Instant::now();
        let _ = a * b;
        let time = start.elapsed();

        println!("Trial {}: {}s", i, time.as_millis() as f32 / 1e3);
        times.push(time);
    }

    times.iter().fold(0, |acc, d| acc + d.as_micros()) as f32 / (num as f32 * 1e6)
}

fn random_multiplication() {
    let mut v: [i16; 500 * 500] = [0; 500 * 500];
    rand::fill(&mut v);
    let a = Matrix::try_from_vec(v.iter().map(|a| *a as i64).collect(), 500, 500).unwrap();

    rand::fill(&mut v);
    let b = Matrix::try_from_vec(v.iter().map(|a| *a as i64).collect(), 500, 500).unwrap();

    let _ = a * b;
}
