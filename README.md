# perceptual-lib-dct

Rust implementation of the libpHash 64-bit image DCT fingerprint.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-lib-dct.git perceptual-lib-dct
```

```rust
use perceptual_lib_dct::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_lib_dct::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The algorithm sums 7×7 neighborhoods of limited-range luma on a 32×32 grid. Only the 63 nonconstant low-frequency coefficients determine the median threshold. All 64 coefficients contribute output bits.

## Implementation notes

Rust computes the 7×7 sums only at the 1,024 locations retained by CImg’s nearest-neighbor resize and reuses eight cosine basis vectors. Each product rounds to single precision before the double-precision accumulation, matching CImg’s matrix arithmetic. The `e5bdad184` profile starts at coefficient `(0, 0)` and emits the most significant bit first. pHash 0.9.4 and 0.9.6 start at `(1, 1)`, take the median of all 64 selected coefficients and emit the least significant bit first.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 6 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. Noise B uses seed 7917. The C++ reference includes reading a cached uncompressed PPM file. Rust receives decoded pixels. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and pHash e5bdad184

All 6 outputs matched. Rust had a lower median in 6 of 6 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 102.4 | 102.5 | 182.9 | 906.1 | 1209.9 | 8.842× | 9757.5 |
| 512×512 noise | 104.5 | 104.5 | 234.8 | 53,238 | 56,293 | 509.607× | 9572.3 |
| 512×512 pattern | 142.5 | 111.7 | 882.6 | 59,503 | 131,921 | 532.618× | 8951.1 |
| 640×480 noise | 105.1 | 110.0 | 302.4 | 60,826 | 87,491 | 552.799× | 9088.2 |
| 640×480 noise B | 105.7 | 106.2 | 262.8 | 63,256 | 70,639 | 595.811× | 9419.0 |
| 1024×1024 noise | 107.6 | 107.6 | 257.9 | 220,210 | 243,594 | 2046.941× | 9295.4 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 126.4 | 937.2 | 1.93 | 2.51 | 1.21 | 7.20 |
| 512×512 noise | 153.3 | 53,120 | 2.73 | 4.22 | 2.01 | 8.21 |
| 512×512 pattern | 162.4 | 69,868 | 2.91 | 4.22 | 2.19 | 8.21 |
| 640×480 noise | 171.4 | 63,180 | 3.04 | 4.52 | 2.32 | 8.21 |
| 640×480 noise B | 128.9 | 63,948 | 3.04 | 4.52 | 2.32 | 8.21 |
| 1024×1024 noise | 132.6 | 221,346 | 5.09 | 9.47 | 4.37 | 11.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 48 | 48 | 3 / 0 | 48 | 40 |
| 512×512 noise | 786,432 | 48 | 48 | 3 / 0 | 48 | 40 |
| 512×512 pattern | 786,432 | 48 | 48 | 3 / 0 | 48 | 40 |
| 640×480 noise | 921,600 | 48 | 48 | 3 / 0 | 48 | 40 |
| 640×480 noise B | 921,600 | 48 | 48 | 3 / 0 | 48 | 40 |
| 1024×1024 noise | 3,145,728 | 48 | 48 | 3 / 0 | 48 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 212.4 | 114.3 | 126.4 | 0 | 100.01% | 487 | 0 | 0 |
| 512×512 noise | 177.8 | 7179.2 | 153.3 | 0 | 100.01% | 478 | 0 | 0 |
| 512×512 pattern | 426.2 | 6713.3 | 162.4 | 0 | 100.01% | 447 | 0 | 0 |
| 640×480 noise | 190.1 | 7987.7 | 171.4 | 0 | 100.01% | 454 | 0 | 0 |
| 640×480 noise B | 178.9 | 8278.4 | 128.0 | 0.945 | 100.01% | 470 | 0 | 0 |
| 1024×1024 noise | 255.8 | 27,886 | 132.6 | 0 | 100.01% | 464 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.69 | 1.93 | 1.16 | 132 | 0 |
| 512×512 noise | 2.55 | 2.73 | 1.95 | 132 | 0 |
| 512×512 pattern | 2.68 | 2.91 | 2.14 | 132 | 0 |
| 640×480 noise | 2.86 | 3.04 | 2.26 | 132 | 0 |
| 640×480 noise B | 2.81 | 3.04 | 2.27 | 132 | 0 |
| 1024×1024 noise | 4.91 | 5.09 | 4.31 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| 640×480 noise B | pHash 0.9.4 (C++) | 25,494 | 37,315 | 32 bits differ |
| 640×480 noise B | pHash 0.9.6 (C++) | 24,849 | 28,220 | 32 bits differ |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-lib-dct/blob/a46402538b3ac1a3b408c4baed10353fafa90b67/LICENSE).
