use rand;
use std::time::{Duration, Instant};

use matrices::Matrix;

const TEST_MATRIX_SIZE: usize = 5000;

fn main() {
    let mean = time_mults(20, &mut [0i16; TEST_MATRIX_SIZE], TEST_MATRIX_SIZE);
    println!("Average of 20 trials: {}", mean);
}

fn time_mults(num: usize, v: &mut [i16], size: usize) -> f32 {
    let mut times: Vec<Duration> = Vec::with_capacity(num);

    for i in 0..num {
        let a = random_square_matrix(size, v);
        let b = random_square_matrix(size, v);

        let start = Instant::now();
        let _ = a * b;
        let time = start.elapsed();

        println!("Trial {}: {}s", i, time.as_millis() as f32 / 1e3);
        times.push(time);
    }

    times.iter().fold(0, |acc, d| acc + d.as_micros()) as f32 / (num as f32 * 1e6)
}

fn rand_500_mult() -> Matrix<i64> {
    let a = random_square_matrix(500, &mut [0; 500]);
    let b = random_square_matrix(500, &mut [0; 500]);

    (a * b).unwrap()
}

fn random_square_matrix(size: usize, v: &mut [i16]) -> Matrix<i64> {
    let mut m = Vec::new();
    for _ in 0..size {
        rand::fill(v);
        m.append(&mut v.iter().map(|a| *a as i64).collect());
    }

    Matrix::try_from_vec(m, size, size).unwrap()
}
