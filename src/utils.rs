use crate::{
    ChangeFreq, SiteMapData, Sitemap, SitemapError, SitemapResult,
};
use clap::{Arg, ArgAction, Command};
use dtt::{datetime::DateTime, dtt_now};
use indicatif::{ProgressBar, ProgressStyle};
use log::{info, warn};
use std::io::BufRead;
use std::io::Write;
use std::{collections::HashSet, fs::File, io};
use url::Url;

/// Maximum number of URLs allowed in a single sitemap.
pub const MAX_URLS: usize = 50000;

/// Default change frequency for URLs.
pub const DEFAULT_CHANGE_FREQ: &str = "weekly";

/// Creates the command-line interface for the application.
///
/// This function defines all the possible arguments and options
/// for the sitemap generator CLI.
pub fn create_cli() -> Command {
    Command::new("sitemap-gen")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Generates XML sitemaps")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("generate")
                .about("Generates a sitemap")
                .arg(
                    Arg::new("output")
                        .short('o')
                        .long("output")
                        .value_name("FILE")
                        .help("Sets the output file")
                        .required(true),
                )
                .arg(
                    Arg::new("url")
                        .short('u')
                        .long("url")
                        .value_name("URL")
                        .help("Adds a URL to the sitemap")
                        .action(ArgAction::Append)
                        .conflicts_with("input"),
                )
                .arg(
                    Arg::new("input")
                        .short('i')
                        .long("input")
                        .value_name("FILE")
                        .help("Read URLs from a file")
                        .conflicts_with("url"),
                )
                .arg(
                    Arg::new("changefreq")
                        .short('c')
                        .long("changefreq")
                        .value_name("FREQ")
                        .help("Sets the change frequency for all URLs")
                        .default_value(DEFAULT_CHANGE_FREQ),
                )
                .arg(
                    Arg::new("verbose")
                        .short('v')
                        .long("verbose")
                        .help("Enable verbose output")
                        .action(ArgAction::SetTrue),
                ),
        )
}

/// Generates a sitemap based on the provided command-line arguments.
///
/// This function handles the core logic of sitemap generation, including
/// reading URLs, creating sitemap entries, and writing the output file.
///
/// # Arguments
///
/// * `matches` - The matches from the command-line argument parsing
///
/// # Errors
///
/// This function will return an error if:
/// - There are issues reading input files
/// - A URL is not valid
/// - No `http` or `https` URL is left to write
/// - The number of URLs exceeds the maximum limit
/// - Sitemap generation fails
/// - Writing output files fails
pub fn generate_sitemap(
    matches: &clap::ArgMatches,
) -> SitemapResult<()> {
    let output_file = matches.get_one::<String>("output").unwrap();
    let verbose = matches.get_flag("verbose");

    let requested = requested_urls(matches)?;
    let count = requested.len();
    let left_out =
        requested.iter().filter(|url| !is_valid_url(url)).count();
    let urls = normalize_urls(requested);
    if urls.is_empty() {
        // The schema of sitemaps asks for at least one URL.
        return Err(SitemapError::CustomError(
            "There is no http or https URL to write, so there is no sitemap."
                .to_string(),
        ));
    }
    if urls.len() > MAX_URLS {
        return Err(SitemapError::MaxUrlLimitExceeded(urls.len()));
    }

    let changefreq = matches
        .get_one::<String>("changefreq")
        .map_or(DEFAULT_CHANGE_FREQ, String::as_str)
        .parse::<ChangeFreq>()?;

    let progress = verbose.then(|| progress_bar(urls.len()));
    let mut sitemap = Sitemap::new();
    for url in urls {
        if let Some(bar) = &progress {
            bar.set_message(format!("Processing: {url}"));
            bar.inc(1);
        }
        sitemap.add_entry(SiteMapData {
            loc: url,
            lastmod: format_date(dtt_now!()),
            changefreq,
        })?;
    }
    if let Some(bar) = progress {
        bar.finish_with_message("Sitemap generation complete");
    }

    let xml = sitemap.to_xml()?;
    write_output(&xml, output_file)?;
    if left_out > 0 {
        eprintln!(
            "sitemap-gen: {left_out} of {count} URLs left out: not http or https."
        );
    }

    info!("Sitemap generated successfully: {}", output_file);
    Ok(())
}

/// The URLs that the command line names, or that stand in the file it
/// names.
fn requested_urls(
    matches: &clap::ArgMatches,
) -> SitemapResult<Vec<Url>> {
    if let Some(input_file) = matches.get_one::<String>("input") {
        read_urls_from_file(input_file)
    } else if let Some(texts) = matches.get_many::<String>("url") {
        texts.map(|text| parse_url(text)).collect()
    } else {
        Err(SitemapError::CustomError(
            "No URLs provided. Use either -u or -i option.".to_string(),
        ))
    }
}

/// The bar that shows how many of `count` URLs are done.
fn progress_bar(count: usize) -> ProgressBar {
    let bar = ProgressBar::new(count as u64);
    bar.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos:>7}/{len:7} {msg}")
            .unwrap()
            .progress_chars("██-"),
    );
    bar
}

/// Parses `text`, and names it in the error if it is not a URL.
fn parse_url(text: &str) -> SitemapResult<Url> {
    Url::parse(text).map_err(|source| SitemapError::InvalidUrl {
        url: text.to_string(),
        source,
    })
}

/// `error` as a [`SitemapError`] that names `file`.
fn file_error(file: &str, error: &io::Error) -> SitemapError {
    SitemapError::IoError(io::Error::new(
        error.kind(),
        format!("{file}: {error}"),
    ))
}

/// Reads URLs from a file, one URL per line.
///
/// # Arguments
///
/// * `filename` - The name of the file to read URLs from
///
/// # Errors
///
/// This function will return an error if:
/// - The file cannot be opened
/// - There are issues reading lines from the file
/// - Any of the URLs in the file are invalid
pub fn read_urls_from_file(filename: &str) -> SitemapResult<Vec<Url>> {
    let failed = |error| file_error(filename, &error);
    let file = File::open(filename).map_err(failed)?;

    let mut urls = Vec::new();
    for line in io::BufReader::new(file).lines() {
        let line = line.map_err(failed)?;
        if !line.trim().is_empty() {
            urls.push(parse_url(&line)?);
        }
    }
    Ok(urls)
}

/// Normalizes a list of URLs to avoid duplicates.
///
/// This function removes URL fragments and ensures each URL ends with a trailing slash
/// if it doesn't have a path or if the path is just "/".
/// It also logs a warning if duplicate URLs are found after normalization.
/// Invalid URLs (those not using http or https schemes) are filtered out.
///
/// # Arguments
///
/// * `urls` - A vector of URLs to normalize
///
/// # Returns
///
/// A vector of normalized unique URLs, in the order each first appears
pub fn normalize_urls(urls: Vec<Url>) -> Vec<Url> {
    // The set only detects duplicates; the Vec keeps first-seen order
    // so the same input always yields the same sitemap.
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for mut url in urls {
        if !is_valid_url(&url) {
            warn!("Invalid URL scheme: {}", url);
            continue;
        }
        url.set_fragment(None);
        if url.path().is_empty() || url.path() == "/" {
            url.set_path("/");
        }
        if seen.insert(url.clone()) {
            normalized.push(url);
        } else {
            warn!("Duplicate URL found after normalization: {}", url);
        }
    }
    normalized
}

/// Checks if a URL is valid for inclusion in the sitemap.
///
/// This function checks if the URL uses either the HTTP or HTTPS scheme.
///
/// # Arguments
///
/// * `url` - The URL to validate
///
/// # Returns
///
/// `true` if the URL is valid, `false` otherwise
pub fn is_valid_url(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

/// Writes the sitemap XML to an output file.
///
/// # Arguments
///
/// * `xml` - The XML content to write
/// * `output_file` - The name of the output file
///
/// # Errors
///
/// This function will return an error if:
/// - The output file cannot be created
/// - There are issues writing to the file
pub fn write_output(xml: &str, output_file: &str) -> SitemapResult<()> {
    File::create(output_file)
        .and_then(|mut file| file.write_all(xml.as_bytes()))
        .map_err(|error| file_error(output_file, &error))
}

/// Formats a DateTime object into a string suitable for sitemap use.
///
/// # Arguments
///
/// * `dt` - The DateTime object to format
///
/// # Returns
///
/// A string representation of the date in YYYY-MM-DD format
pub fn format_date(dt: DateTime) -> String {
    dt.format("[year]-[month]-[day]")
        .unwrap_or_else(|_| String::new())
}

#[cfg(test)]
mod tests;
