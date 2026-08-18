use windows::{
    core::Result,
    Win32::{
        Foundation::{HWND, WPARAM, LPARAM},
        System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED},
        UI::{
            Input::KeyboardAndMouse::GetKeyState,
            WindowsAndMessaging::{
                DispatchMessageW, GA_ROOT, GetAncestor, GetClassNameW,
                GetMessageW, PostMessageW, TranslateMessage, MSG,
            },
        },
    },
};

use crate::policies::PolicySet;
use crate::window::BrowserWindow;

const WM_KEYDOWN: u32 = 0x0100;
const WM_SYSKEYDOWN: u32 = 0x0104;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12; // Alt

fn is_browser_hotkey(vk: u32) -> bool {
    let ctrl = unsafe { (GetKeyState(VK_CONTROL) & -0x8000i16) != 0 };
    let alt  = unsafe { (GetKeyState(VK_MENU)    & -0x8000i16) != 0 };
    match vk {
        0x74 | 0x7B | 0x1B => true,  // F5, F12, Esc — always intercept
        0x54 | 0x57 | 0x52 | 0x4E | 0x4C | 0x44 | 0x42 | 0x4F | 0x09 | 0x30 | 0x46 if ctrl => true,
        // Ctrl+T,W,R,N,L,D,B,O,Tab,0,F
        0x4A | 0x50 if ctrl => true, // Ctrl+J, Ctrl+P
        0xBB | 0xBD if ctrl => true, // Ctrl+=, Ctrl+-
        0x31..=0x39 if ctrl => true, // Ctrl+1-9
        0x25 | 0x27 if alt => true,  // Alt+Left, Alt+Right
        _ => false,
    }
}

pub fn run() -> Result<()> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };

    let policies = PolicySet::load();

    // If a URL was passed on the command line (e.g. when the OS opens a link),
    // use it as the initial page; otherwise fall back to the policy default or Google.
    let cli_url: Option<String> = std::env::args().nth(1).filter(|s| {
        let s = s.trim();
        s.starts_with("http://") || s.starts_with("https://") || s.starts_with("file://")
    });

    let initial_url = cli_url
        .or_else(|| policies.new_tab_page.clone())
        .unwrap_or_else(|| "https://www.google.com".to_string());

    let _win = BrowserWindow::create_with_policies("MonsterBrowser", &initial_url, policies)?;

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            // Forward browser hotkeys that WebView2 would otherwise swallow.
            // WebView2's internal windows use class names starting with "Chrome_".
            if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
                let root = GetAncestor(msg.hwnd, GA_ROOT);
                if !root.is_invalid() && root.0 != msg.hwnd.0 {
                    // Forward browser hotkeys from ANY child window to root,
                    // as long as root is our browser window. This covers:
                    //   - Chrome_ internal WebView2 windows (previously handled)
                    //   - Our toolbar EDIT control (address bar)
                    //   - Custom-drawn child panels (tab bar overlay, etc.)
                    if is_browser_hotkey(msg.wParam.0 as u32) {
                        let mut root_class = [0u16; 64];
                        let root_len = GetClassNameW(root, &mut root_class) as usize;
                        if root_len > 0 {
                            let root_name = String::from_utf16_lossy(&root_class[..root_len]);
                            if root_name == "MonsterBrowserWnd" {
                                let _ = PostMessageW(
                                    Some(root),
                                    WM_KEYDOWN,
                                    msg.wParam,
                                    msg.lParam,
                                );
                                continue; // Don't dispatch to child — root handles it
                            }
                        }
                    }
                }
            }

            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}
