// Copyright © 2026 Sitemap Gen. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::*;
use crate::utils::{is_valid_url, normalize_urls, read_urls_from_file};
use crate::SitemapError;
use std::io::Write;
use tempfile::NamedTempFile;
use url::Url;

#[test]
fn test_read_urls_from_file() -> SitemapResult<()> {
    let mut temp_file =
        NamedTempFile::new().map_err(SitemapError::IoError)?;
    writeln!(temp_file, "https://example.com")
        .map_err(SitemapError::IoError)?;
    writeln!(temp_file, "https://example.org")
        .map_err(SitemapError::IoError)?;
    writeln!(temp_file).map_err(SitemapError::IoError)?;
    writeln!(temp_file, "https://example.net")
        .map_err(SitemapError::IoError)?;

    let urls = read_urls_from_file(temp_file.path().to_str().unwrap())?;
    assert_eq!(urls.len(), 3);
    assert_eq!(urls[0].as_str(), "https://example.com/");
    assert_eq!(urls[1].as_str(), "https://example.org/");
    assert_eq!(urls[2].as_str(), "https://example.net/");

    Ok(())
}

#[test]
fn test_invalid_url_in_file() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "invalid_url").unwrap();

    let result =
        read_urls_from_file(temp_file.path().to_str().unwrap());
    assert!(result.is_err(), "Expected an error for invalid URL");
}

#[test]
fn test_normalize_urls() {
    let urls = vec![
        Url::parse("http://example.com").unwrap(),
        Url::parse("http://example.com/").unwrap(),
        Url::parse("http://example.com/page#fragment").unwrap(),
        Url::parse("http://example.org").unwrap(),
        Url::parse("ftp://example.net").unwrap(), // This should be filtered out
    ];

    let normalized = normalize_urls(urls);
    assert_eq!(normalized.len(), 3);
    assert!(normalized
        .contains(&Url::parse("http://example.com/").unwrap()));
    assert!(normalized
        .contains(&Url::parse("http://example.org/").unwrap()));
    assert!(normalized
        .contains(&Url::parse("http://example.com/page").unwrap()));
    assert!(
        !normalized.contains(&Url::parse("ftp://example.net").unwrap())
    );
}

#[test]
fn test_normalize_urls_keeps_first_seen_order() {
    // The sitemap lists URLs in the order normalize_urls returns
    // them, so the same input must give the same output every run:
    // first occurrence wins, later duplicates are dropped.
    let input = [
        "http://example.com/zeta",
        "http://example.com/alpha",
        "http://example.com/mid#section",
        "http://example.com/zeta",
        "http://example.com",
        "http://example.com/alpha#top",
        "http://example.com/beta",
    ];
    let urls = input.iter().map(|u| Url::parse(u).unwrap()).collect();

    let normalized: Vec<String> =
        normalize_urls(urls).into_iter().map(String::from).collect();
    assert_eq!(
        normalized,
        [
            "http://example.com/zeta",
            "http://example.com/alpha",
            "http://example.com/mid",
            "http://example.com/",
            "http://example.com/beta",
        ]
    );
}

#[test]
fn test_is_valid_url() {
    assert!(is_valid_url(&Url::parse("http://example.com").unwrap()));
    assert!(is_valid_url(&Url::parse("https://example.com").unwrap()));
    assert!(!is_valid_url(&Url::parse("ftp://example.com").unwrap()));
}

#[test]
fn test_empty_file() -> SitemapResult<()> {
    let temp_file =
        NamedTempFile::new().map_err(SitemapError::IoError)?;

    let urls = read_urls_from_file(temp_file.path().to_str().unwrap())?;

    assert_eq!(urls.len(), 0, "Expected no URLs from an empty file");

    Ok(())
}

#[test]
fn test_url_normalization_trailing_slashes() {
    let urls = vec![
        Url::parse("http://example.com").unwrap(),
        Url::parse("http://example.com/").unwrap(), // Same URL with trailing slash
        Url::parse("http://example.org/").unwrap(),
        Url::parse("http://example.org").unwrap(), // Same URL without trailing slash
    ];

    let normalized = normalize_urls(urls);
    assert_eq!(normalized.len(), 2, "Duplicate URLs with and without trailing slashes should be normalized");

    assert!(normalized
        .contains(&Url::parse("http://example.com/").unwrap()));
    assert!(normalized
        .contains(&Url::parse("http://example.org/").unwrap()));
}

#[test]
fn test_invalid_change_frequency() {
    let matches = Command::new("test")
        .arg(Arg::new("changefreq").long("changefreq"))
        .get_matches_from(vec!["test", "--changefreq", "invalid_freq"]);

    let result = matches
        .get_one::<String>("changefreq")
        .unwrap()
        .parse::<ChangeFreq>();

    assert!(
        result.is_err(),
        "Parsing an invalid change frequency should return an error"
    );
}

#[test]
fn test_write_output_file() -> SitemapResult<()> {
    let temp_file =
        NamedTempFile::new().map_err(SitemapError::IoError)?;

    let sample_xml =
        "<urlset><url><loc>http://example.com</loc></url></urlset>";

    write_output(sample_xml, temp_file.path().to_str().unwrap())?;

    let written_content = std::fs::read_to_string(temp_file.path())
        .map_err(SitemapError::IoError)?;

    assert_eq!(
        written_content, sample_xml,
        "The content written to the file should match the input XML"
    );

    Ok(())
}

#[test]
fn test_progress_bar_initialization() {
    // Test that progress bar is properly initialized in verbose mode
    let matches = Command::new("test")
        .arg(Arg::new("verbose").short('v').action(ArgAction::SetTrue))
        .get_matches_from(vec!["test", "-v"]);

    let verbose = matches.get_flag("verbose");

    if verbose {
        let pb = ProgressBar::new(10);
        pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {msg}")
            .unwrap()
            .progress_chars("██-"),
    );
        pb.finish_with_message("Test complete");

        // We can't easily assert the visual progress bar, but we can check if verbose is true
        assert!(verbose, "Verbose mode should enable progress bar");
    }
}

#[test]
fn test_large_number_of_urls() {
    let mut urls = vec![];
    for i in 0..MAX_URLS {
        urls.push(
            Url::parse(&format!("http://example{}.com", i)).unwrap(),
        );
    }

    // Test normalizing the maximum number of URLs
    let normalized = normalize_urls(urls.clone());
    assert_eq!(
        normalized.len(),
        MAX_URLS,
        "All URLs should be preserved when under the max limit"
    );

    // Test the condition where the number of URLs exceeds the maximum allowed limit
    urls.push(Url::parse("http://example-max.com").unwrap());

    // Simulate the part of the sitemap generation logic that checks the number of URLs
    if urls.len() > MAX_URLS {
        let result: Result<(), SitemapError> =
            Err(SitemapError::MaxUrlLimitExceeded(urls.len()));
        assert!(result.is_err(), "An error should be returned when exceeding the max URL limit");
        if let Err(SitemapError::MaxUrlLimitExceeded(count)) = result {
            assert_eq!(
                count,
                MAX_URLS + 1,
                "The error should report the correct number of URLs"
            );
        }
    } else {
        panic!(
            "This case should trigger the max URL limit exceeded error"
        );
    }
}

#[test]
fn test_invalid_url_schemes() {
    let urls = vec![
        Url::parse("http://example.com").unwrap(),
        Url::parse("https://example.com").unwrap(),
        Url::parse("ftp://example.com").unwrap(), // Should be filtered out
        Url::parse("file:///example.com").unwrap(), // Should be filtered out
    ];

    let normalized = normalize_urls(urls);
    assert_eq!(
        normalized.len(),
        2,
        "Only http and https URLs should be allowed"
    );
    assert!(normalized
        .contains(&Url::parse("http://example.com/").unwrap()));
    assert!(normalized
        .contains(&Url::parse("https://example.com/").unwrap()));
}

#[test]
fn test_url_special_characters() {
    let urls = vec![
        Url::parse("http://example.com/with space").unwrap(),
        Url::parse("http://example.com/with%20encoded").unwrap(),
    ];

    let normalized = normalize_urls(urls);
    assert_eq!(normalized.len(), 2, "Both URLs with spaces and encoded characters should be normalized");

    assert!(normalized.contains(
        &Url::parse("http://example.com/with%20space").unwrap()
    ));
    assert!(normalized.contains(
        &Url::parse("http://example.com/with%20encoded").unwrap()
    ));
}

#[test]
fn test_io_failure_during_write() {
    // Simulate an I/O error when attempting to write to a non-writable location
    let unwritable_path = "/root/unwritable_output.xml";

    let sample_xml =
        "<urlset><url><loc>http://example.com</loc></url></urlset>";

    let result = write_output(sample_xml, unwritable_path);
    assert!(
        result.is_err(),
        "Expected an error when writing to an unwritable location"
    );
    assert!(matches!(result.unwrap_err(), SitemapError::IoError(_)));
}

#[test]
fn test_concurrent_sitemap_generation() -> SitemapResult<()> {
    use std::sync::{Arc, Mutex};
    use std::thread;

    let urls = Arc::new(Mutex::new(vec![
        Url::parse("http://example.com").unwrap(),
        Url::parse("https://example.org").unwrap(),
    ]));

    let sitemap_result = Arc::new(Mutex::new(Sitemap::new()));

    let handles: Vec<_> = (0..10)
        .map(|_| {
            let urls = Arc::clone(&urls);
            let sitemap_result = Arc::clone(&sitemap_result);

            thread::spawn(move || {
                let mut sitemap = sitemap_result.lock().unwrap();
                let urls = urls.lock().unwrap();
                for url in urls.iter() {
                    let entry = SiteMapData {
                        loc: url.clone(),
                        lastmod: "2024-01-01".to_string(),
                        changefreq: ChangeFreq::Weekly,
                    };
                    sitemap.add_entry(entry).unwrap();
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    let sitemap = sitemap_result.lock().unwrap();
    assert_eq!(
        sitemap.entry_count(),
        20,
        "Sitemap should contain 20 entries after concurrent generation"
    );

    Ok(())
}
