# MonsterBrowser test MCP

A local Model Context Protocol server that lets Claude Code drive
`MonsterBrowser.exe` for automated UI testing — launch it, send keystrokes,
screenshot it, and inspect window state without involving a human.

Built with the official `mcp` Python SDK + `pywin32` + `Pillow`. Stdio
transport, no network ports. Single launched browser at a time.

## Install

A venv is already provisioned at `.venv\` and dependencies are pinned in
`requirements.txt`. To rebuild from scratch:

```powershell
py -3.10 -m venv "M:\Tools\Browser\test-mcp\.venv"
& "M:\Tools\Browser\test-mcp\.venv\Scripts\pip.exe" install -r "M:\Tools\Browser\test-mcp\requirements.txt"
```

## Register with Claude Code

Run this once from any shell:

```powershell
claude mcp add browser-test --scope user -- "M:\Tools\Browser\test-mcp\.venv\Scripts\python.exe" "M:\Tools\Browser\test-mcp\server.py"
```

Notes:
- `--scope user` makes the server available to every project. Use `--scope local`
  (the default) if you only want it in the current project.
- Everything after the bare `--` is the command + args used to spawn the server.
  Using the venv's `python.exe` directly avoids any `PATH` / global-Python
  ambiguity.
- Verify registration: `claude mcp list`. Remove with `claude mcp remove browser-test`.

After registration the tools appear in Claude prefixed `mcp__browser-test__*`.

## Tools

| Tool | Purpose |
| --- | --- |
| `launch` | Start `MonsterBrowser.exe`, wait for the `MonsterBrowserWnd` main window. Returns `{pid, main_hwnd, binary}`. Optional `url`, `timeout_s`. |
| `close` | `WM_CLOSE` to main hwnd, fall back to `TerminateProcess` after `grace_s` (default 3s). Idempotent. |
| `screenshot` | Capture a window via `PrintWindow(PW_RENDERFULLCONTENT)` with `BitBlt` fallback. Returns base64 PNG (auto-downscaled to 1600px wide). Optional `hwnd`. |
| `list_windows` | Enumerate every top-level window owned by the launched PID. |
| `get_window_text` | `GetWindowTextW(hwnd)`. |
| `get_window_info` | Class / title / rect / visible / minimized / parent / owner / styles for one hwnd. |
| `send_chord` | Parse and send a chord like `"ctrl+j"`, `"ctrl+shift+t"`, `"alt+left"`, `"f5"`, `"escape"`. Focuses the target hwnd first (defaults to main). |
| `send_keys` | Type a unicode string via `SendInput` `KEYEVENTF_UNICODE`. |
| `click` | Synthetic `WM_LBUTTONDOWN` / `WM_LBUTTONUP` at window-relative `(x, y)`. |
| `wait_for_window` | Poll `EnumWindows` (75ms cadence) until a window matching `class_name` (and optional `title_substr`) appears for the launched PID, or timeout. |

## Smoke test

`smoke_test.py` exercises the win32 helpers directly (no MCP plumbing):

```powershell
& "M:\Tools\Browser\test-mcp\.venv\Scripts\python.exe" "M:\Tools\Browser\test-mcp\smoke_test.py"
```

It launches the browser, screenshots, sends `Ctrl+T`, screenshots again, sends
`Ctrl+J`, enumerates windows (to detect `MonsterDownloadsPnl`), and closes.
The two screenshots land at `smoke_before.png` and `smoke_after.png`.

## Example: debugging the Ctrl+J bug

```
launch()                                         -> { pid, main_hwnd }
send_chord({ chord: "ctrl+j" })
wait_for_window({ class_name: "MonsterDownloadsPnl", timeout_s: 2 })
list_windows()                                   -> confirm
screenshot()                                     -> visual confirmation
close()
```

## Files

- `server.py` — MCP entry point.
- `winutil.py` — Win32 helpers (used by both the server and the smoke test).
- `smoke_test.py` — standalone end-to-end check.
- `_verify_server.py` — internal harness that confirms the MCP advertises all 10 tools.
- `requirements.txt` — pinned deps.
- `.venv\` — pre-built virtual env.
