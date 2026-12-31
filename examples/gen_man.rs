// Copyright © 2026 Sitemap Gen. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Writes the manual pages of `sitemap-gen` from the definition of its command
//! line, so that they always say what `--help` says.
//!
//! Nothing that it writes is committed; `make man` runs it.
//!
//! ```text
//! cargo run --example gen_man -- [DIRECTORY]
//! ```
//!
//! The pages are `sitemap-gen.1` and one for each command, such as
//! `sitemap-gen-generate.1`. The default directory is `target/man`.

use clap::Command;
use clap_mangen::Man;
use sitemap_gen::utils::create_cli;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// What the definition of the command line does not say about `sitemap-gen`.
const PROGRAM: &str = r#".SH EXIT STATUS
.TP
.B 0
The sitemap was written, or the help text or version was printed.
.TP
.B 1
The sitemap could not be made: a URL or the change frequency is not valid,
there is no
.B http
or
.B https
URL, there are more than 50,000, or a file cannot be read or written.
The reason is on the standard error.
.TP
.B 2
The command or an argument is wrong or missing.
.SH ENVIRONMENT
.TP
.B RUST_LOG
What to log on the standard error:
.BR error ", " warn ", " info ", " debug ", " trace " or " off .
The default is
.BR error .
.SH EXAMPLES
Write a sitemap of two pages:
.PP
.EX
$ sitemap\-gen generate \-o sitemap.xml \e
    \-u https://example.com/ \-u https://example.com/about
.EE
.PP
Write a sitemap of the URLs in a file, one on each line, and say that the
pages change each day:
.PP
.EX
$ sitemap\-gen generate \-o sitemap.xml \-i urls.txt \-c daily
.EE
.SH REPORTING BUGS
Report a bug at <https://github.com/sebastienrousseau/sitemap\-gen/issues>.
.SH SEE ALSO
.BR sitemap\-gen\-generate (1)
.PP
The documentation of the library: <https://docs.rs/sitemap\-gen>
"#;

/// What stands at the end of the page of each command of `sitemap-gen`.
const COMMAND: &str = r#".SH NOTES
The input file has one URL on each line; empty lines are skipped.
The output file is replaced if it exists.
.PP
URLs that are not
.B http
or
.B https
are left out, and a message on the standard error says how many.
The second and later copies of a URL are left out too.
The part of a URL after
.B #
is removed.
Each entry has the date of today.
.PP
The change frequency is
.BR always ", " hourly ", " daily ", " weekly ", " monthly ", " yearly " or " never .
.SH SEE ALSO
.BR sitemap\-gen (1)
for the exit status, the environment, examples and where to report bugs
"#;

/// Writes the page of `cmd` into `out`, with `sections` at its end.
fn write_page(
    cmd: Command,
    sections: &str,
    out: &Path,
) -> io::Result<()> {
    let has_commands = cmd.has_subcommands();
    let man = Man::new(cmd)
        .source(concat!("sitemap-gen ", env!("CARGO_PKG_VERSION")))
        // clap_mangen does not quote an empty date, and man would take the
        // source for it.
        .date(" ")
        .manual("User Commands");
    let mut page = Vec::new();
    man.render_title(&mut page)?;
    man.render_name_section(&mut page)?;
    man.render_synopsis_section(&mut page)?;
    man.render_description_section(&mut page)?;
    man.render_options_section(&mut page)?;
    if has_commands {
        man.render_subcommands_section(&mut page)?;
    }
    page.extend_from_slice(sections.as_bytes());

    let path = out.join(man.get_filename());
    fs::write(&path, page)?;
    println!("wrote {}", path.display());
    Ok(())
}

fn main() -> io::Result<()> {
    let out = env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/man"), PathBuf::from);
    fs::create_dir_all(&out)?;

    let mut program = create_cli().disable_help_subcommand(true);
    program.build();
    for command in program.get_subcommands().cloned() {
        write_page(command, COMMAND, &out)?;
    }
    write_page(program, PROGRAM, &out)
}
