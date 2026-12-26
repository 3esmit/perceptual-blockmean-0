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

## Implementation notes

Mode 0 uses disjoint blocks. The previous Rust implementation built a 256×256 grayscale image and combined four 8×8 tiles per block, sharing code with the overlapping windows of mode 1. The current implementation converts one RGB row at a time to grayscale and accumulates 16 rows of column sums. Each group of 16 adjacent columns gives one block sum. Temporary rows and sums live on the stack.

- At 256×256 the algorithm reads the original rows directly.
- When each axis shrinks by a factor of two or four, the four central samples have equal weights. Rust adds their values per channel and rounds once with `(sum + 2) >> 2`.
- For other sizes, Rust computes the same fixed-point interpolation weights as OpenCV, preserving the reciprocal scale and ties-to-even rounding. It caches two horizontally interpolated rows and delays rounding to RGB8 until after vertical interpolation.

Rounding the RGB channels before grayscale conversion preserves OpenCV’s order of operations. The exact integer test `block_sum * 256 >= image_sum` keeps ties set. The public API, bit order and 64-digit output are unchanged. The crate uses safe Rust throughout and has no runtime dependency on OpenCV.

**Compatibility.** All 256 bits matched both the prior Rust implementation and OpenCV 5.1.0 with IPP AVX2 in 4,251 tests covering 4,247 distinct RGB inputs. The tests include photographs, low contrast, every bit position, rounding boundaries and each valid width and height in separate sweeps. Both Rust versions returned identical errors on 11 invalid inputs. Unit tests also check the 256 sums before thresholding against the full grayscale calculation.

### Lossless index storage

An index can store each 64-digit hexadecimal value as 32 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. RGB to BGR conversion occurs before the OpenCV timer. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and OpenCV 5.1.0 IPP AVX2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 167.9 | 194.5 | 3127.5 | 380.7 | 949.6 | 1.958× | 5142.1 |
| 512×512 noise | 161.9 | 170.6 | 545.2 | 323.9 | 1197.5 | 1.898× | 5860.7 |
| 512×512 pattern | 157.5 | 180.6 | 2616.6 | 310.1 | 2483.2 | 1.717× | 5537.1 |
| 640×480 noise | 418.0 | 608.4 | 2643.3 | 1332.0 | 2001.4 | 2.189× | 1643.6 |
| 1024×1024 noise | 197.8 | 239.4 | 887.3 | 1422.5 | 2132.0 | 5.943× | 4177.6 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 307.3 | 535.9 | 1.96 | 40.29 | 1.26 | 7.20 |
| 512×512 noise | 380.8 | 462.1 | 2.70 | 41.87 | 2.00 | 8.21 |
| 512×512 pattern | 551.0 | 605.5 | 2.76 | 41.79 | 2.06 | 8.21 |
| 640×480 noise | 831.8 | 1507.4 | 2.83 | 42.29 | 2.13 | 8.21 |
| 1024×1024 noise | 396.6 | 1545.5 | 5.01 | 46.50 | 4.31 | 11.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 88 | 88 | 2 / 0 | 88 | 88 |
| 512×512 noise | 786,432 | 88 | 88 | 2 / 0 | 88 | 88 |
| 512×512 pattern | 786,432 | 88 | 88 | 2 / 0 | 88 | 88 |
| 640×480 noise | 921,600 | 88 | 88 | 2 / 0 | 88 | 88 |
| 1024×1024 noise | 3,145,728 | 88 | 88 | 2 / 0 | 88 | 88 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 211.0 | 60.26 | 307.3 | 0 | 99.95% | 257 | 0 | 1 |
| 512×512 noise | 243.0 | 4395.5 | 380.8 | 0 | 100.01% | 293 | 0 | 0 |
| 512×512 pattern | 636.6 | 4152.8 | 551.0 | 0 | 100.00% | 276 | 0 | 0 |
| 640×480 noise | 2939.3 | 1444.6 | 831.8 | 0 | 100.01% | 82 | 0 | 0 |
| 1024×1024 noise | 2515.3 | 12,533 | 396.6 | 0 | 99.99% | 208 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.82 | 1.96 | 1.20 | 132 | 0 |
| 512×512 noise | 2.49 | 2.70 | 1.93 | 132 | 0 |
| 512×512 pattern | 2.62 | 2.76 | 2.00 | 132 | 0 |
| 640×480 noise | 2.56 | 2.83 | 2.06 | 132 | 0 |
| 1024×1024 noise | 4.86 | 5.01 | 4.24 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with OpenCV 4.14.0 IPP AVX2 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 271.3 | 682.0 | 352.2 | 42.59 | yes |
| 512×512 noise | 258.4 | 525.3 | 315.8 | 44.14 | yes |
| 512×512 pattern | 248.4 | 350.4 | 248.9 | 44.13 | yes |
| 640×480 noise | 993.6 | 1080.3 | 970.7 | 44.39 | yes |
| 1024×1024 noise | 1137.7 | 1856.4 | 1295.4 | 48.63 | yes |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Earlier optimization study · v3 and v4</summary>

The earlier study compared v3 and v4 using 36 batches of 13 calls per implementation and input. These medians are in µs. Wins count batches with a lower median than the preceding Rust implementation.

| Input | Prior Rust µs | Optimized Rust µs | OpenCV 5.1 µs | Time saved vs prior | OpenCV / optimized | Wins vs prior |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 480.8 | 167.9 | 379.4 | 65.1% | 2.26× | 36/36 |
| 512×512 noise | 440.2 | 157.8 | 301.9 | 64.2% | 1.91× | 36/36 |
| 512×512 pattern | 443.9 | 158.9 | 300.1 | 64.2% | 1.89× | 36/36 |
| 640×480 noise | 498.0 | 422.0 | 1219.3 | 15.3% | 2.89× | 34/36 |
| 1024×1024 noise | 473.6 | 205.2 | 1287.4 | 56.7% | 6.28× | 36/36 |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-blockmean-0/blob/82e11abbee705c0a895d1be2ade01a7443efb3d4/LICENSE).
