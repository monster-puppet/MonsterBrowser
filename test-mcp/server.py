"""MonsterBrowser test MCP server.

Stack: Python + official `mcp` SDK + pywin32 + Pillow. Python was chosen over
Rust because pywin32 already exposes every Win32 primitive we need; this is
a debugging utility, not part of the shipped product.

Tools exposed:
    launch, close, screenshot, list_windows, get_window_text,
    get_window_info, send_chord, send_keys, click, wait_for_window,
    read_stdout, read_stderr, read_debug_log
"""
from __future__ import annotations

import json
import threading
from typing import Any, Optional

import mcp.server.stdio
import mcp.types as types
from mcp.server import Server
from mcp.server.models import InitializationOptions
from mcp.server import NotificationOptions

import winutil

# ---------------------------------------------------------------------------
# Shared state — one launched browser at a time.
# ---------------------------------------------------------------------------

_state_lock = threading.Lock()
_launched: Optional[winutil.LaunchedBrowser] = None


def _require_launched() -> winutil.LaunchedBrowser:
    if _launched is None:
        raise RuntimeError(
            "No browser launched. Call `launch` first."
        )
    return _launched


def _resolve_hwnd(hwnd: Optional[int]) -> int:
    if hwnd:
        return int(hwnd)
    return _require_launched().main_hwnd


# ---------------------------------------------------------------------------
# MCP server
# ---------------------------------------------------------------------------

server: Server = Server("monsterbrowser-test")


def _text(payload: Any) -> list[types.TextContent]:
    if not isinstance(payload, str):
        payload = json.dumps(payload, indent=2, default=str)
    return [types.TextContent(type="text", text=payload)]


@server.list_tools()
async def _list_tools() -> list[types.Tool]:
    return [
        types.Tool(
            name="launch",
            description=(
                "Launch MonsterBrowser.exe and wait for its main window "
                "(class MonsterBrowserWnd). Returns {pid, main_hwnd, binary}."
            ),
            inputSchema={
                "type": "object",
                "properties": {
                    "url": {"type": "string", "description": "Optional URL to open."},
                    "timeout_s": {"type": "number", "default": 10.0},
                },
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="close",
            description="Close the launched browser cleanly. Idempotent.",
            inputSchema={
                "type": "object",
                "properties": {"grace_s": {"type": "number", "default": 3.0}},
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="screenshot",
            description=(
                "Capture the launched browser's main window (or any hwnd) "
                "as base64 PNG. Uses PrintWindow with BitBlt fallback."
            ),
            inputSchema={
                "type": "object",
                "properties": {
                    "hwnd": {"type": "integer"},
                    "max_width": {"type": "integer", "default": 1600},
                },
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="list_windows",
            description=(
                "List all top-level windows owned by the launched browser PID."
            ),
            inputSchema={"type": "object", "properties": {}, "additionalProperties": False},
        ),
        types.Tool(
            name="get_window_text",
            description="GetWindowTextW for a given hwnd.",
            inputSchema={
                "type": "object",
                "properties": {"hwnd": {"type": "integer"}},
                "required": ["hwnd"],
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="get_window_info",
            description="Full info (rect/visible/minimized/class/title/parent/owner/styles) for an hwnd.",
            inputSchema={
                "type": "object",
                "properties": {"hwnd": {"type": "integer"}},
                "required": ["hwnd"],
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="send_chord",
            description=(
                "Send a keyboard chord like 'ctrl+j', 'ctrl+shift+t', 'alt+left', "
                "'f5', 'escape'. Defaults to focusing the main browser window first."
            ),
            inputSchema={
                "type": "object",
                "properties": {
                    "chord": {"type": "string"},
                    "hwnd": {"type": "integer", "description": "Optional focus target. Defaults to main browser window."},
                },
                "required": ["chord"],
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="send_keys",
            description="Type a unicode string into the focused control via SendInput.",
            inputSchema={
                "type": "object",
                "properties": {
                    "text": {"type": "string"},
                    "hwnd": {"type": "integer"},
                },
                "required": ["text"],
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="click",
            description="Synthetic left-click at window-relative (x, y) for a given hwnd.",
            inputSchema={
                "type": "object",
                "properties": {
                    "hwnd": {"type": "integer"},
                    "x": {"type": "integer"},
                    "y": {"type": "integer"},
                },
                "required": ["x", "y"],
                "additionalProperties": False,
            },
        ),
        types.Tool(
            name="read_stdout",
            description=(
                "Return everything the launched browser has written to stdout "
                "since the last read_stdout call (delta). Best-effort: a pure "
                "Win32 GUI-subsystem exe with no AllocConsole typically writes "
                "nothing here — use read_debug_log instead. Returns "
                "{text, length, capture_active}."
            ),
            inputSchema={"type": "object", "properties": {}, "additionalProperties": False},
        ),
        types.Tool(
            name="read_stderr",
            description=(
                "Return everything the launched browser has written to stderr "
                "since the last read_stderr call (delta). Same caveat as stdout."
            ),
            inputSchema={"type": "object", "properties": {}, "additionalProperties": False},
        ),
        types.Tool(
            name="read_debug_log",
            description=(
                "Return OutputDebugStringW lines emitted by the launched PID "
                "since the last read_debug_log call (delta). This is the "
                "reliable channel for Win32 GUI apps. Caveat: only one "
                "DBWIN listener can be active system-wide — if DebugView or "
                "Visual Studio is attached, capture will fail. Returns "
                "{entries: [{timestamp, pid, message}], capture_error}."
            ),
            inputSchema={"type": "object", "properties": {}, "additionalProperties": False},
        ),
        types.Tool(
            name="wait_for_window",
            description=(
                "Poll EnumWindows for a window in the browser PID matching "
                "the given class (and optional title substring), or null on timeout."
            ),
            inputSchema={
                "type": "object",
                "properties": {
                    "class_name": {"type": "string"},
                    "title_substr": {"type": "string"},
                    "timeout_s": {"type": "number", "default": 5.0},
                },
                "required": ["class_name"],
                "additionalProperties": False,
            },
        ),
    ]


@server.call_tool()
async def _call_tool(name: str, arguments: dict | None) -> list[types.TextContent | types.ImageContent]:
    arguments = arguments or {}
    global _launched

    try:
        if name == "launch":
            with _state_lock:
                if _launched is not None:
                    # Re-check still alive — if the prior pid is dead, drop it.
                    if not winutil.enum_windows_for_pid(_launched.pid):
                        _launched = None
                if _launched is None:
                    lb = winutil.launch_browser(
                        url=arguments.get("url"),
                        timeout_s=float(arguments.get("timeout_s", 10.0)),
                    )
                    _launched = lb
            assert _launched is not None
            return _text({
                "pid": _launched.pid,
                "main_hwnd": _launched.main_hwnd,
                "binary": _launched.binary,
            })

        if name == "close":
            with _state_lock:
                if _launched is None:
                    return _text({"closed": True, "via": "noop"})
                result = winutil.close_browser(
                    _launched.pid,
                    _launched.main_hwnd,
                    grace_s=float(arguments.get("grace_s", 3.0)),
                    dbwin=_launched.dbwin,
                )
                _launched = None
                return _text(result)

        if name == "screenshot":
            hwnd = _resolve_hwnd(arguments.get("hwnd"))
            shot = winutil.screenshot_window(
                hwnd, max_width=int(arguments.get("max_width", 1600))
            )
            content: list[types.TextContent | types.ImageContent] = [
                types.ImageContent(
                    type="image", mimeType="image/png", data=shot["png_base64"]
                ),
                types.TextContent(
                    type="text",
                    text=json.dumps(
                        {k: v for k, v in shot.items() if k != "png_base64"},
                        indent=2,
                    ),
                ),
            ]
            return content

        if name == "list_windows":
            lb = _require_launched()
            hwnds = winutil.enum_windows_for_pid(lb.pid)
            rows = [winutil.describe_window(h) for h in hwnds]
            return _text({"pid": lb.pid, "count": len(rows), "windows": rows})

        if name == "get_window_text":
            return _text({"hwnd": int(arguments["hwnd"]), "text": winutil.get_title(int(arguments["hwnd"]))})

        if name == "get_window_info":
            return _text(winutil.describe_window(int(arguments["hwnd"])))

        if name == "send_chord":
            hwnd = _resolve_hwnd(arguments.get("hwnd"))
            winutil.send_chord(arguments["chord"], hwnd=hwnd)
            return _text({"ok": True, "chord": arguments["chord"], "hwnd": hwnd})

        if name == "send_keys":
            hwnd = _resolve_hwnd(arguments.get("hwnd"))
            winutil.send_keys(arguments["text"], hwnd=hwnd)
            return _text({"ok": True, "chars": len(arguments["text"]), "hwnd": hwnd})

        if name == "click":
            hwnd = int(arguments.get("hwnd") or _require_launched().main_hwnd)
            winutil.click(hwnd, int(arguments["x"]), int(arguments["y"]))
            return _text({"ok": True, "hwnd": hwnd, "x": arguments["x"], "y": arguments["y"]})

        if name == "read_stdout":
            lb = _require_launched()
            text = lb.stdout_buf.read_all() if lb.stdout_buf else ""
            return _text({
                "text": text,
                "length": len(text),
                "capture_active": lb.stdout_buf is not None,
            })

        if name == "read_stderr":
            lb = _require_launched()
            text = lb.stderr_buf.read_all() if lb.stderr_buf else ""
            return _text({
                "text": text,
                "length": len(text),
                "capture_active": lb.stderr_buf is not None,
            })

        if name == "read_debug_log":
            lb = _require_launched()
            if lb.dbwin is None:
                return _text({"entries": [], "capture_error": "DBWIN reader not initialized"})
            entries = lb.dbwin.drain()
            return _text({
                "entries": entries,
                "capture_error": lb.dbwin.error,
            })

        if name == "wait_for_window":
            lb = _require_launched()
            hwnd = winutil.wait_for_window(
                lb.pid,
                arguments["class_name"],
                title_substr=arguments.get("title_substr"),
                timeout_s=float(arguments.get("timeout_s", 5.0)),
            )
            if hwnd is None:
                return _text({"matched": False, "hwnd": None})
            return _text({"matched": True, **winutil.describe_window(hwnd)})

        raise ValueError(f"Unknown tool: {name}")

    except Exception as e:
        return _text({"error": type(e).__name__, "message": str(e)})


async def _run() -> None:
    async with mcp.server.stdio.stdio_server() as (read, write):
        await server.run(
            read,
            write,
            InitializationOptions(
                server_name="monsterbrowser-test",
                server_version="0.1.0",
                capabilities=server.get_capabilities(
                    notification_options=NotificationOptions(),
                    experimental_capabilities={},
                ),
            ),
        )


def main() -> None:
    import asyncio

    asyncio.run(_run())


if __name__ == "__main__":
    main()
