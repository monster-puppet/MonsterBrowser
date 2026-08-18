"""Win32 helpers for the MonsterBrowser test MCP.

All functions take or return plain Python primitives so they can be reused
from both the MCP server and the standalone smoke test.
"""
from __future__ import annotations

import base64
import ctypes
import io
import os
import subprocess
import threading
import time
from ctypes import wintypes
from dataclasses import dataclass
from typing import Optional

import win32api
import win32con
import win32gui
import win32process
from PIL import Image

# ---------------------------------------------------------------------------
# Constants
# ---------------------------------------------------------------------------

MAIN_CLASS = "MonsterBrowserWnd"
DOWNLOADS_CLASS = "MonsterDownloadsPnl"

DEFAULT_BINARY_CANDIDATES = [
    r"M:\Tools\Browser\target\release\MonsterBrowser.exe",
    r"M:\Tools\Browser\dist\MonsterBrowser.exe",
]

PW_RENDERFULLCONTENT = 0x00000002

# ---------------------------------------------------------------------------
# SendInput plumbing (pywin32 doesn't expose structured SendInput cleanly)
# ---------------------------------------------------------------------------

INPUT_KEYBOARD = 1
KEYEVENTF_KEYUP = 0x0002
KEYEVENTF_UNICODE = 0x0004
KEYEVENTF_SCANCODE = 0x0008
KEYEVENTF_EXTENDEDKEY = 0x0001

ULONG_PTR = ctypes.c_size_t


class KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ULONG_PTR),
    ]


class MOUSEINPUT(ctypes.Structure):
    _fields_ = [
        ("dx", wintypes.LONG),
        ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", ULONG_PTR),
    ]


class HARDWAREINPUT(ctypes.Structure):
    _fields_ = [
        ("uMsg", wintypes.DWORD),
        ("wParamL", wintypes.WORD),
        ("wParamH", wintypes.WORD),
    ]


class _INPUT_UNION(ctypes.Union):
    _fields_ = [("ki", KEYBDINPUT), ("mi", MOUSEINPUT), ("hi", HARDWAREINPUT)]


class INPUT(ctypes.Structure):
    _anonymous_ = ("u",)
    _fields_ = [("type", wintypes.DWORD), ("u", _INPUT_UNION)]


user32 = ctypes.WinDLL("user32", use_last_error=True)
user32.SendInput.argtypes = (wintypes.UINT, ctypes.POINTER(INPUT), ctypes.c_int)
user32.SendInput.restype = wintypes.UINT


def _send_inputs(inputs):
    arr = (INPUT * len(inputs))(*inputs)
    n = user32.SendInput(len(inputs), arr, ctypes.sizeof(INPUT))
    if n != len(inputs):
        raise ctypes.WinError(ctypes.get_last_error())


def _make_key_input(vk: int, key_up: bool, extended: bool = False) -> INPUT:
    flags = 0
    if key_up:
        flags |= KEYEVENTF_KEYUP
    if extended:
        flags |= KEYEVENTF_EXTENDEDKEY
    inp = INPUT()
    inp.type = INPUT_KEYBOARD
    inp.ki = KEYBDINPUT(wVk=vk, wScan=0, dwFlags=flags, time=0, dwExtraInfo=0)
    return inp


def _make_unicode_input(ch: str, key_up: bool) -> INPUT:
    flags = KEYEVENTF_UNICODE | (KEYEVENTF_KEYUP if key_up else 0)
    inp = INPUT()
    inp.type = INPUT_KEYBOARD
    inp.ki = KEYBDINPUT(wVk=0, wScan=ord(ch), dwFlags=flags, time=0, dwExtraInfo=0)
    return inp


# ---------------------------------------------------------------------------
# Key parsing
# ---------------------------------------------------------------------------

_MOD_VKS = {
    "ctrl": win32con.VK_CONTROL,
    "control": win32con.VK_CONTROL,
    "alt": win32con.VK_MENU,
    "shift": win32con.VK_SHIFT,
    "win": win32con.VK_LWIN,
    "meta": win32con.VK_LWIN,
}

# A handful of named keys; everything else falls back to single character.
_NAMED_VKS = {
    "escape": win32con.VK_ESCAPE,
    "esc": win32con.VK_ESCAPE,
    "enter": win32con.VK_RETURN,
    "return": win32con.VK_RETURN,
    "tab": win32con.VK_TAB,
    "space": win32con.VK_SPACE,
    "backspace": win32con.VK_BACK,
    "delete": win32con.VK_DELETE,
    "del": win32con.VK_DELETE,
    "insert": win32con.VK_INSERT,
    "home": win32con.VK_HOME,
    "end": win32con.VK_END,
    "pageup": win32con.VK_PRIOR,
    "pagedown": win32con.VK_NEXT,
    "left": win32con.VK_LEFT,
    "right": win32con.VK_RIGHT,
    "up": win32con.VK_UP,
    "down": win32con.VK_DOWN,
}
for _i in range(1, 25):
    _NAMED_VKS[f"f{_i}"] = win32con.VK_F1 + (_i - 1)

_EXTENDED = {
    win32con.VK_LEFT,
    win32con.VK_RIGHT,
    win32con.VK_UP,
    win32con.VK_DOWN,
    win32con.VK_HOME,
    win32con.VK_END,
    win32con.VK_PRIOR,
    win32con.VK_NEXT,
    win32con.VK_INSERT,
    win32con.VK_DELETE,
}


def parse_chord(chord: str):
    """Return (list_of_modifier_vks, main_vk, extended_flag)."""
    parts = [p.strip().lower() for p in chord.split("+") if p.strip()]
    if not parts:
        raise ValueError(f"Empty chord: {chord!r}")
    mods = []
    main = None
    for p in parts:
        if p in _MOD_VKS:
            mods.append(_MOD_VKS[p])
        else:
            if main is not None:
                raise ValueError(f"Chord has multiple non-modifier keys: {chord!r}")
            main = p
    if main is None:
        raise ValueError(f"Chord has no main key: {chord!r}")
    if main in _NAMED_VKS:
        vk = _NAMED_VKS[main]
    elif len(main) == 1:
        # Letters/digits — VkKeyScanW returns a short whose low byte is the VK.
        vk_scan = ctypes.windll.user32.VkKeyScanW(ord(main.upper()))
        if vk_scan == -1:
            raise ValueError(f"Unmappable key: {main!r}")
        vk = vk_scan & 0xFF
    else:
        raise ValueError(f"Unknown key name: {main!r}")
    return mods, vk, vk in _EXTENDED


# ---------------------------------------------------------------------------
# Window enumeration
# ---------------------------------------------------------------------------

GWL_STYLE = -16
GWL_EXSTYLE = -20
GW_OWNER = 4


def _get_window_pid(hwnd: int) -> int:
    try:
        _tid, pid = win32process.GetWindowThreadProcessId(hwnd)
        return pid
    except Exception:
        return 0


def enum_windows_for_pid(pid: int):
    """Return all top-level windows belonging to pid (visible or not)."""
    out = []

    def cb(hwnd, _):
        if _get_window_pid(hwnd) == pid:
            out.append(hwnd)
        return True

    win32gui.EnumWindows(cb, None)
    return out


def get_class(hwnd: int) -> str:
    try:
        return win32gui.GetClassName(hwnd)
    except Exception:
        return ""


def get_title(hwnd: int) -> str:
    try:
        return win32gui.GetWindowText(hwnd)
    except Exception:
        return ""


def describe_window(hwnd: int) -> dict:
    rect = (0, 0, 0, 0)
    try:
        rect = win32gui.GetWindowRect(hwnd)
    except Exception:
        pass
    try:
        visible = bool(win32gui.IsWindowVisible(hwnd))
    except Exception:
        visible = False
    try:
        minimized = bool(win32gui.IsIconic(hwnd))
    except Exception:
        minimized = False
    parent = 0
    try:
        parent = win32gui.GetParent(hwnd) or 0
    except Exception:
        pass
    owner = 0
    try:
        owner = win32gui.GetWindow(hwnd, GW_OWNER) or 0
    except Exception:
        pass
    style = 0
    exstyle = 0
    try:
        style = win32api.GetWindowLong(hwnd, GWL_STYLE)
        exstyle = win32api.GetWindowLong(hwnd, GWL_EXSTYLE)
    except Exception:
        pass
    return {
        "hwnd": int(hwnd),
        "class": get_class(hwnd),
        "title": get_title(hwnd),
        "rect": list(rect),
        "visible": visible,
        "minimized": minimized,
        "parent_hwnd": int(parent),
        "owner_hwnd": int(owner),
        "style": int(style) & 0xFFFFFFFF,
        "exstyle": int(exstyle) & 0xFFFFFFFF,
    }


def find_window_by_class(pid: int, class_name: str, title_substr: Optional[str] = None) -> Optional[int]:
    for hwnd in enum_windows_for_pid(pid):
        if get_class(hwnd) == class_name:
            if title_substr is None or title_substr.lower() in get_title(hwnd).lower():
                return hwnd
    return None


def wait_for_window(
    pid: int,
    class_name: str,
    title_substr: Optional[str] = None,
    timeout_s: float = 5.0,
    poll_ms: int = 75,
) -> Optional[int]:
    deadline = time.time() + timeout_s
    while time.time() < deadline:
        hwnd = find_window_by_class(pid, class_name, title_substr)
        if hwnd:
            return hwnd
        time.sleep(poll_ms / 1000.0)
    return None


# ---------------------------------------------------------------------------
# Process management
# ---------------------------------------------------------------------------


@dataclass
class LaunchedBrowser:
    pid: int
    main_hwnd: int
    binary: str
    # Captured streams. None if capture wasn't started.
    proc: Optional[subprocess.Popen] = None
    stdout_buf: Optional["StreamBuffer"] = None
    stderr_buf: Optional["StreamBuffer"] = None
    dbwin: Optional["DbWinReader"] = None


class StreamBuffer:
    """Thread-safe accumulator drained from a subprocess pipe."""

    def __init__(self, name: str, stream) -> None:
        self.name = name
        self._stream = stream
        self._lock = threading.Lock()
        self._chunks: list[bytes] = []
        self._closed = False
        self._thread = threading.Thread(target=self._run, name=f"drain-{name}", daemon=True)
        self._thread.start()

    def _run(self) -> None:
        try:
            while True:
                chunk = self._stream.read(4096)
                if not chunk:
                    break
                with self._lock:
                    self._chunks.append(chunk)
        except Exception:
            pass
        finally:
            self._closed = True

    def read_all(self) -> str:
        """Return everything accumulated since the last read_all() and clear."""
        with self._lock:
            data = b"".join(self._chunks)
            self._chunks.clear()
        try:
            return data.decode("utf-8", errors="replace")
        except Exception:
            return repr(data)


class DbWinReader:
    """Capture OutputDebugStringA/W output from the system, filtered by PID.

    Implements the DBWIN protocol used by Sysinternals DebugView:
      - file mapping `DBWIN_BUFFER` (4 KiB)
      - event       `DBWIN_BUFFER_READY`
      - event       `DBWIN_DATA_READY`

    Only one process at a time can own these objects. If DebugView (or another
    listener) is already attached we'll fail to create the events with
    ERROR_ALREADY_EXISTS — we just log it and stop. The MCP keeps working,
    `read_debug_log` simply returns nothing.
    """

    BUF_SIZE = 4096
    PAGE_READWRITE = 0x04
    FILE_MAP_READ = 0x0004
    EVENT_ALL_ACCESS = 0x1F0003
    SYNCHRONIZE = 0x00100000
    EVENT_MODIFY_STATE = 0x0002
    INVALID_HANDLE_VALUE = ctypes.c_void_p(-1).value
    INFINITE = 0xFFFFFFFF
    WAIT_OBJECT_0 = 0
    WAIT_TIMEOUT = 0x102
    ERROR_ALREADY_EXISTS = 183

    def __init__(self, target_pid: int) -> None:
        self.target_pid = target_pid
        self.entries: list[dict] = []
        self._lock = threading.Lock()
        self._stop = threading.Event()
        self._error: Optional[str] = None
        self._thread: Optional[threading.Thread] = None
        # Resolve win32 entry points
        self._k32 = ctypes.WinDLL("kernel32", use_last_error=True)

    def start(self) -> None:
        if self._thread is not None:
            return
        self._thread = threading.Thread(
            target=self._run, name="dbwin-reader", daemon=True
        )
        self._thread.start()

    def stop(self) -> None:
        self._stop.set()

    @property
    def error(self) -> Optional[str]:
        return self._error

    def drain(self) -> list[dict]:
        """Return accumulated entries since last drain and clear."""
        with self._lock:
            out = self.entries
            self.entries = []
        return out

    def _run(self) -> None:
        k32 = self._k32
        # Prototypes
        k32.CreateFileMappingW.restype = wintypes.HANDLE
        k32.CreateFileMappingW.argtypes = [
            wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD,
            wintypes.DWORD, wintypes.DWORD, wintypes.LPCWSTR,
        ]
        k32.MapViewOfFile.restype = ctypes.c_void_p
        k32.MapViewOfFile.argtypes = [
            wintypes.HANDLE, wintypes.DWORD, wintypes.DWORD,
            wintypes.DWORD, ctypes.c_size_t,
        ]
        k32.UnmapViewOfFile.restype = wintypes.BOOL
        k32.UnmapViewOfFile.argtypes = [ctypes.c_void_p]
        k32.CreateEventW.restype = wintypes.HANDLE
        k32.CreateEventW.argtypes = [
            ctypes.c_void_p, wintypes.BOOL, wintypes.BOOL, wintypes.LPCWSTR,
        ]
        k32.SetEvent.restype = wintypes.BOOL
        k32.SetEvent.argtypes = [wintypes.HANDLE]
        k32.WaitForSingleObject.restype = wintypes.DWORD
        k32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
        k32.CloseHandle.restype = wintypes.BOOL
        k32.CloseHandle.argtypes = [wintypes.HANDLE]

        h_map = h_ready = h_data = None
        addr = None
        try:
            # File mapping (system page file, RW, 4 KiB).
            h_map = k32.CreateFileMappingW(
                wintypes.HANDLE(self.INVALID_HANDLE_VALUE),
                None, self.PAGE_READWRITE, 0, self.BUF_SIZE, "DBWIN_BUFFER",
            )
            if not h_map:
                self._error = f"CreateFileMappingW failed (GetLastError={ctypes.get_last_error()})"
                return
            addr = k32.MapViewOfFile(h_map, self.FILE_MAP_READ, 0, 0, 0)
            if not addr:
                self._error = f"MapViewOfFile failed (GetLastError={ctypes.get_last_error()})"
                return

            # The two events. Manual reset for BUFFER_READY (initially signaled),
            # auto-reset for DATA_READY (initially non-signaled).
            h_ready = k32.CreateEventW(None, True, True, "DBWIN_BUFFER_READY")
            if not h_ready:
                self._error = f"CreateEventW(DBWIN_BUFFER_READY) failed (le={ctypes.get_last_error()})"
                return
            if ctypes.get_last_error() == self.ERROR_ALREADY_EXISTS:
                # Another DBWIN consumer is running. We could still race; bail.
                self._error = "DBWIN_BUFFER_READY already exists — another debugger is attached (DebugView/VS?)."
                return

            h_data = k32.CreateEventW(None, False, False, "DBWIN_DATA_READY")
            if not h_data:
                self._error = f"CreateEventW(DBWIN_DATA_READY) failed (le={ctypes.get_last_error()})"
                return

            while not self._stop.is_set():
                # Signal "buffer ready for next message".
                k32.SetEvent(h_ready)
                # Wait up to 250ms so we can poll _stop.
                rc = k32.WaitForSingleObject(h_data, 250)
                if rc == self.WAIT_TIMEOUT:
                    continue
                if rc != self.WAIT_OBJECT_0:
                    self._error = f"WaitForSingleObject returned 0x{rc:x}"
                    break
                # Layout: DWORD pid; CHAR data[BUF_SIZE - 4]
                pid = ctypes.cast(addr, ctypes.POINTER(wintypes.DWORD))[0]
                msg_addr = addr + ctypes.sizeof(wintypes.DWORD)
                raw = ctypes.string_at(msg_addr, self.BUF_SIZE - 4)
                # Null-terminated ANSI.
                nul = raw.find(b"\x00")
                if nul >= 0:
                    raw = raw[:nul]
                try:
                    text = raw.decode("utf-8", errors="replace")
                except Exception:
                    text = raw.decode("latin-1", errors="replace")
                if pid == self.target_pid:
                    with self._lock:
                        self.entries.append({
                            "timestamp": time.time(),
                            "pid": int(pid),
                            "message": text.rstrip("\r\n"),
                        })
        finally:
            try:
                if addr:
                    k32.UnmapViewOfFile(ctypes.c_void_p(addr))
            except Exception:
                pass
            for h in (h_map, h_ready, h_data):
                if h:
                    try:
                        k32.CloseHandle(h)
                    except Exception:
                        pass


def find_binary() -> str:
    for cand in DEFAULT_BINARY_CANDIDATES:
        if os.path.isfile(cand):
            return cand
    raise FileNotFoundError(
        "MonsterBrowser.exe not found. Tried: " + ", ".join(DEFAULT_BINARY_CANDIDATES)
    )


def launch_browser(url: Optional[str] = None, timeout_s: float = 10.0) -> LaunchedBrowser:
    binary = find_binary()
    args = [binary]
    if url:
        args.append(url)
    # CREATE_NO_WINDOW keeps the GUI exe consoleless; combined with redirected
    # stdout/stderr handles, Rust's `eprintln!`/`println!` will write into our
    # pipes (best effort — for a pure GUI subsystem exe with no AllocConsole
    # call, the runtime never opens stdout/stderr in the first place, so the
    # pipes typically stay empty. The DBWIN channel is the reliable path.).
    CREATE_NO_WINDOW = 0x08000000
    proc = subprocess.Popen(
        args,
        cwd=os.path.dirname(binary),
        creationflags=CREATE_NO_WINDOW,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        stdin=subprocess.DEVNULL,
        close_fds=True,
    )

    # Start DBWIN listener BEFORE the child emits anything important.
    dbwin = DbWinReader(target_pid=proc.pid)
    dbwin.start()

    stdout_buf = StreamBuffer("stdout", proc.stdout) if proc.stdout else None
    stderr_buf = StreamBuffer("stderr", proc.stderr) if proc.stderr else None

    main_hwnd = wait_for_window(proc.pid, MAIN_CLASS, timeout_s=timeout_s)
    if not main_hwnd:
        # Couldn't find the window — kill the process and report.
        try:
            dbwin.stop()
        except Exception:
            pass
        try:
            proc.terminate()
        except Exception:
            pass
        raise RuntimeError(
            f"MonsterBrowser launched (pid={proc.pid}) but no '{MAIN_CLASS}' "
            f"window appeared within {timeout_s}s."
        )
    return LaunchedBrowser(
        pid=proc.pid,
        main_hwnd=int(main_hwnd),
        binary=binary,
        proc=proc,
        stdout_buf=stdout_buf,
        stderr_buf=stderr_buf,
        dbwin=dbwin,
    )


def close_browser(pid: int, main_hwnd: int, grace_s: float = 3.0, dbwin: Optional["DbWinReader"] = None) -> dict:
    if dbwin is not None:
        try:
            dbwin.stop()
        except Exception:
            pass
    closed_via = None
    if main_hwnd and win32gui.IsWindow(main_hwnd):
        try:
            win32gui.PostMessage(main_hwnd, win32con.WM_CLOSE, 0, 0)
            closed_via = "WM_CLOSE"
        except Exception:
            pass
    deadline = time.time() + grace_s
    PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
    STILL_ACTIVE = 259
    handle = None
    try:
        handle = win32api.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    except Exception:
        return {"closed": True, "via": closed_via or "no-process"}
    try:
        while time.time() < deadline:
            code = win32process.GetExitCodeProcess(handle)
            if code != STILL_ACTIVE:
                return {"closed": True, "via": closed_via or "exited"}
            time.sleep(0.1)
    finally:
        try:
            win32api.CloseHandle(handle)
        except Exception:
            pass
    # Force kill
    try:
        khandle = win32api.OpenProcess(win32con.PROCESS_TERMINATE, False, pid)
        win32api.TerminateProcess(khandle, 1)
        win32api.CloseHandle(khandle)
        return {"closed": True, "via": "TerminateProcess"}
    except Exception as e:
        return {"closed": False, "error": str(e)}


# ---------------------------------------------------------------------------
# Input
# ---------------------------------------------------------------------------


def focus_window(hwnd: int) -> None:
    try:
        if win32gui.IsIconic(hwnd):
            win32gui.ShowWindow(hwnd, win32con.SW_RESTORE)
    except Exception:
        pass
    try:
        win32gui.SetForegroundWindow(hwnd)
    except Exception:
        # SetForegroundWindow can fail silently if focus stealing prevention
        # is on. Try BringWindowToTop as a softer alternative.
        try:
            win32gui.BringWindowToTop(hwnd)
        except Exception:
            pass
    time.sleep(0.05)


def send_chord(chord: str, hwnd: Optional[int] = None) -> None:
    mods, vk, extended = parse_chord(chord)
    if hwnd:
        focus_window(hwnd)
    inputs = []
    for m in mods:
        inputs.append(_make_key_input(m, key_up=False))
    inputs.append(_make_key_input(vk, key_up=False, extended=extended))
    inputs.append(_make_key_input(vk, key_up=True, extended=extended))
    for m in reversed(mods):
        inputs.append(_make_key_input(m, key_up=True))
    _send_inputs(inputs)
    # Tiny delay so subsequent calls don't trample the message pump.
    time.sleep(0.05)


def send_keys(text: str, hwnd: Optional[int] = None) -> None:
    if hwnd:
        focus_window(hwnd)
    inputs = []
    for ch in text:
        if ch == "\n":
            inputs.append(_make_key_input(win32con.VK_RETURN, False))
            inputs.append(_make_key_input(win32con.VK_RETURN, True))
        else:
            inputs.append(_make_unicode_input(ch, False))
            inputs.append(_make_unicode_input(ch, True))
    if inputs:
        _send_inputs(inputs)


def click(hwnd: int, x: int, y: int) -> None:
    """Synthetic left-click in window-relative coordinates."""
    lparam = (y << 16) | (x & 0xFFFF)
    win32api.SendMessage(hwnd, win32con.WM_MOUSEMOVE, 0, lparam)
    win32api.SendMessage(hwnd, win32con.WM_LBUTTONDOWN, win32con.MK_LBUTTON, lparam)
    time.sleep(0.02)
    win32api.SendMessage(hwnd, win32con.WM_LBUTTONUP, 0, lparam)


# ---------------------------------------------------------------------------
# Screenshot
# ---------------------------------------------------------------------------


def screenshot_window(hwnd: int, max_width: int = 1600) -> dict:
    import win32ui

    if not win32gui.IsWindow(hwnd):
        raise ValueError(f"Not a window: hwnd={hwnd}")

    left, top, right, bottom = win32gui.GetWindowRect(hwnd)
    w, h = max(1, right - left), max(1, bottom - top)

    hwnd_dc = win32gui.GetWindowDC(hwnd)
    src_dc = win32ui.CreateDCFromHandle(hwnd_dc)
    mem_dc = src_dc.CreateCompatibleDC()
    bmp = win32ui.CreateBitmap()
    bmp.CreateCompatibleBitmap(src_dc, w, h)
    mem_dc.SelectObject(bmp)

    # PrintWindow first; fall back to BitBlt.
    user32_local = ctypes.windll.user32
    result = user32_local.PrintWindow(hwnd, mem_dc.GetSafeHdc(), PW_RENDERFULLCONTENT)
    if not result:
        mem_dc.BitBlt((0, 0), (w, h), src_dc, (0, 0), win32con.SRCCOPY)

    bmpinfo = bmp.GetInfo()
    bmpstr = bmp.GetBitmapBits(True)
    img = Image.frombuffer(
        "RGB",
        (bmpinfo["bmWidth"], bmpinfo["bmHeight"]),
        bmpstr,
        "raw",
        "BGRX",
        0,
        1,
    )

    # Cleanup
    try:
        win32gui.DeleteObject(bmp.GetHandle())
    except Exception:
        pass
    try:
        mem_dc.DeleteDC()
        src_dc.DeleteDC()
        win32gui.ReleaseDC(hwnd, hwnd_dc)
    except Exception:
        pass

    if img.width > max_width:
        new_h = int(img.height * (max_width / img.width))
        img = img.resize((max_width, new_h), Image.LANCZOS)

    buf = io.BytesIO()
    img.save(buf, format="PNG", optimize=True)
    png_bytes = buf.getvalue()
    return {
        "png_base64": base64.b64encode(png_bytes).decode("ascii"),
        "rect": [left, top, right, bottom],
        "width": img.width,
        "height": img.height,
        "bytes": len(png_bytes),
    }
