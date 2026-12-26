//! OpenCV BlockMeanHash mode 0, with disjoint 16×16 blocks.
use crate::Rgb;
use perceptual_core::pixels::hex;

const SIDE: usize = 256;
const BLOCK: usize = 16;
const GRID: usize = SIDE / BLOCK;
type Pixel = [u8; 3];
type Row = [Pixel; SIDE];
type Sums = [u32; GRID * GRID];

pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    let sums = image_sums(image);
    let total = sums.iter().sum::<u32>();
    let mut bytes = [0u8; GRID * GRID / 8];
    for (index, sum) in sums.into_iter().enumerate() {
        // Compare the means exactly, including ties. Block zero is bit zero.
        bytes[index / 8] |= u8::from(sum * (GRID * GRID) as u32 >= total) << (index % 8);
    }
    vec![hex(&bytes)]
}

fn image_sums(image: &Rgb<'_>) -> Sums {
    let (w, h) = (image.width, image.height);
    let pixels = image.pixels.as_chunks::<3>().0;
    match (w, h) {
        // With even integer scale factors, the four center pixels have equal weights.
        (512, 512 | 1024) => downscale::<2>(pixels, h),
        (1024, 512 | 1024) => downscale::<4>(pixels, h),
        (SIDE, SIDE) => {
            let rows = pixels.as_chunks::<SIDE>().0;
            block_sums(|y, row| *row = rows[y])
        }
        _ => interpolate(pixels, w, h),
    }
}

// Keep one RGB row and the vertical sums for one band of blocks. OpenCV
// rounds each resized channel to a byte before converting it to grayscale.
fn block_sums(mut resize: impl FnMut(usize, &mut Row)) -> Sums {
    let mut row = [[0; 3]; SIDE];
    let mut sums = [0; GRID * GRID];
    for (band, blocks) in sums.chunks_exact_mut(GRID).enumerate() {
        let mut columns = [0u16; SIDE];
        for y in band * BLOCK..(band + 1) * BLOCK {
            resize(y, &mut row);
            for (sum, &[r, g, b]) in columns.iter_mut().zip(&row) {
                let luma = 9798 * u32::from(r) + 19235 * u32::from(g) + 3735 * u32::from(b);
                *sum += ((luma + 16384) >> 15) as u16;
            }
        }
        for (dst, group) in blocks.iter_mut().zip(columns.chunks_exact(BLOCK)) {
            *dst = group.iter().copied().map(u32::from).sum();
        }
    }
    sums
}

fn downscale<const STEP: usize>(pixels: &[Pixel], height: usize) -> Sums {
    let width = SIDE * STEP;
    let dy = height / SIDE;
    // Vertical addition is contiguous over all three channels. Keep the
    // intermediate sums unrounded until the two columns are combined.
    let mut vertical = [[0u16; 3]; 1024];
    block_sums(|y, out| {
        let start = (y * dy + dy / 2 - 1) * width;
        let (top, bottom) = pixels[start..start + 2 * width].split_at(width);
        let sums = &mut vertical[..width];
        for ((dst, &a), &b) in sums
            .as_flattened_mut()
            .iter_mut()
            .zip(top.as_flattened())
            .zip(bottom.as_flattened())
        {
            *dst = u16::from(a) + u16::from(b);
        }
        for (dst, group) in out.iter_mut().zip(sums.as_chunks::<STEP>().0) {
            let x = STEP / 2;
            *dst = std::array::from_fn(|c| ((group[x - 1][c] + group[x][c] + 2) >> 2) as u8);
        }
    })
}

// Match the reciprocal and tie rounding of OpenCV’s exact linear resize.
fn taps(n: usize) -> [(usize, usize, u16); SIDE] {
    let scale = 1.0 / (SIDE as f64 / n as f64);
    std::array::from_fn(|i| {
        let x = ((i as f64 + 0.5) * scale - 0.5).clamp(0., n as f64 - 1.);
        let weight = (x.fract() * 256.).round_ties_even() as u16;
        (x as usize, (x as usize + 1).min(n - 1), weight)
    })
}

fn interpolate(pixels: &[Pixel], width: usize, height: usize) -> Sums {
    let xs = taps(width);
    let ys = taps(height);
    let mut cache = [[[0u16; 3]; SIDE]; 2];
    let mut keys = [usize::MAX; 2];
    block_sums(|y, out| {
        let (y0, y1, fy) = ys[y];
        // Consecutive rows always occupy different slots. At a clamped
        // border the same row can supply both samples.
        for index in [y0, y1] {
            let slot = index % 2;
            if keys[slot] == index {
                continue;
            }
            let row = &pixels[index * width..][..width];
            for (dst, &(i, j, fx)) in cache[slot].iter_mut().zip(&xs) {
                // The horizontal weights add to 256, so 255 * 256 fits in u16.
                *dst = std::array::from_fn(|c| {
                    u16::from(row[i][c]) * (256 - fx) + u16::from(row[j][c]) * fx
                });
            }
            keys[slot] = index;
        }
        let top = cache[y0 % 2].as_flattened();
        let bottom = cache[y1 % 2].as_flattened();
        let t = u32::from(fy);
        for (i, v) in out.as_flattened_mut().iter_mut().enumerate() {
            let value = u32::from(top[i]) * (256 - t) + u32::from(bottom[i]) * t;
            *v = ((value + 32768) >> 16) as u8;
        }
    })
}

#[test]
fn includes_ties_and_packs_rows_lsb_first() {
    let mut pixels = vec![128; 256 * 256 * 3];
    pixels[..3].fill(129);
    let offset = (16 * 256 + 10 * 16) * 3; // Block row 1, column 10.
    pixels[offset..offset + 3].fill(127);
    let image = crate::Rgb {
        width: 256,
        height: 256,
        pixels: &pixels,
    };
    assert_eq!(
        hash(&image),
        ["fffffffbffffffffffffffffffffffffffffffffffffffffffffffffffffffff"]
    );
}

#[cfg(test)]
fn pattern(width: usize, height: usize) -> Vec<u8> {
    (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                [
                    (13 * x + 7 * y) as u8,
                    ((5 * x) ^ (17 * y)) as u8,
                    (x * y + 19 * y) as u8,
                ]
            })
        })
        .collect()
}

#[test]
fn matches_opencv_mode_zero_at_half_size() {
    let image = Rgb {
        width: 512,
        height: 512,
        pixels: &pattern(512, 512),
    };
    assert_eq!(
        hash(&image),
        ["60602525b5b5969652525a5a5b5b2b2b60602525b5b5969652525a5a5b5b2b2b"]
    );
}

#[test]
fn matches_full_grayscale_block_sums() {
    // Compare the sums before thresholding. A one-byte rounding difference
    // might be invisible in the final hash.
    for (w, h) in [
        (1, 1),
        (1, 17),
        (49, 93),
        (64, 64),
        (253, 257),
        (256, 256),
        (737, 251),
        (511, 511),
        (511, 512),
        (640, 640),
        (1023, 1024),
        (640, 480),
        (512, 512),
        (512, 1024),
        (1024, 512),
        (1024, 1024),
    ] {
        let image = Rgb {
            width: w,
            height: h,
            pixels: &pattern(w, h),
        };
        let actual = image_sums(&image);
        let gray = perceptual_core::pixels::cv_gray(&image, SIDE, SIDE);
        let mut expected = [0; GRID * GRID];
        for (y, row) in gray.chunks_exact(SIDE).enumerate() {
            for (x, &value) in row.iter().enumerate() {
                expected[y / BLOCK * GRID + x / BLOCK] += u32::from(value);
            }
        }
        assert_eq!(actual, expected, "{w}×{h}");
        assert_eq!(
            hash(&image),
            [perceptual_core::pixels::block_means(&image, false)]
        );
    }
}

#[test]
fn rounds_each_channel_before_luma_at_even_scales() {
    for (w, h) in [(512, 512), (1024, 1024), (1024, 512), (512, 1024)] {
        let mut rgb = vec![128; w * h * 3];
        // One extra unit in the four center samples rounds down. Two
        // units round up, raising the mean above all but the first block.
        let i = 3 * ((h / SIDE / 2) * w + w / SIDE / 2);
        rgb[i..i + 3].fill(129);
        assert_eq!(
            hash(&Rgb {
                width: w,
                height: h,
                pixels: &rgb
            }),
            ["ff".repeat(32)]
        );
        rgb[i..i + 3].fill(130);
        assert_eq!(
            hash(&Rgb {
                width: w,
                height: h,
                pixels: &rgb
            }),
            [format!("01{}", "00".repeat(31))]
        );
    }
}
