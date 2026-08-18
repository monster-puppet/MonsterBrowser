"""Standalone smoke test for the win32 helpers — no MCP plumbing.

Steps:
    1. Launch MonsterBrowser (with stdout/stderr pipes + DBWIN listener).
    2. Screenshot main window  -> smoke_before.png
    3. send_chord("ctrl+t")    (open new tab)
    4. Screenshot main window  -> smoke_after.png
    5. read_debug_log()        (baseline; should be empty)
    6. send_chord("ctrl+j")    (the bug under investigation)
    7. wait 200ms, read_debug_log() again — proves the
       keystroke -> WndProc -> OutputDebugString -> MCP capture roundtrip.
    8. List windows; report whether MonsterDownloadsPnl appeared.
    9. Close cleanly.

Exits with code 0 on success, non-zero on the first hard failure.
"""
from __future__ import annotations

import base64
import os
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import winutil  # noqa: E402


def _save_png(b64: str, path: str) -> None:
    with open(path, "wb") as f:
        f.write(base64.b64decode(b64))


def main() -> int:
    print("[smoke] looking for binary…")
    binary = winutil.find_binary()
    print(f"[smoke] binary: {binary}")

    print("[smoke] launching…")
    lb = winutil.launch_browser(timeout_s=15.0)
    print(f"[smoke] pid={lb.pid} main_hwnd=0x{lb.main_hwnd:X}")

    failures: list[str] = []
    try:
        # Give the WebView2 a beat to paint chrome.
        time.sleep(1.0)

        print("[smoke] screenshot before…")
        before = winutil.screenshot_window(lb.main_hwnd)
        _save_png(before["png_base64"], os.path.join(HERE, "smoke_before.png"))
        print(f"[smoke]   {before['width']}x{before['height']} ({before['bytes']} bytes)")

        print("[smoke] focus + ctrl+t (new tab)…")
        winutil.focus_window(lb.main_hwnd)
        time.sleep(0.3)
        winutil.send_chord("ctrl+t", hwnd=lb.main_hwnd)
        time.sleep(0.8)

        print("[smoke] screenshot after…")
        after = winutil.screenshot_window(lb.main_hwnd)
        _save_png(after["png_base64"], os.path.join(HERE, "smoke_after.png"))
        print(f"[smoke]   {after['width']}x{after['height']} ({after['bytes']} bytes)")

        # Baseline debug log read (should typically be empty).
        if lb.dbwin is not None:
            if lb.dbwin.error:
                print(f"[smoke] DBWIN capture error: {lb.dbwin.error}")
            baseline = lb.dbwin.drain()
            print(f"[smoke] debug log baseline: {len(baseline)} entries")
            for e in baseline:
                print(f"   pre   pid={e['pid']} {e['message']!r}")
        else:
            print("[smoke] DBWIN reader not active")

        print("[smoke] ctrl+j (downloads panel)…")
        winutil.focus_window(lb.main_hwnd)
        time.sleep(0.2)
        winutil.send_chord("ctrl+j", hwnd=lb.main_hwnd)

        # Give the wndproc + OutputDebugString a beat to land in our buffer.
        time.sleep(0.2)

        if lb.dbwin is not None:
            after_log = lb.dbwin.drain()
            print(f"[smoke] debug log after Ctrl+J: {len(after_log)} entries")
            saw_ctrl_j = False
            for e in after_log:
                print(f"   dbg   pid={e['pid']} {e['message']!r}")
                if "Ctrl+J pressed" in e["message"]:
                    saw_ctrl_j = True
            if saw_ctrl_j:
                print("[smoke] ROUNDTRIP OK: keystroke -> wndproc -> OutputDebugString -> MCP capture")
            else:
                print("[smoke] ROUNDTRIP MISSING: no '[MB] Ctrl+J pressed' line captured")

        # stdout/stderr (best effort — likely empty for pure GUI exe).
        if lb.stderr_buf is not None:
            err = lb.stderr_buf.read_all()
            if err:
                print(f"[smoke] stderr ({len(err)} chars): {err!r}")
            else:
                print("[smoke] stderr: <empty> (expected for GUI subsystem exe)")
        if lb.stdout_buf is not None:
            out = lb.stdout_buf.read_all()
            if out:
                print(f"[smoke] stdout ({len(out)} chars): {out!r}")
            else:
                print("[smoke] stdout: <empty> (expected for GUI subsystem exe)")

        # Poll briefly for the downloads panel.
        dl_hwnd = winutil.wait_for_window(
            lb.pid, winutil.DOWNLOADS_CLASS, timeout_s=2.5
        )
        print(f"[smoke] downloads panel hwnd = {dl_hwnd!r}")

        print("[smoke] enumerating windows…")
        rows = [winutil.describe_window(h) for h in winutil.enum_windows_for_pid(lb.pid)]
        for r in rows:
            print(
                f"   hwnd=0x{r['hwnd']:08X} class={r['class']!r:30s} "
                f"visible={r['visible']} title={r['title']!r}"
            )

        if dl_hwnd is None:
            print("[smoke] NOTE: MonsterDownloadsPnl did NOT appear — "
                  "this is the Ctrl+J bug under investigation. "
                  "The smoke test does not treat it as a failure of the harness itself.")
        else:
            print("[smoke] downloads panel appeared — Ctrl+J actually works.")

        # Sanity: screenshot non-trivially differs in size from black.
        if before["bytes"] < 200 or after["bytes"] < 200:
            failures.append("Screenshot bytes implausibly small.")

    except Exception as e:
        traceback.print_exc()
        failures.append(f"exception: {e!r}")
    finally:
        print("[smoke] closing…")
        result = winutil.close_browser(lb.pid, lb.main_hwnd, dbwin=lb.dbwin)
        print(f"[smoke] close: {result}")

    if failures:
        print("[smoke] FAILURES:")
        for f in failures:
            print("   -", f)
        return 1
    print("[smoke] OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
