<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/sitemap-gen/v1/logos/sitemap-gen.svg" alt="Sitemap Gen logo" width="128" />
</p>

<h1 align="center">sitemap-gen</h1>

<p align="center">
  An XML sitemap library and command-line tool for Rust: build
  sitemaps.org sitemaps, split sites past 50,000 URLs into a sitemap
  index, and gzip them, with no unsafe code.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/sitemap-gen/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/sitemap-gen/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://crates.io/crates/sitemap-gen"><img src="https://img.shields.io/crates/v/sitemap-gen.svg?style=for-the-badge&color=fc8d62&logo=rust" alt="Crates.io" height="28" /></a>
  <a href="https://docs.rs/sitemap-gen"><img src="https://img.shields.io/badge/docs.rs-sitemap--gen-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" alt="Docs.rs" height="28" /></a>
  <a href="https://lib.rs/crates/sitemap-gen"><img src="https://img.shields.io/badge/lib.rs-sitemap--gen-orange.svg?style=for-the-badge" alt="lib.rs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/sitemap-gen"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/sitemap-gen?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://github.com/sebastienrousseau/sitemap-gen#license"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" height="28" /></a>
  <a href="https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/POLICIES.md"><img src="https://img.shields.io/badge/rust-1.89.0%2B-93450a.svg?style=for-the-badge&logo=rust" alt="Rust 1.89.0 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/sitemap-gen/v1/images/demo.webp" alt="sitemap-gen examples running in a terminal: a sitemap serialised to XML, date and URL errors, the 50,000-entry limit, and 120,000 URLs split into three gzipped sitemaps and a sitemap index" width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install): Cargo library, command-line tool, source
- [Requirements](#requirements): toolchain floor, platforms
- [Quick Start](#quick-start): a sitemap in a dozen lines

**The sitemap-gen ecosystem**

- [The sitemap-gen ecosystem](#the-sitemap-gen-ecosystem): `sitemap-gen`, `oxml`, `staticdatagen`, `rss-gen`

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): the current surface by theme
- [Ecosystem comparison](#ecosystem-comparison): short matrix; full table at [`docs/COMPARISON.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/COMPARISON.md)
- [Benchmarks](#benchmarks): headline numbers; full table at [`docs/BENCHMARKS.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/BENCHMARKS.md)
- [Features](#features): sitemaps, indexes, gzip, the CLI, modules
- [Configuration](#configuration): cargo features, limits, CLI options
- [Examples](#examples): runnable example index

**Operational**

- [When not to use sitemap-gen](#when-not-to-use-sitemap-gen): limitations
- [Development](#development): make targets, CI
- [Security](#security): reporting, posture
- [Documentation](#documentation): all reference docs
- [Stability guarantees](#stability-guarantees): SemVer axis, output stability, minimum toolchain discipline
- [License](#license)

---

## Install

### As a Rust library

```bash
cargo add sitemap-gen
```

Or pin explicitly in `Cargo.toml`:

```toml
[dependencies]
sitemap-gen = "0.0.11"
```

With gzip output for `.xml.gz` files:

```toml
[dependencies]
sitemap-gen = { version = "0.0.11", features = ["gzip"] }
```

### As a command-line tool

```bash
cargo install sitemap-gen
sitemap-gen generate -o sitemap.xml -u https://example.com/ -u https://example.com/about
```

`make install` in a clone installs the program with its manual pages
(`man sitemap-gen`); it takes `PREFIX` and `DESTDIR`. `cargo install`
cannot install them.

### Build from source

```bash
git clone https://github.com/sebastienrousseau/sitemap-gen.git
cd sitemap-gen
cargo test --all-features    # 55 tests, plus the doctests
```

---

## Requirements

- **Rust 1.89.0 or later** (`rust-version` in `Cargo.toml`). The
  `MSRV (1.89.0)` CI job checks the library, tests, benches and
  examples with exactly that toolchain on every CI run. `dtt` 0.0.15
  and `oxml` 0.0.22 declare the same floor themselves. When and how it
  may rise is in
  [`docs/POLICIES.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/POLICIES.md).
- **Platforms:** CI tests on Linux on every push and pull request; the
  release workflow also tests on macOS and Windows and builds the
  binary for Linux (glibc and musl, x86_64 and aarch64), macOS
  (x86_64 and aarch64) and Windows (x86_64).
- **No system libraries.** The `gzip` feature uses `flate2`'s
  pure-Rust backend.

---

## Quick Start

```rust
use sitemap_gen::{ChangeFreq, SiteMapData, Sitemap};
use url::Url;

fn main() -> Result<(), sitemap_gen::SitemapError> {
    let mut sitemap = Sitemap::new();
    sitemap.add_entry(SiteMapData {
        loc: Url::parse("https://example.com/")?,
        lastmod: "2026-12-10".to_string(),
        changefreq: ChangeFreq::Weekly,
    })?;

    let xml = sitemap.to_xml()?;
    assert!(xml.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#));
    assert!(xml.contains("<loc>https://example.com/</loc>"));
    Ok(())
}
```

`to_xml` returns the whole `<urlset>` document, XML declaration
included, as a `String`, with each entry's `loc`, `lastmod` and
`changefreq` in that order. `Url` comes from the
[`url`](https://crates.io/crates/url) crate; add it to your own
`Cargo.toml` to name it.

---

## The sitemap-gen ecosystem

sitemap-gen is the sitemap layer of a family of static-site crates by
the same maintainer. It writes XML through one toolkit and is used by
the site generator's data pipeline.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [`sitemap-gen`](https://github.com/sebastienrousseau/sitemap-gen) | sitemaps.org sitemaps and sitemap indexes, as a library and a CLI | Publishing a sitemap from any Rust program or shell script |
| [`oxml`](https://github.com/sebastienrousseau/oxml) | XML tree and serialiser with no unsafe code; sitemap-gen's only XML dependency, pinned to `=0.0.22` | Every byte of XML sitemap-gen writes goes through it |
| [`staticdatagen`](https://github.com/sebastienrousseau/staticdatagen) | Generates the structured data files of a static site (HTML, RSS feeds, sitemaps, meta tags); depends on sitemap-gen | The site generator's data stage |
| [`rss-gen`](https://github.com/sebastienrousseau/rssgen) | RSS and Atom feeds, written through the same `oxml` | The feed next to the sitemap |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Sitemaps | `<urlset>` with `loc`, `lastmod` and `changefreq`, up to 50,000 URLs | Available |
| Sitemap index | `<sitemapindex>` listing up to 50,000 sitemaps, each with an optional `lastmod` | Available |
| Splitting | `split_entries` and `build_sitemap_set` cut any number of entries into files of at most 50,000 | Available |
| Incremental updates | `upsert_entry` and `remove_entry` on a sitemap, `upsert` on an index | Available |
| Compression | `index::gzip`, behind the `gzip` feature | Available |
| Command-line tool | `sitemap-gen generate` from URLs or a file of URLs | Available |
| `<priority>` | Writing a priority per URL | Not here |
| Extensions | Image, video, news or hreflang sitemaps | Not here |
| Reading | Parsing existing sitemaps | Not here |

---

## Ecosystem comparison

sitemap-gen writes the two sitemaps.org file types and splits large
sites for you. The established crates cover other parts of the format.

| Crate | Splits past 50,000 | Index files | Extensions and `<priority>` | Reads sitemaps | `unsafe` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`sitemap-gen`** 0.0.9 | Yes | Yes | No | No | Forbidden |
| `sitemap-rs` 0.7.1 | No | Yes | Yes | No | None found |
| `sitemap` 0.4.1 | No | Yes | `<priority>` only | Yes | None found |

From each crate's README and published source, December 2026.

See [`docs/COMPARISON.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/COMPARISON.md) for the evidence and complete matrix.

---

## Benchmarks

Measured on 2026-12-10 with Criterion, the `index_example` example and
hyperfine on one machine; useful as ratios, not absolutes.

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Build a 1,000-entry `Sitemap` | 180.22 µs | Ryzen AI 9 HX 370, Linux, rustc 1.100.1 |
| `Sitemap::to_xml`, 1,000 entries | 822.39 µs | Same |
| `build_sitemap_set`, 120,000 URLs into 3 sitemaps and an index | 185 to 189 ms | Same, release build, three runs |
| `sitemap-gen generate`, 50,000 URLs from a file | 120.8 ms ± 3.9 ms | Same, release build, hyperfine, 10 runs |
| A 50,000-URL sitemap, plain and gzip | 5,688,997 and 138,635 bytes | Same |

See [`docs/BENCHMARKS.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/BENCHMARKS.md) for methodology and full results.

---

## Features

| | |
| :--- | :--- |
| **Sitemaps** | `Sitemap` collects `SiteMapData` entries and writes a sitemaps.org 0.9 `<urlset>`. `add_entry` refuses the 50,001st entry with `SitemapError::MaxUrlLimitExceeded`. |
| **Sitemap index** | `SitemapIndex` writes a `<sitemapindex>`; `upsert` adds a sitemap or refreshes the `lastmod` of one already listed. |
| **Splitting** | `split_entries` keeps entry order and cuts files of at most `max_per_file` (1 to 50,000) entries; `build_sitemap_set` also names them `sitemap-1.xml`, `sitemap-2.xml` and so on, and lists them in an index dated from each file's newest `lastmod`. |
| **Compression** | With the `gzip` feature, `index::gzip` compresses any sitemap or index with `flate2`'s pure-Rust backend. |
| **Dates** | `convert_date_format` turns `DD MMM YYYY` and the formats `dtt` parses (such as RFC 3339) into `YYYY-MM-DD`; other input comes back unchanged. |
| **Metadata** | `create_site_map_data` builds an entry from a page's `permalink`, `last_build_date` and `changefreq` metadata, as a static site generator holds them. |
| **XML backend** | [`oxml`](https://crates.io/crates/oxml) 0.0.22. Output is UTF-8, starts with `<?xml version="1.0" encoding="UTF-8"?>`, has no indentation, and escapes text. |
| **Memory safety** | `unsafe_code = "forbid"` in `Cargo.toml`; no FFI. |

### Sitemap indexes for large sites

```rust
use sitemap_gen::{build_sitemap_set, ChangeFreq, SiteMapData, SitemapError};
use url::Url;

fn main() -> Result<(), SitemapError> {
    let base = Url::parse("https://example.com/")?;
    let entries = (0..120_000)
        .map(|i| {
            Ok(SiteMapData {
                loc: base.join(&format!("posts/{i}/"))?,
                lastmod: "2026-12-10".to_string(),
                changefreq: ChangeFreq::Weekly,
            })
        })
        .collect::<Result<Vec<_>, SitemapError>>()?;

    let set = build_sitemap_set(entries, &base, 50_000)?;
    assert_eq!(set.sitemaps.len(), 3);
    assert_eq!(set.sitemaps[0].0, "sitemap-1.xml");

    // Write each (file name, XML) pair, then the index.
    let index = set.index.to_xml()?;
    assert!(index.contains("<loc>https://example.com/sitemap-3.xml</loc>"));
    Ok(())
}
```

### Incremental updates

`upsert_entry` replaces the entry with the same `loc` (or adds it), so
a sitemap can follow a site as pages change; `SitemapIndex::upsert`
does the same for one sitemap's `lastmod` in an index.

```rust
use sitemap_gen::{ChangeFreq, SiteMapData, Sitemap};
use url::Url;

fn main() -> Result<(), sitemap_gen::SitemapError> {
    let page = Url::parse("https://example.com/about/")?;
    let entry = |lastmod: &str| SiteMapData {
        loc: page.clone(),
        lastmod: lastmod.to_string(),
        changefreq: ChangeFreq::Monthly,
    };

    let mut sitemap = Sitemap::new();
    assert!(!sitemap.upsert_entry(entry("2026-11-01"))?); // added
    assert!(sitemap.upsert_entry(entry("2026-12-10"))?); // replaced
    assert_eq!(sitemap.len(), 1);
    assert_eq!(sitemap.latest_lastmod().as_deref(), Some("2026-12-10"));

    assert!(sitemap.remove_entry(&page));
    assert!(sitemap.is_empty());
    Ok(())
}
```

### The command-line tool

```text
$ sitemap-gen generate --help
Generates a sitemap

Usage: sitemap-gen generate [OPTIONS] --output <FILE>

Options:
  -o, --output <FILE>      Sets the output file
  -u, --url <URL>          Adds a URL to the sitemap
  -i, --input <FILE>       Read URLs from a file
  -c, --changefreq <FREQ>  Sets the change frequency for all URLs [default: weekly]
  -v, --verbose            Enable verbose output
  -h, --help               Print help
```

`generate` takes URLs from repeated `-u` options or from a file with
one URL per line (blank lines skipped). It drops URLs that are not
`http` or `https`, removes fragments, drops duplicates keeping the
first, dates every entry with today's date, and gives all of them the
one `--changefreq`. More than 50,000 URLs, an invalid URL or an unknown
frequency ends it with an error and exit status 1. A message on the
standard error says how many URLs were not `http` or `https`; the exit
status stays 0 as long as one URL is left to write.

### Modules

| Module | Surface |
| :--- | :--- |
| `sitemap_gen::sitemap` | `Sitemap`, `SiteMapData`, `ChangeFreq`, `create_site_map_data`, `convert_date_format`. |
| `sitemap_gen::index` | `SitemapIndex`, `SitemapIndexEntry`, `SitemapSet`, `split_entries`, `build_sitemap_set`, `MAX_ENTRIES_PER_FILE`, and `gzip` with the `gzip` feature. |
| `sitemap_gen::error` | `SitemapError`, with a `context()` description per variant, and the `SitemapResult<T>` alias. |
| `sitemap_gen::utils` | The CLI's building blocks: `create_cli`, `generate_sitemap`, `read_urls_from_file`, `normalize_urls`, `is_valid_url`, `write_output`, `format_date`. |
| `sitemap_gen::prelude` | `Sitemap`, `SiteMapData`, `ChangeFreq`, `SitemapError` and `SitemapResult`. |

---

## Configuration

The library has no global state and reads no environment variables.
The CLI logs through `env_logger`, so `RUST_LOG=info` shows its
progress messages.

### Cargo features

| Feature | Default | Enables |
| :--- | :---: | :--- |
| `gzip` | Off | `index::gzip` and the `flate2` dependency |
| `async` | Off | Nothing: the feature is declared but no code uses it |

### Limits

| Constant | Value | Enforced by |
| :--- | ---: | :--- |
| `index::MAX_ENTRIES_PER_FILE` | 50,000 | `SitemapIndex::upsert`, and the upper bound of `max_per_file` in `split_entries` and `build_sitemap_set` |
| `utils::MAX_URLS` | 50,000 | The CLI, after normalising |
| A private constant | 50,000 | `Sitemap::add_entry` and `upsert_entry` |

The sitemaps.org protocol also caps a file at 50 MB uncompressed;
sitemap-gen does not check the size (a 50,000-URL sitemap of short
URLs is about 5.7 MB).

### Command-line options

See [The command-line tool](#the-command-line-tool).

---

## Examples

Every example lives in [`examples/`](https://github.com/sebastienrousseau/sitemap-gen/tree/main/examples)
and runs with `cargo run --example <name>`.

| Example | Shows |
| :--- | :--- |
| `index_example` | 120,000 URLs split into three sitemaps and an index, then one sitemap refreshed in place (add `--features gzip` for `.xml.gz` sizes, `--release` for realistic timing) |
| `sitemap_example` | Building `SiteMapData`, adding entries, `to_xml`, and the 50,000-entry limit |
| `lib_example` | A sitemap end to end, `convert_date_format`, and a URL error |
| `utils_example` | The CLI builder, reading URLs from a file, normalising, writing output, formatting dates |
| `main_example` | The CLI's steps without the CLI |
| `error_example` | Each `SitemapError` variant and its message |

The demo at the top of this README runs `lib_example`,
`sitemap_example` and `index_example`:
[`.github/demo.tape`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/.github/demo.tape),
recorded with `make demo` ([VHS](https://github.com/charmbracelet/vhs)).

---

## When not to use sitemap-gen

Honestly:

- **You need `<priority>`, image, video, news or hreflang entries.**
  `SiteMapData` has `loc`, `lastmod` and `changefreq` only.
  `sitemap-rs` writes the extensions and `<priority>`.
- **You need to read sitemaps.** sitemap-gen only writes them. `sitemap`
  has a reader.
- **Sitemaps are larger than memory.** `to_xml` returns the whole
  document as one `String`; there is no streaming writer.
- **You want the CLI to split a large site.** The binary writes one
  sitemap and stops at 50,000 URLs; splitting is in the library
  (`build_sitemap_set`).
- **You need per-URL dates from the CLI.** It dates every URL with the
  day it runs.
- **You need `lastmod` validated.** `lastmod` is a `String` written as
  given; only the CLI and `convert_date_format` produce `YYYY-MM-DD`.
- **You need a stable API today.** Until `0.1.0`, any `0.0.x` release
  may break the API (see [Stability guarantees](#stability-guarantees)).

---

## Development

```bash
make ci                                   # fmt, versions, clippy, docs, tests, cargo deny
cargo test --all-features                 # 55 tests, plus the doctests
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
make versions                             # version agreement, and the release-page steps against stubs
cargo bench --bench sitemap_benchmark     # Criterion harness
make demo                                 # re-record .github/demo.gif with VHS
```

CI runs on pushes to `main` and `feat/**` branches and on every pull
request: formatting, Clippy and tests on Linux, the MSRV build,
`cargo audit`, `cargo deny`, CodeQL, the API docs build, and the
release version check. Coverage is switched off; the comment in
[`ci.yml`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/.github/workflows/ci.yml)
says why. See
[CONTRIBUTING.md](https://github.com/sebastienrousseau/sitemap-gen/blob/main/CONTRIBUTING.md)
for PR guidelines.

---

## Security

Report a vulnerability privately through GitHub's private vulnerability
reporting:
<https://github.com/sebastienrousseau/sitemap-gen/security/advisories/new>.
Do not open a public issue for it. The policy is in
[`.github/SECURITY.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/.github/SECURITY.md).

Posture:

- **No `unsafe` code.** `unsafe_code = "forbid"` applies to the
  library, the binary, the examples and the tests. Dependencies and the
  Rust runtime remain part of the trust boundary.
- **No XML parsing.** sitemap-gen builds a tree and serialises it; it
  never calls oxml's parser, so nothing it is given is read as XML.
  It still pins `oxml = "=0.0.22"`, which carries the fixes for
  GHSA-ccjf-58vf-f66c and GHSA-jxm2-mmgm-ggm5, so no affected oxml
  release can resolve in a project that uses sitemap-gen.
- **Escaped output.** The serialiser escapes text (`&` becomes
  `&amp;`), and `Url` percent-encodes characters such as `<`, `>` and
  `"`, so a URL cannot break the document.
- **Bounded files.** Every sitemap and index refuses its 50,001st entry.
- **The CLI writes where it is told.** `-o` creates or overwrites that
  file and `-i` reads that file; neither is confined to a directory.
- **Supply chain.** `cargo audit`, `cargo deny` and CodeQL run on every
  CI run, and dependency review on pull requests. Dependabot proposes
  Cargo minor and patch updates as one weekly group, and GitHub Actions
  updates as another. OpenSSF Scorecard publishes its score (see the
  badge).

There are no fuzz targets.

---

## Documentation

- **User manual:** none yet; this README and the API reference are the
  guide.
- **API reference:** [docs.sitemap-gen.co](https://docs.sitemap-gen.co/sitemap_gen/),
  built from `main`; [docs.rs/sitemap-gen](https://docs.rs/sitemap-gen)
  for each published version.
- **Developer docs:** [CONTRIBUTING.md](https://github.com/sebastienrousseau/sitemap-gen/blob/main/CONTRIBUTING.md).
- **Family map:** [The sitemap-gen ecosystem](#the-sitemap-gen-ecosystem).

| Document | Covers |
| :--- | :--- |
| [`CHANGELOG.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/CHANGELOG.md) | Per-release notes following Keep a Changelog 1.1.0. |
| [`docs/POLICIES.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/POLICIES.md) | MSRV, versioning, output stability, deprecation and support policy. |
| [`docs/COMPARISON.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/COMPARISON.md) | sitemap-gen against `sitemap-rs` and `sitemap`, with sources. |
| [`docs/BENCHMARKS.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/BENCHMARKS.md) | Benchmark method, environment and full results. |
| [`docs/release-notes/`](https://github.com/sebastienrousseau/sitemap-gen/tree/main/docs/release-notes) | Per-release highlights; the release page's Highlights section is taken from these. |
| [`.github/SECURITY.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/.github/SECURITY.md) | How to report a vulnerability. |

---

## Stability guarantees

- **SemVer axis.** Until `0.1.0`, every `0.0.x` release may break the
  public API; that is what `0.0.x` means here. Releases move in `0.0.1`
  steps, and each one's breaking changes are listed in `CHANGELOG.md`.
- **Output stability.** The XML that `Sitemap::to_xml` and
  `SitemapIndex::to_xml` write, and the `sitemap-<n>.xml` names
  `build_sitemap_set` gives, are part of the contract: a change to them
  is a breaking change even when no signature moves, and the changelog
  lists it as one.
- **Deprecation.** Before `0.1.0` no deprecation window is promised.
  From `0.1.0`, an item to be removed is first marked `#[deprecated]`,
  naming its replacement, and keeps working for at least one minor
  release.
- **Minimum toolchain.** Rust 1.89.0, built by CI on every run. The
  floor may rise in any `0.0.x` release, only when a dependency or a
  language feature needs it; the changelog names the new floor and the
  reason. No Linux distribution's packaged toolchain is promised to
  build sitemap-gen.

Full policy: [`docs/POLICIES.md`](https://github.com/sebastienrousseau/sitemap-gen/blob/main/docs/POLICIES.md).

---

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/sebastienrousseau/sitemap-gen/blob/main/LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/sebastienrousseau/sitemap-gen/blob/main/LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

**THE ARCHITECT**: [Sebastien Rousseau](https://sebastienrousseau.com)

**THE ENGINE**: [EUXIS](https://euxis.co), Enterprise Unified Execution Intelligence System

<p align="right"><a href="#contents">Back to Top</a></p>
