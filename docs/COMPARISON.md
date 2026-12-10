<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Comparison

sitemap-gen against the two most-downloaded sitemap crates on
crates.io. Each cell comes from the crate's published source for the
version named (downloaded from static.crates.io on 2026-12-10) and its
README; a cell marked "Not checked" was not verified.

| | **sitemap-gen** 0.0.9 | `sitemap-rs` 0.7.1 | `sitemap` 0.4.1 |
| :--- | :---: | :---: | :---: |
| Writes `<urlset>` sitemaps | Yes | Yes | Yes |
| Writes `<sitemapindex>` files | Yes | Yes | Yes |
| Splits a list past 50,000 URLs into several files | Yes | No | No |
| Refuses a 50,001st URL in one sitemap | Yes | Yes | No |
| `<priority>` | No | Yes | Yes |
| Image, video and news extensions | No | Yes | No |
| Reads (parses) sitemaps | No | No | Yes |
| gzip output | Yes (`gzip` feature) | No | No |
| Command-line tool | Yes | No | No |
| `unsafe` | Forbidden | None found | None found |
| Declared MSRV | 1.89.0 | 1.100 | None |
| Last release | 0.0.9 (this one) | 2026-11-13 | 2020-11-03 |
| Licence | MIT OR Apache-2.0 | MIT | MIT |
| Performance | See [BENCHMARKS.md](BENCHMARKS.md) | Not checked | Not checked |

## Evidence

- **sitemap-gen**: `src/sitemap.rs` (`Sitemap::add_entry` refuses the
  50,001st entry), `src/index.rs` (`SitemapIndex`, `split_entries`,
  `build_sitemap_set`, `gzip` behind the `gzip` feature),
  `src/utils.rs` and `src/main.rs` (the `sitemap-gen` binary), and
  `unsafe_code = "forbid"` in `Cargo.toml`. `SiteMapData` has `loc`,
  `lastmod` and `changefreq` and nothing else, so there is no
  `<priority>` and no extension.
- **sitemap-rs 0.7.1**: `UrlSet::new` and `SitemapIndex::new` return an
  error past 50,000 entries rather than splitting; `src/image.rs`,
  `src/video.rs` and `src/news.rs` hold the extensions; `src/url.rs`
  has `priority`. The README says it "cannot parse sitemaps of any
  kind". No `gz` or `flate` in `src/`, and no `unsafe` (the crate does
  not set `forbid(unsafe_code)` either). `rust-version = "1.100"`.
- **sitemap 0.4.1**: `src/reader.rs` (`SiteMapReader`) and
  `src/writer.rs` (`SiteMapWriter`, `start_sitemapindex`, `priority`).
  No 50,000 check anywhere in `src/`, no `unsafe`, no `rust-version`.
  Last published 2020-11-03.
