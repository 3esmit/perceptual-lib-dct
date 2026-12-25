//! libpHash's 64-bit image DCT. The top-left 8×8 block includes DC in
//! the output, but only the other 63 coefficients determine the threshold.

use crate::Rgb;
use perceptual_core::pixels::pack_hex;
use std::{array, f64::consts::PI, sync::OnceLock};

// CImg's default nearest-neighbor resize picks floor(i * size / 32).
// Only these 32 neighborhoods on each axis need to be convolved.
fn neighborhoods(size: usize) -> [[usize; 7]; 32] {
    array::from_fn(|i| {
        let center = i * size / 32;
        array::from_fn(|offset| (center + offset).saturating_sub(3).min(size - 1))
    })
}

fn samples(image: &Rgb<'_>) -> [[f32; 32]; 32] {
    let xs = neighborhoods(image.width);
    let ys = neighborhoods(image.height);
    // Keep the unnormalized 7×7 sum and replicate pixels at the borders.
    ys.map(|rows| {
        xs.map(|cols| {
            let mut sum = 0u32;
            for y in rows {
                for x in cols {
                    let i = 3 * (y * image.width + x);
                    let r = u32::from(image.pixels[i]);
                    let g = u32::from(image.pixels[i + 1]);
                    let b = u32::from(image.pixels[i + 2]);
                    // CImg converts RGB to limited-range Y before filtering.
                    sum += 16 + ((66 * r + 129 * g + 25 * b + 128) >> 8);
                }
            }
            sum as f32
        })
    })
}

fn basis() -> &'static [[f32; 32]; 8] {
    static BASIS: OnceLock<[[f32; 32]; 8]> = OnceLock::new();
    BASIS.get_or_init(|| {
        array::from_fn(|k| {
            if k == 0 {
                return [1.0 / 32.0_f32.sqrt(); 32];
            }
            array::from_fn(|i| (0.25 * (PI / 64.0 * k as f64 * (2 * i + 1) as f64).cos()) as f32)
        })
    })
}

// Match CImg's matrix arithmetic. Each product is single precision,
// while the sum is double precision and rounded once per output element.
fn dot(row: &[f32; 32], column: impl Fn(usize) -> f32) -> f32 {
    (0..32).map(|i| f64::from(row[i] * column(i))).sum::<f64>() as f32
}

pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    vec![pack_hex(bits(&samples(image)))]
}

/// Compute the 64 DCT hash bits of an already resampled grayscale matrix.
pub fn bits(input: &[[f32; 32]; 32]) -> [bool; 64] {
    let matrix = basis();
    let vertical: [[f32; 32]; 8] =
        array::from_fn(|k| array::from_fn(|x| dot(&matrix[k], |y| input[y][x])));
    let coefficients: [f32; 64] = array::from_fn(|i| dot(&vertical[i / 8], |x| matrix[i % 8][x]));
    let mut sorted = coefficients;
    let median = *sorted[1..].select_nth_unstable_by(31, f32::total_cmp).1;
    coefficients.map(|value| value > median)
}

#[test]
fn matches_libphash_on_rgb_pngs() {
    // Reference vectors from engine.image_print("lib-dct", image).
    assert_eq!(
        hash(&Rgb {
            width: 1,
            height: 1,
            pixels: &[127; 3]
        }),
        ["8000000000000000"]
    );
    for (width, height, expected) in [
        (10, 8, "83065d052f677373"),
        (51, 39, "879b2714069f07af"),
        (9, 63, "ef171b050f17170d"),
    ] {
        let mut pixels = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                pixels.extend([
                    (x * 37 + y * 17 + x * y) as u8,
                    (y * 51 + x * 5) as u8,
                    (x * 11 + y * 23) as u8,
                ]);
            }
        }
        assert_eq!(
            hash(&Rgb {
                width,
                height,
                pixels: &pixels
            }),
            [expected]
        );
    }
}
