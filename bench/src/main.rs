//! The Rust half of the blast/burst comparison.
//!
//! It must match `blood/main.blood` exactly: same sizes, same reps, same input
//! values, same timing shape, same GFLOP/s formula. Anything else is not a
//! comparison.
//!
//! Run: cargo run --release

use burst::kernels::{matmul, matmul_naive};
use std::time::Instant;

/// Same deterministic values as the Blood side's `fill`.
fn fill(n: usize, step: f32, base: f32) -> Vec<f32> {
    (0..n).map(|i| base + ((i % 17) as f32) * step).collect()
}

fn bench(label: &str, s: usize, reps: usize, f: impl Fn() -> Vec<f32>) {
    let warm = f();
    std::hint::black_box(warm[0]);
    let t0 = Instant::now();
    for _ in 0..reps {
        std::hint::black_box(f()[0]);
    }
    let secs = t0.elapsed().as_secs_f64() / reps as f64;
    let gf = 2.0 * (s as f64).powi(3) / secs / 1e9;
    println!("  {label:<18} {s:>5}   {secs:>14.10}   {gf:>8.3}");
}

fn main() {
    println!("burst (Rust) matmul, square, f32");
    println!("  {:<18} {:>5}   {:>14}   {:>8}", "kernel", "size", "seconds", "GFLOP/s");
    for &s in &[128usize, 256, 512] {
        let a = fill(s * s, 0.37, -1.1);
        let b = fill(s * s, -0.21, 0.9);
        let reps = if s >= 512 { 5 } else { 20 };
        bench("naive (lesson 1)", s, reps, || matmul_naive(&a, &b, s, s, s));
        bench("tuned kernel", s, reps, || matmul(&a, &b, s, s, s));
    }
}
