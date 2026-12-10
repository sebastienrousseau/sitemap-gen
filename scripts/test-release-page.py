#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Run the release workflow's page-building steps against stubs.

Each test lifts a step's `run:` script out of
.github/workflows/release.yml and executes it with stub `curl`,
`cargo` and `gh` binaries, so a change to the workflow that breaks the
release page fails on a pull request instead of on release day.
Nothing is published and the network is never used. Adapted from
metadata-gen's scripts/test-release-page.py.

    python3 -I scripts/test-release-page.py
"""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
WORKFLOW = (ROOT / ".github/workflows/release.yml").read_text(encoding="utf-8")
CRATE = "sitemap-gen"
VERSION = "0.0.0"
SHA = "a" * 40
OWN = [f"{CRATE}-{VERSION}.cdx.json", f"{CRATE}-{VERSION}.cdx.xml", f"{CRATE}-{VERSION}.crate"]
BUILT = ["aarch64-apple-darwin.tar.gz", "sbom.spdx.json", "x86_64-unknown-linux-gnu.tar.gz"]


def step(name: str) -> str:
    """The `run:` script of the step called `name`, dedented."""
    body = WORKFLOW.split(f"      - name: {name}\n", 1)[1]
    body = body.split("        run: |\n", 1)[1]
    lines = []
    for line in body.splitlines():
        if line.strip() and not line.startswith("          "):
            break
        lines.append(line[10:])
    return "\n".join(lines)


def stubs(directory: Path, tools: dict) -> str:
    """Write executable stubs and return a PATH that finds them first."""
    directory.mkdir()
    for name, source in tools.items():
        tool = directory / name
        tool.write_text("#!/bin/bash\n" + source)
        tool.chmod(0o755)
    return str(directory) + os.pathsep + os.environ.get("PATH", os.defpath)


def run(script: str, cwd: Path, env: dict) -> subprocess.CompletedProcess:
    base = {"GITHUB_REF_NAME": f"v{VERSION}", "GITHUB_SHA": SHA,
            "GITHUB_REPOSITORY": f"sebastienrousseau/{CRATE}", "CRATE": CRATE,
            "LC_ALL": "C"}
    return subprocess.run(["bash", "-c", script], cwd=cwd, env={**base, **env},
                          capture_output=True, text=True, check=False, timeout=30)


def git(cwd: Path, *args: str) -> None:
    """Git without the caller's config: no signing, a fixed identity."""
    env = {"PATH": os.environ.get("PATH", os.defpath), "GIT_CONFIG_GLOBAL": os.devnull,
           "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t",
           "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
    subprocess.run(["git", *args], cwd=cwd, env=env, check=True)


def crate_archive(path: Path, vcs: dict) -> str:
    """A .crate holding only .cargo_vcs_info.json; returns its SHA-256."""
    with tempfile.TemporaryDirectory() as tmp:
        info = Path(tmp, ".cargo_vcs_info.json")
        info.write_text(json.dumps(vcs))
        with tarfile.open(path, "w:gz") as tar:
            tar.add(info, arcname=f"{CRATE}-{VERSION}/.cargo_vcs_info.json")
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fill(directory: Path, names: list) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    for name in names:
        (directory / name).write_text(name)


class Highlights(unittest.TestCase):
    """Only the Highlights section reaches the page, last bullet included."""

    def extract(self, text: str) -> str:
        with tempfile.TemporaryDirectory() as tmp:
            notes = Path(tmp, "notes.md")
            notes.write_text(text, encoding="utf-8")
            line = next(l.strip() for l in step("Compose the release page").splitlines()
                        if l.strip().startswith("awk "))
            result = subprocess.run(["bash", "-c", line], env={"notes": str(notes)},
                                    capture_output=True, text=True, check=True)
            return result.stdout.rstrip()

    def test_section_is_cut_at_the_next_heading(self) -> None:
        want = "## Highlights ⭐️\n\n* **First**: kept.\n* **Last**: kept."
        for suffix in ["", "\n", "\n\n## Upgrade notes\nNot a highlight.\n"]:
            with self.subTest(suffix=suffix):
                self.assertEqual(self.extract("# Release\n\nIntro.\n\n" + want + suffix), want)

    def test_release_notes_keep_the_reference_shape(self) -> None:
        notes = sorted((ROOT / "docs/release-notes").glob("*.md"))
        self.assertTrue(notes)
        for path in notes:
            with self.subTest(notes=path.name):
                lines = self.extract(path.read_text(encoding="utf-8")).splitlines()
                self.assertEqual(lines[0], "## Highlights ⭐️")
                bullets = [l for l in lines[1:] if l.strip()]
                self.assertTrue(2 <= len(bullets) <= 4, bullets)
                for bullet in bullets:
                    self.assertRegex(bullet, r"^\* \*\*[^*]+\*\*: \S")
                    self.assertNotIn("—", bullet)


class Crate(unittest.TestCase):
    """The attached crate is the registry's, from the tagged commit."""

    def package(self, vcs: dict, checksum=None) -> subprocess.CompletedProcess:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "registry.crate"
            digest = checksum or crate_archive(archive, vcs)
            if checksum:
                crate_archive(archive, vcs)
            api = json.dumps({"version": {"crate": CRATE, "num": VERSION, "checksum": digest}})
            path = stubs(root / "bin", {
                "curl": f'case "$*" in *--output*) cp "$ARCHIVE" "dist/{CRATE}-{VERSION}.crate" ;;\n'
                        f"  *) printf '%s' '{api}' ;;\nesac\n",
                "cargo": 'for a in "$@"; do case "$prev" in --format) f="$a" ;; esac; prev="$a"; done\n'
                         f'printf "{{}}" > "{CRATE}-{VERSION}.cdx.$f"\n',
            })
            result = run(step("Crate and SBOM"), root, {"PATH": path, "ARCHIVE": str(archive)})
            if result.returncode == 0:
                self.assertEqual(sorted(p.name for p in (root / "dist").iterdir()), OWN)
            return result

    def test_matching_crate_is_accepted(self) -> None:
        result = self.package({"git": {"sha1": SHA}, "path_in_vcs": ""})
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_wrong_commit_dirty_tree_or_checksum_is_refused(self) -> None:
        for vcs, checksum in [({"git": {"sha1": "b" * 40}}, None),
                              ({"git": {"sha1": SHA, "dirty": True}}, None),
                              ({"git": {}}, None),
                              ({"git": {"sha1": SHA}}, "c" * 64)]:
            with self.subTest(vcs=vcs, checksum=checksum):
                self.assertNotEqual(self.package(vcs, checksum).returncode, 0)


class Draft(unittest.TestCase):
    """The draft's build assets join the page; this job's stale ones do not."""

    def collect(self, on_draft: list) -> tuple:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fill(root / "dist", OWN)
            fill(root / "remote", on_draft)
            path = stubs(root / "bin", {
                "gh": 'mkdir -p draft && cp -r "$REMOTE"/. draft/\n',
            })
            result = run(step("Collect the draft's assets"), root,
                         {"PATH": path, "REMOTE": str(root / "remote")})
            listed = (root / "draft-assets.txt").read_text().split() if result.returncode == 0 else []
            return result, sorted(p.name for p in (root / "dist").iterdir()), listed

    def test_build_assets_join_and_stale_page_assets_are_dropped(self) -> None:
        stale = [f"{CRATE}-{VERSION}.crate", f"{CRATE}-{VERSION}.sha256"]
        result, dist, listed = self.collect(BUILT + stale)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(listed, BUILT)
        self.assertEqual(dist, sorted(BUILT + OWN))

    def test_a_draft_without_build_assets_is_refused(self) -> None:
        result, _, _ = self.collect([])
        self.assertNotEqual(result.returncode, 0)


class Page(unittest.TestCase):
    """Provenance ships as assets, and the page checksums every asset."""

    def test_checksum_file_lists_every_other_asset(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fill(root / "dist", BUILT + OWN)
            result = run(step("Checksum file"), root, {"PATH": os.environ["PATH"]})
            self.assertEqual(result.returncode, 0, result.stderr)
            listed = (root / f"dist/{CRATE}-{VERSION}.sha256").read_text().split()
            self.assertEqual(listed[1::2], sorted(BUILT + OWN))

    def test_bundle_and_envelope_are_attached(self) -> None:
        envelope = {"payload": "e30=", "payloadType": "application/vnd.in-toto+json",
                    "signatures": [{"sig": "AA=="}]}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "dist").mkdir()
            bundle = root / "bundle.json"
            bundle.write_text(json.dumps({"verificationMaterial": {}, "dsseEnvelope": envelope}))
            result = run(step("Attach the provenance"), root,
                         {"PATH": os.environ["PATH"], "BUNDLE": str(bundle)})
            self.assertEqual(result.returncode, 0, result.stderr)
            dist = root / "dist"
            self.assertEqual((dist / f"{CRATE}-{VERSION}.sigstore.json").read_text(),
                             bundle.read_text())
            envelopes = (dist / f"{CRATE}-{VERSION}.intoto.jsonl").read_text().splitlines()
            self.assertEqual([json.loads(e) for e in envelopes], [envelope])

    def test_page_has_the_reference_sections_in_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for args in (["init", "-q"], ["commit", "-q", "--allow-empty", "-m", "base"],
                         ["tag", "v0.0.0-prev"], ["commit", "-q", "--allow-empty", "-m", "head"],
                         ["tag", f"v{VERSION}"]):
                git(root, *args)
            notes = root / f"docs/release-notes/{VERSION}.md"
            notes.parent.mkdir(parents=True)
            notes.write_text("# x\n\n## Highlights ⭐️\n\n* **One**: a.\n", encoding="utf-8")
            fill(root / "dist", ["a.crate", "a.sha256"])
            generated = ("## What's Changed\n* fix by @x in https://e/pull/1\n\n"
                         "**Full Changelog**: https://e/compare/a...b")
            path = stubs(root / "bin", {"gh": 'printf "%s\\n" "$NOTES"\n'})
            result = run(step("Compose the release page"), root, {"PATH": path, "NOTES": generated})
            self.assertEqual(result.returncode, 0, result.stderr)
            page = (root / "body.md").read_text(encoding="utf-8")
            order = [page.index(h) for h in ["## Highlights ⭐️", "## What's Changed",
                                             "## Checksums", "**Full Changelog**"]]
            self.assertEqual(order, sorted(order))
            self.assertEqual(page.count("**Full Changelog**"), 1)
            self.assertIn(f"compare/v0.0.0-prev...v{VERSION}", page)
            self.assertIn("SHA-256 of every asset attached to this release:", page)
            block = page.split("```text\n", 1)[1].split("```", 1)[0].split()
            self.assertEqual(block[1::2], ["a.crate", "a.sha256"])


class Publish(unittest.TestCase):
    """The draft is published only holding exactly the checksummed assets."""

    def publish(self, released: list) -> tuple:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fill(root / "dist", BUILT + OWN)
            (root / "draft-assets.txt").write_text("\n".join(BUILT) + "\n")
            (root / "body.md").write_text("page\n")
            log = root / "gh.log"
            path = stubs(root / "bin", {
                "gh": 'echo "$*" >> "$LOG"\n'
                      'if [ "$2" = view ]; then printf "%s\\n" $RELEASED; fi\n',
            })
            result = run(step("Publish the release page"), root,
                         {"PATH": path, "LOG": str(log), "RELEASED": " ".join(released)})
            return result, log.read_text().splitlines() if log.exists() else []

    def test_uploads_only_new_assets_and_publishes_with_the_title(self) -> None:
        result, calls = self.publish(BUILT + OWN)
        self.assertEqual(result.returncode, 0, result.stderr)
        upload = next(c for c in calls if c.startswith("release upload"))
        self.assertTrue(upload.endswith("--clobber -- " + " ".join(OWN)), upload)
        edit = next(c for c in calls if c.startswith("release edit"))
        self.assertIn(f"--title {CRATE} {VERSION}", edit)
        self.assertIn("--draft=false", edit)

    def test_an_asset_outside_the_checksum_list_fails_the_job(self) -> None:
        for released in (BUILT + OWN + ["extra.spdx.json"], BUILT[1:] + OWN):
            with self.subTest(released=released):
                result, _ = self.publish(released)
                self.assertNotEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
