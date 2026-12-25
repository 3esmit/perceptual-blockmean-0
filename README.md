# perceptual-blockmean-0

OpenCV-style BlockMeanHash mode 0 in Rust using non-overlapping image blocks.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-blockmean-0.git perceptual-blockmean-0
```

```rust
use perceptual_blockmean_0::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_blockmean_0::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 256-bit hash encoded as 64 hexadecimal digits. Compare the decoded bits by Hamming distance.

The algorithm divides a 256×256 grayscale image into 16×16 blocks. A block sets a bit when its mean reaches or exceeds the image mean. Each byte starts with the least significant bit.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
