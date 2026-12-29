"""tools/expedition_helper/release.py and its workflow: check, notes, cut, on synthetic files.

Every case in `Check`, `Notes` and `Cut` builds a minimal copy of the files
that carry the expedition helper's version and of its guide's "Release notes"
in a temporary folder; `cut` runs against a git repository there whose
`origin` is a bare repository beside it, so nothing touches this checkout or
the network.

The baseline is a consistent tree at 1.2.0 that `check` accepts and `cut`
tags `expedition-helper-v1.2.0`. The targets are the refusals: a file that
disagrees (named), a version with no or empty notes, uncommitted changes, a
HEAD behind the remote's branch, and a tag that already exists here or on the
remote. The workspace lists its members as `["crates/*", "src-tauri"]`, and
the reading of them is the crafting helper tool's, so what is checked here is
that it sees this app's four members and that its errors name this app's
folder. A path package in `Cargo.lock` that is not a member (the shared
`apps/shared/` crates, the quest tracker's readers) carries its own version
and is not read.

`Workflow` reads `.github/workflows/expedition-helper-release.yml` as text (no
YAML parser is installed) and checks each property the release path relies on.
Every property has a broken copy of the file that must be caught, and a
property without one fails the test. The signing checks are the waystone
roller test's, for this app's one exe name, `Expedition.Helper.exe` (the built
`Expedition Helper.exe` as GitHub stores it).

`Steps` runs the workflow's own lines with bash in a temporary folder: the
Collect step on a fake build; the sign step with an `npm` that writes a
made-up signature, with and without the key; and the release step with a `gh`
that only writes down its arguments, which shows that both the create and the
re-upload path hand it the exe with its display label as one argument. No
real `npm` or `gh` runs.

`RealTree` checks the real checkout, so a version bump that misses a file
fails here first. It needs the app and its guide in place.
"""
import base64
import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.expedition_helper import release  # noqa: E402
# The helpers only, as a module: binding its TestCase classes here would run them twice.
from tests import test_waystone_roller_release as wr_test  # noqa: E402

WORKFLOW = ROOT / ".github" / "workflows" / "expedition-helper-release.yml"

GUIDE = """# Expedition Helper

Intro.

## Release notes

### 1.2.0

- First item, wrapped
  onto a second line.
- Second item.

  A paragraph after the list,
  wrapped too.

### 1.2.0-rc1

- A pre-release whose heading starts with the same text.

### 1.1.0 (older)

- Old item.

## After the notes
"""

# Member directory -> package name. `crates/*` matches the first three.
MEMBER_DIRS = {"crates/eh-app": "eh-app", "crates/eh-core": "eh-core", "crates/eh-watch": "eh-watch",
               "src-tauri": "expedition-helper"}
MEMBERS = tuple(MEMBER_DIRS.values())
SIBLINGS = tuple(form for name in ("quest tracker", "waystone roller", "crafting helper")
                 for form in (name, name.replace(" ", "-"), name.replace(" ", "_"), name.replace(" ", ".")))


def write_tree(root: Path, version: str = "1.2.0", guide: str = GUIDE, lag: dict | None = None,
               extra_lock: str = "") -> None:
    """A minimal app tree at `version`; `lag` overrides one file's version.

    `extra_lock` is appended to `Cargo.lock` as written.
    """
    lag = lag or {}
    app = root / "apps" / "expedition-helper"
    (app / "src-tauri").mkdir(parents=True)
    (root / "docs" / "expedition-helper").mkdir(parents=True)

    def v(key: str) -> str:
        return lag.get(key, version)

    (app / "package.json").write_text(json.dumps({"name": "expedition-helper-ui", "version": v("package")}),
                                      encoding="utf-8")
    (app / "package-lock.json").write_text(json.dumps(
        {"name": "expedition-helper-ui", "version": v("lock"), "packages": {"": {"version": v("lock-root")}}}),
        encoding="utf-8")
    (app / "src-tauri" / "tauri.conf.json").write_text(json.dumps({"version": v("tauri")}), encoding="utf-8")
    (app / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["crates/*", "src-tauri"]\n\n[workspace.package]\nversion = "%s"\n'
        % v("cargo"), encoding="utf-8")
    for member, name in MEMBER_DIRS.items():
        (app / member).mkdir(parents=True, exist_ok=True)
        (app / member / "Cargo.toml").write_text(
            '[package]\nname = "%s"\nversion.workspace = true\n' % name, encoding="utf-8")
    lock = "version = 4\n\n"
    for name in MEMBERS:
        lock += '[[package]]\nname = "%s"\nversion = "%s"\n\n' % (name, v("lock-" + name))
    lock += '[[package]]\nname = "serde"\nversion = "9.9.9"\nsource = "registry+https://example.invalid"\n'
    (app / "Cargo.lock").write_text(lock + extra_lock, encoding="utf-8")
    (root / "docs" / "expedition-helper" / "README.md").write_text(guide, encoding="utf-8")


def git(cwd: Path, *args: str) -> str:
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True).stdout.strip()


class Check(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.app = self.root / "apps" / "expedition-helper"

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_consistent_tree_passes(self):
        write_tree(self.root)
        self.assertEqual(release.check(None, self.root), "1.2.0")
        self.assertEqual(release.check("1.2.0", self.root), "1.2.0")

    def test_every_member_the_glob_matches_is_read(self):
        write_tree(self.root)
        found = release.versions(self.root)
        for name in MEMBERS:
            self.assertEqual(found["Cargo.lock " + name], "1.2.0")
        self.assertNotIn("Cargo.lock serde", found)

    def test_a_member_that_writes_its_own_version_is_read_there_too(self):
        write_tree(self.root)
        manifest = self.app / "crates" / "eh-core" / "Cargo.toml"
        manifest.write_text('[package]\nname = "eh-core"\nversion = "1.1.0"\n', encoding="utf-8")
        with self.assertRaises(release.ReleaseError) as e:
            release.check("1.2.0", self.root)
        self.assertIn("crates/eh-core/Cargo.toml [package] is 1.1.0", str(e.exception))

    def test_a_lagging_file_is_named(self):
        cases = [("package", "package.json"), ("lock", "package-lock.json is"),
                 ("lock-root", 'packages[""]'), ("tauri", "tauri.conf.json"), ("cargo", "Cargo.toml [workspace")]
        cases += [("lock-" + name, "Cargo.lock " + name) for name in MEMBERS]
        for key, where in cases:
            with self.subTest(key=key), tempfile.TemporaryDirectory() as d:
                write_tree(Path(d), lag={key: "1.1.0"})
                with self.assertRaises(release.ReleaseError) as e:
                    release.check("1.2.0", Path(d))
                self.assertIn(where, str(e.exception))

    def test_an_error_about_a_member_names_this_apps_folder(self):
        # The reading is the crafting helper tool's, whose own errors name
        # `apps/crafting-helper`.
        write_tree(self.root)
        (self.app / "crates" / "eh-half").mkdir()
        with self.assertRaises(release.ReleaseError) as e:
            release.check("1.2.0", self.root)
        self.assertIn("apps/expedition-helper/crates/eh-half has no Cargo.toml", str(e.exception))
        self.assertNotIn("crafting", str(e.exception))
        (self.app / "Cargo.toml").write_text(
            '[workspace]\nmembers = ["parts/*"]\n\n[workspace.package]\nversion = "1.2.0"\n', encoding="utf-8")
        with self.assertRaises(release.ReleaseError) as e:
            release.check("1.2.0", self.root)
        self.assertIn("'parts/*' matches no directory under apps/expedition-helper", str(e.exception))

    def test_a_path_crate_of_another_workspace_is_not_a_member(self):
        # The shared crates and the quest tracker's readers are in the lock
        # with no source, each at its own workspace's version.
        write_tree(self.root, extra_lock='\n[[package]]\nname = "ep-update"\nversion = "0.9.0"\n'
                                         '\n[[package]]\nname = "qt-capture"\nversion = "0.8.0"\n')
        self.assertEqual(release.check("1.2.0", self.root), "1.2.0")
        found = release.versions(self.root)
        self.assertNotIn("Cargo.lock ep-update", found)
        self.assertNotIn("Cargo.lock qt-capture", found)

    def test_a_member_missing_from_the_lock_is_named(self):
        # Negative control for the case above: a member the lock does not
        # list fails rather than going unchecked.
        write_tree(self.root)
        lock = self.app / "Cargo.lock"
        lock.write_text(lock.read_text(encoding="utf-8").replace('name = "eh-watch"', 'name = "other"'),
                        encoding="utf-8")
        with self.assertRaises(release.ReleaseError) as e:
            release.check("1.2.0", self.root)
        self.assertIn("eh-watch", str(e.exception))

    def test_a_version_the_files_do_not_carry_fails(self):
        write_tree(self.root)
        with self.assertRaises(release.ReleaseError):
            release.check("1.3.0", self.root)

    def test_missing_or_empty_notes_fail(self):
        write_tree(self.root, version="1.3.0")
        with self.assertRaises(release.ReleaseError) as e:
            release.check(None, self.root)
        self.assertIn("no release notes for 1.3.0", str(e.exception))
        self.assertIn("docs/expedition-helper/README.md", str(e.exception))
        empty = GUIDE.replace("### 1.2.0\n\n- First item, wrapped\n  onto a second line.\n- Second item.\n\n"
                              "  A paragraph after the list,\n  wrapped too.\n", "### 1.2.0\n\n")
        self.assertNotEqual(empty, GUIDE)
        with tempfile.TemporaryDirectory() as d:
            write_tree(Path(d), guide=empty)
            with self.assertRaises(release.ReleaseError) as e:
                release.check(None, Path(d))
            self.assertIn("empty", str(e.exception))

    def test_a_guide_without_release_notes_fails(self):
        write_tree(self.root, guide=GUIDE.replace("## Release notes", "## Notes"))
        with self.assertRaises(release.ReleaseError) as e:
            release.check(None, self.root)
        self.assertIn('no "## Release notes" section', str(e.exception))


class Notes(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        write_tree(self.root)

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_section_stops_at_the_next_version(self):
        text = release.changelog("1.2.0", self.root)
        self.assertNotIn("Old item", text)
        self.assertNotIn("pre-release", text)
        self.assertEqual(release.changelog("1.1.0", self.root), "- Old item.")

    def test_a_heading_matches_the_version_then_space_or_end_only(self):
        # Negative control for the heading rule: "1.2.0" must not pick up
        # "### 1.2.0-rc1", and "1.2" names no section at all.
        self.assertIn("pre-release", release.changelog("1.2.0-rc1", self.root))
        with self.assertRaises(release.ReleaseError):
            release.changelog("1.2", self.root)

    def test_items_and_paragraphs_are_unwrapped(self):
        self.assertIn("\n- First item, wrapped onto a second line.\n- Second item.\n\n"
                      "  A paragraph after the list, wrapped too.\n", release.notes("1.2.0", self.root))

    def test_the_header_names_the_app_its_files_and_the_guide_at_the_tag(self):
        body = release.notes("1.2.0", self.root)
        self.assertTrue(body.startswith("Expedition Helper 1.2.0"))
        # The list shows one name and the download has another; both are said.
        self.assertIn("shows it as `Expedition Helper`, and it downloads as `Expedition.Helper.exe`", body)
        for needed in ("`SHA256SUMS.txt`", "`Expedition.Helper.exe.minisig`", "WebView2", "64-bit", "English",
                       "/blob/expedition-helper-v1.2.0/docs/expedition-helper/README.md"):
            self.assertIn(needed, body)
        # Negative control: no sibling's header leaks in, and there is no
        # second, kebab-case exe to name.
        for other in SIBLINGS + ("expedition-helper.exe",):
            self.assertNotIn(other, body.lower())

    def test_out_writes_the_same_body_with_lf_ends(self):
        out = self.root / "notes.md"
        with mock.patch.object(release, "notes", return_value="one\ntwo\n") as notes:
            self.assertEqual(release.main(["notes", "1.2.0", "--out", str(out)]), 0)
        notes.assert_called_once_with("1.2.0")
        self.assertEqual(out.read_bytes(), b"one\ntwo\n")


class Cut(unittest.TestCase):
    TAG = "expedition-helper-v1.2.0"

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.remote = base / "remote.git"
        self.root = base / "work"
        git(base, "init", "--quiet", "--bare", str(self.remote))
        git(base, "init", "--quiet", "-b", "main", str(self.root))
        git(self.root, "config", "user.email", "test@example.invalid")
        git(self.root, "config", "user.name", "test")
        git(self.root, "config", "core.autocrlf", "false")
        write_tree(self.root)
        git(self.root, "add", "-A")
        git(self.root, "commit", "--quiet", "-m", "tree")
        git(self.root, "remote", "add", "origin", str(self.remote))
        git(self.root, "push", "--quiet", "origin", "main")

    def tearDown(self):
        self.tmp.cleanup()

    def remote_tags(self) -> str:
        return git(self.root, "ls-remote", "--tags", "origin")

    def test_cut_tags_and_pushes_only_when_asked(self):
        self.assertEqual(release.cut(root=self.root), self.TAG)
        self.assertEqual(git(self.root, "cat-file", "-t", self.TAG), "tag")
        self.assertEqual(git(self.root, "tag", "-l", "--format=%(contents:subject)", self.TAG),
                         "Expedition Helper 1.2.0")
        self.assertEqual(self.remote_tags(), "")
        git(self.root, "push", "--quiet", "origin", "refs/tags/" + self.TAG)
        git(self.root, "tag", "-d", self.TAG)
        with self.assertRaises(release.ReleaseError) as e:
            release.cut(root=self.root)
        self.assertIn("already exists on origin", str(e.exception))

    def test_cut_with_push_reaches_the_remote(self):
        release.cut(push=True, root=self.root)
        self.assertIn("refs/tags/" + self.TAG, self.remote_tags())

    def test_the_command_pushes_only_with_its_flag(self):
        for argv, push in ((["cut"], False), (["cut", "--push"], True)):
            with self.subTest(argv=argv), mock.patch.object(release, "cut", return_value=self.TAG) as cut, \
                    mock.patch("builtins.print") as printed:
                self.assertEqual(release.main(argv), 0)
                cut.assert_called_once_with(push=push, remote="origin", branch="main")
                said = printed.call_args.args[0]
                self.assertEqual("git push origin refs/tags/" + self.TAG in said, not push, said)

    def test_another_apps_tag_does_not_block_the_cut(self):
        # Negative control for the tag checks: a sibling's tag at the same
        # version is a different tag.
        for tag in ("quest-tracker-v1.2.0", "waystone-roller-v1.2.0", "crafting-helper-v1.2.0"):
            git(self.root, "tag", tag)
            git(self.root, "push", "--quiet", "origin", "refs/tags/" + tag)
        self.assertEqual(release.cut(root=self.root), self.TAG)

    def test_a_local_tag_is_refused(self):
        git(self.root, "tag", self.TAG)
        with self.assertRaises(release.ReleaseError) as e:
            release.cut(root=self.root)
        self.assertIn("already exists here", str(e.exception))

    def test_uncommitted_changes_are_refused(self):
        (self.root / "docs" / "expedition-helper" / "README.md").write_text(GUIDE + "\nmore\n", encoding="utf-8")
        with self.assertRaises(release.ReleaseError) as e:
            release.cut(root=self.root)
        self.assertIn("uncommitted", str(e.exception))
        self.assertEqual(git(self.root, "tag", "--list"), "")

    def test_a_head_off_the_remote_tip_is_refused(self):
        (self.root / "extra.txt").write_text("x\n", encoding="utf-8")
        git(self.root, "add", "extra.txt")
        git(self.root, "commit", "--quiet", "-m", "unpushed")
        with self.assertRaises(release.ReleaseError) as e:
            release.cut(root=self.root)
        self.assertIn("is not the tip of origin/main", str(e.exception))
        self.assertEqual(git(self.root, "tag", "--list"), "")

    def test_an_inconsistent_tree_is_refused_before_git(self):
        (self.root / "apps" / "expedition-helper" / "package.json").write_text(
            json.dumps({"name": "expedition-helper-ui", "version": "1.3.0"}), encoding="utf-8")
        with self.assertRaises(release.ReleaseError) as e:
            release.cut(root=self.root)
        self.assertIn("version mismatch", str(e.exception))


COLLECT_STEP, SIGN_STEP, RELEASE_STEP = wr_test.COLLECT_STEP, wr_test.SIGN_STEP, wr_test.RELEASE_STEP
EXE = "Expedition.Helper.exe"
LABELLED_EXE = "dist-release/Expedition.Helper.exe#Expedition Helper"
SUMS, SIGNATURE = "dist-release/SHA256SUMS.txt", "dist-release/Expedition.Helper.exe.minisig"
COLLECT_EXE = 'cp "apps/expedition-helper/target/release/Expedition Helper.exe" dist-release/Expedition.Helper.exe'
ASSETS = 'assets=("%s" %s %s)' % (LABELLED_EXE, SUMS, SIGNATURE)
NOTES_LINE = "python -m tools.expedition_helper.release notes"
# The toolchains the other three release workflows pin too.
TOOLCHAINS = ('python-version: "3.13"', 'node-version: "24.19.0"',
              "rustup toolchain install 1.98.1 --profile minimal", "rustup default 1.98.1")


def step_lines(text: str, name: str) -> list[str]:
    """The `run: |` lines of the workflow's step `name`, stripped."""
    body = next((body for step, body in wr_test.workflow_steps(text) if step == name), [])
    return body[body.index("run: |") + 1:] if "run: |" in body else []


def attached(text: str) -> list[str]:
    """The arguments bash makes of the release step's one `assets=(...)`."""
    arrays = [line for line in step_lines(text, RELEASE_STEP) if line.startswith("assets=(") and line.endswith(")")]
    return shlex.split(arrays[0][len("assets=("):-1]) if len(arrays) == 1 else []


def workflow_properties(text: str) -> dict[str, bool]:
    """Each property the release path relies on, and whether `text` has it."""
    lines = [line.strip() for line in text.splitlines()]
    assets = attached(text)
    paths, labels = [a.partition("#")[0] for a in assets], {a for a in assets if "#" in a}
    properties = {
        "tag trigger": '- "expedition-helper-v*"' in lines,
        "manual run with a tag input": "workflow_dispatch:" in lines and "tag:" in lines,
        "contents: write": "contents: write" in lines,
        "concurrency group":
            "group: expedition-helper-release-${{ github.event.inputs.tag || github.ref_name }}" in lines,
        "repository guard": "if: github.repository == 'S-Borkowski/ExilePact2'" in lines,
        "windows runner": "runs-on: windows-latest" in lines,
        "builds the tag": "ref: refs/tags/${{ env.TAG }}" in lines,
        "refuses another tag": "expedition-helper-v*) ;;" in lines and any(
            line.startswith('*) echo "::error::') and line.endswith("exit 1 ;;") for line in lines),
        "checks the version": 'python -m tools.expedition_helper.release check "$version"' in lines,
        "pinned toolchains": all(line in lines for line in TOOLCHAINS),
        "npm cache of this app": "cache-dependency-path: apps/expedition-helper/package-lock.json" in lines,
        "rust cache of this app": "workspaces: apps/expedition-helper" in lines,
        "installs from the lock": "npm --prefix apps/expedition-helper ci" in lines,
        "builds the app": "npm --prefix apps/expedition-helper run release" in lines,
        "takes the exe": COLLECT_EXE in lines,
        "one exe, no second name": sum(line.startswith("cp ") for line in lines) == 1
                                   and "expedition-helper.exe" not in text.lower(),
        "hashes it": any(line.startswith("(cd dist-release && sha256sum Expedition.Helper.exe > SHA256SUMS.txt")
                         for line in lines),
        "notes from the guide": any(line.startswith(NOTES_LINE) for line in lines),
        "checks the signature names the file and the version":
            'if ! grep -qF "file:Expedition.Helper.exe" %s \\' % SIGNATURE in lines
            and '|| ! grep -qF "version:$VERSION" %s; then' % SIGNATURE in lines,
        "attaches the exe, the sums and the signature": paths == ["dist-release/" + EXE, SUMS, SIGNATURE],
        "the exe carries the display label": LABELLED_EXE in assets,
        "no other file carries a label": labels <= {LABELLED_EXE},
        "a new release gets those files":
            'gh release create "$TAG" "${assets[@]}" --draft --verify-tag \\' in lines,
        "a rebuilt tag gets those files": 'gh release upload "$TAG" "${assets[@]}" --clobber' in lines,
        "its title": any('--title "Expedition Helper $VERSION"' in line for line in lines),
        "nothing publishes": "--draft=false" not in text and "--latest" not in text
                             and "gh release edit" not in text,
        "a failed step ends the job": "continue-on-error" not in text and "always()" not in text
                                      and "failure()" not in text,
        "nothing of a sibling": not any(name in text.lower() for name in SIBLINGS),
    }
    properties.update(wr_test.signing_problems(text, EXE, "apps/expedition-helper"))
    return properties


def workflow_problems(text: str) -> list[str]:
    return [name for name, ok in workflow_properties(text).items() if not ok]


def broken_copies(text: str) -> dict[str, list[str]]:
    """For each property, copies of the workflow `text` that lack it."""
    def swap(old: str, new: str) -> str:
        if old not in text:
            raise AssertionError("the workflow has no %r to break" % old)
        return text.replace(old, new, 1)

    secret = "TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}"
    # The sign step moved after the release step: a failed sign would come
    # too late to stop the release.
    start, end = text.index("      - name: " + SIGN_STEP), text.index("      - name: " + RELEASE_STEP)
    sign_last = text[:start] + text[end:] + "\n" + text[start:end]
    return {
        "tag trigger": [swap('- "expedition-helper-v*"', '- "v*"')],
        "manual run with a tag input": [swap("  workflow_dispatch:\n", "  workflow_call:\n")],
        "contents: write": [swap("contents: write", "contents: read")],
        "concurrency group": [swap("group: expedition-helper-release-", "group: release-")],
        "repository guard": [swap("if: github.repository == 'S-Borkowski/ExilePact2'", "if: true")],
        "windows runner": [swap("runs-on: windows-latest", "runs-on: ubuntu-latest")],
        "builds the tag": [swap("ref: refs/tags/${{ env.TAG }}", "ref: main")],
        "refuses another tag": [swap("            expedition-helper-v*) ;;", "            *-v*) ;;"),
                                swap("exit 1 ;;", ";;")],
        "checks the version": [swap('release check "$version"', "release check")],
        "pinned toolchains": [swap('node-version: "24.19.0"', 'node-version: "latest"'),
                              swap('python-version: "3.13"', 'python-version: "3.x"'),
                              swap("rustup default 1.98.1", "rustup default stable")],
        "npm cache of this app": [swap("apps/expedition-helper/package-lock.json", "package-lock.json")],
        "rust cache of this app": [swap("workspaces: apps/expedition-helper", "workspaces: apps")],
        "installs from the lock": [swap("npm --prefix apps/expedition-helper ci",
                                        "npm --prefix apps/expedition-helper install")],
        "builds the app": [swap("run release\n", "run build\n")],
        "takes the exe": [swap("target/release/Expedition Helper.exe", "target/release/Expedition.Helper.exe")],
        "one exe, no second name": [swap(COLLECT_EXE, COLLECT_EXE + "\n          cp dist-release/Expedition.Helper.exe "
                                                                    "dist-release/expedition-helper.exe")],
        "hashes it": [swap("sha256sum Expedition.Helper.exe", "sha256sum *")],
        "notes from the guide": [swap(NOTES_LINE, "python -m tools.expedition_helper.release changes")],
        "checks the signature names the file and the version": [
            swap('grep -qF "file:Expedition.Helper.exe"', 'grep -qF "file:"'),
            swap('grep -qF "version:$VERSION"', 'grep -qF "version:"')],
        "attaches the exe, the sums and the signature": [
            swap(" " + SIGNATURE + ")", ")"),
            swap(" " + SIGNATURE + ")", " %s dist-release/other.exe)" % SIGNATURE)],
        "the exe carries the display label": [
            # Missing, unquoted (bash then sees two files), and another text.
            swap('"%s"' % LABELLED_EXE, "dist-release/" + EXE),
            swap('"%s"' % LABELLED_EXE, LABELLED_EXE),
            swap('"%s"' % LABELLED_EXE, '"dist-release/%s#Expedition Helper.exe"' % EXE)],
        "no other file carries a label": [
            # On another file as well, and on another file instead.
            swap(" %s " % SUMS, ' "%s#Expedition Helper" ' % SUMS),
            swap(ASSETS, 'assets=(dist-release/%s %s "%s#Expedition Helper")' % (EXE, SUMS, SIGNATURE))],
        "a new release gets those files": [
            swap("--draft --verify-tag", "--verify-tag"),
            swap('gh release create "$TAG" "${assets[@]}"', 'gh release create "$TAG" dist-release/*')],
        "a rebuilt tag gets those files": [
            swap('gh release upload "$TAG" "${assets[@]}"', 'gh release upload "$TAG" dist-release/*'),
            swap(" --clobber", "")],
        "its title": [swap('--title "Expedition Helper $VERSION"', '--title "$VERSION"')],
        "nothing publishes": [text + '\n      - run: gh release edit "$TAG" --draft=false\n',
                              swap("--draft --verify-tag", "--draft --latest --verify-tag")],
        "a failed step ends the job": [
            swap("      - name: %s\n" % SIGN_STEP, "      - name: %s\n        continue-on-error: true\n" % SIGN_STEP),
            swap("      - name: %s\n" % RELEASE_STEP, "      - name: %s\n        if: always()\n" % RELEASE_STEP)],
        # One mention, anywhere (a comment counts), of any sibling.
        "nothing of a sibling": [text + "\n%s\n" % mention for mention in (
            "apps/quest-tracker/package-lock.json", "tools.waystone_roller.release", "# as the Crafting Helper does",
            "dist-release/Crafting.Helper.exe")],
        "signs with the app's own CLI and the version": [
            swap('tauri signer sign --app-version "$VERSION" ', "tauri signer sign ")],
        "the secrets reach only the sign step's env": [
            swap("GH_TOKEN: ${{ github.token }}", "GH_TOKEN: ${{ github.token }}\n      " + secret)],
        "fails without the key": [swap("\n            exit 1\n          fi\n          npm --prefix",
                                       "\n          fi\n          npm --prefix")],
        "writes the .minisig": [swap("base64 -d dist-release/Expedition.Helper.exe.sig",
                                     "cp dist-release/Expedition.Helper.exe.sig")],
        "signs before the release": [sign_last],
    }


class Workflow(unittest.TestCase):
    def setUp(self):
        self.text = WORKFLOW.read_text(encoding="utf-8")

    def test_the_workflow_has_every_property(self):
        self.assertEqual(workflow_problems(self.text), [])

    def test_each_property_is_caught_when_missing(self):
        copies = broken_copies(self.text)
        self.assertEqual(sorted(copies), sorted(workflow_properties(self.text)), "a property with no broken copy")
        for name, texts in copies.items():
            for i, text in enumerate(texts):
                with self.subTest(name=name, copy=i):
                    self.assertNotEqual(text, self.text)
                    self.assertIn(name, workflow_problems(text))


class Steps(unittest.TestCase):
    """The workflow's own shell lines, run with bash in a temporary folder."""
    BUILT = b"the built Expedition Helper.exe of the test"
    # What stands in for `npm exec tauri signer sign`: it notes the call and
    # writes `<exe>.sig`, base64 as the real tool does, for the file it was
    # given and the version the test sets.
    NPM = '''npm() {
echo called >> npm-calls.txt
local exe="${!#}"
printf 'untrusted comment: x\\nRUQ=\\ntrusted comment: timestamp:1\\tfile:%s\\tversion:%s\\nRUQ=\\n' \\
"${exe##*/}" "$SIGNED_VERSION" | base64 > "$exe.sig"
}'''
    # What stands in for `gh`: `release view` answers whether the release
    # exists, and any other call writes its arguments down, one a line.
    GH = '''gh() {
if [ "$1 $2" = "release view" ]; then return "$GH_VIEW"; fi
printf '%s\\n' "$@" >> gh-args.txt
}'''

    def setUp(self):
        self.text = WORKFLOW.read_text(encoding="utf-8")
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.dist = self.root / "dist-release"

    def tearDown(self):
        self.tmp.cleanup()

    def run_lines(self, lines: list[str], prelude: str = "", **env: str) -> subprocess.CompletedProcess:
        script = "\n".join([prelude, *lines]) + "\n"
        if os.name == "nt":
            script = 'export PATH="/usr/bin:$PATH"\n' + script
        clean = {k: v for k, v in os.environ.items() if not k.startswith(("TAURI_", "GH_", "GITHUB_"))}
        clean.update(env, VERSION="1.2.0", TAG="expedition-helper-v1.2.0", GITHUB_WORKSPACE=self.root.as_posix())
        # The flags GitHub Actions runs a `shell: bash` step with.
        return subprocess.run([wr_test.find_bash(), "--noprofile", "--norc", "-eo", "pipefail", "-c", script],
                              cwd=self.root, env=clean, capture_output=True, text=True)

    def test_the_collect_step_takes_the_built_exe_and_its_hash(self):
        target = self.root / "apps" / "expedition-helper" / "target" / "release"
        target.mkdir(parents=True)
        # Without the notes line, which `Notes` covers.
        lines = [line for line in step_lines(self.text, COLLECT_STEP) if not line.startswith(NOTES_LINE)]
        self.assertIn(COLLECT_EXE, lines)
        # Negative control: with the asset's name, dots and all, in place of
        # the built file's, the step fails and makes no sums.
        (target / EXE).write_bytes(self.BUILT)
        self.assertNotEqual(self.run_lines(lines).returncode, 0)
        self.assertFalse((self.dist / "SHA256SUMS.txt").exists())

        (target / "Expedition Helper.exe").write_bytes(self.BUILT)
        done = self.run_lines(lines)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertEqual(sorted(p.name for p in self.dist.iterdir()), [EXE, "SHA256SUMS.txt"])
        self.assertEqual((self.dist / EXE).read_bytes(), self.BUILT)
        sums = (self.dist / "SHA256SUMS.txt").read_text(encoding="utf-8")
        self.assertRegex(sums, r"\A%s [ *]%s\n\Z" % (hashlib.sha256(self.BUILT).hexdigest(), re.escape(EXE)))

    def test_the_sign_step_leaves_the_signature_and_makes_none_without_the_key(self):
        self.dist.mkdir()
        (self.dist / EXE).write_bytes(self.BUILT)
        lines = step_lines(self.text, SIGN_STEP)
        # No key: the step fails before it signs anything.
        for key in ({}, {"TAURI_SIGNING_PRIVATE_KEY": ""}):
            with self.subTest(key=key):
                done = self.run_lines(lines, self.NPM, SIGNED_VERSION="1.2.0", **key)
                self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
                self.assertIn("::error::The TAURI_SIGNING_PRIVATE_KEY secret is missing or empty", done.stdout)
                self.assertFalse((self.root / "npm-calls.txt").exists())
                self.assertEqual([p.name for p in self.dist.iterdir()], [EXE])
        # Positive control: with a key it signs once and leaves the text.
        key = {"TAURI_SIGNING_PRIVATE_KEY": base64.b64encode(b"not a key").decode()}
        done = self.run_lines(lines, self.NPM, SIGNED_VERSION="1.2.0", **key)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertEqual((self.root / "npm-calls.txt").read_text(encoding="utf-8").split(), ["called"])
        self.assertEqual(sorted(p.name for p in self.dist.iterdir()), [EXE, EXE + ".minisig"])
        self.assertIn("file:%s\tversion:1.2.0" % EXE,
                      (self.dist / (EXE + ".minisig")).read_text(encoding="utf-8"))
        # A signature made for another version is refused.
        done = self.run_lines(lines, self.NPM, SIGNED_VERSION="1.1.0", **key)
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn("does not name", done.stdout)

    def gh_arguments(self, text: str, exists: bool) -> list[str]:
        done = self.run_lines(step_lines(text, RELEASE_STEP), self.GH, GH_VIEW="0" if exists else "1")
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        written = self.root / "gh-args.txt"
        arguments = written.read_text(encoding="utf-8").splitlines()
        written.unlink()
        return arguments

    def test_both_release_paths_attach_the_labelled_exe(self):
        tag, files = "expedition-helper-v1.2.0", [LABELLED_EXE, SUMS, SIGNATURE]
        create = ["release", "create", tag, *files, "--draft", "--verify-tag",
                  "--title", "Expedition Helper 1.2.0", "--notes-file", "release-notes.md"]
        upload = ["release", "upload", tag, *files, "--clobber"]
        self.assertEqual(self.gh_arguments(self.text, exists=False), create)
        self.assertEqual(self.gh_arguments(self.text, exists=True), upload)
        # Negative control: unquoted, the label's space makes two arguments
        # of the exe, on both paths.
        unquoted = self.text.replace('"%s"' % LABELLED_EXE, LABELLED_EXE)
        self.assertNotEqual(unquoted, self.text)
        for exists in (False, True):
            self.assertEqual(self.gh_arguments(unquoted, exists)[3:5],
                             ["dist-release/Expedition.Helper.exe#Expedition", "Helper"])


class RealTree(unittest.TestCase):
    def test_the_real_tree_is_consistent(self):
        version = release.check()
        self.assertTrue(release.notes(version).startswith("Expedition Helper " + version))
        # Every member of the real workspace is among what was compared.
        found = release.versions()
        for name in MEMBERS:
            self.assertEqual(found["Cargo.lock " + name], version)


if __name__ == "__main__":
    unittest.main()
