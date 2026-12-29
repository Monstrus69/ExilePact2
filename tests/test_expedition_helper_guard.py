"""What the Expedition Helper may do, read off its sources: each rule beside a
synthetic offender it has to report, so that a rule that sees nothing fails.

- **Network.** One file of the Tauri glue names `ep_net`, once, for its three
  requests and this app's releases alone, and nothing in the app names another
  way out; its manifests take no network crate or feature. `eh-app` starts
  every request: the glue names what sends one only where `eh-app` or a command
  calls it (`ONLY_CALLED_IN`), since `eh-app`'s tests count requests in a fake
  that stands in for the glue and cannot see one the glue starts by itself.
  `eh-app` in its turn starts each in one place (`CALLS_IN_EH_APP`), since those
  tests count only on the ways through the app that they take.
- **The restart.** One process is ever started: the app's own exe, once an
  install asked for it and the app has shut down.
- **The updates** are the main window's: the label window gets neither their
  event nor their commands.
- **The game.** No source names a call that sends input, opens a process, reads
  its memory or hooks it. Asking which window is in front, where the pointer is
  and how much CPU time a thread has used, and showing the app's own label
  window, is for the glue alone, and one file of it reads which window is in
  front and its title; the logic crates have no `unsafe` code at all.
- **The screen.** Only the glue takes `qt-capture`, and `eh-watch` for its
  screenshot tests on Windows.
- **The label window** lets every click through, takes no focus and may only
  listen for events.
- **Versions** are the quest tracker's, in the manifests and in both locks.
- **Pictures**: no image outside the theme and the icons, so that no screenshot
  is ever committed.

The scanning helpers are the waystone roller's guard's
(tests/test_waystone_roller_guard.py), whose test classes are not imported.
"""

import json
import re
import sys
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from tests import test_waystone_roller_guard as wr  # noqa: E402

APP = ROOT / "apps" / "expedition-helper"
TAURI = APP / "src-tauri"
GLUE = TAURI / "src"
QT = ROOT / "apps" / "quest-tracker"
QT_CAPTURE = QT / "crates" / "qt-capture"

LOGIC_CRATES = ("eh-core", "eh-watch", "eh-app")
MANIFESTS = [APP / "Cargo.toml", TAURI / "Cargo.toml"] + [
    APP / "crates" / name / "Cargo.toml" for name in LOGIC_CRATES
]

# ---------------------------------------------------------------------------
# Names.

# The glue alone: they ask, or act on the app's own window.
GLUE_ONLY_LABELS = ("GetForegroundWindow", "GetWindowText", "ShowWindow")
GLUE_ONLY_NAMES = [m for m in wr.PASTE_ONLY_NAMES + wr.GAME_NAMES if m[0] in GLUE_ONLY_LABELS] + [
    ("GetCursorPos", re.compile(r"\bGetCursorPos\b")),
    ("GetThreadTimes", re.compile(r"\bGetThreadTimes\b")),
    ("GetCurrentThread", re.compile(r"\bGetCurrentThread\b")),
    ("GetWindowRect", re.compile(r"\bGetWindowRect\b")),
    ("GetClientRect", re.compile(r"\bGetClientRect\b")),
    ("IsWindowVisible", re.compile(r"\bIsWindowVisible\b")),
    ("GetWindowLong", re.compile(r"\bGetWindowLong(Ptr)?[AW]?\b")),
]
# No source at all.
NEVER_NAMES = [m for m in wr.PASTE_ONLY_NAMES + wr.GAME_NAMES if m[0] not in GLUE_ONLY_LABELS] + [
    ("GetKeyState", re.compile(r"\bGetKey(board)?State\b")),
    ("RegisterHotKey", re.compile(r"\bRegisterHotKey\b")),
    ("RegisterRawInputDevices", re.compile(r"\bRegisterRawInputDevices\b")),
    ("SetWinEventHook", re.compile(r"\bSetWinEventHook\b")),
    ("SetWindowLong", re.compile(r"\bSetWindowLong(Ptr)?[AW]?\b")),
    ("OpenThread", re.compile(r"\bOpenThread\b")),
    ("OpenProcessToken", re.compile(r"\bOpenProcessToken\b")),
    ("CreateToolhelp32Snapshot", re.compile(r"\bCreateToolhelp32Snapshot\b")),
    ("NtReadVirtualMemory", re.compile(r"\bNt(Read|Write)VirtualMemory\b")),
    ("CreateProcess", re.compile(r"\bCreateProcess[AW]?\b")),
    ("ShellExecute", re.compile(r"\bShellExecute(Ex)?[AW]?\b")),
    # Tauri's own ways to start the app again; ours is `start_offences`'.
    ("restart()", re.compile(r"\.\s*restart\s*\(|\bprocess\s*::\s*restart\b")),
    ("request_restart", re.compile(r"\brequest_restart\b")),
    ("LoadLibrary", re.compile(r"\bLoadLibrary(Ex)?[AW]?\b")),
    ("GetProcAddress", re.compile(r"\bGetProcAddress\b")),
]
# The glue's sources, and its test on the real screen, which no build ships.
GLUE_FOLDERS = ("src-tauri/src/", "src-tauri/tests/")
# A page of nothing, for that test's label window: no address.
NO_PAGE = 'WebviewUrl::External("about:blank"'
# The one file that asks which window is in front and reads a title.
GAME_WINDOW = "src-tauri/src/game_window.rs"
IN_FRONT = re.compile(r"\b(GetForegroundWindow|GetWindowText\w*)\b")
# How a window may be shown: never activated.
SHOW_MODE = re.compile(r"(?<!\w)SW_\w+")
SHOW_MODES = {"SW_SHOWNOACTIVATE", "SW_HIDE"}

# The one file that names `ep_net`, and all of it that sends a request.
NET = "src-tauri/src/net.rs"
REQUESTS = {"fetch_exchange_hour_for_expedition_helper", "fetch_release_list", "download_asset"}
NET_IMPORT = re.compile(r"\buse\s+ep_net\s*::\s*\{([^{}]*)\}\s*;")
#: What sends a request or starts a process, and the one function of the glue
#: that names it, once; `None`: only `eh-app` calls it. Beside that, the glue
#: names each where it is defined, imported from `ep_net` or listed as a command.
ONLY_CALLED_IN = {
    "fetch_exchange_hour_for_expedition_helper": "exchange_hour",
    "fetch_release_list": "fetch_releases",
    "download_asset": "download",
    "exchange_hour": "ask_for_hour",
    "ask_for_hour": None,
    "fetch_releases": None,
    "download": None,
    "Updater": None,
    "update_settings": "update_settings",
    "check_for_updates": "check_for_updates",
    "install_update": "install_update",
    "start_the_new_version": "run",
}
COMMAND_LIST = re.compile(r"\bgenerate_handler!\s*\[[^\]]*\]")
#: What in `eh-app` begins or sends a request or an install, and how often its
#: sources name each, by a method call or a path. The transport's own two are for
#: `ep-update` to call, once a check or an install has begun.
CALLS_IN_EH_APP = [
    ("ask_for_hour", re.compile(r"(?:\.|::)\s*ask_for_hour\b"), 1),
    ("begin_manual", re.compile(r"(?:\.|::)\s*begin_manual\b"), 1),
    ("begin_auto", re.compile(r"(?:\.|::)\s*begin_auto\b"), 1),
    ("Updater::spawn", re.compile(r"\bUpdater\s*::\s*spawn\w*"), 1),
    ("install", re.compile(r"(?:\.|::)\s*install\b"), 1),
    ("fetch_releases", re.compile(r"(?:\.|::)\s*fetch_releases\b"), 0),
    ("download", re.compile(r"(?:\.|::)\s*download\b"), 0),
]
# The one file that starts a process, and how.
RESTART = "src-tauri/src/restart.rs"
STARTS = re.compile(r"\bprocess\s*::\s*Command\b|\bCommand\s*::\s*new\b")
THE_START = re.compile(
    r"\bif\s+!app\.restart_requested\(\)\s*\{\s*return;\s*\}\s*"
    r"let started = match &self\.path \{\s*Ok\(path\) => std::process::Command::new\(path\)"
)
AFTER_THE_END = re.compile(r"\bRunEvent::Exit\b.*\bshutdown\(\);.*\bstart_the_new_version\(", re.DOTALL)
# What the glue sends the pages: the event, and to which window.
EMIT = re.compile(r"\.\s*emit\w*\s*\(\s*(\w+)\s*,\s*(\w+)|\.\s*emit\w*\b")
EMITTED = {("window", "VIEW_EVENT"), ("MAIN", "APP_SETTINGS_EVENT")}
# What the label window's page may not name.
UPDATE_NAMES = [
    (name, re.compile(rf"\b{name}\b"))
    for name in (
        "get_app_settings", "check_for_updates", "install_update", "cancel_update",
        "app-settings", "tauriUpdates", "previewUpdates", "UpdatesSection",
    )
]

RUST_STRING = re.compile(r'r(#*)".*?"\1|"(?:\\.|[^"\\])*"', re.DOTALL)
FORBID_UNSAFE = "#![forbid(unsafe_code)]"
CAPTURE_NAME = re.compile(r"\bqt_capture\b")
CLICK_THROUGH = re.compile(r"\bset_ignore_cursor_events\s*\(\s*(\w+)\s*\)")


def blank_strings(code: str) -> str:
    """`code` with what its string literals hold turned to spaces: the name of
    a call as text (`eh-app` writes a failed one on the status line) is not the
    call."""
    return RUST_STRING.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), code)


def name_offences(name: str, text: str, glue: bool) -> list[str]:
    """The input, process, memory, hook and window names one Rust source may
    not name; `glue` says whether it is the glue's."""
    code = wr.blank_rust_comments(text)
    offences = wr.text_offences(name, code, NEVER_NAMES)
    if not glue:
        return offences + wr.text_offences(name, blank_strings(code), GLUE_ONLY_NAMES)
    for m in SHOW_MODE.finditer(code):
        if m.group(0) not in SHOW_MODES:
            line = code.count("\n", 0, m.start()) + 1
            offences.append(f"{name}:{line}: {m.group(0)}")
    return offences


def bare(text: str) -> str:
    """The code of a Rust source: its comments and strings turned to spaces."""
    return blank_strings(wr.blank_rust_comments(text))


def glue_code(sources: dict[str, str]) -> dict[str, str]:
    return {name: bare(text) for name, text in sources.items() if name.startswith("src-tauri/src/")}


def network_crate_offences(sources: dict[str, str]) -> list[str]:
    """`ep_net` is named exactly once in `sources` (path in the app: text), in
    [`NET`], by an import that lists what it takes: the three requests, and
    nothing renamed but an error."""
    hits = []
    for name, text in sources.items():
        hits += [name] * len(wr.NETWORK_CRATE_NAME.findall(bare(text)))
    offences = [f"{name}: names ep_net" for name in hits if name != NET]
    if len(hits) != 1:
        offences.append(f"ep_net is named {len(hits)} times: {hits}")
    listed = NET_IMPORT.search(bare(sources.get(NET, "")))
    if not listed:
        return offences + [f"{NET}: does not list what it takes of ep_net"]
    taken = [" ".join(item.split()) for item in listed.group(1).split(",") if item.strip()]
    plain = {item for item in taken if not re.fullmatch(r"[A-Z]\w*|[A-Z]\w*Error as \w+", item)}
    return offences + [f"{NET}: takes {item}" for item in sorted(plain ^ REQUESTS)]


def product_offences(sources: dict[str, str]) -> list[str]:
    """Each release the glue reads that is not this app's."""
    named = re.findall(r"\bProduct\s*::\s*(\w+|\*|\{)", "\n".join(glue_code(sources).values()))
    offences = [f"Product::{name}" for name in named if name != "ExpeditionHelper"]
    return offences if named else ["no product is named"]


def bodies(code: str, function: str) -> list[tuple[int, int]]:
    """Where each function of that name in bare Rust `code` has its body."""
    found = []
    for m in re.finditer(rf"\bfn\s+{function}\b[^{{;]*\{{", code):
        depth, end = 1, m.end()
        while depth and end < len(code):
            depth += {"{": 1, "}": -1}.get(code[end], 0)
            end += 1
        found.append((m.end(), end))
    return found


def call_offences(sources: dict[str, str]) -> list[str]:
    """Each place of the glue that names one of [`ONLY_CALLED_IN`] where it may
    not, and each that is not named once in the function it is for."""
    offences = []
    code = glue_code(sources)
    listed = {
        name: [m.span() for rule in (NET_IMPORT, COMMAND_LIST) for m in rule.finditer(text)]
        for name, text in code.items()
    }
    for called, caller in ONLY_CALLED_IN.items():
        in_place = 0
        for name, text in code.items():
            home = bodies(text, caller) if caller else []
            for m in re.finditer(rf"(\bfn\s+)?\b{called}\b", text):
                if m.group(1) or any(a <= m.start() < b for a, b in listed[name]):
                    continue
                if any(a <= m.start() < b for a, b in home):
                    in_place += 1
                else:
                    line = text.count("\n", 0, m.start()) + 1
                    offences.append(f"{name}:{line}: {called}")
        if caller and in_place != 1:
            offences.append(f"{called} is named {in_place} times in {caller}")
    return offences


def eh_app_call_offences(sources: dict[str, str]) -> list[str]:
    """Each of [`CALLS_IN_EH_APP`] that the sources of `eh-app` name more or less
    often than that."""
    ours = [bare(text) for name, text in sources.items() if name.startswith("crates/eh-app/src/")]
    counts = [(label, sum(len(call.findall(code)) for code in ours), want) for label, call, want in CALLS_IN_EH_APP]
    return [f"eh-app names {label} {found} times, not {want}" for label, found, want in counts if found != want]


def start_offences(sources: dict[str, str]) -> list[str]:
    """The app starts one process: its own exe, in [`RESTART`], if an install
    asked for it, and only once it has shut down."""
    starts = [name for name, text in sources.items() for _ in STARTS.findall(bare(text))]
    offences = [f"{name}: starts a process" for name in starts if name != RESTART]
    if len(starts) != 1:
        offences.append(f"{len(starts)} process starts")
    code = glue_code(sources)
    restart = code.get(RESTART, "")
    if not any(THE_START.search(restart[a:b]) for a, b in bodies(restart, "start_the_new_version")):
        offences.append(f"{RESTART}: not the app's own exe, or not only when an install asked")
    if not AFTER_THE_END.search(code.get("src-tauri/src/lib.rs", "")):
        offences.append("the new version is not started after the end")
    return offences


def emit_offences(sources: dict[str, str]) -> list[str]:
    """The glue sends the view to a window it names and the updates to the main
    one, and no other event."""
    sent = [m.groups() for text in glue_code(sources).values() for m in EMIT.finditer(text)]
    offences = [f"emits {event} to {window}" for window, event in sent if (window, event) not in EMITTED]
    return offences + [f"never emits {event} to {window}" for window, event in EMITTED - set(sent)]


def capture_name_offences(sources: dict[str, str]) -> list[str]:
    """Each source naming `qt_capture` outside the glue and `eh-watch`'s own
    tests."""
    allowed = ("src-tauri/src/", "crates/eh-watch/tests/")
    return [
        f"{name}: names qt_capture"
        for name, text in sources.items()
        if CAPTURE_NAME.search(wr.blank_rust_comments(text)) and not name.startswith(allowed)
    ]


def in_front_offences(sources: dict[str, str]) -> list[str]:
    """Each source the app is built of that asks for the window in front, or for
    a title, but [`GAME_WINDOW`], where another window's title is dropped."""
    return [
        f"{name}: {m.group(1)}"
        for name, text in sources.items()
        if name.startswith("src-tauri/src/") and name != GAME_WINDOW
        for m in IN_FRONT.finditer(blank_strings(wr.blank_rust_comments(text)))
    ]


def click_through_offences(glue: str) -> list[str]:
    """The glue turns click-through on, and nowhere off."""
    values = CLICK_THROUGH.findall(wr.blank_rust_comments(glue))
    offences = [f"set_ignore_cursor_events({v})" for v in values if v != "true"]
    return offences if values else ["the label window is never made click-through"]


# ---------------------------------------------------------------------------
# Manifests, windows, versions.

WINDOWS_SYS_FEATURES = {
    "Win32_Foundation",
    "Win32_UI_WindowsAndMessaging",
    "Win32_System_Threading",
}
TAURI_PLUGINS = {"tauri-plugin-single-instance"}
WINDOWS_TABLE = "target.cfg(windows).dependencies"
WINDOWS_DEV_TABLE = "target.cfg(windows).dev-dependencies"
#: Where a crate may be taken, by its package: (package, table).
ONLY_TAKEN_BY = {
    "ep-net": {("src-tauri", "dependencies")},
    "ep-update": {("eh-app", "dependencies")},
    "qt-capture": {("src-tauri", WINDOWS_TABLE), ("eh-watch", WINDOWS_DEV_TABLE)},
    "windows-sys": {("src-tauri", WINDOWS_TABLE)},
}
#: The crates taken from the sister apps, and where each lives.
SHARED_PATHS = {
    "ep-net": ROOT / "apps" / "shared" / "crates" / "ep-net",
    "ep-prices": ROOT / "apps" / "shared" / "crates" / "ep-prices",
    "ep-update": ROOT / "apps" / "shared" / "crates" / "ep-update",
    "qt-screen": QT / "crates" / "qt-screen",
    "qt-capture": QT_CAPTURE,
}


def manifest_offences(path: Path, manifest: dict) -> list[str]:
    """Network and input crates, Tauri plugins and features this app does not
    take, `windows-sys` features beyond the pinned set, a crate in a package
    that may not have it, one not taken from where it lives, and a version named
    by a member."""
    package = path.parent.name
    name = package if package != APP.name else "workspace"
    offences = []
    for table, deps in wr.dependency_tables(manifest):
        for dep, spec in deps.items():
            where = f"{name}: {table}.{dep}"
            fields = spec if isinstance(spec, dict) else {"version": spec}
            if wr.forbidden_crate(dep):
                offences.append(where)
            if dep.startswith("tauri-plugin-") and dep not in TAURI_PLUGINS:
                offences.append(f"{where} is a Tauri plugin")
            allowed = WINDOWS_SYS_FEATURES if dep == "windows-sys" else {"derive"} if dep == "serde" else set()
            for feature in sorted(set(fields.get("features", [])) - allowed):
                offences.append(f"{where} feature {feature}")
            if table == "workspace.dependencies":
                continue
            if dep in ONLY_TAKEN_BY and (package, table) not in ONLY_TAKEN_BY[dep]:
                offences.append(f"{where} is not for this package")
            if "version" in fields or not ("path" in fields or fields.get("workspace") is True):
                offences.append(f"{where} names a version of its own")
            if dep in SHARED_PATHS:
                target = (path.parent / fields.get("path", ".")).resolve()
                if target != SHARED_PATHS[dep].resolve():
                    offences.append(f"{where} is not taken from {wr.rel(SHARED_PATHS[dep])}")
    return offences


LABEL_WINDOW = {
    "url": "labels.html",
    "transparent": True,
    "decorations": False,
    "alwaysOnTop": True,
    "skipTaskbar": True,
    "focus": False,
    "focusable": False,
    "shadow": False,
    "resizable": False,
    "visible": False,
}
MAIN_WINDOW = {
    "title": "Expedition Helper",
    "width": 480,
    "height": 720,
    "minWidth": 400,
    "minHeight": 480,
    "resizable": True,
}
#: Each capability file: its windows, and all it grants them.
CAPABILITIES = {
    "default.json": (["main"], ["core:event:default", "core:window:default"]),
    "labels.json": (["labels"], ["core:event:default"]),
}


def window_offences(conf: dict, label: str, pins: dict) -> list[str]:
    windows = [w for w in conf["app"]["windows"] if w.get("label") == label]
    if len(windows) != 1:
        return [f"{len(windows)} windows labelled {label}"]
    return [
        f"{label}: {key} is {windows[0].get(key)!r}, not {want!r}"
        for key, want in pins.items()
        if windows[0].get(key) != want
    ]


def capability_offences(name: str, capability: dict) -> list[str]:
    windows, permissions = CAPABILITIES.get(name, ([], []))
    offences = [] if name in CAPABILITIES else [f"{name}: not a capability of this app"]
    offences += [
        f"{name}: {key} is {capability.get(key)!r}, not {want!r}"
        for key, want in (("windows", windows), ("permissions", permissions))
        if capability.get(key) != want
    ]
    return offences + ([f"{name}: remote"] if "remote" in capability else [])


def pin_offences(ours: dict, theirs: dict) -> list[str]:
    """Each version our workspace pins otherwise than the quest tracker's."""

    def version(spec):
        return spec.get("version") if isinstance(spec, dict) else spec

    return [
        f"{dep}: {version(spec)}, the quest tracker has {version(theirs.get(dep))}"
        for dep, spec in ours.items()
        if version(spec) != version(theirs.get(dep))
    ]


PICTURES = {".png", ".jpg", ".jpeg", ".bmp", ".gif", ".webp", ".tif", ".tiff", ".avif"}
PICTURE_FOLDERS = ("theme/", "src-tauri/icons/")


def picture_offences(names: list[str]) -> list[str]:
    """Each picture (path in the app) that is neither the theme's nor an icon."""
    return [
        name
        for name in names
        if Path(name).suffix.lower() in PICTURES and not name.startswith(PICTURE_FOLDERS)
    ]


def in_app(path: Path) -> str:
    return path.relative_to(APP).as_posix()


def rust_sources() -> dict[str, str]:
    return {in_app(p): wr.read(p) for p in wr.walk(APP, {".rs"})}


def toml(path: Path) -> dict:
    return tomllib.loads(wr.read(path))


def load(path: Path) -> dict:
    return json.loads(wr.read(path))


# ---------------------------------------------------------------------------


class NoInputNoNetworkNoGame(unittest.TestCase):
    def test_every_name_is_seen_in_the_glue_and_out_of_it(self):
        spelled = {
            "MapVirtualKey": "MapVirtualKeyW", "KeyboardAndMouse": "KeyboardAndMouse::x",
            "PathOfExile": "PathOfExile.exe", "restart()": "app.restart()",
            "Client.txt": "Client.txt", "Content.ggpk": "Content.ggpk",
        }
        for label, _ in NEVER_NAMES:
            line = f"    {spelled.get(label, label)};\n"
            for glue in (True, False):
                hits = name_offences("x.rs", "fn f() {\n" + line + "}\n", glue)
                self.assertIn(f"x.rs:2: {label}", hits)
        for label, _ in GLUE_ONLY_NAMES:
            offender = f"fn f() {{ {label}() }}"
            self.assertEqual(name_offences("x.rs", offender, True), [])
            self.assertEqual(name_offences("x.rs", offender, False), [f"x.rs:1: {label}"])
            # A comment about it, or its name as text, is no call.
            harmless = f'// {label}\nlet call = "{label}"; let raw = r#"a "{label}" b"#;'
            self.assertEqual(name_offences("x.rs", harmless, False), [])
        # A name that is never to be called is an offence as text too.
        self.assertEqual(len(name_offences("x.rs", 'load("SendInput")', False)), 1)

    def test_a_window_is_only_shown_without_activating_it(self):
        good = "ShowWindow(h, if shown { SW_SHOWNOACTIVATE } else { SW_HIDE });"
        self.assertEqual(name_offences("x.rs", good, True), [])
        for mode in ("SW_SHOW", "SW_RESTORE", "SW_SHOWNORMAL"):
            offender = f"ShowWindow(h, {mode});"
            self.assertEqual(name_offences("x.rs", offender, True), [f"x.rs:1: {mode}"])

    def test_no_source_names_what_it_may_not(self):
        sources = rust_sources()
        self.assertIn("src-tauri/src/lib.rs", sources)
        self.assertGreaterEqual(len(sources), 12)
        offences = []
        for name, text in sources.items():
            offences += name_offences(name, text, name.startswith(GLUE_FOLDERS))
            if name.startswith("src-tauri/tests/"):
                text = text.replace(NO_PAGE, "")
            offences += wr.rust_offences(name, text, wr.RUST_NETWORK_NAMES)
        self.assertEqual(offences, [])

    def test_one_file_alone_reads_the_window_in_front(self):
        for call in ("GetForegroundWindow()", "GetWindowTextW(h, p, 9)", "GetWindowTextLengthW(h)"):
            self.assertEqual(in_front_offences({GAME_WINDOW: call}), [])
            self.assertEqual(len(in_front_offences({"src-tauri/src/screen.rs": call})), 1)
        sources = rust_sources()
        self.assertTrue(IN_FRONT.search(sources[GAME_WINDOW]), "the control")
        self.assertEqual(in_front_offences(sources), [])

    def test_the_network_matchers_see_their_names(self):
        for label, _ in wr.RUST_NETWORK_NAMES:
            text = {"WinSock": "WSAStartup"}.get(label, label)
            self.assertEqual(len(wr.rust_offences("x.rs", text, wr.RUST_NETWORK_NAMES)), 1, label)
        for label, _ in wr.UI_NETWORK_NAMES:
            self.assertEqual(len(wr.text_offences("x.ts", label, wr.UI_NETWORK_NAMES)), 1, label)

    def test_one_file_of_the_glue_names_ep_net_and_once(self):
        app = "crates/eh-app/src/app.rs"
        requests = ", ".join(sorted(REQUESTS))
        once = f"use ep_net::{{{requests}, Asset,\n DownloadError as FileError}}; // ep_net\n"
        self.assertEqual(network_crate_offences({NET: once, app: "// ep_net"}), [])
        for offender in (
            {NET: once + "ep_net::c();"},
            {NET: once, app: "ep_net::c();"},
            {app: once},
            {"src-tauri/src/lib.rs": once},
            {NET: "fn f() {}"},
            {NET: "use ep_net::*;"},
            {NET: "use ep_net;"},
            # The three and no other, by their own names.
            {NET: once.replace("Asset", "fetch_exchange_hour")},
            {NET: once.replace("download_asset, ", "")},
            {NET: once.replace("download_asset", "download_asset as get")},
            {NET: once.replace("Asset", "Product as Any")},
        ):
            self.assertTrue(network_crate_offences(offender), offender)
        self.assertEqual(network_crate_offences(rust_sources()), [])

    def test_the_releases_are_this_apps_own(self):
        self.assertEqual(product_offences({NET: "Product::ExpeditionHelper"}), [])
        for offender in ("Product::WaystoneRoller", "use Product::*;", "use Product::{A};", ""):
            self.assertTrue(product_offences({NET: "// Product::ExpeditionHelper\n" + offender}))
        self.assertEqual(product_offences(rust_sources()), [])

    def test_the_glue_starts_no_request_by_itself(self):
        sources = rust_sources()
        self.assertEqual(call_offences(sources), [])
        lib = "src-tauri/src/lib.rs"
        start = "            shell.start();\n"
        self.assertEqual(sources[lib].count(start), 1)
        # Each planted where the glue sets the app up.
        for planted, name in (
            ("let _ = eh_app::Shell::ask_for_hour(&*glue, 0);", "ask_for_hour"),
            ("std::thread::spawn(move || glue.ask_for_hour(0));", "ask_for_hour"),
            ("let _ = net::exchange_hour(0);", "exchange_hour"),
            ("let ask = net::exchange_hour;", "exchange_hour"),
            ("let _ = net::GitHub.fetch_releases();", "fetch_releases"),
            ("net::GitHub.download(v, a, 1, &mut s, &mut p, &c);", "download"),
            ("Updater::spawn(Arc::new(net::GitHub), |_| ());", "Updater"),
            ("shell.check_for_updates();", "check_for_updates"),
            ("App::check_for_updates(&shell);", "check_for_updates"),
            ("let _ = shell.install_update();", "install_update"),
            ("let _ = shell.update_settings(&on);", "update_settings"),
            ("OwnExe::taken_now().start_the_new_version(&shell);", "start_the_new_version"),
        ):
            offender = {**sources, lib: sources[lib].replace(start, f"{start}            {planted}\n")}
            # `run` is the function that starts the new version, once.
            line = sources[lib][: sources[lib].index(start)].count("\n") + 2
            twice = f"{name} is named 2 times in run"
            want = twice if name == "start_the_new_version" else f"{lib}:{line}: {name}"
            self.assertEqual(call_offences(offender), [want], planted)
        # In the right function, but twice; and not at all.
        for call in ("fetch_release_list(PRODUCT)", "download_asset(release, asset, limit, sink, progress, cancel)"):
            self.assertEqual(sources[NET].count(call), 1)
            for changed in (f"{call}; {call}", "()"):
                offender = {**sources, NET: sources[NET].replace(call, changed)}
                self.assertEqual(len(call_offences(offender)), 1, changed)
        more = sources[NET] + "\npub fn again() { let _ = fetch_release_list(PRODUCT); }\n"
        self.assertEqual(len(call_offences({**sources, NET: more})), 1)
        # A word in a comment or a text is no call.
        harmless = sources[NET] + '\n// ask_for_hour(0)\nconst A: &str = "check_for_updates()";\n'
        self.assertEqual(call_offences({**sources, NET: harmless}), [])

    def test_eh_app_starts_each_request_in_one_place(self):
        sources = rust_sources()
        self.assertEqual(eh_app_call_offences(sources), [])
        app, updates = "crates/eh-app/src/app.rs", "crates/eh-app/src/app/updates.rs"
        # Each planted beside the one there is, in a file that has none.
        for planted, name, found, want in (
            ("let _ = app.shell.ask_for_hour(0);", "ask_for_hour", 2, 1),
            ("let _ = crate::Shell::ask_for_hour(&*app.shell, 0);", "ask_for_hour", 2, 1),
            ("let ask = Shell::ask_for_hour;", "ask_for_hour", 2, 1),
            ("app.check(true, app.updater.begin_manual(0));", "begin_manual", 2, 1),
            ("let begin = Updater::begin_manual(&app.updater, 0);", "begin_manual", 2, 1),
            ("app.check(false, app.updater.begin_auto(0, true));", "begin_auto", 2, 1),
            ("app.check(false, app.updater\n        .begin_auto(0, true));", "begin_auto", 2, 1),
            ("let _ = app.updater.install(events);", "install", 2, 1),
            ("let _ = Updater::install(&app.updater, events);", "install", 2, 1),
            ("let _ = Updater::spawn(transport, |_| ());", "Updater::spawn", 2, 1),
            ("let _ = Updater::spawn_if(transport, || true, |_| ());", "Updater::spawn", 2, 1),
            ("let _ = transport.fetch_releases();", "fetch_releases", 1, 0),
            ("let _ = transport.download(v, a, 1, &mut s, &mut p, &c);", "download", 1, 0),
        ):
            offender = {**sources, "crates/eh-app/src/again.rs": f"fn again(app: &App) {{\n    {planted}\n}}\n"}
            self.assertEqual(eh_app_call_offences(offender), [f"eh-app names {name} {found} times, not {want}"], planted)
        # And not at all.
        for name, call in (
            (app, "shell.ask_for_hour(hour)"),
            (updates, "self.updater.begin_manual(self.steady_ms())"),
            (updates, "self.updater.begin_auto(self.steady_ms(), on)"),
            (updates, "Updater::spawn_if("),
            (updates, ".install(events)"),
        ):
            self.assertEqual(sources[name].count(call), 1, call)
            gone = {**sources, name: sources[name].replace(call, "(")}
            self.assertEqual(len(eh_app_call_offences(gone)), 1, call)
        # A definition, a comment, a text and a test of the crate are no call.
        harmless = 'fn begin_auto() {} // app.updater.begin_auto(0, true)\nconst A: &str = "x.install(y)";\n'
        for name in ("crates/eh-app/src/again.rs", "crates/eh-app/tests/again.rs"):
            text = harmless if "/src/" in name else "fn f() { shell.ask_for_hour(0); }"
            self.assertEqual(eh_app_call_offences({**sources, name: text}), [])

    def test_the_app_starts_nothing_but_itself(self):
        sources = rust_sources()
        self.assertEqual(start_offences(sources), [])
        lib, app = "src-tauri/src/lib.rs", "crates/eh-app/src/app.rs"
        changes = [
            (lib, "shell.start();", 'shell.start(); std::process::Command::new("cmd");'),
            (app, "self.tick_slowly();", 'Command::new("cmd").spawn();'),
            (RESTART, "Command::new(path)", 'Command::new("cmd")'),
            (RESTART, "if !app.restart_requested() {", "if app.stopped() {"),
            (RESTART, "std::process::Command::new(path)", "Err(String::new())"),
            (lib, "shell.shutdown();", ""),
        ]
        for name, old, new in changes:
            self.assertIn(old, sources[name])
            offender = {**sources, name: sources[name].replace(old, new, 1)}
            self.assertTrue(start_offences(offender), new)

    def test_the_label_window_gets_nothing_of_the_updates(self):
        sources = rust_sources()
        self.assertEqual(emit_offences(sources), [])
        lib = "src-tauri/src/lib.rs"
        good = "self.app.emit_to(MAIN, APP_SETTINGS_EVENT, view)"
        self.assertEqual(sources[lib].count(good), 1)
        for bad in (
            "self.app.emit_to(LABELS, APP_SETTINGS_EVENT, view)",
            "self.app.emit(APP_SETTINGS_EVENT, view)",
            "self.app.emit_filter(APP_SETTINGS_EVENT, view, |_| true)",
            f"{good}; self.app.emit_to(LABELS, APP_SETTINGS_EVENT, view)",
            "()",
        ):
            self.assertTrue(emit_offences({lib: sources[lib].replace(good, bad)}), bad)

        for label, _ in UPDATE_NAMES:
            offender = f"import x from './{label}';"
            self.assertEqual(wr.text_offences("x.ts", offender, UPDATE_NAMES), [f"x.ts:1: {label}"])
        pages = wr.walk(APP / "src" / "labels", wr.UI_SUFFIXES) + [APP / "labels.html"]
        self.assertGreaterEqual(len(pages), 3)
        for path in pages:
            self.assertEqual(wr.text_offences(wr.rel(path), wr.read(path), UPDATE_NAMES), [])

    def test_only_the_glue_and_the_shot_tests_name_the_capture(self):
        use = "use qt_capture::WindowsBackend;"
        for name in ("src-tauri/src/screen.rs", "crates/eh-watch/tests/shots.rs"):
            self.assertEqual(capture_name_offences({name: use}), [])
        for name in ("crates/eh-watch/src/lib.rs", "crates/eh-app/src/app.rs"):
            self.assertEqual(capture_name_offences({name: use}), [f"{name}: names qt_capture"])
        self.assertEqual(capture_name_offences(rust_sources()), [])

    def test_the_logic_has_no_unsafe_code(self):
        for name in LOGIC_CRATES:
            text = wr.blank_rust_comments(wr.read(APP / "crates" / name / "src" / "lib.rs"))
            self.assertIn(FORBID_UNSAFE, text, name)
        self.assertNotIn(FORBID_UNSAFE, wr.blank_rust_comments(f"// {FORBID_UNSAFE}"))

    def test_the_pages_reach_nothing_but_the_app(self):
        files = [p for p in wr.walk(APP / "src", wr.UI_SUFFIXES)] + sorted(APP.glob("*.html"))
        self.assertGreaterEqual(len(files), 10)
        matchers = wr.UI_NETWORK_NAMES + wr.UI_INPUT_NAMES
        self.assertEqual(len(wr.text_offences("x.ts", "await fetch('a')", matchers)), 1)
        offences = []
        for path in files:
            offences += wr.text_offences(wr.rel(path), wr.read(path), matchers)
        self.assertEqual(offences, [])
        package = load(APP / "package.json")
        self.assertTrue(wr.package_offences("x", {"dependencies": {"@tauri-apps/plugin-http": "2"}}))
        self.assertEqual(wr.package_offences("package.json", package), [])


class Manifests(unittest.TestCase):
    def offences(self, package: str, text: str) -> list[str]:
        """What `manifest_offences` says of `text` as that package's manifest."""
        folder = {"workspace": APP, "src-tauri": TAURI}.get(package, APP / "crates" / package)
        return manifest_offences(folder / "Cargo.toml", tomllib.loads(text))

    def test_an_offender_of_each_kind_is_reported(self):
        net = 'ep-net = { path = "../../shared/crates/ep-net" }'
        capture = 'qt-capture = { path = "../../../quest-tracker/crates/qt-capture" }'
        good = [
            ("src-tauri", f"[dependencies]\n{net}"),
            ("eh-watch", f"[target.'cfg(windows)'.dev-dependencies]\n{capture}"),
            ("eh-app", "[dependencies]\nserde = { workspace = true }"),
            ("workspace", '[workspace.dependencies]\nserde = { version = "=1", features = ["derive"] }'),
        ]
        for package, text in good:
            self.assertEqual(self.offences(package, text), [], text)
        bad = [
            ("eh-app", '[dependencies]\nep-net = { path = "../../../shared/crates/ep-net" }'),
            ("src-tauri", '[dependencies]\nep-net = { path = "../ep-net" }'),
            ("src-tauri", '[dependencies]\nep-update = { path = "../../shared/crates/ep-update" }'),
            ("eh-app", '[dependencies]\nep-update = { path = "../ep-update" }'),
            ("eh-watch", f"[target.'cfg(windows)'.dependencies]\n{capture}"),
            ("eh-watch", f"[dev-dependencies]\n{capture}"),
            ("eh-app", f"[target.'cfg(windows)'.dev-dependencies]\n{capture}"),
            ("eh-core", "[target.'cfg(windows)'.dependencies]\nwindows-sys = { workspace = true }"),
            ("eh-app", '[dependencies]\nserde = "1"'),
            ("eh-app", "[dependencies]\nreqwest = { workspace = true }"),
            ("eh-app", "[dependencies]\nenigo = { workspace = true }"),
            ("src-tauri", "[dependencies]\ntauri-plugin-http = { workspace = true }"),
            ("src-tauri", "[dependencies]\ntauri-plugin-global-shortcut = { workspace = true }"),
            ("workspace", '[workspace.dependencies]\ntauri = { version = "=2", features = ["http"] }'),
            (
                "workspace",
                '[workspace.dependencies]\nwindows-sys = { version = "=0", '
                'features = ["Win32_UI_Input_KeyboardAndMouse"] }',
            ),
            (
                "workspace",
                '[workspace.dependencies]\nwindows-sys = { version = "=0", '
                'features = ["Win32_Networking_WinHttp"] }',
            ),
        ]
        for package, text in bad:
            self.assertEqual(len(self.offences(package, text)), 1, text)

    def test_the_manifests_take_only_what_they_may(self):
        found = sorted(p for p in wr.walk(APP, names={"Cargo.toml"}))
        self.assertEqual(found, sorted(MANIFESTS))
        for path in MANIFESTS:
            self.assertEqual(manifest_offences(path, toml(path)), [])

    def test_each_crate_is_taken_where_it_is_meant_to_be(self):
        taken = {dep: set() for dep in ONLY_TAKEN_BY}
        for path in MANIFESTS[1:]:
            for table, deps in wr.dependency_tables(toml(path)):
                for dep in ONLY_TAKEN_BY.keys() & deps.keys():
                    taken[dep].add((path.parent.name, table))
        self.assertEqual(taken, ONLY_TAKEN_BY)


class Windows(unittest.TestCase):
    def setUp(self):
        self.conf = load(TAURI / "tauri.conf.json")

    def test_the_label_window_takes_no_focus_and_no_click(self):
        self.assertEqual(window_offences(self.conf, "labels", LABEL_WINDOW), [])
        for key, wrong in (("focusable", True), ("focus", True), ("visible", True)):
            conf = json.loads(json.dumps(self.conf))
            next(w for w in conf["app"]["windows"] if w["label"] == "labels")[key] = wrong
            self.assertEqual(len(window_offences(conf, "labels", LABEL_WINDOW)), 1, key)
        self.assertTrue(window_offences({"app": {"windows": []}}, "labels", LABEL_WINDOW))

        self.assertEqual(click_through_offences("w.set_ignore_cursor_events(true)"), [])
        self.assertTrue(click_through_offences("// w.set_ignore_cursor_events(true)"))
        self.assertTrue(
            click_through_offences("w.set_ignore_cursor_events(true); w.set_ignore_cursor_events(on)")
        )
        glue = "".join(wr.read(p) for p in wr.walk(GLUE, {".rs"}))
        self.assertEqual(click_through_offences(glue), [])
        self.assertNotIn("set_focusable", wr.blank_rust_comments(glue))

    def test_there_are_two_windows_and_the_main_one_is_ordinary(self):
        self.assertEqual([w["label"] for w in self.conf["app"]["windows"]], ["main", "labels"])
        self.assertEqual(window_offences(self.conf, "main", MAIN_WINDOW), [])

    def test_the_labels_may_only_listen_for_events(self):
        files = sorted(p.name for p in (TAURI / "capabilities").iterdir())
        self.assertEqual(files, sorted(CAPABILITIES))
        for name in files:
            capability = load(TAURI / "capabilities" / name)
            self.assertEqual(capability_offences(name, capability), [])
        labels = load(TAURI / "capabilities" / "labels.json")
        more = {**labels, "permissions": [*labels["permissions"], "core:window:default"]}
        self.assertEqual(len(capability_offences("labels.json", more)), 1)
        self.assertEqual(len(capability_offences("labels.json", {**labels, "windows": ["*"]})), 1)
        self.assertEqual(len(capability_offences("labels.json", {**labels, "remote": {}})), 1)
        self.assertTrue(capability_offences("more.json", labels))

    def test_the_pages_load_nothing_from_outside(self):
        self.assertEqual(self.conf["app"]["security"], {"csp": wr.PINNED_CSP})
        self.assertIs(self.conf["app"]["withGlobalTauri"], False)

    def test_the_names_are_the_apps(self):
        self.assertEqual(self.conf["productName"], "Expedition Helper")
        self.assertEqual(self.conf["mainBinaryName"], "Expedition Helper")
        self.assertEqual(self.conf["identifier"], "net.exilepact2.expedition-helper")
        self.assertEqual(self.conf["build"]["devUrl"], "http://127.0.0.1:1423")
        self.assertRegex(wr.read(APP / "vite.config.ts"), r"\bport: 1423,")


class Versions(unittest.TestCase):
    def test_one_version_everywhere(self):
        workspace = toml(APP / "Cargo.toml")["workspace"]["package"]
        lock = load(APP / "package-lock.json")
        versions = {
            "Cargo.toml": workspace["version"],
            "tauri.conf.json": load(TAURI / "tauri.conf.json")["version"],
            "package.json": load(APP / "package.json")["version"],
            "package-lock.json": lock["version"],
            "package-lock.json, its own package": lock["packages"][""]["version"],
        }
        locked = {p["name"]: p["version"] for p in toml(APP / "Cargo.lock")["package"]}
        for path in MANIFESTS[1:]:
            package = toml(path)["package"]
            for key in ("version", "edition", "publish"):
                self.assertEqual(package[key], {"workspace": True}, f"{path}: {key}")
            versions[f"Cargo.lock, {package['name']}"] = locked[package["name"]]
        self.assertEqual(wr.version_offences(versions), [])
        self.assertTrue(wr.version_offences({**versions, "package.json": "0.9.0"}))

    def test_the_pins_are_the_quest_trackers(self):
        ours = toml(APP / "Cargo.toml")["workspace"]["dependencies"]
        theirs = toml(QT / "Cargo.toml")["workspace"]["dependencies"]
        self.assertEqual(pin_offences(ours, theirs), [])
        self.assertTrue(pin_offences({**ours, "serde_json": "=1.0.1"}, theirs))
        self.assertTrue(pin_offences({**ours, "left-pad": "=1.0.0"}, theirs))

    def test_every_locked_crate_is_in_the_quest_trackers_lock(self):
        ours = wr.registry_packages(toml(APP / "Cargo.lock"))
        theirs = wr.registry_packages(toml(QT / "Cargo.lock"))
        self.assertGreater(len(ours), 100)
        self.assertEqual(sorted(ours - theirs), [])
        self.assertTrue((ours | {("left-pad", "1.0.0")}) - theirs)
        # Every other package is one of this repository's own.
        local = {p["name"] for p in toml(APP / "Cargo.lock")["package"] if "source" not in p}
        self.assertEqual(local, {*LOGIC_CRATES, "expedition-helper", *SHARED_PATHS})
        self.assertEqual(len(ours) + len(local), len(toml(APP / "Cargo.lock")["package"]))

    def test_every_npm_package_is_the_quest_trackers(self):
        ours = wr.npm_packages(load(APP / "package-lock.json"))
        theirs = wr.npm_packages(load(QT / "package-lock.json"))
        self.assertGreater(len(ours), 50)
        self.assertEqual(sorted(ours - theirs), [])
        package = load(APP / "package.json")
        for table in ("dependencies", "devDependencies"):
            for dep, version in package[table].items():
                self.assertRegex(version, r"^\d+\.\d+\.\d+$", f"{dep} is not pinned")


class Pictures(unittest.TestCase):
    def test_no_picture_outside_the_theme_and_the_icons(self):
        for offender in ("fixtures/shot.png", "crates/eh-watch/tests/list.PNG", "src/a.jpg"):
            self.assertEqual(picture_offences([offender]), [offender])
        names = [in_app(p) for p in wr.walk(APP, PICTURES | {s.upper() for s in PICTURES})]
        self.assertIn("src-tauri/icons/icon.png", names)
        self.assertEqual(picture_offences(names), [])


if __name__ == "__main__":
    unittest.main()
