//! Lightweight diagnostic logging for MonsterBrowser.
//!
//! `dbg_log` emits a line via `OutputDebugStringW`, which any attached
//! debugger or DBWIN listener (Sysinternals DebugView, our test MCP's
//! `read_debug_log` tool) can capture. As a Windows GUI-subsystem exe
//! we have no console to print to; this is the reliable channel.
//!
//! Cost is roughly a kernel call per line when no listener is attached,
//! so use it for diagnostic breadcrumbs — not high-frequency spam.

use windows::core::PCWSTR;
use windows::Win32::System::Diagnostics::Debug::OutputDebugStringW;

/// Emit a debug log line visible to OutputDebugString listeners.
pub fn dbg_log(msg: &str) {
    let line = format!("[MB] {}\0", msg);
    let wide: Vec<u16> = line.encode_utf16().collect();
    unsafe {
        OutputDebugStringW(PCWSTR::from_raw(wide.as_ptr()));
    }
}
