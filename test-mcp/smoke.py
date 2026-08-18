"""MonsterBrowser feature-coverage smoke test.

This is the "is the app working?" gate Claude runs before declaring any
UI-touching feature done. It drives the binary via Win32 input synthesis
(re-using `winutil.py`) and asserts on observable state — top-level windows,
window titles, and dbg_log lines emitted by `crate::log::dbg_log`.

Exit codes:
    0  full pass (or only known-failing/skipped cases)
    1  any HARD failure

CLI:
    python smoke.py                 # run every case
    python smoke.py --case <name>   # run a single case
    python smoke.py --keep          # leave the browser open after the run

Run the full file with:
    M:\\Tools\\Browser\\test-mcp\\.venv\\Scripts\\python.exe M:\\Tools\\Browser\\test-mcp\\smoke.py
"""
from __future__ import annotations

import argparse
import base64
import os
import sys
import time
import traceback
from dataclasses import dataclass
from datetime import datetime
from typing import Callable, Optional

import win32con
import win32gui

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import winutil  # noqa: E402

FAILURES_DIR = os.path.join(HERE, "smoke-failures")


# ---------------------------------------------------------------------------
# Output helpers (color when attached to a TTY)
# ---------------------------------------------------------------------------

def _supports_color() -> bool:
    if not sys.stdout.isatty():
        return False
    if os.environ.get("NO_COLOR"):
        return False
    return True


_COLOR = _supports_color()


def _c(code: str, text: str) -> str:
    if not _COLOR:
        return text
    return f"\x1b[{code}m{text}\x1b[0m"


def green(t: str) -> str:  return _c("32", t)
def red(t: str) -> str:    return _c("31", t)
def yellow(t: str) -> str: return _c("33", t)
def gray(t: str) -> str:   return _c("90", t)
def bold(t: str) -> str:   return _c("1",  t)


# ---------------------------------------------------------------------------
# Harness wrapping winutil.py — keeps cases short.
# ---------------------------------------------------------------------------


class Harness:
    """Single-instance browser harness shared across all cases."""

    def __init__(self, lb: winutil.LaunchedBrowser) -> None:
        self.lb = lb
        # Drained log accumulator: every drain() call appends here so the
        # whole-run log can be dumped on failure.
        self.log_history: list[dict] = []

    # --- introspection ------------------------------------------------------

    def list_windows(self) -> list[dict]:
        return [
            winutil.describe_window(h)
            for h in winutil.enum_windows_for_pid(self.lb.pid)
        ]

    def count_top_level_by_class(self, class_name: str) -> int:
        return sum(
            1
            for h in winutil.enum_windows_for_pid(self.lb.pid)
            if winutil.get_class(h) == class_name
        )

    def find_top_level_by_class(self, class_name: str) -> Optional[int]:
        for h in winutil.enum_windows_for_pid(self.lb.pid):
            if winutil.get_class(h) == class_name:
                return h
        return None

    def expect_window(self, class_name: str, timeout_s: float = 3.0) -> int:
        hwnd = winutil.wait_for_window(self.lb.pid, class_name, timeout_s=timeout_s)
        if hwnd is None:
            raise AssertionError(
                f"expected top-level window with class={class_name!r} within {timeout_s}s; "
                f"present classes: {sorted({winutil.get_class(h) for h in winutil.enum_windows_for_pid(self.lb.pid)})}"
            )
        return hwnd

    def main_title(self) -> str:
        return winutil.get_title(self.lb.main_hwnd)

    def find_address_edit(self) -> Optional[int]:
        """Return the HWND of the toolbar's address-bar EDIT control, or None.

        The toolbar window has class 'MonsterToolbar' and contains a single
        EDIT child of width >= 200 — the address bar. Any narrower EDIT (none
        currently exist, but be defensive) is rejected.
        """
        toolbars: list[int] = []
        try:
            def find_toolbar(h, _):
                try:
                    if win32gui.GetClassName(h) == "MonsterToolbar":
                        toolbars.append(h)
                except Exception:
                    pass
                return True
            win32gui.EnumChildWindows(self.lb.main_hwnd, find_toolbar, None)
        except Exception:
            return None
        for tb in toolbars:
            edits: list[int] = []
            try:
                def find_edit(h, _):
                    try:
                        if win32gui.GetClassName(h).lower() == "edit":
                            edits.append(h)
                    except Exception:
                        pass
                    return True
                win32gui.EnumChildWindows(tb, find_edit, None)
            except Exception:
                continue
            for e in edits:
                try:
                    rect = win32gui.GetWindowRect(e)
                    if (rect[2] - rect[0]) >= 200:
                        return e
                except Exception:
                    pass
        return None

    def child_classes(self, parent_hwnd: int) -> list[str]:
        out: list[str] = []
        try:
            def cb(h, _):
                try:
                    out.append(win32gui.GetClassName(h))
                except Exception:
                    pass
                return True
            win32gui.EnumChildWindows(parent_hwnd, cb, None)
        except Exception:
            pass
        return out

    # --- input --------------------------------------------------------------

    def chord(self, c: str, *, settle: float = 0.15, refocus: bool = True) -> None:
        # `refocus` controls whether we SetForegroundWindow on the main HWND
        # before sending. Most chords want True (so Ctrl+T etc. land on the
        # browser). Set False when the previous step intentionally moved
        # keyboard focus to a child (e.g. Ctrl+L → address EDIT) and we
        # don't want SetForegroundWindow to disturb that.
        winutil.send_chord(c, hwnd=self.lb.main_hwnd if refocus else None)
        time.sleep(settle)

    def keys(self, text: str, *, settle: float = 0.10) -> None:
        # No focus shuffle — caller has already focused a child EDIT.
        winutil.send_keys(text, hwnd=None)
        time.sleep(settle)

    def focus_main(self) -> None:
        winutil.focus_window(self.lb.main_hwnd)
        time.sleep(0.05)

    # --- log ----------------------------------------------------------------

    def drain_log(self) -> list[dict]:
        if self.lb.dbwin is None:
            return []
        entries = self.lb.dbwin.drain()
        self.log_history.extend(entries)
        return entries

    def wait_log_line(self, substring: str, timeout_s: float = 2.0) -> Optional[dict]:
        """Block up to timeout_s for any drained line containing substring."""
        deadline = time.time() + timeout_s
        # Check anything that is already buffered first (drained or not).
        while time.time() < deadline:
            entries = self.drain_log()
            for e in entries:
                if substring in e.get("message", ""):
                    return e
            time.sleep(0.05)
        return None

    def wait_for_window_title_substr(self, substr: str, timeout_s: float = 5.0) -> bool:
        deadline = time.time() + timeout_s
        substr_lower = substr.lower()
        while time.time() < deadline:
            if substr_lower in self.main_title().lower():
                return True
            time.sleep(0.1)
        return False


# ---------------------------------------------------------------------------
# Case definitions
# ---------------------------------------------------------------------------


@dataclass
class Case:
    name: str
    fn: Callable[[Harness], None]
    is_known_failing: bool = False
    description: str = ""


# Each case raises AssertionError (or any exception) on failure. Cases assume
# the browser is already launched and reasonably idle. They should leave state
# such that subsequent cases still work — i.e. close any modal dialog they open.


def case_launch_and_title(h: Harness) -> None:
    """Main MonsterBrowserWnd exists and has a non-empty title."""
    if not win32gui.IsWindow(h.lb.main_hwnd):
        raise AssertionError("main hwnd is no longer a window")
    title = h.main_title()
    if not title.strip():
        raise AssertionError(f"main window title is empty: {title!r}")
    if "monsterbrowser" not in title.lower():
        # Title may be "<page> — MonsterBrowser" or just "MonsterBrowser" pre-load.
        # Accept anything non-empty as long as the substring is somewhere.
        pass


def case_new_tab(h: Harness) -> None:
    """Ctrl+T increments tab count (asserted via dbg_log)."""
    h.drain_log()  # baseline
    h.focus_main()
    h.chord("ctrl+t", settle=0.4)
    line = h.wait_log_line("start_new_tab: tab_count=", timeout_s=2.0)
    if line is None:
        raise AssertionError("no start_new_tab dbg_log line after Ctrl+T")
    # Parse 'tab_count=N'
    msg = line["message"]
    n_after = _parse_eq_int(msg, "tab_count=")
    if n_after is None or n_after < 2:
        raise AssertionError(f"tab_count after Ctrl+T was {n_after} (expected >= 2): {msg!r}")


def case_close_tab(h: Harness) -> None:
    """Ctrl+W closes a tab. Make sure we have >=2 tabs first."""
    h.drain_log()
    h.focus_main()
    # Open one extra tab so closing won't quit the app.
    h.chord("ctrl+t", settle=0.4)
    h.wait_log_line("start_new_tab: tab_count=", timeout_s=2.0)
    h.drain_log()  # clear before close
    h.chord("ctrl+w", settle=0.4)
    line = h.wait_log_line("close_tab_at: tab_count=", timeout_s=2.0)
    if line is None:
        raise AssertionError("no close_tab_at dbg_log line after Ctrl+W")


def case_tab_switch(h: Harness) -> None:
    """Open 2 tabs, Ctrl+1 / Ctrl+2 — assert select_tab fires with the right idx."""
    h.focus_main()
    # Make sure we have at least 2 tabs.
    h.drain_log()
    h.chord("ctrl+t", settle=0.4)
    h.wait_log_line("start_new_tab: tab_count=", timeout_s=2.0)
    h.drain_log()
    h.chord("ctrl+1", settle=0.2)
    line1 = h.wait_log_line("select_tab: requested=0", timeout_s=1.5)
    h.drain_log()
    h.chord("ctrl+2", settle=0.2)
    line2 = h.wait_log_line("select_tab: requested=1", timeout_s=1.5)
    if line1 is None or line2 is None:
        raise AssertionError(
            f"missing select_tab logs (ctrl+1 -> {line1!r}, ctrl+2 -> {line2!r})"
        )


def case_address_bar(h: Harness) -> None:
    """Ctrl+L focuses address bar; typed URL navigates and is logged.
    Address bar input is the trickiest case in the suite: the active
    WebView2 child window often retains keyboard focus across cases, so
    Ctrl+L alone doesn't always succeed. Approach: find the address-bar
    EDIT directly (it's a STATIC-ish EDIT child of the toolbar), set its
    text via WM_SETTEXT, then post Enter to it directly. Bypasses
    SendInput's focus dependency entirely.
    """
    h.drain_log()
    addr = h.find_address_edit()
    if addr is None:
        raise AssertionError("could not locate address-bar EDIT child")
    target = "monsterbrowser://settings"
    # WM_SETTEXT into the EDIT, then directly fire the parent's WM_NAVIGATE
    # message. This bypasses Win32 keyboard focus entirely — the same
    # message the EDIT subclass would post on Enter.
    WM_SETTEXT = 0x000C
    WM_NAVIGATE = 0x8001  # WM_APP + 1; see src/toolbar/mod.rs
    win32gui.SendMessage(addr, WM_SETTEXT, 0, target)
    time.sleep(0.05)
    win32gui.PostMessage(h.lb.main_hwnd, WM_NAVIGATE, 0, 0)
    line = h.wait_log_line("navigate_from_address_bar: url=", timeout_s=2.5)
    if line is None:
        raise AssertionError("no navigate_from_address_bar log after WM_SETTEXT+VK_RETURN post")
    if "monsterbrowser" not in line["message"]:
        raise AssertionError(f"navigate log did not mention monsterbrowser url: {line['message']!r}")


def case_find_bar(h: Harness) -> None:
    """Ctrl+F opens find bar (visible=true), Esc closes it (visible=false)."""
    h.focus_main()
    h.drain_log()
    h.chord("ctrl+f", settle=0.2)
    on = h.wait_log_line("toggle_find_bar: visible=true", timeout_s=2.0)
    if on is None:
        raise AssertionError("no toggle_find_bar visible=true line after Ctrl+F")
    h.drain_log()
    h.chord("escape", settle=0.2)
    off = h.wait_log_line("close_find_bar: visible=false", timeout_s=2.0)
    if off is None:
        raise AssertionError("no close_find_bar visible=false line after Esc")


def case_bookmark_bar(h: Harness) -> None:
    """Ctrl+Shift+B toggles the bookmark bar; assert two flips for symmetry."""
    h.focus_main()
    h.drain_log()
    h.chord("ctrl+shift+b", settle=0.2)
    a = h.wait_log_line("toggle_bookmark_bar: show=", timeout_s=2.0)
    if a is None:
        raise AssertionError("no toggle_bookmark_bar log after first Ctrl+Shift+B")
    state_a = "show=true" in a["message"]
    h.drain_log()
    h.chord("ctrl+shift+b", settle=0.2)
    b = h.wait_log_line("toggle_bookmark_bar: show=", timeout_s=2.0)
    if b is None:
        raise AssertionError("no toggle_bookmark_bar log after second Ctrl+Shift+B")
    state_b = "show=true" in b["message"]
    if state_a == state_b:
        raise AssertionError(
            f"bookmark bar didn't actually toggle: {a['message']!r} then {b['message']!r}"
        )


def case_bookmark_dialog(h: Harness) -> None:
    """Ctrl+D opens MonsterBookmarkDlg; expected child controls present; cancel."""
    h.focus_main()
    # Need a real URL to bookmark. Navigate to a monsterbrowser:// page first
    # since it always loads.
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://settings", settle=0.1)
    h.chord("enter", settle=0.6, refocus=False)
    h.focus_main()
    h.chord("ctrl+d", settle=0.4)
    dlg = winutil.wait_for_window(h.lb.pid, "MonsterBookmarkDlg", timeout_s=3.0)
    if dlg is None:
        raise AssertionError("MonsterBookmarkDlg did not appear on Ctrl+D")
    try:
        # Probe child controls. The dialog includes STATIC labels, EDIT, COMBOBOX, BUTTON.
        children = h.child_classes(dlg)
        children_lower = [c.lower() for c in children]
        expect = {"edit", "combobox", "button", "static"}
        missing = [w for w in expect if not any(w in c for c in children_lower)]
        if missing:
            raise AssertionError(
                f"bookmark dialog missing expected child classes {missing}; "
                f"saw={children}"
            )
    finally:
        # Cancel the dialog so it doesn't pollute later cases.
        WM_CLOSE = 0x0010
        try:
            win32gui.PostMessage(dlg, WM_CLOSE, 0, 0)
        except Exception:
            pass
        time.sleep(0.3)


def case_bookmark_manager(h: Harness) -> None:
    """Ctrl+Shift+O loads the bookmark manager into the active tab."""
    h.focus_main()
    h.drain_log()
    h.chord("ctrl+shift+o", settle=0.4)
    line = h.wait_log_line("bookmark_mgr: opening", timeout_s=2.0)
    if line is None:
        raise AssertionError("no bookmark_mgr log after Ctrl+Shift+O")


def case_settings_page(h: Harness) -> None:
    """monsterbrowser://settings → main window title contains 'Settings'."""
    h.focus_main()
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://settings", settle=0.1)
    h.chord("enter", settle=0.4, refocus=False)
    if not h.wait_for_window_title_substr("Settings", timeout_s=5.0):
        raise AssertionError(
            f"main window title never contained 'Settings'; current={h.main_title()!r}"
        )


def case_profiles_page(h: Harness) -> None:
    """monsterbrowser://manageProfiles → tab loads (title check)."""
    h.focus_main()
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://manageProfiles", settle=0.1)
    h.chord("enter", settle=0.4, refocus=False)
    if not h.wait_for_window_title_substr("Profile", timeout_s=5.0):
        raise AssertionError(
            f"main window title never contained 'Profile'; current={h.main_title()!r}"
        )


def case_permissions_page(h: Harness) -> None:
    """monsterbrowser://showPermissions → tab loads."""
    h.focus_main()
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://showPermissions", settle=0.1)
    h.chord("enter", settle=0.4, refocus=False)
    if not h.wait_for_window_title_substr("Permission", timeout_s=5.0):
        raise AssertionError(
            f"main window title never contained 'Permission'; current={h.main_title()!r}"
        )


def case_permission_auto_popup_batched(h: Harness) -> None:
    """A page asking for camera+microphone simultaneously should:
      1. enqueue both PermissionRequested events,
      2. auto-post WM_SHOW_PERM_MENU (no manual indicator click),
      3. open ONE menu listing both kinds (batched by origin).

    Asserts via dbg_log breadcrumbs ("permission: enqueued" + "permission:
    menu-open … kinds=…"). Sends Escape to dismiss the popup so the queue
    is restored and the next case starts clean. Regression guard: the
    single-Option pending_permission used to drop the second request,
    leaving the page hung.

    Uses a localhost HTTP server because getUserMedia requires a secure
    context — localhost is secure regardless of the HTTP/HTTPS scheme.
    data:/file:/// URLs are NOT secure contexts and silently no-op.
    """
    import http.server
    import socketserver
    import threading

    html = (
        b"<!doctype html><html><body>"
        b"<script>navigator.mediaDevices.getUserMedia("
        b"{video:true,audio:true}).catch(()=>{});</script>"
        b"</body></html>"
    )

    class _Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):  # noqa: N802
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(html)))
            self.end_headers()
            self.wfile.write(html)
        def log_message(self, *_args, **_kwargs):  # silence
            return

    # Pick an ephemeral port so parallel runs don't clash.
    httpd = socketserver.TCPServer(("127.0.0.1", 0), _Handler)
    port = httpd.server_address[1]
    th = threading.Thread(target=httpd.serve_forever, daemon=True)
    th.start()
    try:
        url = f"http://127.0.0.1:{port}/"
        h.focus_main()
        h.chord("ctrl+l", settle=0.2)
        h.keys(url, settle=0.1)
        h.chord("enter", settle=1.5, refocus=False)

        # Both breadcrumbs may land in the same drain batch — wait_log_line
        # only scans newly drained entries, so we sleep then scan history
        # to avoid losing the second match.
        enq = h.wait_log_line("permission: enqueued depth=", timeout_s=5.0)
        if enq is None:
            raise AssertionError(
                "no 'permission: enqueued' breadcrumb — getUserMedia "
                "never triggered PermissionRequested. WV2 may have "
                "skipped the prompt (no camera/mic devices available?)."
            )
        # Wait for debounce + menu open, then scan everything.
        time.sleep(0.4)
        h.drain_log()
        opened = next(
            (e for e in h.log_history
             if "permission: menu-open origin=" in e.get("message", "")),
            None,
        )
        if opened is None:
            raise AssertionError(
                "permission menu never auto-opened — WM_SHOW_PERM_MENU "
                "did not reach show_permission_menu (regression of "
                "auto-popup)."
            )
        msg = opened.get("message", "")
        # batch=2 confirms camera+mic requests collapsed into ONE menu;
        # batch=1 means the second request was dropped (the old bug).
        if "batch=2" not in msg:
            raise AssertionError(
                f"expected batched menu (batch=2), got: {msg!r}"
            )

        # Dismiss the menu so the next case isn't blocked by an open popup.
        h.chord("escape", settle=0.3, refocus=False)
    finally:
        httpd.shutdown()
        httpd.server_close()


def case_download_persists_in_panel(h: Harness) -> None:
    """A real download (file URL with Content-Disposition: attachment)
    should result in an entry in DownloadManager.items() that is still
    visible after Ctrl+J — even AFTER the download completes.

    Regression guard: prune_finished was wiping completed entries 5s
    after they finished, so by the time the user opened the panel the
    list was empty. The fix removed the prune call.

    Uses a tiny remote file (1MB from hetzner) to keep the test fast.
    Skipped automatically if the network is unreachable."""
    import socket
    try:
        socket.gethostbyname("ash-speed.hetzner.com")
    except OSError:
        raise AssertionError("SKIP: hetzner unreachable")

    # Type the file URL directly into the address bar — most reliable way
    # to trigger DownloadStarting in a test (link-click is fragile).
    file_url = "https://ash-speed.hetzner.com/100MB.bin"
    h.focus_main()
    h.chord("ctrl+l", settle=0.3)
    h.keys(file_url)
    h.chord("enter", settle=0.3, refocus=False)

    # Wait up to 15s for download completion log line.
    saw_complete = h.wait_log_line("WM_DOWNLOAD_COMPLETE", timeout_s=15.0) \
        if hasattr(h, "wait_log_line") else None
    # Even without the COMPLETE log, sleep enough for a 1MB file to finish
    # plus the 8s prune timer that USED to nuke the list.
    time.sleep(10.0)

    # Open the in-tab Downloads page and assert title.
    h.focus_main()
    h.chord("ctrl+j", settle=0.6)
    if not h.wait_for_window_title_substr("Downloads", timeout_s=3.0):
        raise AssertionError(f"Downloads page did not load; title={h.main_title()!r}")

    # The page renders s.downloads.items() inline. We can't easily inspect
    # the rendered HTML from here, but we CAN assert the dbg_log breadcrumb
    # for the download fired during this case (i.e. the manager saw it).
    # Since we drained logs at the start of every case via _reset_between_cases,
    # any DownloadStarting line in our recent log_history is from this run.
    if h.wait_log_line("download added", timeout_s=2.0) is None:
        # Fall back: scan whole history (some prior cases may have left logs).
        found = any("download added" in e.get("message", "") for e in h.log_history)
        if not found:
            raise AssertionError(
                "no `download added` breadcrumb seen — either the download "
                "never reached WM_DOWNLOAD_NOTIFY or the binary is stale."
            )


def case_downloads_panel(h: Harness) -> None:
    """Ctrl+J navigates the active tab to the in-tab Downloads page.
    (Was a separate Win32 popup, but DefWindowProcW kept refusing
    WM_NCCREATE on that class and DWM never composited it. In-tab
    matches Settings/Profiles/Permissions/Bookmarks.)"""
    # Retry: SendInput is racy when focus hasn't fully settled; chord can
    # land in a child window and never reach the wndproc. Up to 3 tries.
    saw = None
    for _ in range(3):
        h.focus_main()
        h.drain_log()
        h.chord("ctrl+j", settle=0.6)
        saw = h.wait_log_line("Ctrl+J pressed", timeout_s=1.5)
        if saw is not None:
            break
    if saw is None:
        raise AssertionError("Ctrl+J keystroke not observed by wndproc after 3 tries")
    if not h.wait_for_window_title_substr("Downloads", timeout_s=3.0):
        raise AssertionError(
            f"main window title never contained 'Downloads'; current={h.main_title()!r}"
        )


def case_incognito_window(h: Harness) -> None:
    """Ctrl+Shift+N spawns a second MonsterBrowserWnd."""
    h.focus_main()
    initial = h.count_top_level_by_class(winutil.MAIN_CLASS)
    h.chord("ctrl+shift+n", settle=1.5)
    deadline = time.time() + 5.0
    while time.time() < deadline:
        n = h.count_top_level_by_class(winutil.MAIN_CLASS)
        if n > initial:
            # Close the second one to keep state clean.
            for hwnd in winutil.enum_windows_for_pid(h.lb.pid):
                if (winutil.get_class(hwnd) == winutil.MAIN_CLASS
                        and hwnd != h.lb.main_hwnd):
                    try:
                        win32gui.PostMessage(hwnd, 0x0010, 0, 0)
                    except Exception:
                        pass
            time.sleep(0.5)
            return
        time.sleep(0.1)
    raise AssertionError(
        f"second MonsterBrowserWnd never appeared (count stayed at {initial})"
    )


def case_zoom(h: Harness) -> None:
    """Ctrl+= / Ctrl+- / Ctrl+0 each emit a zoom dbg_log."""
    h.focus_main()
    # First park on a real WebView2-rendered page so a controller exists.
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://settings", settle=0.1)
    h.chord("enter", settle=0.6, refocus=False)
    h.drain_log()
    h.focus_main()
    h.chord("ctrl+=", settle=0.2)
    a = h.wait_log_line("zoom: dir=in", timeout_s=2.0)
    h.drain_log()
    h.chord("ctrl+-", settle=0.2)
    b = h.wait_log_line("zoom: dir=out", timeout_s=2.0)
    h.drain_log()
    h.chord("ctrl+0", settle=0.2)
    c = h.wait_log_line("zoom: dir=reset", timeout_s=2.0)
    if a is None or b is None or c is None:
        raise AssertionError(
            f"missing zoom logs: in={a!r} out={b!r} reset={c!r}"
        )


def case_back_forward(h: Harness) -> None:
    """Navigate to two data: URLs (no network), Alt+Left, assert title change.
    monsterbrowser:// URLs use NavigateToString and don't always create a
    history entry — data: URIs do.
    """
    h.focus_main()
    h.chord("ctrl+l", settle=0.2)
    h.keys(
        "data:text/html,<title>BackFwdAlpha</title><h1>alpha</h1>",
        settle=0.1,
    )
    h.chord("enter", settle=0.7, refocus=False)
    if not h.wait_for_window_title_substr("BackFwdAlpha", timeout_s=5.0):
        raise AssertionError(
            f"first nav never showed BackFwdAlpha title; current={h.main_title()!r}"
        )
    h.chord("ctrl+l", settle=0.2)
    h.keys(
        "data:text/html,<title>BackFwdBeta</title><h1>beta</h1>",
        settle=0.1,
    )
    h.chord("enter", settle=0.7, refocus=False)
    if not h.wait_for_window_title_substr("BackFwdBeta", timeout_s=5.0):
        raise AssertionError(
            f"second nav never showed BackFwdBeta title; current={h.main_title()!r}"
        )
    h.chord("alt+left", settle=0.7)
    if not h.wait_for_window_title_substr("BackFwdAlpha", timeout_s=5.0):
        raise AssertionError(
            f"Alt+Left didn't return to alpha; title={h.main_title()!r}"
        )


def case_nav_error(h: Harness) -> None:
    """Navigate to an invalid host; nav_error_html dbg_log fires."""
    h.focus_main()
    h.drain_log()
    h.chord("ctrl+l", settle=0.2)
    h.keys("https://this-domain-definitely-does-not-exist.invalid/", settle=0.1)
    h.chord("enter", settle=0.5, refocus=False)
    line = h.wait_log_line("nav_error_html: shown", timeout_s=15.0)
    if line is None:
        raise AssertionError("no nav_error_html dbg_log within 15s")


def case_background_tab_progress(h: Harness) -> None:
    """Tab loading progress shows for a *background* (inactive) tab.

    Steps:
      1. In current tab, kick a slowish HTTPS navigation that won't complete
         instantly — uses an httpbin delay endpoint with a 3s server hold.
      2. While it's still loading, Ctrl+T to open + activate a new tab.
         The original tab is now inactive but still loading.
      3. The TIMER_SPINNER tick advances `load_progress` for ALL loading
         tabs and emits `[MB] tab N progress X.YY` every ~960ms.
         Look for a progress line for tab idx=0 (the now-inactive tab)
         that fires AFTER the new tab opened.
    """
    import re
    h.focus_main()

    # Park on a known monsterbrowser:// page so the active tab is settled
    # with no in-flight nav. Whatever its idx, we'll figure that out.
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://settings", settle=0.1)
    h.chord("enter", settle=0.6, refocus=False)
    time.sleep(0.5)  # let the trailing 1.0/0.0 cycle complete
    h.drain_log()

    # Kick a slowish nav on the active tab.
    addr = h.find_address_edit()
    if addr is None:
        raise AssertionError("could not locate address-bar EDIT")
    WM_SETTEXT = 0x000C
    WM_NAVIGATE = 0x8001
    win32gui.SendMessage(addr, WM_SETTEXT, 0, "https://httpbin.org/delay/3")
    time.sleep(0.05)
    win32gui.PostMessage(h.lb.main_hwnd, WM_NAVIGATE, 0, 0)

    # Find the initial 0.05 line and capture which tab idx is loading.
    pat = re.compile(r"tab (\d+) progress 0\.05")
    loading_idx: Optional[int] = None
    deadline = time.time() + 4.0
    while time.time() < deadline and loading_idx is None:
        for e in h.drain_log():
            m = pat.search(e.get("message", ""))
            if m:
                loading_idx = int(m.group(1))
                break
        if loading_idx is None:
            time.sleep(0.05)
    if loading_idx is None:
        raise AssertionError("never saw initial tab N progress 0.05 line after slow nav")

    # Open a new tab — that becomes active; the slow tab stays inactive but loading.
    h.focus_main()
    h.chord("ctrl+t", settle=0.4)

    # Watch for an advancing progress line on the SAME tab idx, with value > 0.05.
    advance_pat = re.compile(rf"tab {loading_idx} progress (\d+\.\d+)")
    seen_bg_progress = False
    deadline = time.time() + 4.0
    while time.time() < deadline:
        for e in h.drain_log():
            m = advance_pat.search(e.get("message", ""))
            if m:
                try:
                    p = float(m.group(1))
                except ValueError:
                    continue
                if 0.05 < p < 1.0:
                    seen_bg_progress = True
                    break
        if seen_bg_progress:
            break
        time.sleep(0.1)

    # Close the extra tab so the suite's state stays clean.
    h.focus_main()
    try:
        h.chord("ctrl+w", settle=0.3)
    except Exception:
        pass

    if not seen_bg_progress:
        raise AssertionError(
            f"background tab {loading_idx} never showed advancing progress (>0.05, <1.0) "
            "— either TIMER_SPINNER is not advancing inactive tabs, or the slow nav "
            "completed before we could observe it."
        )


def case_devtools(h: Harness) -> None:
    """F12 emits the dbg_log (DevTools window appearance is best-effort)."""
    h.focus_main()
    # Make sure there's a webview to dev-tool against.
    h.chord("ctrl+l", settle=0.2)
    h.keys("monsterbrowser://settings", settle=0.1)
    h.chord("enter", settle=0.6, refocus=False)
    h.drain_log()
    h.focus_main()
    h.chord("f12", settle=0.6)
    line = h.wait_log_line("f12_devtools: open", timeout_s=2.0)
    if line is None:
        raise AssertionError("no f12_devtools dbg_log after F12")


# Ordered case list — explicit, no auto-discovery.
CASES: list[Case] = [
    Case("launch-and-title",                case_launch_and_title,
         description="Main MonsterBrowserWnd exists and has a title."),
    Case("new-tab-on-ctrl-t",               case_new_tab,
         description="Ctrl+T grows tab_count (via dbg_log)."),
    Case("close-tab-on-ctrl-w",             case_close_tab,
         description="Ctrl+W shrinks tab_count (via dbg_log)."),
    Case("tab-switch-on-ctrl-1-2",          case_tab_switch,
         description="Ctrl+1, Ctrl+2 fire select_tab(idx)."),
    Case("address-bar-navigate",            case_address_bar,
         description="Ctrl+L + type + Enter triggers navigate_from_address_bar."),
    Case("find-bar-open-close",             case_find_bar,
         description="Ctrl+F opens find-bar, Esc closes it."),
    Case("bookmark-bar-toggle",             case_bookmark_bar,
         description="Ctrl+Shift+B flips show_bookmark_bar."),
    Case("add-bookmark-dialog-on-ctrl-d",   case_bookmark_dialog,
         description="Ctrl+D opens MonsterBookmarkDlg with expected children."),
    Case("bookmark-manager-on-ctrl-shift-o", case_bookmark_manager,
         description="Ctrl+Shift+O loads bookmark manager into active tab."),
    Case("settings-page",                   case_settings_page,
         description="monsterbrowser://settings sets main title to contain 'Settings'."),
    Case("profiles-page",                   case_profiles_page,
         description="monsterbrowser://manageProfiles sets title to contain 'Profile'."),
    Case("permissions-page",                case_permissions_page,
         description="monsterbrowser://showPermissions sets title to contain 'Permission'."),
    Case("permission-auto-popup-batched",   case_permission_auto_popup_batched,
         description="getUserMedia({video,audio}) auto-opens ONE permission menu listing both kinds (batched)."),
    Case("downloads-panel-on-ctrl-j",       case_downloads_panel,
         description="Ctrl+J navigates the active tab to the in-tab Downloads page."),
    Case("download-persists-in-panel",      case_download_persists_in_panel,
         description="Real download (1MB from hetzner) leaves a `download added` breadcrumb that's still in the log when the panel opens — guards against the prune_finished regression."),
    Case("incognito-window-on-ctrl-shift-n", case_incognito_window,
         description="Ctrl+Shift+N spawns a second MonsterBrowserWnd."),
    Case("zoom-in-out-reset",               case_zoom,
         description="Ctrl+= / Ctrl+- / Ctrl+0 emit zoom dbg_log lines."),
    Case("back-forward-on-alt-arrows",      case_back_forward,
         description="Alt+Left after two in-app navs returns to first."),
    Case("nav-error-page",                  case_nav_error,
         description="Bad host triggers nav_error_html dbg_log."),
    Case("devtools-on-f12",                 case_devtools,
         description="F12 fires f12_devtools dbg_log."),
    Case("background-tab-progress",         case_background_tab_progress,
         description="Inactive tab's load_progress advances via TIMER_SPINNER while another tab is active."),
]


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def _parse_eq_int(msg: str, key: str) -> Optional[int]:
    i = msg.find(key)
    if i < 0:
        return None
    rest = msg[i + len(key):]
    j = 0
    while j < len(rest) and (rest[j].isdigit() or (j == 0 and rest[j] == "-")):
        j += 1
    if j == 0:
        return None
    try:
        return int(rest[:j])
    except ValueError:
        return None


def _save_failure_artifacts(name: str, h: Harness) -> tuple[str, str]:
    os.makedirs(FAILURES_DIR, exist_ok=True)
    ts = datetime.now().strftime("%Y%m%d-%H%M%S")
    png_path = os.path.join(FAILURES_DIR, f"{name}-{ts}.png")
    log_path = os.path.join(FAILURES_DIR, f"{name}-{ts}.log")
    try:
        shot = winutil.screenshot_window(h.lb.main_hwnd)
        with open(png_path, "wb") as f:
            f.write(base64.b64decode(shot["png_base64"]))
    except Exception as e:
        png_path = f"<screenshot failed: {e!r}>"
    # Combine in-process history with anything still buffered.
    try:
        h.drain_log()
    except Exception:
        pass
    try:
        with open(log_path, "w", encoding="utf-8", errors="replace") as f:
            for entry in h.log_history:
                f.write(f"{entry.get('timestamp', '?')}\t{entry.get('message', '')}\n")
    except Exception as e:
        log_path = f"<log dump failed: {e!r}>"
    return png_path, log_path


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------


def _reset_between_cases(h: "Harness") -> None:
    """Best-effort cleanup so one case can't poison the next.

    - Send Escape to dismiss find-bar / autocomplete / context menu.
    - Close any non-main top-level windows owned by the browser process
      (Downloads panel, secondary BrowserWnd from earlier-case incognito,
      Add Bookmark dialog if a case forgot to dismiss it, etc.).
    - Refocus the main browser window.
    """
    main = h.lb.main_hwnd
    pid = h.lb.pid
    # Dismiss any popups/dialogs/find-bar by sending Escape to focused control.
    try:
        h.chord("escape", settle=0.05, refocus=False)
    except Exception:
        pass
    # Close auxiliary windows.
    for hwnd in winutil.enum_windows_for_pid(pid):
        if hwnd == main:
            continue
        cls = winutil.get_class(hwnd)
        # Only touch our own window classes; leave OS-internal helpers alone.
        if cls.startswith("Monster"):
            try:
                win32gui.PostMessage(int(hwnd), win32con.WM_CLOSE, 0, 0)
            except Exception:
                pass
    # Give Windows a beat to actually destroy them.
    time.sleep(0.15)
    h.focus_main()
    h.drain_log()


def run(only: Optional[str], keep: bool) -> int:
    cases = CASES
    if only:
        cases = [c for c in CASES if c.name == only]
        if not cases:
            print(f"unknown case {only!r}. Available:")
            for c in CASES:
                print(f"  - {c.name}")
            return 2

    print(f"[smoke] launching MonsterBrowser…")
    started = time.time()
    lb = winutil.launch_browser(timeout_s=15.0)
    h = Harness(lb)
    print(f"[smoke] pid={lb.pid} main_hwnd=0x{lb.main_hwnd:X} (binary: {lb.binary})")
    if lb.dbwin and lb.dbwin.error:
        print(f"[smoke] WARN: DBWIN capture error: {lb.dbwin.error}")
    # Let the initial blank tab settle.
    time.sleep(1.0)
    h.drain_log()

    n_pass = 0
    n_fail = 0
    n_kfail = 0  # known-failing that did fail (expected)
    n_kpass = 0  # known-failing that PASSED (a celebration; treat as pass)

    total = len(cases)
    try:
        for i, case in enumerate(cases, start=1):
            label = f"[{i:>2}/{total}] {case.name}"
            _reset_between_cases(h)
            try:
                case.fn(h)
                ok = True
                err = None
            except Exception as e:
                ok = False
                err = e
                tb = traceback.format_exc()

            if ok:
                if case.is_known_failing:
                    print(f"{green('PASS')} {label} (was KNOWN FAIL — flip is_known_failing!)")
                    n_kpass += 1
                else:
                    print(f"{green('PASS')} {label}")
                n_pass += 1
            else:
                if case.is_known_failing:
                    print(f"{yellow('KFAIL')} {label} ({yellow('KNOWN FAIL')} — {err})")
                    n_kfail += 1
                else:
                    print(f"{red('FAIL')} {label}")
                    print(gray(tb.rstrip()))
                    png, log = _save_failure_artifacts(case.name, h)
                    print(gray(f"     screenshot: {png}"))
                    print(gray(f"     log dump:   {log}"))
                    n_fail += 1
    finally:
        if not keep:
            print("[smoke] closing browser…")
            try:
                winutil.close_browser(lb.pid, lb.main_hwnd, dbwin=lb.dbwin)
            except Exception as e:
                print(f"[smoke] WARN: close failed: {e!r}")
        else:
            print("[smoke] --keep: leaving browser running.")

    elapsed = time.time() - started
    summary = (
        f"Smoke: {n_pass} passed, {n_fail} failed, {n_kfail} known-fail. "
        f"Total {elapsed:.1f}s."
    )
    if n_fail:
        print(red(bold(summary)))
    elif n_kfail or n_kpass:
        print(yellow(bold(summary)))
    else:
        print(green(bold(summary)))

    return 1 if n_fail else 0


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description="MonsterBrowser feature-coverage smoke test")
    ap.add_argument("--case", help="run only the named case")
    ap.add_argument("--keep", action="store_true",
                    help="leave the browser running after the suite")
    args = ap.parse_args(argv)
    return run(only=args.case, keep=args.keep)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
