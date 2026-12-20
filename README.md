# rust-fma-bench

Multi-threaded Mandelbrot benchmark in Rust using `rayon` and explicit `f64::mul_add` (FMA).

## Usage

Run in release mode for realistic throughput numbers:

```bash
cargo test
RUSTFLAGS="-C target-cpu=native" cargo run --release
```

## Build

```bash
git clone https://github.com/XcrusoX/rust-fma-bench.git
cd rust-fma-bench
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## Details

- Evaluates an `800x800` grid up to `16,000` iterations per pixel using `rayon::par_chunks_mut`.
- Sums the actual iterations executed across all pixels to report true `iters/sec`.
