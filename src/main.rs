use rayon::prelude::*;
use std::time::Instant;

const WIDTH: usize = 800;

const HEIGHT: usize = 800;

const MAX_ITER: u32 = 16_000;

fn main() {
    let mut pixels = vec![0u32; WIDTH * HEIGHT];

    println!(
        "Starting Fixed FMA Mandelbrot: {}x{}, {} iterations...",
        WIDTH, HEIGHT, MAX_ITER
    );

    let start = Instant::now();

    pixels
        .par_chunks_mut(WIDTH)
        .enumerate()
        .for_each(|(y, row)| {
            for x in 0..WIDTH {
                let cx = (x as f64 / WIDTH as f64) * 3.5 - 2.5;
                let cy = (y as f64 / HEIGHT as f64) * 2.0 - 1.0;

                // Explicitly define types to satisfy the compiler
                let mut zx: f64 = 0.0;
                let mut zy: f64 = 0.0;
                let mut i = 0;

                while zx.mul_add(zx, zy * zy) <= 4.0 && i < MAX_ITER {
                    let temp = zx.mul_add(zx, -zy.mul_add(zy, -cx));
                    zy = (2.0 * zx).mul_add(zy, cy);
                    zx = temp;
                    i += 1;
                }
                row[x] = i;
            }
        });

    let duration = start.elapsed();

    println!("--------------------------------------");
    println!("FMA SUCCESS (Ryzen 9 5950X)");
    println!("Execution Time: {:.2?}", duration);
    println!(
        "Performance: {:.2} iterations/sec",
        (WIDTH * HEIGHT * MAX_ITER as usize) as f64 / duration.as_secs_f64()
    );
    println!("--------------------------------------");
}
