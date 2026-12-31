// Copyright © 2026 Sitemap Gen. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! `sitemap-gen --help` and `--version` name the program, print to the
//! standard output and end with 0.

use std::process::Command;

/// What `sitemap-gen` prints; it must end with 0 and be silent on the
/// standard error.
fn stdout_of(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_sitemap-gen"))
        .args(args)
        .output()
        .expect("sitemap-gen should run");
    assert!(out.status.success(), "{args:?}: {out:?}");
    assert!(out.stderr.is_empty(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn help_goes_to_the_standard_output() {
    assert!(stdout_of(&["--help"]).contains("Usage: sitemap-gen"));
    assert!(stdout_of(&["generate", "--help"])
        .contains("Usage: sitemap-gen generate"));
}

#[test]
fn version_names_the_program() {
    assert_eq!(
        stdout_of(&["--version"]),
        format!("sitemap-gen {}\n", env!("CARGO_PKG_VERSION"))
    );
}
