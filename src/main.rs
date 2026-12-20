use rayon::prelude::*;
use std::time::Instant;

const WIDTH: usize = 800;
const HEIGHT: usize = 800;
const MAX_ITER: u32 = 16_000;

#[inline(always)]
fn mandelbrot_escape(cx: f64, cy: f64, max_iter: u32) -> u32 {
    let mut zx: f64 = 0.0;
    let mut zy: f64 = 0.0;
    let mut i = 0;

    while zx.mul_add(zx, zy * zy) <= 4.0 && i < max_iter {
        let temp = zx.mul_add(zx, -zy.mul_add(zy, -cx));
        zy = (2.0 * zx).mul_add(zy, cy);
        zx = temp;
        i += 1;
    }
    i
}

fn render_mandelbrot(width: usize, height: usize, max_iter: u32) -> (Vec<u32>, u64) {
    let mut pixels = vec![0u32; width * height];

    let total_iters: u64 = pixels
        .par_chunks_mut(width)
        .enumerate()
        .map(|(y, row)| {
            let cy = (y as f64 / height as f64) * 2.0 - 1.0;
            let mut row_iters = 0u64;
            for (x, cell) in row.iter_mut().enumerate() {
                let cx = (x as f64 / width as f64) * 3.5 - 2.5;
                let iters = mandelbrot_escape(cx, cy, max_iter);
                *cell = iters;
                row_iters += iters as u64;
            }
            row_iters
        })
        .sum();

    (pixels, total_iters)
}

fn main() {
    println!(
        "[MAGI-BENCH] FMA Mandelbrot: {}x{}, max_iter={}, threads={}",
        WIDTH,
        HEIGHT,
        MAX_ITER,
        rayon::current_num_threads()
    );

    let start = Instant::now();
    let (_pixels, total_iters) = render_mandelbrot(WIDTH, HEIGHT, MAX_ITER);
    let duration = start.elapsed();

    let secs = duration.as_secs_f64();
    let iters_per_sec = if secs > 0.0 {
        total_iters as f64 / secs
    } else {
        0.0
    };

    println!("--------------------------------------");
    println!("Total Iterations : {total_iters}");
    println!("Execution Time   : {duration:.2?}");
    println!("Throughput       : {iters_per_sec:.2} iters/sec");
    println!("--------------------------------------");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_stays_bounded_and_far_point_escapes_immediately() {
        assert_eq!(mandelbrot_escape(0.0, 0.0, 256), 256);
        assert_eq!(mandelbrot_escape(2.0, 2.0, 256), 1);
    }

    #[test]
    fn small_render_sums_exact_iterations() {
        let (pixels, total) = render_mandelbrot(16, 16, 64);
        assert_eq!(pixels.len(), 256);
        assert_eq!(total, pixels.iter().map(|&n| n as u64).sum::<u64>());
    }
}
