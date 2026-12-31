# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.11]

### Fixed

- **`sitemap-gen` without a command** shows its help on the standard
  error and ends with 2. It did nothing and ended with 0.
- **A failure is a sentence that names the text or the file**, such as
  `sitemap-gen: "nope" is not a valid URL: relative URL without a base`.
  It was the Rust value `Error: UrlError(RelativeUrlWithoutBase)`.
- A run without any `http` or `https` URL fails. It wrote a sitemap
  without entries, which the sitemap schema does not allow, and ended
  with 0.
- URLs that are neither `http` nor `https` are counted in a message on
  the standard error when the sitemap is written without them, such as
  `sitemap-gen: 2 of 3 URLs left out: not http or https.` They were left
  out in silence. The exit status stays 0.
- A line of the input file that is not UTF-8 is an error. It was left
  out in silence.
- A folder given as input file is an error. The program kept reading it
  and never ended.

### Changed

- `utils::read_urls_from_file` and `utils::generate_sitemap` return the
  new `SitemapError::InvalidUrl`, which holds the text, where they
  returned `SitemapError::UrlError`.
- Dependencies: thiserror 2.0.27 and flate2 1.2.0 (Dependabot #65), and
  taiki-e/install-action 2.91.11 in the release workflow (#63).

## [0.0.10]

### Added

- **Manual pages**: `man sitemap-gen` and `man sitemap-gen-generate`.
  `make man` writes them from the definition of the command line.
  `make install` and `make uninstall` are new, take `PREFIX` and
  `DESTDIR`, and include the pages; `make man-check`, which CI runs,
  installs into an empty folder and fails when a page is missing or
  `man` warns.

### Changed

- `sitemap-gen --version` prints `sitemap-gen` and the version, where it
  printed `Sitemap Generator`. The placeholder author in
  `utils::create_cli` is gone.
- Dependencies: thiserror 2.0.24, and taiki-e/install-action 2.91.8 in
  the release workflow.

## [0.0.9] - 2026-12-10

0.0.8 was never tagged or published, so this is the first release on
crates.io since 0.0.7 and carries the changes listed under 0.0.8 too.

### Added

- `examples/index_example.rs`: 120,000 URLs split into three sitemaps
  and a sitemap index, then one sitemap's `lastmod` refreshed in place;
  with `--features gzip` it also prints each file's `.xml.gz` size.
- A terminal demo of the examples (`.github/demo.tape`, `make demo`),
  shown in the README from cloudcdn.pro.
- Release pages in the family's shape: the `release-page` job in
  `release.yml` attaches the `.crate` crates.io serves (checked against
  the registry checksum and the tagged commit), CycloneDX SBOMs, a
  `.sha256` file and build provenance for every asset, and writes
  Highlights from `docs/release-notes/<version>.md`, What's Changed,
  the SHA-256 of every asset and the Full Changelog link.
  `scripts/test-release-page.py` runs those steps against stubs in CI.
- `scripts/verify-release-versions.sh` and the "Release versions" CI
  job: Cargo.lock, the oxml pin, the changelog, the release notes, the
  install snippets and every MSRV statement must agree with
  `Cargo.toml`.
- An `MSRV (1.89.0)` CI job, and an OpenSSF Scorecard workflow.
- `docs/POLICIES.md`, `docs/COMPARISON.md`, `docs/BENCHMARKS.md` and
  `docs/release-notes/0.0.9.md`.

### Changed

- **The README is rewritten to the family standard** and now matches
  the code. It no longer claims news, image and video sitemaps,
  sitemap validation or "optimisation", none of which exist, nor Rust
  1.56 (the floor is 1.89.0); every image loads from cloudcdn.pro.
- `unsafe_code` is `forbid` instead of `allow`; the crate has no
  unsafe code.
- A manual run of the release workflow is always a dry run. The shared
  pipelines workflows are pinned by commit instead of `@main`.
- `lib_example` and `error_example` demonstrate a URL error with input
  `Url::parse` really rejects (`htp:/example.com` parses), and
  `utils_example` writes to the temporary directory instead of the
  working directory.
- **The API docs move to docs.sitemap-gen.co**, on Cloudflare Workers
  instead of GitHub Pages, through the shared `docs.yml` with `host:
  cloudflare`. `/` and `/sitemap_gen` answer with a 301 to
  `/sitemap_gen/index.html`, every page gets security headers, a missing
  page gets a 404 status, and doc.sitemap-gen.co answers with a 301 to
  the same path on docs.sitemap-gen.co.
- `dtt` 0.0.15, with its default `serde` feature off: sitemap-gen never
  serialised dates, and the feature was the only route by which
  `serde_json` reached a runtime build.

### Removed

- `TEMPLATE.md`, an unreferenced README draft with a broken logo URL.
- Six `cargo audit` ignores for crates no longer in `Cargo.lock`
  (`bincode`, `fxhash`, `number_prefix`, `paste`, `proc-macro-error2`,
  `yaml-rust`).

### Security

- **oxml 0.0.22, pinned exactly** (was 0.0.13). It fixes
  GHSA-ccjf-58vf-f66c (fixed in 0.0.21: entity references in
  `<!ATTLIST>` defaults took exponential time or overflowed the stack,
  and entity expansion was quadratic) and GHSA-jxm2-mmgm-ggm5 (fixed in
  0.0.22: the streaming reader's memory grew with the number of distinct
  names). The `=0.0.22` requirement keeps every affected release, 0.0.4
  to 0.0.21, from resolving. sitemap-gen builds documents and serialises
  them; none of the APIs oxml changed in between needed a code change.
  Neither advisory was reachable through sitemap-gen: both are in
  oxml's parser and streaming reader, which sitemap-gen never calls.
  The pin keeps affected releases out of dependents' lockfiles.
- `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650,
  RUSTSEC-2026-0659), now only a dev-dependency through `criterion`;
  `serde` 1.0.230, off the yanked 1.0.229.
- `deny.toml` allows `Unicode-3.0` (the ICU crates under `url`) and
  drops the unused `Unicode-DFS-2016`, so `cargo deny check` passes.

## [0.0.8] - 2026-11-22

Prepared but never tagged or published; these changes first ship in
0.0.9.

### Added

- Sitemap index support for sites with more than 50,000 URLs (#12).
  `split_entries` cuts entries into sitemaps of at most 50,000 URLs,
  in order; `SitemapIndex` serialises a `<sitemapindex>` and refreshes
  one listed sitemap's `lastmod` in place through `upsert`;
  `build_sitemap_set` does both, naming the children `sitemap-<n>.xml`
  under a base URL and dating each from its newest entry.
- Incremental updates: `Sitemap::upsert_entry` replaces the entry with
  the same `loc` (or adds it), `Sitemap::remove_entry` drops one, and
  `Sitemap::latest_lastmod` returns the newest `lastmod`.
- `gzip` feature: `index::gzip` compresses a sitemap or index for
  serving as `.xml.gz`, with `flate2`'s pure-Rust backend. Off by
  default, so default builds gain no dependency.

### Security

- `url` 2.5.9 (RUSTSEC-2026-0592, stack overflow in `Url::origin()`
  on nested `blob:` URLs) and `rustix` 1.1.6 (RUSTSEC-2026-0486,
  xattr functions on a zero-length buffer), both transitive.

### Changed

- `log` 0.4.35 (Dependabot #45).
- `clap` 4.6.9 and `regex` 1.13.2 (Dependabot #49).

### Fixed

- `normalize_urls` returns URLs in the order each first appears instead
  of hash-set order, so the same input gives the same sitemap on every
  run. Duplicates are still dropped, keeping the first occurrence.

### Removed

- The `euxis-commons` and `time` dependencies. No code in the crate
  used either (`time` still arrives through `dtt`); they only added to
  every build and to the supply-chain surface.

## [0.0.7] - 2026-10-31

### Added

- Tag-driven GitHub Actions release workflow (`.github/workflows/release.yml`)
  that runs `./scripts/release-preflight.sh`, cross-platform CI, cross-compiled
  binary builds, SLSA provenance attestation, SPDX SBOM generation, and
  crates.io publishing via OIDC Trusted Publishing.

### Changed

- **Replaced `quick-xml` with `oxml` 0.0.13** for memory-safe, zero-`unsafe`
  W3C XML 1.0 sitemap serialization and parsing.
- **Breaking: the MSRV is now Rust 1.89.0** (was 1.80.0), one floor
  shared with the maintainer's other Rust crates. `rust-version` in
  `Cargo.toml` is the only place sitemap-gen states it.

### Dependencies

- Added `oxml` 0.0.13 and removed `quick-xml` 0.39.
- The minor-and-patch dependency group (Dependabot #40).

## [0.0.2] - 2026-06-21

### Added

- Unified GitHub Actions pipeline (`.github/workflows/ci.yml`) that delegates
  to the shared `sebastienrousseau/pipelines` reusable workflows for CI,
  security, and docs.
- `.github/labeler.yml` for automatic PR labelling (docs, rust, ci, tests,
  dependencies).

### Changed

- **CI consolidation.** Replaced the seven per-concern workflow files
  (`audit.yml`, `check.yml`, `coverage.yml`, `document.yml`, `lint.yml`,
  `release.yml`, `test.yml`) with a single `ci.yml` that fans out to the
  shared pipeline. Concurrency is now gated per-ref to cancel superseded
  runs.
- **Dependabot configuration.** Cadence moved from daily to weekly (Mondays
  at 09:00 UTC), grouped minor/patch updates for the Cargo ecosystem, raised
  the open-PR cap, added labels, and standardised the `chore(deps)` commit
  prefix.
- **Release profile.** `opt-level` raised from `"s"` to `3` to prioritise
  runtime performance over binary size for the published artefact.
- **README.** Rewritten with a centred layout, refreshed badges (now pointing
  at the unified `ci.yml`), corrected install snippets to `0.0.2`, and a
  working `Usage` example that matches the current public API
  (`Sitemap` / `SiteMapData` / `ChangeFreq`).
- Replaced `"".to_string()` with `String::new()` in `utils::format_date` for
  a minor allocation tidy.

### Dependencies

- `scraper` 0.22 -> 0.23 (supersedes #10).
- `criterion` 0.5 -> 0.6 (supersedes #11). Updated the benchmark to import
  `black_box` from `std::hint` per the criterion 0.6 deprecation notice.
- Refreshed `Cargo.lock` via `cargo update` (transitive bumps only).

## [0.0.1] - 2024-10

- Initial public release.
