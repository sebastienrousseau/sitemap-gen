<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Benchmarks

Three harnesses measure sitemap-gen, and all three are in the
repository, so every figure below can be regenerated:

- **`benches/sitemap_benchmark.rs`**
  (`cargo bench --bench sitemap_benchmark`): Criterion
  micro-benchmarks that build a 1,000-entry `Sitemap` and serialise it.
- **`examples/index_example.rs`**
  (`cargo run --release --example index_example --features gzip`):
  one wall-clock pass that splits 120,000 entries into sitemaps of
  50,000, builds the index and serialises every file.
- **The `sitemap-gen` binary**, timed with
  [hyperfine](https://github.com/sharkdp/hyperfine) on a file of
  50,000 URLs.

## Environment

All figures below were measured on 2026-12-10 at commit `f47fcf7` on
the `feat/v0.0.9` branch (the code is the same as the 0.0.9 release
candidate; later commits change documentation, CI and the version):

| | |
| :--- | :--- |
| CPU | AMD Ryzen AI 9 HX 370 (24 threads) |
| OS | Linux 7.3.6 (CachyOS) |
| Toolchain | rustc 1.100.1, Criterion 0.8.2, `bench` profile (optimised, with debug info) and `release` profile (LTO) |
| Load | Not an idle machine: the 1-minute load average was 2.1 when the Criterion run started |

Treat the figures as ratios on one machine, not as absolutes.

## Criterion

`cargo bench --bench sitemap_benchmark`. Each figure is Criterion's
point estimate, with its confidence interval.

| Benchmark | What it does | Time | Interval |
| :--- | :--- | ---: | :--- |
| `sitemap_generation` | Parses 1,000 URLs and adds them to a `Sitemap` | 180.22 µs | 178.97 to 181.28 µs |
| `sitemap_serialization` | `Sitemap::to_xml` on 1,000 entries | 822.39 µs | 818.77 to 826.26 µs |

## Sitemap index, 120,000 URLs

`cargo run --release --example index_example --features gzip`, three
runs. `build_sitemap_set` splits the entries into three sitemaps,
builds the index and serialises all three; the time covers those steps,
not building the 120,000 entries or the gzip compression.

| Measure | Result |
| :--- | ---: |
| Split, index and serialise | 185, 189 and 189 ms |
| `sitemap-1.xml` (50,000 URLs) | 5,688,997 bytes |
| `sitemap-1.xml` gzip-compressed (`index::gzip`) | 138,635 bytes |
| `sitemap-3.xml` (20,000 URLs) | 2,300,107 bytes |

## Command-line tool, 50,000 URLs

```bash
cargo build --release --bin sitemap-gen
seq 0 49999 | sed 's|^|https://example.com/posts/|' > urls50k.txt
hyperfine -N --warmup 2 --runs 10 \
  './target/release/sitemap-gen generate -o out.xml -i urls50k.txt'
```

| Measure | Result |
| :--- | ---: |
| Wall time, mean of 10 runs | 120.8 ms ± 3.9 ms |
| Range | 116.3 to 129.9 ms |
| Output size | 5,638,997 bytes |

The run reads the file, normalises and de-duplicates the URLs, and
writes one sitemap. A 50,001st URL makes it exit with
`MaxUrlLimitExceeded(50001)`; the binary does not split.

## Not measured

- No comparison with other crates was benchmarked; the
  [comparison](COMPARISON.md) is about features only.
- Memory use was not measured.
