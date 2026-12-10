// SPDX-License-Identifier: Apache-2.0 OR MIT
#![allow(missing_docs)]
//! A site larger than one sitemap: split 120,000 URLs into sitemaps of
//! at most 50,000, list them in a sitemap index, then refresh one page
//! in place. Run with `--features gzip` to see the `.xml.gz` sizes too.
//!
//! ```bash
//! cargo run --release --example index_example --features gzip
//! ```

use sitemap_gen::{
    build_sitemap_set, ChangeFreq, SiteMapData, Sitemap,
    SitemapIndexEntry, SitemapResult,
};
use std::time::Instant;
use url::Url;

const PAGES: usize = 120_000;

fn main() -> SitemapResult<()> {
    println!("\n🧪 sitemap-gen: sitemap index for {PAGES} URLs\n");
    let base = Url::parse("https://example.com/")?;
    let entries = pages(&base)?;

    let started = Instant::now();
    let mut set = build_sitemap_set(entries, &base, 50_000)?;
    let elapsed = started.elapsed();
    for (name, xml) in &set.sitemaps {
        println!("    ✅ {name}: {} bytes{}", xml.len(), gz_note(xml)?);
    }
    println!(
        "    ⏱  split, index and serialise: {} ms",
        elapsed.as_millis()
    );

    refresh_one_page(&mut set.index)?;
    println!("\n🦀 sitemap_index.xml\n{}", set.index.to_xml()?);
    Ok(())
}

/// One entry per page; every tenth page changed more recently.
fn pages(base: &Url) -> SitemapResult<Vec<SiteMapData>> {
    (0..PAGES)
        .map(|i| {
            let lastmod = if i % 10 == 0 {
                "2026-12-01"
            } else {
                "2026-11-15"
            };
            Ok(SiteMapData {
                loc: base.join(&format!("posts/{i}/"))?,
                lastmod: lastmod.to_string(),
                changefreq: ChangeFreq::Weekly,
            })
        })
        .collect()
}

/// A page listed in `sitemap-2.xml` changed. `upsert_entry` replaces its
/// entry (a fresh `Sitemap` stands in for that file's entries here), and
/// `SitemapIndex::upsert` moves that file's `lastmod` in the index,
/// leaving the other two entries as they were.
fn refresh_one_page(
    index: &mut sitemap_gen::SitemapIndex,
) -> SitemapResult<()> {
    let mut second = Sitemap::new();
    let page = Url::parse("https://example.com/posts/50000/")?;
    let _ = second.upsert_entry(SiteMapData {
        loc: page.clone(),
        lastmod: "2026-12-10".to_string(),
        changefreq: ChangeFreq::Daily,
    })?;
    index.upsert(SitemapIndexEntry {
        loc: Url::parse("https://example.com/sitemap-2.xml")?,
        lastmod: second.latest_lastmod(),
    })?;
    println!(
        "\n    ✅ {page} changed: sitemap-2.xml now dated 2026-12-10"
    );
    Ok(())
}

#[cfg(feature = "gzip")]
fn gz_note(xml: &str) -> SitemapResult<String> {
    Ok(format!(
        ", {} bytes as .xml.gz",
        sitemap_gen::index::gzip(xml)?.len()
    ))
}

#[cfg(not(feature = "gzip"))]
fn gz_note(_xml: &str) -> SitemapResult<String> {
    Ok(String::new())
}
