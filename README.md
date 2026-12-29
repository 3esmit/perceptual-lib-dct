# lib-dct

Version 0.1.0

Rust implementation of the libpHash 64-bit image DCT fingerprint.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| pHash | **99.82%** | 8.84×–2,046.94× | 6/6 | 6/6 |

The reference reads a cached PPM file. Rust receives decoded pixels.

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-lib-dct.git --branch release/0.1 lib-dct
```

```rust
use lib_dct::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = lib_dct::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The algorithm sums 7×7 neighborhoods of limited-range luma on a 32×32 grid. Only the 63 nonconstant low-frequency coefficients determine the median threshold. All 64 coefficients contribute output bits.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. Noise B uses seed 7917. The C++ reference includes reading a cached uncompressed PPM file. Rust receives decoded pixels. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

### `hash` vs. pHash

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **88.69% less** | 8.84× | 102.485 | 906.122 |
| 512×512 noise | **99.80% less** | 509.61× | 104.468 | 53,237.648 |
| 512×512 pattern | **99.81% less** | 532.62× | 111.718 | 59,502.976 |
| 640×480 noise | **99.82% less** | 552.80× | 110.033 | 60,826.143 |
| 640×480 noise B | **99.83% less** | 595.81× | 106.168 | 63,256.054 |
| 1024×1024 noise | **99.95% less** | 2,046.94× | 107.58 | 220,209.962 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 182.9 | 1209.9 | 9757.5 |
| 512×512 noise | 234.8 | 56,293 | 9572.3 |
| 512×512 pattern | 882.6 | 131,921 | 8951.1 |
| 640×480 noise | 302.4 | 87,491 | 9088.2 |
| 640×480 noise B | 262.8 | 70,639 | 9419.0 |
| 1024×1024 noise | 257.9 | 243,594 | 9295.4 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 126.4 | 937.2 | 1.93 | 2.51 | 1.21 | 7.20 |
| 512×512 noise | 153.3 | 53,120 | 2.73 | 4.22 | 2.01 | 8.21 |
| 512×512 pattern | 162.4 | 69,868 | 2.91 | 4.22 | 2.19 | 8.21 |
| 640×480 noise | 171.4 | 63,180 | 3.04 | 4.52 | 2.32 | 8.21 |
| 640×480 noise B | 128.9 | 63,948 | 3.04 | 4.52 | 2.32 | 8.21 |
| 1024×1024 noise | 132.6 | 221,346 | 5.09 | 9.47 | 4.37 | 11.21 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust computes the 7×7 sums only at the 1,024 locations retained by CImg’s nearest-neighbor resize and reuses eight cosine basis vectors. Each product rounds to single precision before the double-precision accumulation, matching CImg’s matrix arithmetic. The 8×8 coefficient grid starts at `(0, 0)`, and output starts with the most significant bit. A grid starting at `(1, 1)` changes the median and the selected coefficients. Packing the least significant bit first also changes the byte layout.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [pHash reference source](https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-lib-dct/blob/main/LICENSE).
