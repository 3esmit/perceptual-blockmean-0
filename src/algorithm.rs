//! OpenCV BlockMeanHash mode 0 compares 16×16 non-overlapping blocks
//! against the mean brightness of the whole 256×256 grayscale image.

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    vec![perceptual_core::pixels::block_means(image, false)]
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
