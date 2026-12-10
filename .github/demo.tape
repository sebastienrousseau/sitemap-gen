# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT

# The README's terminal demo: `make demo` (needs vhs, ttyd and ffmpeg).
# Every command below runs one of the crate's own examples.

Output .github/demo.gif

Set Shell "bash"
Set FontSize 15
Set Width 1200
Set Height 640
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms

Hide
Type "export PS1='$ '"
Enter
Type "cargo build -q --examples && cargo build -q --release --features gzip --example index_example && clear"
Enter
Wait@600s /^\$\s*$/
Show

Type "cargo run -q --example lib_example"
Enter
Sleep 5s

Type "clear && cargo run -q --example sitemap_example"
Enter
Sleep 6s

Type "clear && cargo run -q --release --features gzip --example index_example"
Enter
Sleep 8s
