# Rust FMA Mandelbrot Benchmark

A highly parallelized Mandelbrot fractal engine designed to benchmark multi-core CPUs. 

Written in Rust, it leverages the `rayon` crate for zero-cost data parallelism across all available threads. It explicitly forces Fused Multiply-Add (FMA) instructions via `.mul_add()` to maximize floating-point throughput and minimize rounding errors.

Currently tested against the AMD Ryzen 9 5950X (16C/32T).

## Execution

To get actual benchmark numbers, you **must** compile with release optimizations. Do not run this in debug mode.

```bash
cargo run --release
