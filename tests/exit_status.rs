// Copyright © 2026 Sitemap Gen. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `sitemap-gen` ends with 0 only when it did what it was asked, and says
//! in a sentence on the standard error why it did not.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// How `sitemap-gen` ended: its status, and what it said on the standard
/// error.
struct Ending {
    status: Option<i32>,
    message: String,
}

/// Runs `sitemap-gen` in `folder`. A run that takes longer than 20 seconds
/// is stopped and has no status.
fn ending_of(folder: &Path, args: &[&str]) -> Ending {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sitemap-gen"))
        .args(args)
        .current_dir(folder)
        .env_remove("RUST_LOG")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("sitemap-gen should run");
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(20) {
            child.kill().unwrap();
            break;
        }
        sleep(Duration::from_millis(10));
    }
    let out = child.wait_with_output().unwrap();
    Ending {
        status: out.status.code(),
        message: String::from_utf8(out.stderr).unwrap(),
    }
}

/// A folder with a file `urls.txt` that holds `urls`.
fn folder_with(urls: &[u8]) -> (TempDir, PathBuf) {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("urls.txt"), urls).unwrap();
    let sitemap = folder.path().join("sitemap.xml");
    (folder, sitemap)
}

/// `args` must end with 1, write no sitemap, and say `sentence` and
/// nothing else.
fn assert_fails(urls: &[u8], args: &[&str], sentence: &str) {
    let (folder, sitemap) = folder_with(urls);
    let end = ending_of(folder.path(), args);
    assert_eq!(end.status, Some(1), "{args:?}: {}", end.message);
    assert_eq!(end.message, format!("sitemap-gen: {sentence}\n"));
    assert!(!sitemap.exists(), "{args:?} wrote a sitemap");
}

#[test]
fn a_written_sitemap_ends_with_0_in_silence() {
    let from_file = ["generate", "-o", "sitemap.xml", "-i", "urls.txt"];
    let from_url =
        ["generate", "-o", "sitemap.xml", "-u", "https://a.example/"];
    for args in [from_file, from_url] {
        let (folder, sitemap) = folder_with(b"https://a.example/\n");
        let end = ending_of(folder.path(), &args);
        assert_eq!(end.status, Some(0), "{args:?}: {}", end.message);
        assert_eq!(end.message, "", "{args:?}");
        let xml = fs::read_to_string(sitemap).unwrap();
        assert!(xml.contains("<loc>https://a.example/</loc>"), "{xml}");
    }
}

#[test]
fn urls_that_are_left_out_are_counted_in_a_message() {
    let (folder, sitemap) = folder_with(
        b"https://a.example/\n\nftp://a.example/\nmailto:a@a.example\n",
    );
    let end = ending_of(
        folder.path(),
        &["generate", "-o", "sitemap.xml", "-i", "urls.txt"],
    );
    assert_eq!(end.status, Some(0), "{}", end.message);
    assert_eq!(
        end.message,
        "sitemap-gen: 2 of 3 URLs left out: not http or https.\n"
    );
    let xml = fs::read_to_string(sitemap).unwrap();
    assert_eq!(xml.matches("<loc>").count(), 1, "{xml}");
}

#[test]
fn no_command_ends_with_2_and_shows_the_help() {
    let folder = TempDir::new().unwrap();
    let end = ending_of(folder.path(), &[]);
    assert_eq!(end.status, Some(2));
    assert!(
        end.message.contains("Usage: sitemap-gen <COMMAND>"),
        "{}",
        end.message
    );
}

#[test]
fn a_wrong_command_or_argument_ends_with_2() {
    let folder = TempDir::new().unwrap();
    for args in [vec!["nonsense"], vec!["generate"]] {
        let end = ending_of(folder.path(), &args);
        assert_eq!(end.status, Some(2), "{args:?}: {}", end.message);
        assert!(end.message.starts_with("error: "), "{}", end.message);
    }
}

#[test]
fn a_text_that_is_no_url_is_named_in_the_message() {
    let sentence =
        "\"nope\" is not a valid URL: relative URL without a base";
    assert_fails(
        b"",
        &["generate", "-o", "sitemap.xml", "-u", "nope"],
        sentence,
    );
    assert_fails(
        b"https://a.example/\nnope\n",
        &["generate", "-o", "sitemap.xml", "-i", "urls.txt"],
        sentence,
    );
}

#[test]
fn a_run_without_any_url_to_write_fails() {
    assert_fails(
        b"",
        &["generate", "-o", "sitemap.xml"],
        "No URLs provided. Use either -u or -i option.",
    );
    let sentence =
        "There is no http or https URL to write, so there is no sitemap.";
    assert_fails(
        b"\n\n",
        &["generate", "-o", "sitemap.xml", "-i", "urls.txt"],
        sentence,
    );
    assert_fails(
        b"",
        &["generate", "-o", "sitemap.xml", "-u", "ftp://a.example/"],
        sentence,
    );
}

#[test]
fn a_wrong_change_frequency_fails() {
    assert_fails(
        b"https://a.example/\n",
        &[
            "generate",
            "-o",
            "sitemap.xml",
            "-i",
            "urls.txt",
            "-c",
            "often",
        ],
        "Invalid change frequency: often",
    );
}

#[test]
fn a_line_that_is_not_utf8_fails_and_is_not_left_out() {
    assert_fails(
        b"https://a.example/\nhttps://b.example/\xff\n",
        &["generate", "-o", "sitemap.xml", "-i", "urls.txt"],
        "I/O error: urls.txt: stream did not contain valid UTF-8",
    );
}

#[test]
fn a_file_that_cannot_be_opened_is_named_in_the_message() {
    let (folder, _) = folder_with(b"https://a.example/\n");
    for args in [
        ["generate", "-o", "sitemap.xml", "-i", "none.txt"],
        ["generate", "-o", "none.txt/x", "-i", "urls.txt"],
    ] {
        let end = ending_of(folder.path(), &args);
        assert_eq!(end.status, Some(1), "{args:?}: {}", end.message);
        assert!(
            end.message.starts_with("sitemap-gen: I/O error: none.txt"),
            "{args:?}: {}",
            end.message
        );
    }
}

#[test]
fn a_folder_as_input_file_fails_and_does_not_hang() {
    let folder = TempDir::new().unwrap();
    let end = ending_of(
        folder.path(),
        &["generate", "-o", "sitemap.xml", "-i", "."],
    );
    assert_eq!(end.status, Some(1), "{}", end.message);
    assert!(
        end.message.starts_with("sitemap-gen: I/O error: .: "),
        "{}",
        end.message
    );
}
