use core::mem::MaybeUninit;

use crate::AppError;

pub const MAX_SIZE: usize = 64;

pub fn draw(
    pixels: &mut [MaybeUninit<u32>; MAX_SIZE * MAX_SIZE],
    size: usize,
    is_active: bool,
) -> Result<(), AppError> {
    if !(16..=MAX_SIZE).contains(&size) {
        return Err(AppError::Icon);
    }

    let mut axis = [[0i32; 4]; MAX_SIZE];
    for (i, coord) in axis.iter_mut().take(size).flatten().enumerate() {
        *coord = ((i as i32 * 2 + 1) * 32 + size as i32 / 2) / size as i32 - 128;
    }

    let color = if is_active { [32, 211, 91] } else { [255, 55, 55] };
    for (row, ys) in pixels.chunks_exact_mut(size).zip(axis.iter().take(size)) {
        for (pixel, xs) in row.iter_mut().zip(&axis) {
            let mut coverage = 0;
            for &y in ys {
                for &x in xs {
                    let r = x * x + (y - 11) * (y - 11);
                    let is_ring = (68 * 68..=110 * 110).contains(&r) && (y >= 11 || x.abs() * 2 > 11 - y);
                    let bar = y - y.clamp(-101, -4);
                    if is_ring || x * x + bar * bar <= 21 * 21 {
                        coverage += 1;
                    }
                }
            }
            let [r, g, b] = color.map(|v| v * coverage / 16);
            pixel.write((255 * coverage / 16) << 24 | r << 16 | g << 8 | b);
        }
    }
    Ok(())
}
