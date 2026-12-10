#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0 OR MIT
set -euo pipefail

# Assert every version-bearing file in this repository agrees with the
# crate version, before a tag exists.
#
# Adapted from rssgen's scripts/verify-release-versions.sh in the 0.0.9
# cycle. sitemap-gen 0.0.8 had Cargo.toml, the README and a dated
# CHANGELOG section all naming 0.0.8 and was never tagged or published;
# this check also requires the release notes the release page is built
# from, so a version cannot reach a tag without them.
#
# Usage:
#   scripts/verify-release-versions.sh            # against Cargo.toml
#   scripts/verify-release-versions.sh 0.0.9      # against an intended version
#   scripts/verify-release-versions.sh v0.0.9     # a leading v is accepted
#
# SITEMAP_GEN_ROOT overrides the repository root (used by the tests).

cd "${SITEMAP_GEN_ROOT:-$(cd "$(dirname -- "$0")/.." && pwd)}"
exec python3 -I - "${1:-}" <<'PY'
import pathlib
import re
import sys

ROOT = pathlib.Path.cwd()
FAILED = []
HIGHLIGHTS = "## Highlights ⭐️"
BULLET = re.compile(r"^\* \*\*[^*]+\*\*: \S")
MSRV_PATTERNS = (
    r"MSRV \((\d+\.\d+(?:\.\d+)?)\)",
    r"Rust (\d+\.\d+(?:\.\d+)?)(?:\+| or newer| or later)",
    r"floor is \*\*Rust (\d+\.\d+(?:\.\d+)?)\*\*",
    r"rust-(\d+\.\d+(?:\.\d+)?)%2B",
)


def report(good, what, detail):
    mark = "ok  " if good else "FAIL"
    print(f"  {mark}  {what:<36} {detail}")
    if not good:
        FAILED.append(what)


def read(rel):
    path = ROOT / rel
    return path.read_text(encoding="utf-8") if path.is_file() else None


def package_field(key):
    block = re.search(r"^\[package\](.*?)(?=^\[|\Z)", read("Cargo.toml") or "", re.S | re.M)
    found = block and re.search(rf'^{key}\s*=\s*"([^"]+)"', block.group(1), re.M)
    return found.group(1) if found else ""


def locked(pkg):
    found = re.search(rf'^name = "{re.escape(pkg)}"\nversion = "([^"]+)"', read("Cargo.lock") or "", re.M)
    return found.group(1) if found else None


def check_lock(name, version):
    own = locked(name)
    report(own == version, "Cargo.lock", own or f"no entry for {name}")
    pin = re.search(r'^oxml\s*=\s*(?:"=([^"]+)"|\{\s*version\s*=\s*"=([^"]+)")', read("Cargo.toml"), re.M)
    if pin:
        want = pin.group(1) or pin.group(2)
        report(locked("oxml") == want, "Cargo.toml oxml pin", f"={want}, lock has {locked('oxml')}")


def check_changelog(version, tagging):
    text = read("CHANGELOG.md") or ""
    heading = re.search(rf"^## \[v?{re.escape(version)}\](.*)$", text, re.M)
    report(bool(heading), "CHANGELOG.md", f"[{version}] section" if heading else f"no [{version}] heading")
    if heading and tagging:
        dated = re.match(r" - \d{4}-\d{2}-\d{2}$", heading.group(1))
        report(bool(dated), "CHANGELOG.md date", heading.group(1).strip() or "undated")


def check_notes(version):
    rel = f"docs/release-notes/{version}.md"
    text = read(rel)
    if text is None or HIGHLIGHTS not in text.splitlines():
        report(False, rel, "missing" if text is None else f"no '{HIGHLIGHTS}' section")
        return
    section = text.split(HIGHLIGHTS + "\n", 1)[1].split("\n## ", 1)[0]
    bullets = [line for line in section.splitlines() if line.strip()]
    shaped = bullets and all(BULLET.match(line) for line in bullets)
    report(bool(shaped), rel, f"{len(bullets)} highlights" if shaped else "highlights not '* **Title**: text'")


def snippet_files():
    files = [ROOT / "README.md"] + sorted((ROOT / "docs").rglob("*.md"))
    return [f for f in files if f.is_file() and "release-notes" not in f.parts]


def check_snippets(name, version):
    for path in snippet_files():
        stale = set()
        for line in path.read_text(encoding="utf-8").splitlines():
            if re.search(rf"\b{re.escape(name)}\s*=\s*[\"{{]", line):
                stale.update(v for v in re.findall(r"\d+\.\d+\.\d+", line) if v != version)
        rel = str(path.relative_to(ROOT))
        report(not stale, rel, "mentions " + ", ".join(sorted(stale)) if stale else "install snippets current")


def floor(v):
    return tuple(int(x) for x in (v.split(".") + ["0", "0"])[:3])


def check_msrv(msrv):
    for rel in ("README.md", "CONTRIBUTING.md", "docs/POLICIES.md"):
        text = read(rel)
        found = {v for p in MSRV_PATTERNS for v in re.findall(p, text or "")}
        stale = sorted(v for v in found if floor(v) != floor(msrv))
        if found:
            report(not stale, f"{rel} MSRV", "says " + ", ".join(stale) if stale else msrv)
    ci = read(".github/workflows/ci.yml") or ""
    job = re.search(r"toolchain: ['\"]?(\d+\.\d+\.\d+)['\"]?\s*# MSRV", ci)
    report(bool(job) and job.group(1) == msrv, "ci.yml MSRV job", job.group(1) if job else "no '# MSRV' toolchain")


def main():
    wanted = sys.argv[1].lstrip("v") if len(sys.argv) > 1 else ""
    version, name, msrv = package_field("version"), package_field("name"), package_field("rust-version")
    if not version or not msrv:
        sys.exit("Cargo.toml has no [package] version or rust-version")
    if wanted and wanted != version:
        sys.exit(f"Cargo.toml says {version}, you asked for {wanted}: bump Cargo.toml first.")
    print(f"Verifying every version-bearing file against {name} {version}\n")
    check_lock(name, version)
    check_changelog(version, bool(wanted))
    check_notes(version)
    check_snippets(name, version)
    check_msrv(msrv)
    print()
    if FAILED:
        sys.exit(f"{len(FAILED)} version mismatch(es); fix them before tagging v{version}.")
    print(f"All version-bearing files agree on {version}.")


main()
PY
