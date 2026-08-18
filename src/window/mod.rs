use std::sync::{OnceLock, atomic::{AtomicI32, Ordering}};
use std::time::{Duration, Instant};

static WINDOW_COUNT: AtomicI32 = AtomicI32::new(0);
static WINDOW_GDIPLUS_TOKEN: OnceLock<usize> = OnceLock::new();

use windows::core::Interface;
use windows::{
    core::{w, Result, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::{
            Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE},
            GdiPlus::{
                GdipBitmapLockBits, GdipBitmapUnlockBits,
                GdipCreateBitmapFromFile, GdipCreateHBITMAPFromBitmap, GdipDisposeImage,
                GdipGetImageWidth, GdipGetImageHeight,
                GdiplusStartup, GdiplusStartupInput, GdiplusStartupOutput,
                BitmapData, GpBitmap, GpImage, ImageLockModeRead,
                Ok as GdipOk, Rect as GpRect,
            },
            Gdi::{
                AlphaBlend, BLENDFUNCTION, AC_SRC_OVER, AC_SRC_ALPHA,
                BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateDIBSection,
                CreateEllipticRgn, CreateFontW, CreateSolidBrush,
                DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint, FillRect, GdiFlush, GetDC, GetObjectW,
                GetStockObject, GetTextExtentPoint32W, HDC, InvalidateRect, ReleaseDC,
                RoundRect, SelectClipRgn, SelectObject, UpdateWindow,
                SetBkColor, SetBkMode, SetBrushOrgEx, SetStretchBltMode, SetTextColor, StretchBlt, TextOutW,
                BITMAP, BITMAPINFO, BITMAPINFOHEADER, RGBQUAD, DIB_USAGE,
                FONT_CHARSET, STRETCH_BLT_MODE,
                FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION, FONT_QUALITY, HBITMAP, HBRUSH, HFONT,
                NULL_BRUSH, NULL_PEN, PAINTSTRUCT, SRCCOPY, TRANSPARENT, WHITE_BRUSH, DT_CENTER,
                DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER,
            },
        },
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW},
        UI::{
            Controls::{
                InitCommonControlsEx, INITCOMMONCONTROLSEX, ICC_LISTVIEW_CLASSES,
                WC_LISTVIEWW,
                LVCOLUMNW, LVCF_TEXT, LVCF_WIDTH, LVCF_FMT,
                LVCFMT_LEFT,
                LVITEMW,
                LVIF_TEXT,
                LVS_REPORT, LVS_SINGLESEL, LVS_SHOWSELALWAYS,
                LVS_EX_FULLROWSELECT, LVS_EX_DOUBLEBUFFER,
                LVM_INSERTCOLUMN, LVM_INSERTITEM, LVM_DELETEALLITEMS, LVM_SETITEM,
                LVM_SETBKCOLOR, LVM_SETTEXTCOLOR, LVM_SETTEXTBKCOLOR,
                LVM_SETEXTENDEDLISTVIEWSTYLE, LVM_GETNEXTITEM,
                LVNI_SELECTED,
            },
            Input::KeyboardAndMouse::{GetFocus, GetKeyState, ReleaseCapture, SetCapture, SetFocus},
            WindowsAndMessaging::{
                AppendMenuW, BM_GETCHECK, BM_SETCHECK, CreatePopupMenu,
                CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, GetAncestor,
                GetClassNameW, GetClientRect, GetCursorPos, GetDlgItem, GetWindowLongPtrW,
                HMENU, IsWindow, KillTimer, LoadCursorW, LoadIconW, PostMessageW, PostQuitMessage, RegisterClassExW,
                SendMessageW, SetForegroundWindow, SetLayeredWindowAttributes, SetMenuItemInfoW, SetTimer, SetWindowLongPtrW,
                SetWindowPos, SetWindowTextW, ShowWindow, TrackPopupMenu, CREATESTRUCTW,
                CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GA_ROOT, GWLP_USERDATA,
                HWND_NOTOPMOST, HWND_TOPMOST,
                IDC_ARROW, LAYERED_WINDOW_ATTRIBUTES_FLAGS, MENUINFO, MF_CHECKED, MF_GRAYED, MF_POPUP,
                MF_SEPARATOR, MF_STRING, MENUITEMINFOW, MIIM_BITMAP, MIM_APPLYTOSUBMENUS, MIM_BACKGROUND, SetMenuInfo,
                SW_HIDE, SW_SHOW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
                SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN, WM_ACTIVATE,
                WM_COMMAND, WM_CREATE,
                WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_PAINT, WM_SIZE, WM_TIMER,
                WNDCLASSEXW, WS_BORDER, WS_CHILD, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE,
                WINDOW_STYLE, WindowFromPoint, GetWindowTextLengthW, GetWindowTextW,
            },
        },
    },
};

use uuid::Uuid;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Environment, ICoreWebView2EnvironmentOptions, ICoreWebView2Profile7,
    ICoreWebView2AcceleratorKeyPressedEventArgs,
    ICoreWebView2ContextMenuRequestedEventArgs,
    ICoreWebView2NavigationCompletedEventArgs,
    ICoreWebView2PermissionRequestedEventArgs,
    ICoreWebView2_4, ICoreWebView2_11, ICoreWebView2_13,
    ICoreWebView2DownloadOperation,
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
    COREWEBVIEW2_PERMISSION_KIND,
    COREWEBVIEW2_WEB_ERROR_STATUS,
    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler,
    AddScriptToExecuteOnDocumentCreatedCompletedHandler,
    CallDevToolsProtocolMethodCompletedHandler,
    ContextMenuRequestedEventHandler,
    CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler,
    BytesReceivedChangedEventHandler,
    DownloadStartingEventHandler,
    NavigationCompletedEventHandler,
    StateChangedEventHandler,
    NavigationStartingEventHandler,
    NewWindowRequestedEventHandler,
    PermissionRequestedEventHandler,
    ProfileAddBrowserExtensionCompletedHandler,
    WebMessageReceivedEventHandler,
};
use windows::Win32::UI::Shell::{
    SHBrowseForFolderW, SHGetPathFromIDListW, ShellExecuteW,
    BROWSEINFOW, BIF_RETURNONLYFSDIRS, BIF_NEWDIALOGSTYLE,
};
use windows::Win32::Graphics::Gdi::ClientToScreen;

use crate::bookmarks::BookmarkStore;
use crate::extensions as ext;
use crate::policies::PolicySet;
use crate::profiles::{self, Profile};
use crate::settings::{self, TabPosition};
use crate::tabs::TabBar;
use crate::toolbar::{self, Toolbar, WM_NAVIGATE};

const CLASS_NAME: PCWSTR = w!("MonsterBrowserWnd");
const GHOST_CLASS_NAME: PCWSTR = w!("MonsterGhostWnd");
const SETTINGS_CLASS_NAME: PCWSTR = w!("MonsterSettingsWnd");
const PROFILES_CLASS_NAME: PCWSTR = w!("MonsterProfilesWnd");
const BOOKMARK_DLG_CLASS: PCWSTR = w!("MonsterBookmarkDlg");

pub const TOOLBAR_HEIGHT: i32 = 44;
pub const TAB_BAR_HEIGHT: i32 = 36;
const CONTENT_TOP: i32 = TOOLBAR_HEIGHT + TAB_BAR_HEIGHT;
const BOOKMARK_BAR_HEIGHT: i32 = 28;
const FIND_BAR_H: i32 = 36;
const ID_FIND_EDIT: i32 = 5001;
const TAB_WIDTH: i32 = 160;
const TAB_CLOSE_W: i32 = 20;
const NEW_TAB_BTN_W: i32 = 32;
/// Side-tab-bar width — runtime-mutable so the user can drag to resize.
/// Persisted to `settings.side_tab_w` so it survives restarts. Read via
/// `side_tab_w()`; written via `set_side_tab_w()` from the resize drag.
static SIDE_TAB_W_PX: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(180);
const SIDE_TAB_W_MIN: i32 = 120;
const SIDE_TAB_W_MAX: i32 = 360;
const SIDE_TAB_RESIZE_GUTTER: i32 = 4; // hit area on right edge for the drag handle
fn side_tab_w() -> i32 { SIDE_TAB_W_PX.load(std::sync::atomic::Ordering::Relaxed) }
fn set_side_tab_w(v: i32) {
    let v = v.clamp(SIDE_TAB_W_MIN, SIDE_TAB_W_MAX);
    SIDE_TAB_W_PX.store(v, std::sync::atomic::Ordering::Relaxed);
}
const SIDE_TAB_H: i32 = 36;
const POLL_MS: u32 = 300;
const ID_PROFILE_BASE: usize = 2000;
const ID_NEW_PROFILE: usize = 2100;
const ID_SETTINGS: usize = 2200;
const ID_IMPORT_CHROME: usize = 2300;
const ID_MANAGE_PROFILES: usize = 2400;

// Settings window control IDs
const ID_RADIO_TOP: i32 = 3001;
const ID_RADIO_SIDE: i32 = 3002;
const ID_BTN_SAVE: i32 = 3003;
const ID_CHK_BOOKMARK_BAR: i32 = 3004;

// Profiles window control IDs
const ID_PROFILES_LIST: i32 = 4001;
const ID_PROFILES_NAME_EDIT: i32 = 4002;
const ID_PROFILES_BTN_SAVE: i32 = 4003;
const ID_PROFILES_BTN_DELETE: i32 = 4004;
const ID_PROFILES_BTN_ADD: i32 = 4005;

// Message constants not re-exported by name
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_DRAWITEM: u32 = 0x002B;

#[repr(C)]
struct DrawItemStruct {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_action: u32,
    item_state: u32,
    hwnd_item: usize,  // HWND — pointer-sized
    hDC: usize,        // HDC — pointer-sized
    rcItem: RECT,
    item_data: usize,
}
const WM_CLOSE: u32 = 0x0010;
const WM_CTLCOLOREDIT: u32 = 0x0133;

// Custom WM_APP messages for WebView2 cross-thread posting (WM_APP = 0x8000)
const WM_NEW_TAB_URL: u32 = 0x8000 + 2;      // wparam = Box<String> ptr (new tab URL)
const WM_SETTINGS_ACTION: u32 = 0x8000 + 3;  // wparam = Box<String> ptr (settings action)
const WM_INSTALL_EXT: u32 = 0x8000 + 4;      // wparam = Box<String> ptr (extension folder path)
const WM_BOOKMARK_SAVED: u32 = 0x8000 + 5;   // bookmark saved, refresh bar
const WM_ADDR_CHANGED: u32 = 0x8000 + 10;    // address bar text changed (EN_CHANGE)
const WM_AC_SELECT: u32 = 0x8000 + 11;       // autocomplete item selected; wparam = Box<String> url
const WM_SHOW_CONTEXT_MENU: u32 = 0x8000 + 12; // show browser context menu at cursor
const WM_DOWNLOAD_NOTIFY: u32 = 0x8000 + 13; // new download started; wparam = Box<String> filename
const WM_AVATAR_READY: u32 = 0x8000 + 14;   // avatar downloaded; wparam = Box<(Uuid, String)>
const WM_NAV_STARTED: u32 = 0x8000 + 15;    // tab nav started; wparam = tab_idx
const WM_NAV_DONE: u32 = 0x8000 + 17;       // tab nav done; wparam = tab_idx, lparam = success(1)/fail(0)
const WM_FAVICON_READY: u32 = 0x8000 + 18; // favicon downloaded; wparam = Box<(String, String)> (domain, path)
const WM_SUGGEST_READY: u32 = 0x8000 + 19; // search suggestions ready; wparam = Box<Vec<String>> ptr
const WM_EXT_LOADED: u32 = 0x8000 + 20;    // extension registered; wparam = Box<LoadedExtension>
const WM_DOWNLOAD_PROGRESS: u32 = 0x8000 + 21; // progress update; wparam = Box<(usize, u64, u64)> (id, bytes, total)
const WM_DOWNLOAD_COMPLETE: u32 = 0x8000 + 22; // download done; wparam = Box<usize>
const WM_DOWNLOAD_FAILED: u32 = 0x8000 + 23;   // download failed; wparam = Box<usize>
const WM_DL_CANCEL: u32 = 0x8000 + 24;         // cancel request from panel; wparam = dl_id
const WM_DL_PAUSE_REQ: u32 = 0x8000 + 25;      // user-initiated pause request; wparam = dl_id
const WM_DL_RESUME_REQ: u32 = 0x8000 + 26;     // user-initiated resume request; wparam = dl_id
const WM_DL_PAUSED: u32 = 0x8000 + 27;         // StateChanged → UserPaused; wparam = Box<usize>
const WM_DL_RESUMED: u32 = 0x8000 + 28;        // StateChanged → InProgress (was paused); wparam = Box<usize>
const WM_PERMISSION_REQUEST: u32 = 0x8000 + 29; // PermissionRequested deferred; wparam = Box<PendingPermission>
const WM_SHOW_PERM_MENU: u32 = 0x8000 + 30;     // auto-popup the permission menu when queue is non-empty

// ListBox messages
const LB_ADDSTRING: u32 = 0x0180;
const LB_SETCURSEL: u32 = 0x0186;
const LB_GETCURSEL: u32 = 0x0188;
const LBN_SELCHANGE: u32 = 1;
const LBS_NOTIFY: u32 = 0x0001;

// Virtual-key constants
const VK_CONTROL: i32 = 0x11;
const VK_SHIFT: i32 = 0x10;
const VK_T: u32 = 0x54;
const VK_W: u32 = 0x57;
const VK_D: u32 = 0x44;
const VK_B: u32 = 0x42;
const VK_O: u32 = 0x4F;
const VK_P: u32 = 0x50;
const VK_R: u32 = 0x52;
const VK_N: u32 = 0x4E;
const VK_F: u32         = 0x46;
const VK_F5: u32        = 0x74;
const VK_F12: u32       = 0x7B;
const VK_ESC: u32       = 0x1B;
const VK_L: u32         = 0x4C;
const VK_TAB: u32       = 0x09;
const VK_1: u32         = 0x31;
const VK_9: u32         = 0x39;
const VK_0: u32         = 0x30;
const VK_OEM_PLUS: u32  = 0xBB;
const VK_OEM_MINUS: u32 = 0xBD;
const VK_LEFT: u32      = 0x25;
const VK_RIGHT: u32     = 0x27;

// Drag detection threshold (pixels)
const DRAG_THRESHOLD: i32 = 20;

// Ghost window size
const GHOST_W: i32 = 160;
const GHOST_H: i32 = 28;

// Layered window alpha flag
const LWA_ALPHA: LAYERED_WINDOW_ATTRIBUTES_FLAGS = LAYERED_WINDOW_ATTRIBUTES_FLAGS(2);

// BM_GETCHECK return value for checked state
const BST_CHECKED: LRESULT = LRESULT(1);

// ---------------------------------------------------------------------------
// Dark theme palette (0xRRGGBB; use hex_rgb() to convert to COLORREF)
// ---------------------------------------------------------------------------
const C_BG: u32           = 0x1F1F1F; // toolbar + tab bar background
const C_TAB_ACTIVE: u32   = 0x383838; // active tab card — clearly elevated
const C_TAB_INACTIVE: u32 = 0x212121; // inactive tab — barely above strip
const C_TAB_HOVER: u32    = 0x2A2A2A; // hovered inactive tab
const C_SURFACE: u32      = 0x2C2C2C; // panel surfaces
const C_STRIP: u32        = 0x181818; // tab strip + bookmark bar background
const C_CTRL: u32         = 0x282828; // address bar bg
const C_ADDR_FOCUS: u32   = 0x333333; // address bar focused bg
const C_TEXT: u32         = 0xEEEEEE; // primary text
const C_TEXT_DIM: u32     = 0x909090; // dimmed / inactive text
const C_TEXT_INACTIVE: u32 = 0xB0B0B0; // inactive tab title
const C_HOVER: u32        = 0x363636; // nav button hover
const C_SEPARATOR: u32    = 0x2B2B2B; // separator lines
const C_BKMK_ITEM: u32    = 0x2C2C2C; // bookmark item pill bg

// Tab corner radius for rounded top-tab cards
const TAB_RADIUS: i32 = 8;

// Swatch colors for profile management
const SWATCH_COLORS: [u32; 6] = [0x0078D4, 0xE74C3C, 0x2ECC71, 0xF39C12, 0x9B59B6, 0x1ABC9C];

/// Convert R,G,B components to Win32 COLORREF (0x00BBGGRR).
#[inline]
fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

/// Convert 0xRRGGBB to Win32 COLORREF.
#[inline]
fn hex_rgb(v: u32) -> COLORREF {
    let r = ((v >> 16) & 0xFF) as u8;
    let g = ((v >> 8)  & 0xFF) as u8;
    let b = (v         & 0xFF) as u8;
    rgb(r, g, b)
}

/// Blend `tint` (0xRRGGBB) into `base` (0xRRGGBB) at given alpha (0-255).
#[inline]
fn blend_color(base: u32, tint: u32, alpha: u8) -> u32 {
    let a = alpha as u32;
    let ch = |b: u32, t: u32| -> u32 { (b * (255 - a) + t * a) / 255 };
    let br = (base >> 16) & 0xFF; let bg = (base >> 8) & 0xFF; let bb = base & 0xFF;
    let tr = (tint >> 16) & 0xFF; let tg = (tint >> 8) & 0xFF; let tb = tint & 0xFF;
    (ch(br, tr) << 16) | (ch(bg, tg) << 8) | ch(bb, tb)
}

/// Single source of truth for the subtle profile-color tint applied across all
/// chrome surfaces (tab strip, toolbar, bookmark bar, popup menus). Same blend
/// ratio everywhere keeps these surfaces visually unified.
#[inline]
pub(crate) fn chrome_tint_color(profile_color: u32) -> u32 {
    blend_color(C_STRIP, profile_color, 16)
}

/// Set a tinted background brush on a popup menu so its chrome matches the
/// rest of the toolbar/bookmark/tab strip surfaces. Returns the brush so the
/// caller can DeleteObject it after TrackPopupMenu/DestroyMenu — the brush
/// must outlive the menu.
unsafe fn apply_menu_tint(menu: HMENU, state: &WindowState) -> HBRUSH {
    let accent = state.profiles.iter()
        .find(|p| p.id == state.active_profile_id)
        .map(|p| p.color)
        .unwrap_or(0x0078D4);
    let brush = CreateSolidBrush(hex_rgb(chrome_tint_color(accent)));
    let mi = MENUINFO {
        cbSize: std::mem::size_of::<MENUINFO>() as u32,
        fMask: MIM_BACKGROUND | MIM_APPLYTOSUBMENUS,
        hbrBack: brush,
        ..Default::default()
    };
    let _ = SetMenuInfo(menu, &mi);
    brush
}

// OnceLock guards to ensure window classes are registered exactly once
static GHOST_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();
static SETTINGS_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();
static PROFILES_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();
static BOOKMARK_DLG_REGISTERED: OnceLock<bool> = OnceLock::new();
static AUTOCOMPLETE_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();

const AUTOCOMPLETE_CLASS: PCWSTR = w!("MonsterAutoComp");
const ID_AC_LIST: i32 = 7001;

// Context menu command IDs
const ID_CM_BACK: usize = 6001;
const ID_CM_FORWARD: usize = 6002;
const ID_CM_RELOAD: usize = 6003;
const ID_CM_NEW_TAB: usize = 6004;
const ID_CM_VIEW_SOURCE: usize = 6005;
const ID_CM_INSPECT: usize = 6006;
const ID_CM_COPY_LINK_URL: usize = 6007;

// Timer IDs
const TIMER_POLL: usize = 1;
const TIMER_DOWNLOAD_CLEAR: usize = 2;
const TIMER_SPINNER: usize = 3;
const TIMER_PERM_DEBOUNCE: usize = 4;

// Tab right-click menu command IDs
const ID_TAB_CLOSE: usize = 9001;
const ID_TAB_CLOSE_OTHERS: usize = 9002;
const ID_TAB_DUPLICATE: usize = 9003;
const ID_TAB_COPY_URL: usize = 9004;

// Downloads panel control IDs
const ID_DL_LIST: i32 = 8001;
const ID_DL_OPEN_FOLDER: i32 = 8002;
const ID_DL_REFRESH: i32 = 8003;
const ID_DL_CANCEL: i32 = 8004;
const TIMER_DL_REFRESH: usize = 10;

// Bookmark dialog control IDs
const ID_BM_TITLE: i32 = 5001;
const ID_BM_FOLDER: i32 = 5002;
const ID_BM_SAVE: i32 = 5003;
const ID_BM_CANCEL: i32 = 5004;
const ID_BM_NEW_FOLDER: i32 = 5005;

// CB_ADDSTRING, CB_GETCURSEL for Combobox
const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_SETCURSEL: u32 = 0x014E;

// Site Permissions dialog
const PERMISSIONS_CLASS_NAME: PCWSTR = w!("MonsterPermsDlg");
static PERMISSIONS_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();
const ID_PERMS_LIST: i32 = 10001;
const ID_PERMS_REVOKE: i32 = 10002;
const ID_PERMS_CLOSE: i32 = 10003;


// Cached brush for WM_CTLCOLOREDIT — created once, never freed (valid for process lifetime)
static EDIT_BG_BRUSH: OnceLock<isize> = OnceLock::new();
// Extension IDs currently being downloaded+installed. Prevents double-install
// when both the JS intercept and the NavigationStarting CRX-URL intercept fire
// for the same click (they both race to the same download endpoint).
static INSTALLING_EXTS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::OnceLock::new();

// Download IDs are pre-assigned in the DownloadStarting handler so progress events can reference them.
static DL_NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
// IDs whose cancel is pending — checked in BytesReceivedChanged to call op.Cancel().
// Active DownloadOperation handles, keyed by our dl_id. Used so WM_DL_PAUSE /
// WM_DL_RESUME handlers can call op.Pause() / op.Resume() directly. Lives on
// the UI thread (thread_local) — ICoreWebView2DownloadOperation is not Send.
thread_local! {
    static DOWNLOAD_OPS: std::cell::RefCell<
        std::collections::HashMap<usize, ICoreWebView2DownloadOperation>
    > = std::cell::RefCell::new(std::collections::HashMap::new());

    // PermissionRequested deferrals waiting for Allow/Deny from the inline
    // indicator. Args + deferral are STA-affine COM pointers — thread_local
    // is required.
    static PERM_DEFERRALS: std::cell::RefCell<
        std::collections::HashMap<usize, (
            ICoreWebView2PermissionRequestedEventArgs,
            webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral,
        )>
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

static PERM_NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

#[derive(Debug, Clone)]
struct PendingPermission {
    id: usize,
    origin: String,
    kind_name: &'static str,
}

static CANCEL_PENDING: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<usize>>> =
    std::sync::OnceLock::new();

// GDI+ token — initialized once per process
static GDIPLUS_TOKEN: OnceLock<usize> = OnceLock::new();

/// State for an in-progress tab drag.
struct DragState {
    tab_idx: usize,
    start_x: i32,
    start_y: i32,
    tearing: bool,
    dragging: bool,
    ghost_hwnd: HWND,
    reordering: bool, // true once an in-strip swap has happened
}

struct AutoCompleteState {
    parent_hwnd: HWND,
    hwnd_list: HWND,
    items: Vec<String>,
}

struct WindowState {
    toolbar: Toolbar,
    tabs: TabBar,
    tab_position: TabPosition,
    environment: Option<ICoreWebView2Environment>,
    initial_url: String,
    profiles: Vec<Profile>,
    active_profile_id: Uuid,
    drag: Option<DragState>,
    recently_closed: Vec<String>,
    bookmarks: Option<BookmarkStore>,
    history: Option<crate::history::HistoryStore>,
    show_bookmark_bar: bool,
    is_incognito: bool,
    incognito_data_dir: Option<std::path::PathBuf>,
    policies: PolicySet,
    pending_session: Option<(Vec<String>, usize)>,
    downloads: crate::downloads::DownloadManager,
    autocomplete_hwnd: HWND,
    download_notice: Option<String>,
    downloads_panel_hwnd: HWND,
    spinner_frame: u8,
    favicon_cache: std::collections::HashMap<String, isize>,
    /// Domains we've already kicked a favicon fetch for; avoids spawning a
    /// fetch thread on every poll tick.
    favicon_fetch_requested: std::collections::HashSet<String>,
    /// True while the user is dragging the right edge of the side tab bar.
    /// Set on WM_LBUTTONDOWN in the resize gutter, cleared on WM_LBUTTONUP.
    side_resize_dragging: bool,
    /// Queue of PermissionRequested events that have been deferred. The
    /// toolbar indicator stays lit while this is non-empty; COM args +
    /// deferrals live in PERM_DEFERRALS keyed by id. Same-origin entries
    /// are batched into a single popup menu.
    pending_permissions: std::collections::VecDeque<PendingPermission>,
    /// True while a permission popup menu is currently being tracked.
    /// Prevents WM_SHOW_PERM_MENU from re-entering TrackPopupMenu.
    permission_menu_open: bool,
    hover_tab: Option<usize>,
    find_bar_visible: bool,
    find_bar_edit: HWND,
    find_query: String,
    zoom_memory: std::collections::HashMap<String, f64>,
    permissions: Option<crate::permissions::PermissionStore>,
    loaded_extensions: Vec<LoadedExtension>,
    /// Set when navigate_active_tab_to_downloads renders the page; cleared
    /// when any other navigation happens. Used by WM_DOWNLOAD_PROGRESS to
    /// know whether to re-render with current progress.
    downloads_page_tab: Option<usize>,
}

struct LoadedExtension {
    id: String,
    name: String,
    popup_path: Option<String>, // relative path inside extension folder, e.g. "popup.html"
}

pub struct BrowserWindow {
    pub hwnd: HWND,
}

impl BrowserWindow {
    pub fn create_with_policies(title: &str, initial_url: &str, policies: PolicySet) -> Result<Self> {
        force_dark_menus();
        unsafe {
            // Initialize ListView (and other common controls).
            let icc = INITCOMMONCONTROLSEX {
                dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_LISTVIEW_CLASSES,
            };
            let _ = InitCommonControlsEx(&icc);

            let hinstance = GetModuleHandleW(None)?;

            // Load the app icon from embedded resources (winres assigns resource ID 1).
            let hicon = LoadIconW(
                Some(hinstance.into()),
                windows::core::PCWSTR(1usize as *const u16),
            ).unwrap_or_default();

            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wndproc),
                hInstance: hinstance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH(GetStockObject(NULL_BRUSH).0),
                lpszClassName: CLASS_NAME,
                hIcon: hicon,
                hIconSm: hicon,
                ..Default::default()
            };
            RegisterClassExW(&wc);

            let (loaded_profiles, active_id) = profiles::load();
            let app_settings = settings::load();
            // Restore the user's last side-tab width — clamped at apply time.
            set_side_tab_w(app_settings.side_tab_w);

            let profile_dir = profiles::data_dir(&active_id)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| profiles::data_dir(&active_id));
            let bookmark_store = BookmarkStore::open(&profile_dir).ok();
            let history_store = crate::history::HistoryStore::open(&profile_dir).ok();

            // Policy overrides settings
            let show_bookmark_bar = policies.bookmark_bar_enabled
                .unwrap_or(app_settings.show_bookmark_bar);

            // Restore previous session if available
            let restore_urls = crate::session::load(active_id);

            let state = Box::new(WindowState {
                toolbar: Toolbar::empty(),
                tabs: TabBar::new(),
                tab_position: app_settings.tab_position,
                environment: None,
                initial_url: initial_url.to_string(),
                profiles: loaded_profiles,
                active_profile_id: active_id,
                drag: None,
                recently_closed: Vec::new(),
                bookmarks: bookmark_store,
                history: history_store,
                show_bookmark_bar,
                is_incognito: false,
                incognito_data_dir: None,
                policies,
                pending_session: restore_urls,
                downloads: crate::downloads::DownloadManager::new(),
                autocomplete_hwnd: HWND::default(),
                downloads_panel_hwnd: HWND::default(),
                download_notice: None,
                spinner_frame: 0,
                favicon_cache: std::collections::HashMap::new(),
            favicon_fetch_requested: std::collections::HashSet::new(),
            side_resize_dragging: false,
            pending_permissions: std::collections::VecDeque::new(),
            permission_menu_open: false,
                hover_tab: None,
                find_bar_visible: false,
                find_bar_edit: HWND::default(),
                find_query: String::new(),
                zoom_memory: std::collections::HashMap::new(),
                permissions: None,
                loaded_extensions: Vec::new(),
            downloads_page_tab: None,
            });
            let state_ptr = Box::into_raw(state);

            let title_wide: Vec<u16> =
                title.encode_utf16().chain(std::iter::once(0)).collect();

            let hwnd = CreateWindowExW(
                Default::default(),
                CLASS_NAME,
                PCWSTR::from_raw(title_wide.as_ptr()),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1280,
                800,
                None,
                None,
                Some(hinstance.into()),
                Some(state_ptr as *const _),
            )?;

            apply_mica(hwnd);
            ShowWindow(hwnd, SW_SHOW);

            Ok(BrowserWindow { hwnd })
        }
    }
}

fn apply_mica(hwnd: HWND) {
    unsafe {
        let backdrop: i32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(38),
            &backdrop as *const _ as *const _,
            4,
        );
    }
}

/// Force Win11 system menus into dark mode via uxtheme undocumented ordinals.
fn force_dark_menus() {
    unsafe {
        let Ok(lib) = LoadLibraryW(windows::core::w!("uxtheme.dll")) else { return };
        // Ordinal 135 = SetPreferredAppMode(i32) — 2 = ForceDark
        if let Some(f) = GetProcAddress(lib, windows::core::PCSTR(135usize as *const u8)) {
            let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            set_mode(2);
        }
        // Ordinal 136 = FlushMenuThemes()
        if let Some(f) = GetProcAddress(lib, windows::core::PCSTR(136usize as *const u8)) {
            let flush: unsafe extern "system" fn() = std::mem::transmute(f);
            flush();
        }
    }
}

unsafe extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            WINDOW_COUNT.fetch_add(1, Ordering::Relaxed);
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let state_ptr = cs.lpCreateParams as *mut WindowState;
            let s = &mut *state_ptr;
            s.toolbar = Toolbar::create(hwnd, 1280);
            s.find_bar_edit = create_find_edit(hwnd);
            if let Some(p) = s.profiles.iter().find(|p| p.id == s.active_profile_id) {
                s.toolbar.set_profile_name(&p.name.clone());
                s.toolbar.set_profile_color(p.color);
                let av = p.avatar_path.as_deref()
                    .map(|ap| ap.to_string())
                    .unwrap_or_else(|| avatar_path_for_profile(p.id)
                        .to_string_lossy().into_owned());
                if std::path::Path::new(&av).exists() {
                    s.toolbar.set_avatar(Some(&av));
                }
            }
            // Load permissions store for this profile
            if !s.is_incognito {
                let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
                s.permissions = Some(crate::permissions::PermissionStore::open(&profile_dir));

                // Pre-load favicons for all bookmarked domains into favicon_cache.
                // fetch_favicons_for_import short-circuits for files already on disk,
                // so this is fast on subsequent launches.
                if let Some(ref store) = s.bookmarks {
                    let all_urls = store.list_all_urls();
                    let domains: Vec<String> = {
                        let mut seen = std::collections::HashSet::new();
                        all_urls.iter()
                            .filter_map(|b| b.url.as_deref().and_then(url_domain))
                            .filter(|d| seen.insert(d.clone()))
                            .collect()
                    };
                    if !domains.is_empty() {
                        let favicons_dir = profile_dir.join("favicons");
                        fetch_favicons_for_import(domains, favicons_dir, hwnd.0 as isize);
                    }
                }
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

            // Scan the extensions directory so previously installed extensions
            // appear in the toolbar without needing to reinstall them.
            if !s.is_incognito {
                let ext_base = crate::profiles::data_dir(&s.active_profile_id)
                    .parent()
                    .map(|p| p.join("extensions"))
                    .unwrap_or_else(|| std::path::PathBuf::from("extensions"));
                if let Ok(rd) = std::fs::read_dir(&ext_base) {
                    for entry in rd.flatten() {
                        let path = entry.path();
                        if path.is_dir() && path.join("manifest.json").exists() {
                            let ext_info = read_extension_manifest(&path.to_string_lossy());
                            let b: Box<LoadedExtension> = Box::new(ext_info);
                            let _ = PostMessageW(Some(hwnd), WM_EXT_LOADED, WPARAM(Box::into_raw(b) as usize), LPARAM(0));
                        }
                    }
                }
            }

            // Restore session or open single tab
            if let Some((urls, active_idx)) = s.pending_session.take() {
                for url in urls {
                    start_new_tab(hwnd, state_ptr, Some(url));
                }
                // Switch to the previously active tab
                let s2 = &*state_ptr;
                if active_idx < s2.tabs.tabs.len() {
                    select_tab(hwnd, state_ptr, active_idx);
                }
            } else {
                start_new_tab(hwnd, state_ptr, None);
            }
            LRESULT(0)
        }

        WM_ERASEBKGND => LRESULT(1),

        WM_PAINT => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                draw_tab_bar(hwnd, &*sp);
            } else {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
                let _ = hdc;
            }
            LRESULT(0)
        }

        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(C_TEXT));
            SetBkColor(hdc, hex_rgb(C_CTRL));
            let brush_raw = EDIT_BG_BRUSH.get_or_init(|| {
                unsafe { CreateSolidBrush(hex_rgb(C_CTRL)).0 as isize }
            });
            LRESULT(*brush_raw as _)
        }
        // Note: WM_CTLCOLOREDIT for the address bar edit (child of toolbar) is handled
        // by the toolbar's own wndproc and does NOT bubble up here.

        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                handle_tab_click(hwnd, sp, x, y);
            }
            LRESULT(0)
        }

        WM_MBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                handle_middle_click(hwnd, sp, x, y);
            }
            LRESULT(0)
        }

        WM_RBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                handle_tab_rclick(hwnd, sp, x, y);
            }
            LRESULT(0)
        }

        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                // EW resize cursor when hovering the side-tab drag gutter or
                // already dragging it. Use IDC_SIZEWE — system-managed handle.
                let s = &*sp;
                let in_gutter = matches!(s.tab_position, TabPosition::Side)
                    && y >= TOOLBAR_HEIGHT
                    && (x - side_tab_w()).abs() <= SIDE_TAB_RESIZE_GUTTER;
                if s.side_resize_dragging || in_gutter {
                    let cursor = windows::Win32::UI::WindowsAndMessaging::LoadCursorW(
                        None, windows::Win32::UI::WindowsAndMessaging::IDC_SIZEWE);
                    if let Ok(c) = cursor {
                        windows::Win32::UI::WindowsAndMessaging::SetCursor(Some(c));
                    }
                }
                update_tab_hover(hwnd, &mut *sp, x, y);
                handle_mouse_move(hwnd, sp, x, y);
            }
            LRESULT(0)
        }

        WM_LBUTTONUP => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let has_drag = !(*sp).drag.is_none();
                let resizing = (*sp).side_resize_dragging;
                if has_drag || resizing {
                    handle_lbuttonup(hwnd, sp);
                } else {
                    let s = &*sp;
                    let bar_y = match s.tab_position {
                        crate::settings::TabPosition::Top => TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
                        crate::settings::TabPosition::Side => TOOLBAR_HEIGHT,
                    };
                    let bm_bar_y = bar_y;
                    let find_bar_y = bm_bar_y + if s.show_bookmark_bar { BOOKMARK_BAR_HEIGHT } else { 0 };
                    if s.show_bookmark_bar && y >= bm_bar_y && y < bm_bar_y + BOOKMARK_BAR_HEIGHT {
                        handle_bookmark_bar_click(hwnd, sp, x);
                    } else if s.find_bar_visible && y >= find_bar_y && y < find_bar_y + FIND_BAR_H {
                        handle_find_bar_click(hwnd, sp, x, y, find_bar_y);
                    } else {
                        handle_lbuttonup(hwnd, sp);
                    }
                }
            }
            LRESULT(0)
        }

        WM_CAPTURECHANGED => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                if let Some(d) = &s.drag {
                    if !d.ghost_hwnd.is_invalid() {
                        let _ = DestroyWindow(d.ghost_hwnd);
                    }
                }
                s.drag = None;
            }
            LRESULT(0)
        }

        WM_KEYDOWN => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let ctrl_held  = (GetKeyState(VK_CONTROL) & 0x8000u16 as i16) != 0;
                let shift_held = (GetKeyState(VK_SHIFT)   & 0x8000u16 as i16) != 0;
                let alt_held   = (GetKeyState(0x12i32)    & 0x8000u16 as i16) != 0;
                let vk = wparam.0 as u32;

                // Alt+Left / Alt+Right — back / forward
                if alt_held && !ctrl_held {
                    let s = &mut *sp;
                    match vk {
                        VK_LEFT => {
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = &tab.webview { let _ = wv.GoBack(); }
                            }
                        }
                        VK_RIGHT => {
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = &tab.webview { let _ = wv.GoForward(); }
                            }
                        }
                        _ => {}
                    }
                }

                if ctrl_held {
                    match vk {
                        VK_T if shift_held => {
                            let s = &mut *sp;
                            if let Some(url) = s.recently_closed.pop() {
                                start_new_tab(hwnd, sp, Some(url));
                            }
                        }
                        VK_T => {
                            start_new_tab(hwnd, sp, None);
                        }
                        VK_W => {
                            let s = &mut *sp;
                            let active = s.tabs.active;
                            close_tab_at(hwnd, sp, active);
                        }
                        VK_D => {
                            bookmark_current_page(hwnd, sp);
                        }
                        VK_B if shift_held => {
                            toggle_bookmark_bar(hwnd, sp);
                        }
                        VK_O if shift_held => {
                            // Ctrl+Shift+O: open bookmark manager in current tab
                            let s = &mut *sp;
                            // smoke: case "bookmark-manager-on-ctrl-shift-o" asserts on this line.
                            crate::log::dbg_log("bookmark_mgr: opening in active tab");
                            let html = s.bookmarks.as_mut()
                                .map(|st| bookmark_mgr_html(st, "bookmark_bar", "Bookmarks", ""))
                                .unwrap_or_default();
                            if !html.is_empty() {
                                if let Some(tab) = s.tabs.active_tab() {
                                    if let Some(wv) = tab.webview.clone() {
                                        let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                                        unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                                    }
                                }
                            }
                        }
                        VK_R if shift_held => {
                            // Ctrl+Shift+R: hard refresh
                            let s = &mut *sp;
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = &tab.webview {
                                    let url = tab.url.clone();
                                    if !url.is_empty() && url != "about:blank" {
                                        navigate_webview(wv, &url);
                                    } else {
                                        let _ = wv.Reload();
                                    }
                                }
                            }
                        }
                        VK_R => {
                            // Ctrl+R — refresh
                            let s = &mut *sp;
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = &tab.webview { let _ = wv.Reload(); }
                            }
                        }
                        VK_N if shift_held => {
                            // Ctrl+Shift+N: open incognito window
                            open_incognito_window(sp);
                        }
                        VK_N => {
                            // Ctrl+N: new window same profile
                            let s = &*sp;
                            let profiles = s.profiles.clone();
                            let active_id = s.active_profile_id;
                            let initial_url = s.initial_url.clone();
                            let policies = s.policies.clone();
                            open_profile_window(active_id, profiles, initial_url, policies);
                        }
                        VK_L => {
                            // Focus address bar, select all text
                            let s = &*sp;
                            // smoke: case "address-bar-navigate" uses this to confirm Ctrl+L reached the wndproc.
                            crate::log::dbg_log("ctrl_l: focusing address bar");
                            let _ = SetFocus(Some(s.toolbar.hwnd_address));
                            let _ = SendMessageW(s.toolbar.hwnd_address, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1isize)));
                        }
                        VK_TAB if shift_held => {
                            // Ctrl+Shift+Tab: previous tab
                            let s = &*sp;
                            let new = if s.tabs.active == 0 {
                                s.tabs.tabs.len().saturating_sub(1)
                            } else {
                                s.tabs.active - 1
                            };
                            select_tab(hwnd, sp, new);
                        }
                        VK_TAB => {
                            // Ctrl+Tab: next tab
                            let s = &*sp;
                            let new = if s.tabs.tabs.is_empty() { 0 }
                                      else { (s.tabs.active + 1) % s.tabs.tabs.len() };
                            select_tab(hwnd, sp, new);
                        }
                        VK_1..=VK_9 => {
                            // Ctrl+1..9 — switch to tab N (0-indexed)
                            let idx = (vk - VK_1) as usize;
                            let s = &*sp;
                            if idx < s.tabs.tabs.len() {
                                select_tab(hwnd, sp, idx);
                            }
                        }
                        VK_OEM_PLUS => {
                            // Ctrl+= zoom in
                            let s = &*sp;
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(ctrl) = &tab.controller {
                                    let mut z = 1.0f64;
                                    let _ = ctrl.ZoomFactor(&mut z);
                                    let new_z = (z + 0.1).min(5.0);
                                    let _ = ctrl.SetZoomFactor(new_z);
                                    // smoke: case "zoom-in-out-reset" asserts on this line.
                                    crate::log::dbg_log(&format!("zoom: dir=in factor={:.2}", new_z));
                                    let url = tab.url.clone();
                                    if url.starts_with("http") {
                                        if let Some(domain) = url_domain(&url) {
                                            let s2 = &mut *sp;
                                            s2.zoom_memory.insert(domain, new_z);
                                        }
                                    }
                                }
                            }
                        }
                        VK_OEM_MINUS => {
                            // Ctrl+- zoom out
                            let s = &*sp;
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(ctrl) = &tab.controller {
                                    let mut z = 1.0f64;
                                    let _ = ctrl.ZoomFactor(&mut z);
                                    let new_z = (z - 0.1).max(0.25);
                                    let _ = ctrl.SetZoomFactor(new_z);
                                    // smoke: case "zoom-in-out-reset" asserts on this line.
                                    crate::log::dbg_log(&format!("zoom: dir=out factor={:.2}", new_z));
                                    let url = tab.url.clone();
                                    if url.starts_with("http") {
                                        if let Some(domain) = url_domain(&url) {
                                            let s2 = &mut *sp;
                                            s2.zoom_memory.insert(domain, new_z);
                                        }
                                    }
                                }
                            }
                        }
                        VK_0 => {
                            // Ctrl+0 reset zoom
                            let s = &*sp;
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(ctrl) = &tab.controller {
                                    let _ = ctrl.SetZoomFactor(1.0);
                                    // smoke: case "zoom-in-out-reset" asserts on this line.
                                    crate::log::dbg_log("zoom: dir=reset factor=1.00");
                                    let url = tab.url.clone();
                                    if url.starts_with("http") {
                                        if let Some(domain) = url_domain(&url) {
                                            let s2 = &mut *sp;
                                            s2.zoom_memory.insert(domain, 1.0);
                                        }
                                    }
                                }
                            }
                        }
                        0x4A => {
                            // Ctrl+J — render the Downloads page in the active tab.
                            // (Was a separate Win32 popup; that approach kept tripping
                            // over DefWindowProcW returning 0 for WM_NCCREATE on this
                            // class and DWM never compositing the resulting window.
                            // In-tab matches Settings/Profiles/Permissions/Bookmarks.)
                            let s = &mut *sp;
                            crate::log::dbg_log("Ctrl+J pressed");
                            navigate_active_tab_to_downloads(s);
                        }
                        VK_P if shift_held => {
                            // Ctrl+Shift+P — open Site Permissions in settings
                            let s = &mut *sp;
                            let html = permissions_page_html(s.permissions.as_ref());
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = &tab.webview {
                                    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                                    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                                }
                            }
                        }
                        VK_P => {
                            // Ctrl+P — print current page via window.print()
                            let s = &*sp;
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = &tab.webview {
                                    let js_wide: Vec<u16> = "window.print()".encode_utf16().chain(std::iter::once(0)).collect();
                                    unsafe { let _ = wv.ExecuteScript(windows::core::PCWSTR::from_raw(js_wide.as_ptr()), None); }
                                }
                            }
                        }
                        VK_F => {
                            // Ctrl+F — open / focus find bar
                            toggle_find_bar(hwnd, sp, true);
                        }
                        _ => {}
                    }
                }

                // Raw keys (no modifier required)
                match vk {
                    VK_F5 => {
                        let s = &*sp;
                        if let Some(tab) = s.tabs.active_tab() {
                            if let Some(wv) = &tab.webview { let _ = wv.Reload(); }
                        }
                    }
                    VK_F12 => {
                        let s = &*sp;
                        // smoke: case "devtools-on-f12" asserts on this line.
                        crate::log::dbg_log("f12_devtools: open");
                        if let Some(tab) = s.tabs.active_tab() {
                            if let Some(wv) = &tab.webview { let _ = wv.OpenDevToolsWindow(); }
                        }
                    }
                    VK_ESC => {
                        let s = &*sp;
                        if s.find_bar_visible {
                            close_find_bar(hwnd, sp);
                        } else if let Some(tab) = s.tabs.active_tab() {
                            if let Some(wv) = &tab.webview { let _ = wv.Stop(); }
                        }
                    }
                    _ => {}
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        WM_SIZE => {
            let w = (lparam.0 & 0xFFFF) as i32;
            let h = ((lparam.0 >> 16) & 0xFFFF) as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                s.toolbar.resize(w);
                position_find_edit(s, w);
                resize_active_webview_dims(s, w, h);
            }
            LRESULT(0)
        }

        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as usize;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                match id {
                    toolbar::ID_BTN_BACK => {
                        if let Some(tab) = s.tabs.active_tab() {
                            if let Some(wv) = &tab.webview { let _ = wv.GoBack(); }
                        }
                    }
                    toolbar::ID_BTN_FORWARD => {
                        if let Some(tab) = s.tabs.active_tab() {
                            if let Some(wv) = &tab.webview { let _ = wv.GoForward(); }
                        }
                    }
                    toolbar::ID_BTN_REFRESH => {
                        if let Some(tab) = s.tabs.active_tab() {
                            if let Some(wv) = &tab.webview { let _ = wv.Reload(); }
                        }
                    }
                    toolbar::ID_BTN_PROFILE => {
                        show_profile_menu(hwnd, sp);
                    }
                    toolbar::ID_BTN_EXTENSIONS => {
                        show_extensions_menu(hwnd, sp);
                    }
                    toolbar::ID_BTN_DOWNLOADS => {
                        // Toolbar download icon clicked → open the in-tab Downloads page.
                        let s = &mut *sp;
                        navigate_active_tab_to_downloads(s);
                    }
                    toolbar::ID_BTN_PERMISSION => {
                        show_permission_menu(hwnd, sp);
                    }
                    x if x == ID_FIND_EDIT as usize => {
                        let notify = (wparam.0 >> 16) as u16;
                        if notify == 0x0300 /* EN_CHANGE */ {
                            execute_find(hwnd, sp, false);
                        }
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }

        WM_NAVIGATE => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let raw_url = (*sp).toolbar.get_address();
                let raw_trimmed = raw_url.trim().to_string();
                hide_autocomplete(&mut *sp);
                if raw_trimmed.starts_with("monsterbrowser://") {
                    let action = raw_trimmed.trim_start_matches("monsterbrowser://").to_string();
                    if !action.is_empty() && action != "settings" {
                        handle_settings_action(hwnd, sp, &action);
                    } else {
                        navigate_from_address_bar(&mut *sp);
                    }
                } else if !raw_trimmed.is_empty()
                    && !raw_trimmed.starts_with("http")
                    && !raw_trimmed.starts_with("file://")
                    && !looks_like_url(&raw_trimmed)
                    && !raw_trimmed.contains(' ')
                {
                    // Keyword query: check history for best match before falling back to search
                    let best = (*sp).history.as_ref()
                        .and_then(|h| h.search(&raw_trimmed).into_iter().next());
                    if let Some(url) = best {
                        (*sp).toolbar.set_address(&url);
                        if let Some(tab) = (*sp).tabs.active_tab_mut() { tab.url = url.clone(); }
                        if let Some(tab) = (*sp).tabs.active_tab() {
                            if let Some(wv) = tab.webview.clone() { navigate_webview(&wv, &url); }
                        }
                    } else {
                        navigate_from_address_bar(&mut *sp);
                    }
                } else {
                    navigate_from_address_bar(&mut *sp);
                }
            }
            LRESULT(0)
        }

        WM_TIMER => {
            if wparam.0 == TIMER_POLL {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    poll_webview_state(hwnd, &mut *sp);
                }
            } else if wparam.0 == TIMER_SPINNER {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.spinner_frame = s.spinner_frame.wrapping_add(1);
                    let now = Instant::now();
                    for (i, t) in s.tabs.tabs.iter_mut().enumerate() {
                        if t.is_loading && t.load_progress < 0.85 {
                            t.load_progress += (0.85 - t.load_progress) * 0.08;
                            if (s.spinner_frame % 8) == 0 {
                                crate::log::dbg_log(&format!(
                                    "tab {} progress {:.2}", i, t.load_progress
                                ));
                            }
                        }
                        if let Some(deadline) = t.load_progress_clear_at {
                            if now >= deadline {
                                t.load_progress = 0.0;
                                t.load_progress_clear_at = None;
                            }
                        }
                    }
                    let any_active = s.tabs.tabs.iter().any(|t|
                        t.is_loading || t.load_progress > 0.0 || t.load_progress_clear_at.is_some()
                    );
                    if !any_active {
                        KillTimer(Some(hwnd), TIMER_SPINNER);
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            } else if wparam.0 == TIMER_DOWNLOAD_CLEAR {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.download_notice = None;
                    // Don't prune the list — the in-tab Downloads page needs
                    // completed entries to stay visible. The 50-item cap in
                    // DownloadManager::add_with_id handles memory bounds.
                    let active = s.downloads.active().len() as u32;
                    s.toolbar.set_download_count(active);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    if active == 0 { KillTimer(Some(hwnd), TIMER_DOWNLOAD_CLEAR); }
                }
            } else if wparam.0 == TIMER_PERM_DEBOUNCE {
                let _ = KillTimer(Some(hwnd), TIMER_PERM_DEBOUNCE);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    if !s.permission_menu_open && !s.pending_permissions.is_empty() {
                        let _ = PostMessageW(Some(hwnd), WM_SHOW_PERM_MENU, WPARAM(0), LPARAM(0));
                    }
                }
            }
            LRESULT(0)
        }

        x if x == WM_NEW_TAB_URL => {
            let url_ptr = wparam.0 as *mut String;
            if !url_ptr.is_null() {
                let url = *Box::from_raw(url_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    open_tab_background(hwnd, sp, url);
                }
            }
            LRESULT(0)
        }

        x if x == WM_SETTINGS_ACTION => {
            let action_ptr = wparam.0 as *mut String;
            if !action_ptr.is_null() {
                let action = *Box::from_raw(action_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    handle_settings_action(hwnd, sp, &action);
                }
            }
            LRESULT(0)
        }

        x if x == WM_INSTALL_EXT => {
            let path_ptr = wparam.0 as *mut String;
            if !path_ptr.is_null() {
                let folder = *Box::from_raw(path_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    install_extension_from_path(hwnd, sp, &folder);
                }
            }
            LRESULT(0)
        }

        x if x == WM_EXT_LOADED => {
            let ext_ptr = wparam.0 as *mut LoadedExtension;
            if !ext_ptr.is_null() {
                let ext = *Box::from_raw(ext_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    // Avoid duplicates (re-installs)
                    s.loaded_extensions.retain(|e| e.id != ext.id);
                    s.loaded_extensions.push(ext);
                    let count = s.loaded_extensions.len() as u32;
                    s.toolbar.set_extensions_count(count);
                }
            }
            LRESULT(0)
        }

        x if x == WM_BOOKMARK_SAVED => {
            unsafe { InvalidateRect(Some(hwnd), None, false); }
            LRESULT(0)
        }

        x if x == WM_ADDR_CHANGED => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                handle_addr_changed(hwnd, sp);
            }
            LRESULT(0)
        }

        x if x == WM_AC_SELECT => {
            let url_ptr = wparam.0 as *mut String;
            if !url_ptr.is_null() {
                let url = *Box::from_raw(url_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    // Hide autocomplete, set address bar, navigate
                    hide_autocomplete(s);
                    s.toolbar.set_address(&url);
                    if let Some(tab) = s.tabs.active_tab_mut() { tab.url = url.clone(); }
                    if let Some(tab) = s.tabs.active_tab() {
                        if let Some(wv) = &tab.webview.clone() { navigate_webview(wv, &url); }
                    }
                }
            }
            LRESULT(0)
        }

        x if x == WM_SHOW_CONTEXT_MENU => {
            let link_uri_ptr = wparam.0 as *mut Option<String>;
            let link_uri = unsafe {
                if !link_uri_ptr.is_null() { *Box::from_raw(link_uri_ptr) } else { None }
            };
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                show_browser_context_menu(hwnd, sp, link_uri);
            }
            LRESULT(0)
        }

        x if x == WM_DOWNLOAD_NOTIFY => {
            let pair_ptr = wparam.0 as *mut (usize, String, String);
            if !pair_ptr.is_null() {
                let (dl_id, fname, url) = *Box::from_raw(pair_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.download_notice = Some(fname.clone());
                    s.downloads.add_with_id(dl_id, &url, &fname, "");
                    crate::log::dbg_log(&format!("download added id={} fname={}", dl_id, fname));
                    let active = s.downloads.active().len() as u32;
                    s.toolbar.set_download_count(active);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    SetTimer(Some(hwnd), TIMER_DOWNLOAD_CLEAR, 8000, None);
                    refresh_downloads_page_if_active(s);
                }
            }
            LRESULT(0)
        }

        x if x == WM_DOWNLOAD_PROGRESS => {
            let prog_ptr = wparam.0 as *mut (usize, u64, u64);
            if !prog_ptr.is_null() {
                let (dl_id, bytes, total) = *Box::from_raw(prog_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.downloads.update_progress(dl_id, bytes, total);
                    let active = s.downloads.active().len() as u32;
                    s.toolbar.set_download_count(active);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    refresh_downloads_page_if_active(s);
                }
            }
            LRESULT(0)
        }

        x if x == WM_DOWNLOAD_COMPLETE => {
            let id_ptr = wparam.0 as *mut usize;
            if !id_ptr.is_null() {
                let dl_id = *Box::from_raw(id_ptr);
                DOWNLOAD_OPS.with(|m| { m.borrow_mut().remove(&dl_id); });
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.downloads.complete(dl_id);
                    let active = s.downloads.active().len() as u32;
                    s.toolbar.set_download_count(active);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    refresh_downloads_page_if_active(s);
                }
            }
            LRESULT(0)
        }

        x if x == WM_DOWNLOAD_FAILED => {
            let id_ptr = wparam.0 as *mut usize;
            if !id_ptr.is_null() {
                let dl_id = *Box::from_raw(id_ptr);
                DOWNLOAD_OPS.with(|m| { m.borrow_mut().remove(&dl_id); });
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.downloads.fail(dl_id);
                    let active = s.downloads.active().len() as u32;
                    s.toolbar.set_download_count(active);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    refresh_downloads_page_if_active(s);
                }
            }
            LRESULT(0)
        }

        x if x == WM_DL_CANCEL => {
            let dl_id = wparam.0;
            // If paused, BytesReceivedChanged isn't firing — call Cancel directly.
            DOWNLOAD_OPS.with(|m| {
                if let Some(op) = m.borrow().get(&dl_id) {
                    unsafe { let _ = op.Cancel(); }
                }
            });
            DOWNLOAD_OPS.with(|m| { m.borrow_mut().remove(&dl_id); });
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                CANCEL_PENDING.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
                    .lock().ok().map(|mut g| g.insert(dl_id));
                s.downloads.cancel(dl_id);
                let active = s.downloads.active().len() as u32;
                s.toolbar.set_download_count(active);
                if !s.downloads_panel_hwnd.is_invalid() && IsWindow(Some(s.downloads_panel_hwnd)).as_bool() {
                    let _ = PostMessageW(Some(s.downloads_panel_hwnd), WM_COMMAND, WPARAM(ID_DL_REFRESH as usize), LPARAM(0));
                }
            }
            LRESULT(0)
        }

        x if x == WM_DL_PAUSE_REQ => {
            let dl_id = wparam.0;
            DOWNLOAD_OPS.with(|m| {
                if let Some(op) = m.borrow().get(&dl_id) {
                    unsafe { let _ = op.Pause(); }
                }
            });
            LRESULT(0)
        }

        x if x == WM_DL_RESUME_REQ => {
            let dl_id = wparam.0;
            DOWNLOAD_OPS.with(|m| {
                if let Some(op) = m.borrow().get(&dl_id) {
                    unsafe { let _ = op.Resume(); }
                }
            });
            LRESULT(0)
        }

        x if x == WM_DL_PAUSED => {
            let id_ptr = wparam.0 as *mut usize;
            if !id_ptr.is_null() {
                let dl_id = *Box::from_raw(id_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.downloads.pause(dl_id);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    refresh_downloads_page_if_active(s);
                }
            }
            LRESULT(0)
        }

        x if x == WM_PERMISSION_REQUEST => {
            let p_ptr = wparam.0 as *mut PendingPermission;
            if !p_ptr.is_null() {
                let pending = *Box::from_raw(p_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.pending_permissions.push_back(pending);
                    let depth = s.pending_permissions.len();
                    s.toolbar.set_permission_pending(true);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    if !s.permission_menu_open {
                        // Debounce: WV2 fires PermissionRequested per-kind
                        // with a small gap. A combined getUserMedia(
                        // {video,audio}) call lands as two events ~30ms
                        // apart. SetTimer (one-shot, 100ms) lets the
                        // second event coalesce into the same batch
                        // before the menu opens. The timer always
                        // re-arms — that just resets the debounce.
                        crate::log::dbg_log(&format!("permission: enqueued depth={} debounce", depth));
                        SetTimer(Some(hwnd), TIMER_PERM_DEBOUNCE, 100, None);
                    } else {
                        crate::log::dbg_log(&format!("permission: enqueued depth={} menu-open", depth));
                    }
                }
            }
            LRESULT(0)
        }

        x if x == WM_SHOW_PERM_MENU => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                if !s.permission_menu_open && !s.pending_permissions.is_empty() {
                    show_permission_menu(hwnd, sp);
                }
            }
            LRESULT(0)
        }

        x if x == WM_DL_RESUMED => {
            let id_ptr = wparam.0 as *mut usize;
            if !id_ptr.is_null() {
                let dl_id = *Box::from_raw(id_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    s.downloads.resume(dl_id);
                    s.toolbar.set_download_progress(aggregate_dl_progress(&s.downloads));
                    refresh_downloads_page_if_active(s);
                }
            }
            LRESULT(0)
        }

        x if x == WM_AVATAR_READY => {
            let payload_ptr = wparam.0 as *mut (uuid::Uuid, String);
            if !payload_ptr.is_null() {
                let (profile_id, path) = *Box::from_raw(payload_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    // Persist avatar_path in the profile record
                    if let Some(p) = s.profiles.iter_mut().find(|p| p.id == profile_id) {
                        p.avatar_path = Some(path.clone());
                    }
                    crate::profiles::save(&s.profiles, s.active_profile_id);
                    // Update toolbar if it's the active profile
                    if profile_id == s.active_profile_id {
                        s.toolbar.set_avatar(Some(&path));
                    }
                    InvalidateRect(Some(hwnd), None, false);
                }
            }
            LRESULT(0)
        }

        x if x == WM_FAVICON_READY => {
            let payload_ptr = wparam.0 as *mut (String, String);
            if !payload_ptr.is_null() {
                let (domain, path) = *Box::from_raw(payload_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    if let Some(hbm) = favicon_file_to_hbitmap(&path) {
                        s.favicon_cache.insert(domain, hbm);
                        InvalidateRect(Some(hwnd), None, false);
                    }
                }
            }
            LRESULT(0)
        }

        x if x == WM_SUGGEST_READY => {
            let suggestions_ptr = wparam.0 as *mut Vec<String>;
            if !suggestions_ptr.is_null() {
                let suggestions = *Box::from_raw(suggestions_ptr);
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
                if !sp.is_null() {
                    let s = &mut *sp;
                    // Only append if address bar still has non-URL search text
                    let current = s.toolbar.get_address();
                    let trimmed = current.trim().to_string();
                    if !trimmed.is_empty()
                        && !trimmed.starts_with("http")
                        && !trimmed.starts_with("file://")
                    {
                        append_to_autocomplete(s, suggestions);
                    }
                }
            }
            LRESULT(0)
        }

        x if x == WM_NAV_STARTED => {
            let tab_idx = wparam.0;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                if tab_idx < s.tabs.tabs.len() {
                    s.tabs.tabs[tab_idx].is_loading = true;
                    s.tabs.tabs[tab_idx].load_progress = 0.05;
                    s.tabs.tabs[tab_idx].load_progress_clear_at = None;
                    crate::log::dbg_log(&format!(
                        "tab {} progress {:.2}",
                        tab_idx, s.tabs.tabs[tab_idx].load_progress
                    ));
                    SetTimer(Some(hwnd), TIMER_SPINNER, 120, None);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        x if x == WM_NAV_DONE => {
            let tab_idx = wparam.0;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let s = &mut *sp;
                if tab_idx < s.tabs.tabs.len() {
                    s.tabs.tabs[tab_idx].is_loading = false;
                    s.tabs.tabs[tab_idx].load_progress = 1.0;
                    s.tabs.tabs[tab_idx].load_progress_clear_at =
                        Some(Instant::now() + Duration::from_millis(250));
                    crate::log::dbg_log(&format!(
                        "tab {} progress {:.2}",
                        tab_idx, s.tabs.tabs[tab_idx].load_progress
                    ));
                }
                let any_active = s.tabs.tabs.iter().any(|t|
                    t.is_loading || t.load_progress > 0.0 || t.load_progress_clear_at.is_some()
                );
                if !any_active {
                    KillTimer(Some(hwnd), TIMER_SPINNER);
                }
                // Restore per-domain zoom level if one is saved
                if tab_idx < s.tabs.tabs.len() {
                    let url = s.tabs.tabs[tab_idx].url.clone();
                    if url.starts_with("http") {
                        if let Some(domain) = url_domain(&url) {
                            if let Some(&z) = s.zoom_memory.get(&domain) {
                                if let Some(ctrl) = &s.tabs.tabs[tab_idx].controller {
                                    let _ = ctrl.SetZoomFactor(z);
                                }
                            }
                        }
                    }
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        WM_DRAWITEM => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                draw_profile_button(wparam, lparam, &*sp);
            }
            LRESULT(1)
        }

        WM_DESTROY => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
            if !sp.is_null() {
                let _ = KillTimer(Some(hwnd), TIMER_POLL);
                let s = &mut *sp;
                // Save session (non-incognito only)
                if !s.is_incognito {
                    let urls: Vec<String> = s.tabs.tabs.iter()
                        .map(|t| t.url.clone())
                        .filter(|u| !u.is_empty() && u != "about:blank")
                        .collect();
                    crate::session::save(s.active_profile_id, &urls, s.tabs.active);
                }
                // Clean up incognito temp dir
                if let Some(ref dir) = s.incognito_data_dir {
                    let _ = std::fs::remove_dir_all(dir);
                }
                for tab in s.tabs.tabs.drain(..) {
                    if let Some(ctrl) = tab.controller {
                        let _ = ctrl.Close();
                    }
                }
                drop(Box::from_raw(sp));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            if WINDOW_COUNT.fetch_sub(1, Ordering::Relaxed) <= 1 {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ---------------------------------------------------------------------------
// Incognito window
// ---------------------------------------------------------------------------

fn open_incognito_window(state_ptr: *mut WindowState) {
    let (profiles, active_id, initial_url) = {
        let s = unsafe { &*state_ptr };
        (s.profiles.clone(), s.active_profile_id, s.initial_url.clone())
    };

    let incognito_dir = std::env::temp_dir()
        .join(format!("MonsterBrowser_incognito_{}", Uuid::new_v4()));
    let _data_dir_str = incognito_dir.to_string_lossy().into_owned();

    let state = Box::new(WindowState {
        toolbar: Toolbar::empty(),
        tabs: TabBar::new(),
        tab_position: TabPosition::Top,
        environment: None,
        initial_url: initial_url.clone(),
        profiles,
        active_profile_id: active_id,
        drag: None,
        recently_closed: Vec::new(),
        bookmarks: None,
        history: None,
        show_bookmark_bar: false,
        is_incognito: true,
        incognito_data_dir: Some(incognito_dir),
        policies: PolicySet::default(),
        pending_session: None,
        downloads: crate::downloads::DownloadManager::new(),
        autocomplete_hwnd: HWND::default(),
        downloads_panel_hwnd: HWND::default(),
        download_notice: None,
        spinner_frame: 0,
        favicon_cache: std::collections::HashMap::new(),
            favicon_fetch_requested: std::collections::HashSet::new(),
            side_resize_dragging: false,
            pending_permissions: std::collections::VecDeque::new(),
            permission_menu_open: false,
        hover_tab: None,
        find_bar_visible: false,
        find_bar_edit: HWND::default(),
        find_query: String::new(),
        zoom_memory: std::collections::HashMap::new(),
        permissions: None,
        loaded_extensions: Vec::new(),
            downloads_page_tab: None,
    });
    let new_state_ptr = Box::into_raw(state);

    unsafe {
        let hinstance = match GetModuleHandleW(None) {
            Ok(h) => h,
            Err(_) => { drop(Box::from_raw(new_state_ptr)); return; }
        };
        let title_wide: Vec<u16> = "Incognito \u{2014} MonsterBrowser"
            .encode_utf16().chain(std::iter::once(0)).collect();
        let hwnd = match CreateWindowExW(
            Default::default(), CLASS_NAME,
            PCWSTR::from_raw(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT, CW_USEDEFAULT, 1280, 800,
            None, None, Some(hinstance.into()), Some(new_state_ptr as *const _),
        ) {
            Ok(h) => h,
            Err(_) => { drop(Box::from_raw(new_state_ptr)); return; }
        };
        apply_mica(hwnd);
        ShowWindow(hwnd, SW_SHOW);
    }
}

// ---------------------------------------------------------------------------
// Ghost window for drag-and-drop
// ---------------------------------------------------------------------------

unsafe extern "system" fn ghost_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_PAINT {
        // ghost window paint handled elsewhere
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn ensure_ghost_class_registered() {
    GHOST_CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(ghost_wndproc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(GetStockObject(NULL_BRUSH).0),
            lpszClassName: GHOST_CLASS_NAME,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });
}

unsafe fn create_ghost_window(title: &str, cursor: POINT) -> HWND {
    ensure_ghost_class_registered();

    let hinstance = match GetModuleHandleW(None) {
        Ok(h) => h,
        Err(_) => return HWND::default(),
    };

    let x = cursor.x - GHOST_W / 2;
    let y = cursor.y - GHOST_H / 2;

    use windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE;
    let ex_style = WINDOW_EX_STYLE(
        0x00080000 |
        0x00000008 |
        0x08000000 |
        0x00000080,
    );

    let style = WINDOW_STYLE(0x80000000u32);

    let title_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();

    let ghost = match CreateWindowExW(
        ex_style,
        GHOST_CLASS_NAME,
        PCWSTR::from_raw(title_wide.as_ptr()),
        style,
        x, y, GHOST_W, GHOST_H,
        None, None, Some(hinstance.into()), None,
    ) {
        Ok(h) => h,
        Err(_) => return HWND::default(),
    };

    paint_ghost_window(ghost, title);
    let _ = SetLayeredWindowAttributes(ghost, COLORREF(0), 180, LWA_ALPHA);
    ShowWindow(ghost, SW_SHOWNOACTIVATE);
    ghost
}

unsafe fn paint_ghost_window(ghost: HWND, title: &str) {
    let hdc = GetDC(Some(ghost));
    if hdc.is_invalid() { return; }

    let mut rc = RECT::default();
    let _ = GetClientRect(ghost, &mut rc);

    let bg = CreateSolidBrush(COLORREF(0x004A90D9));
    FillRect(hdc, &rc, bg);
    let _ = DeleteObject(bg.into());

    let hfont: HFONT = CreateFontW(
        -14, 0, 0, 0, 400, 0, 0, 0,
        FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
        FONT_CLIP_PRECISION(0), FONT_QUALITY(5), // CLEARTYPE_QUALITY
        0, w!("Segoe UI Variable Text"),
    );
    let old_font = SelectObject(hdc, hfont.into());
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, COLORREF(0x00FFFFFF));

    let mut text: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let mut draw_rc = rc;
    DrawTextW(hdc, &mut text, &mut draw_rc as *mut RECT, DT_CENTER | DT_SINGLELINE | DT_VCENTER);

    SelectObject(hdc, old_font);
    let _ = DeleteObject(hfont.into());
    ReleaseDC(Some(ghost), hdc);
}

// ---------------------------------------------------------------------------
// Tab bar drawing
// ---------------------------------------------------------------------------

fn draw_tab_bar(hwnd: HWND, state: &WindowState) {
    match state.tab_position {
        TabPosition::Top => draw_tab_bar_top(hwnd, state),
        TabPosition::Side => draw_tab_bar_side(hwnd, state),
    }
}

fn draw_tab_bar_top(hwnd: HWND, state: &WindowState) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        // Profile accent color
        let accent = state.profiles.iter()
            .find(|p| p.id == state.active_profile_id)
            .map(|p| p.color)
            .unwrap_or(0x0078D4);

        // Tab strip background — very subtle profile tint over dark base
        let strip_bg = chrome_tint_color(accent);
        let bg_brush = CreateSolidBrush(hex_rgb(strip_bg));
        FillRect(hdc, &RECT { left: 0, top: TOOLBAR_HEIGHT, right: client.right, bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT }, bg_brush);
        let _ = DeleteObject(bg_brush.into());

        // 1px hairline between toolbar and tab strip
        let sep_brush = CreateSolidBrush(hex_rgb(C_SEPARATOR));
        FillRect(hdc, &RECT { left: 0, top: TOOLBAR_HEIGHT - 1, right: client.right, bottom: TOOLBAR_HEIGHT }, sep_brush);
        let _ = DeleteObject(sep_brush.into());

        // Font for tab titles (13px — slightly tighter than before)
        let hfont: HFONT = CreateFontW(-13, 0, 0, 0, 400, 0, 0, 0,
            FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
            0, w!("Segoe UI Variable Text"));
        let old_font = SelectObject(hdc, hfont.into());
        SetBkMode(hdc, TRANSPARENT);

        let null_pen = GetStockObject(NULL_PEN);
        let tab_count = state.tabs.tabs.len();

        for i in 0..tab_count {
            let tab = &state.tabs.tabs[i];
            let is_active  = i == state.tabs.active;
            let is_hovered = !is_active && state.hover_tab == Some(i);
            let x = i as i32 * TAB_WIDTH;
            let tab_r = (x + TAB_WIDTH - 1).min(client.right);

            // ---- Tab card background (rounded top corners) ----
            let (tab_bg, card_top) = if is_active {
                (C_TAB_ACTIVE, TOOLBAR_HEIGHT + 2)    // elevated: starts 2px into strip
            } else if is_hovered {
                (C_TAB_HOVER, TOOLBAR_HEIGHT + 4)
            } else {
                (C_TAB_INACTIVE, TOOLBAR_HEIGHT + 5)
            };

            let tab_brush = CreateSolidBrush(hex_rgb(tab_bg));
            let old_brush = SelectObject(hdc, tab_brush.into());
            let old_pen   = SelectObject(hdc, null_pen);
            // Extend rect below strip so WebView2 clips the bottom rounding
            RoundRect(hdc, x + 1, card_top, tab_r, TOOLBAR_HEIGHT + TAB_BAR_HEIGHT + TAB_RADIUS + 2, TAB_RADIUS * 2, TAB_RADIUS * 2);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            let _ = DeleteObject(tab_brush.into());

            // ---- Accent line: profile color at bottom of active card ----
            if is_active {
                let accent_brush = CreateSolidBrush(hex_rgb(accent));
                FillRect(hdc, &RECT {
                    left:   x + TAB_RADIUS + 1,
                    top:    TOOLBAR_HEIGHT + TAB_BAR_HEIGHT - 3,
                    right:  (x + TAB_WIDTH - TAB_RADIUS - 1).min(client.right),
                    bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
                }, accent_brush);
                let _ = DeleteObject(accent_brush.into());
            }

            // ---- Thin separator between adjacent inactive tabs ----
            if !is_active {
                let right_is_active = (i + 1) == state.tabs.active;
                if !right_is_active && i + 1 < tab_count {
                    let sep2 = CreateSolidBrush(hex_rgb(C_SEPARATOR));
                    FillRect(hdc, &RECT {
                        left:   x + TAB_WIDTH - 1,
                        top:    TOOLBAR_HEIGHT + 9,
                        right:  x + TAB_WIDTH,
                        bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT - 9,
                    }, sep2);
                    let _ = DeleteObject(sep2.into());
                }
            }

            // ---- Favicon (16x16 → drawn at 14x14) ----
            let fav_x = x + 8;
            let fav_y = TOOLBAR_HEIGHT + (TAB_BAR_HEIGHT - 14) / 2;

            let favicon_drawn = if tab.favicon_hbm != 0 {
                let hbm = HBITMAP(tab.favicon_hbm as *mut _);
                let mem_dc = CreateCompatibleDC(Some(hdc));
                let old_bm = SelectObject(mem_dc, hbm.into());
                let mut bmi = BITMAP::default();
                GetObjectW(hbm.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bmi as *mut _ as *mut _));
                let sw = if bmi.bmWidth  > 0 { bmi.bmWidth  } else { 16 };
                let sh = if bmi.bmHeight > 0 { bmi.bmHeight } else { 16 };
                SetStretchBltMode(mem_dc, STRETCH_BLT_MODE(4));
                SetBrushOrgEx(mem_dc, 0, 0, None);
                StretchBlt(hdc, fav_x, fav_y, 14, 14, Some(mem_dc), 0, 0, sw, sh, SRCCOPY);
                SelectObject(mem_dc, old_bm);
                DeleteDC(mem_dc);
                true
            } else {
                false
            };

            if !favicon_drawn {
                // Placeholder: small colored circle blended with accent
                let ph_color = blend_color(tab_bg, accent, 160);
                let ph_brush = CreateSolidBrush(hex_rgb(ph_color));
                let old_pb = SelectObject(hdc, ph_brush.into());
                let old_pp = SelectObject(hdc, null_pen);
                Ellipse(hdc, fav_x + 1, fav_y + 1, fav_x + 13, fav_y + 13);
                SelectObject(hdc, old_pp);
                SelectObject(hdc, old_pb);
                let _ = DeleteObject(ph_brush.into());
            }

            // ---- Title text ----
            let show_close = is_active || is_hovered;
            let text_left  = x + 8 + 14 + 4;
            let text_right = (x + TAB_WIDTH - if show_close { TAB_CLOSE_W } else { 4 } - 2).min(client.right);
            let text_color = if is_active { C_TEXT } else { C_TEXT_INACTIVE };
            SetTextColor(hdc, hex_rgb(text_color));
            let mut tw: Vec<u16> = tab.title.encode_utf16().chain(std::iter::once(0)).collect();
            let mut tr = RECT { left: text_left, top: TOOLBAR_HEIGHT, right: text_right, bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT };
            DrawTextW(hdc, &mut tw, &mut tr, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);

            // ---- Close button ×  (shown for active + hovered tabs) ----
            if show_close {
                let close_rect = RECT {
                    left:   x + TAB_WIDTH - TAB_CLOSE_W,
                    top:    TOOLBAR_HEIGHT,
                    right:  x + TAB_WIDTH,
                    bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
                };
                // Subtle circle bg on hover-only (not active)
                if is_hovered {
                    let ch_brush = CreateSolidBrush(hex_rgb(C_HOVER));
                    let old_ch  = SelectObject(hdc, ch_brush.into());
                    let old_cpn = SelectObject(hdc, null_pen);
                    let cy = TOOLBAR_HEIGHT + TAB_BAR_HEIGHT / 2;
                    Ellipse(hdc, close_rect.left + 1, cy - 8, close_rect.right - 1, cy + 8);
                    SelectObject(hdc, old_cpn);
                    SelectObject(hdc, old_ch);
                    let _ = DeleteObject(ch_brush.into());
                }
                SetTextColor(hdc, hex_rgb(if is_active { C_TEXT_DIM } else { C_TEXT_DIM }));
                let mut xw: Vec<u16> = "\u{00D7}".encode_utf16().chain(std::iter::once(0)).collect();
                let mut cr = close_rect;
                DrawTextW(hdc, &mut xw, &mut cr, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            }

            // ---- Loading progress stripe at tab bottom ----
            if tab.load_progress > 0.0 {
                let p = tab.load_progress.clamp(0.0, 1.0);
                let usable_w = (TAB_WIDTH - 2) as f32;
                let fill_w = (p * usable_w).round() as i32;
                let prog_brush = CreateSolidBrush(hex_rgb(accent));
                FillRect(hdc, &RECT {
                    left:   x + 1,
                    top:    TOOLBAR_HEIGHT + TAB_BAR_HEIGHT - 2,
                    right:  (x + 1 + fill_w).min(x + TAB_WIDTH - 1).min(client.right),
                    bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
                }, prog_brush);
                let _ = DeleteObject(prog_brush.into());
            }
        }

        // "+" new tab button — centered in a small strip section
        let new_x = tab_count as i32 * TAB_WIDTH;
        if new_x + NEW_TAB_BTN_W <= client.right {
            let nf: HFONT = CreateFontW(-22, 0, 0, 0, 700, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
                0, w!("Segoe UI Variable Text"));
            let old_nf = SelectObject(hdc, nf.into());
            SetTextColor(hdc, hex_rgb(C_TEXT_DIM));
            let mut plus: Vec<u16> = "+".encode_utf16().chain(std::iter::once(0)).collect();
            let mut nr = RECT { left: new_x, top: TOOLBAR_HEIGHT, right: new_x + NEW_TAB_BTN_W, bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT };
            DrawTextW(hdc, &mut plus, &mut nr, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            SelectObject(hdc, old_nf);
            let _ = DeleteObject(nf.into());
        }

        // Incognito badge (right-aligned)
        if state.is_incognito {
            let mut badge: Vec<u16> = "\u{1F575} Incognito".encode_utf16().chain(std::iter::once(0)).collect();
            SetTextColor(hdc, hex_rgb(0xA855F7));
            let mut badge_r = RECT { left: client.right - 120, top: TOOLBAR_HEIGHT, right: client.right - 6, bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT };
            DrawTextW(hdc, &mut badge, &mut badge_r, DT_RIGHT | DT_SINGLELINE | DT_VCENTER);
        }

        SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont.into());

        draw_bookmark_bar(hwnd, hdc, state);
        if state.find_bar_visible {
            draw_find_bar(hwnd, hdc, state);
        }
        EndPaint(hwnd, &ps);
    }
}

fn draw_tab_bar_side(hwnd: HWND, state: &WindowState) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        // Profile accent color
        let accent = state.profiles.iter()
            .find(|p| p.id == state.active_profile_id)
            .map(|p| p.color)
            .unwrap_or(0x0078D4);

        // Side strip background
        let strip_bg = chrome_tint_color(accent);
        let bg_brush = CreateSolidBrush(hex_rgb(strip_bg));
        FillRect(hdc, &RECT { left: 0, top: TOOLBAR_HEIGHT, right: side_tab_w(), bottom: client.bottom }, bg_brush);
        let _ = DeleteObject(bg_brush.into());

        // Right edge separator
        let sep_brush = CreateSolidBrush(hex_rgb(C_SEPARATOR));
        FillRect(hdc, &RECT { left: side_tab_w() - 1, top: TOOLBAR_HEIGHT, right: side_tab_w(), bottom: client.bottom }, sep_brush);
        let _ = DeleteObject(sep_brush.into());

        let hfont: HFONT = CreateFontW(-13, 0, 0, 0, 400, 0, 0, 0,
            FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
            0, w!("Segoe UI Variable Text"));
        let old_font = SelectObject(hdc, hfont.into());
        SetBkMode(hdc, TRANSPARENT);

        let null_pen  = GetStockObject(NULL_PEN);
        let tab_count = state.tabs.tabs.len();

        for i in 0..tab_count {
            let tab = &state.tabs.tabs[i];
            let is_active  = i == state.tabs.active;
            let is_hovered = !is_active && state.hover_tab == Some(i);
            let y = TOOLBAR_HEIGHT + i as i32 * SIDE_TAB_H;

            // ---- Tab card (rounded right corners, extends left off-screen) ----
            let (tab_bg, card_left) = if is_active {
                (C_TAB_ACTIVE, 2)
            } else if is_hovered {
                (C_TAB_HOVER, 4)
            } else {
                (C_TAB_INACTIVE, 5)
            };

            let tab_brush = CreateSolidBrush(hex_rgb(tab_bg));
            let old_brush = SelectObject(hdc, tab_brush.into());
            let old_pen   = SelectObject(hdc, null_pen);
            // Extend left past the strip to hide left-side rounding
            RoundRect(hdc, card_left, y + 1, side_tab_w() + TAB_RADIUS + 2, y + SIDE_TAB_H - 1, TAB_RADIUS * 2, TAB_RADIUS * 2);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            let _ = DeleteObject(tab_brush.into());

            // ---- Accent line: profile color on right edge of active tab ----
            if is_active {
                let accent_brush = CreateSolidBrush(hex_rgb(accent));
                FillRect(hdc, &RECT {
                    left:   side_tab_w() - 3,
                    top:    y + TAB_RADIUS + 1,
                    right:  side_tab_w(),
                    bottom: y + SIDE_TAB_H - TAB_RADIUS - 1,
                }, accent_brush);
                let _ = DeleteObject(accent_brush.into());
            }

            // ---- Favicon ----
            let fav_x = 10;
            let fav_y = y + (SIDE_TAB_H - 14) / 2;

            let favicon_drawn = if tab.favicon_hbm != 0 {
                let hbm = HBITMAP(tab.favicon_hbm as *mut _);
                let mem_dc = CreateCompatibleDC(Some(hdc));
                let old_bm = SelectObject(mem_dc, hbm.into());
                let mut bmi = BITMAP::default();
                GetObjectW(hbm.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bmi as *mut _ as *mut _));
                let sw = if bmi.bmWidth  > 0 { bmi.bmWidth  } else { 16 };
                let sh = if bmi.bmHeight > 0 { bmi.bmHeight } else { 16 };
                SetStretchBltMode(mem_dc, STRETCH_BLT_MODE(4));
                SetBrushOrgEx(mem_dc, 0, 0, None);
                StretchBlt(hdc, fav_x, fav_y, 14, 14, Some(mem_dc), 0, 0, sw, sh, SRCCOPY);
                SelectObject(mem_dc, old_bm);
                DeleteDC(mem_dc);
                true
            } else {
                false
            };

            if !favicon_drawn {
                let ph_color = blend_color(tab_bg, accent, 160);
                let ph_brush = CreateSolidBrush(hex_rgb(ph_color));
                let old_pb = SelectObject(hdc, ph_brush.into());
                let old_pp = SelectObject(hdc, null_pen);
                Ellipse(hdc, fav_x + 1, fav_y + 1, fav_x + 13, fav_y + 13);
                SelectObject(hdc, old_pp);
                SelectObject(hdc, old_pb);
                let _ = DeleteObject(ph_brush.into());
            }

            // ---- Title ----
            let show_close  = is_active || is_hovered;
            let text_color  = if is_active { C_TEXT } else { C_TEXT_INACTIVE };
            let text_left   = fav_x + 14 + 5;
            let text_right  = side_tab_w() - if show_close { TAB_CLOSE_W } else { 4 } - 2;
            SetTextColor(hdc, hex_rgb(text_color));
            let mut tw: Vec<u16> = tab.title.encode_utf16().chain(std::iter::once(0)).collect();
            let mut tr = RECT { left: text_left, top: y, right: text_right, bottom: y + SIDE_TAB_H };
            DrawTextW(hdc, &mut tw, &mut tr, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);

            // ---- Close × ----
            if show_close {
                let close_rect = RECT {
                    left:   side_tab_w() - TAB_CLOSE_W,
                    top:    y,
                    right:  side_tab_w() - 2,
                    bottom: y + SIDE_TAB_H,
                };
                SetTextColor(hdc, hex_rgb(C_TEXT_DIM));
                let mut xw: Vec<u16> = "\u{00D7}".encode_utf16().chain(std::iter::once(0)).collect();
                let mut cr = close_rect;
                DrawTextW(hdc, &mut xw, &mut cr, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            }

            // ---- Loading progress stripe along the bottom of the tab entry ----
            if tab.load_progress > 0.0 {
                let p = tab.load_progress.clamp(0.0, 1.0);
                let usable_w = (side_tab_w() - 4) as f32;
                let fill_w = (p * usable_w).round() as i32;
                let prog_brush = CreateSolidBrush(hex_rgb(accent));
                FillRect(hdc, &RECT {
                    left:   2,
                    top:    y + SIDE_TAB_H - 3,
                    right:  (2 + fill_w).min(side_tab_w() - 2),
                    bottom: y + SIDE_TAB_H - 1,
                }, prog_brush);
                let _ = DeleteObject(prog_brush.into());
            }
        }

        // "+" new tab button
        let new_y = TOOLBAR_HEIGHT + tab_count as i32 * SIDE_TAB_H;
        if new_y + SIDE_TAB_H <= client.bottom {
            let nf: HFONT = CreateFontW(-22, 0, 0, 0, 700, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
                0, w!("Segoe UI Variable Text"));
            let old_nf = SelectObject(hdc, nf.into());
            SetTextColor(hdc, hex_rgb(C_TEXT_DIM));
            let mut plus: Vec<u16> = "+".encode_utf16().chain(std::iter::once(0)).collect();
            let mut nr = RECT { left: 0, top: new_y, right: side_tab_w(), bottom: new_y + SIDE_TAB_H };
            DrawTextW(hdc, &mut plus, &mut nr, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            SelectObject(hdc, old_nf);
            let _ = DeleteObject(nf.into());
        }

        // Incognito badge
        if state.is_incognito {
            let mut badge: Vec<u16> = "Incognito".encode_utf16().chain(std::iter::once(0)).collect();
            SetTextColor(hdc, hex_rgb(0xA855F7));
            let mut badge_r = RECT { left: 0, top: TOOLBAR_HEIGHT, right: side_tab_w() - 4, bottom: TOOLBAR_HEIGHT + TAB_BAR_HEIGHT };
            DrawTextW(hdc, &mut badge, &mut badge_r, DT_RIGHT | DT_SINGLELINE | DT_VCENTER);
        }

        SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont.into());

        draw_bookmark_bar(hwnd, hdc, state);
        if state.find_bar_visible {
            draw_find_bar(hwnd, hdc, state);
        }
        EndPaint(hwnd, &ps);
    }
}

// ---------------------------------------------------------------------------
// Bookmark bar drawing
// ---------------------------------------------------------------------------

const BOOKMARK_ITEM_GAP: i32 = 4;
const BOOKMARK_ITEM_START_X: i32 = 4;
const BOOKMARK_ICON_W: i32 = 18; // icon area width
const BOOKMARK_ICON_H: i32 = 16; // icon visible height (folder/favicon)
const BOOKMARK_TEXT_MAX: i32 = 150; // max text width
const BOOKMARK_PAD: i32 = 6; // left+right padding inside item

// Folder icon colors
const C_FOLDER_BODY: u32 = 0x4A9AE0; // blue folder
const C_FOLDER_TAB:  u32 = 0x6AB0F0;

// Returns the pixel width of an item given its measured text width.
// Layout: [pad_l(3)] [icon(14)] [gap(3)] [text(text_w)] [pad_r(3)]
fn bm_item_w(text_w: i32) -> i32 {
    (3 + BOOKMARK_ICON_W + 3 + text_w + 3).min(3 + BOOKMARK_ICON_W + 3 + BOOKMARK_TEXT_MAX + 3)
}

// Measure the text width of an item title with the current DC font.
unsafe fn bm_measure_text(hdc: HDC, title: &str) -> i32 {
    let wide: Vec<u16> = title.encode_utf16().collect();
    if wide.is_empty() { return 20; }
    let mut sz = SIZE::default();
    let _ = GetTextExtentPoint32W(hdc, &wide, &mut sz);
    sz.cx
}

fn draw_bookmark_bar(hwnd: HWND, hdc: HDC, state: &WindowState) {
    unsafe {
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        let bar_y = match state.tab_position {
            crate::settings::TabPosition::Top => TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
            crate::settings::TabPosition::Side => TOOLBAR_HEIGHT,
        };
        let bar_left = match state.tab_position {
            crate::settings::TabPosition::Top => 0,
            crate::settings::TabPosition::Side => side_tab_w(),
        };

        // Background — tinted with the active profile's color (matches tab strip)
        let accent = state.profiles.iter()
            .find(|p| p.id == state.active_profile_id)
            .map(|p| p.color)
            .unwrap_or(0x0078D4);
        let bg_brush = CreateSolidBrush(hex_rgb(chrome_tint_color(accent)));
        FillRect(hdc, &RECT { left: bar_left, top: bar_y, right: client.right, bottom: bar_y + BOOKMARK_BAR_HEIGHT }, bg_brush);
        let _ = DeleteObject(bg_brush.into());

        // 1px top separator
        let sep_brush = CreateSolidBrush(hex_rgb(C_SEPARATOR));
        FillRect(hdc, &RECT { left: bar_left, top: bar_y, right: client.right, bottom: bar_y + 1 }, sep_brush);
        let _ = DeleteObject(sep_brush.into());

        let hfont: HFONT = CreateFontW(
            -12, 0, 0, 0, 400, 0, 0, 0,
            FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
            FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
            0, w!("Segoe UI Variable Text"),
        );
        let old_font = SelectObject(hdc, hfont.into());
        SetBkMode(hdc, TRANSPARENT);

        let bar_items = state.bookmarks.as_ref().map(|b| b.list_bar()).unwrap_or_default();
        if bar_items.is_empty() {
            let mut hint: Vec<u16> = "Bookmark pages with Ctrl+D"
                .encode_utf16().chain(std::iter::once(0)).collect();
            SetTextColor(hdc, hex_rgb(0x666666));
            let mut tr = RECT { left: bar_left + BOOKMARK_ITEM_START_X, top: bar_y, right: client.right, bottom: bar_y + BOOKMARK_BAR_HEIGHT };
            DrawTextW(hdc, &mut hint, &mut tr, DT_LEFT | DT_SINGLELINE | DT_VCENTER);
        } else {
            let bar_profile_color = state.profiles.iter()
                .find(|p| p.id == state.active_profile_id)
                .map(|p| p.color)
                .unwrap_or(C_FOLDER_BODY);
            let folder_body_brush = CreateSolidBrush(hex_rgb(bar_profile_color));
            let folder_tab_brush  = CreateSolidBrush(hex_rgb(blend_color(bar_profile_color, 0xFFFFFF, 80)));
            let url_dot_brush     = CreateSolidBrush(hex_rgb(0x555555));

            let mut x = bar_left + BOOKMARK_ITEM_START_X;
            for item in &bar_items {
                if x + 30 > client.right { break; }

                let title = &item.title;
                let text_w = bm_measure_text(hdc, title).min(BOOKMARK_TEXT_MAX);
                let item_w = bm_item_w(text_w).min(client.right - x);
                if item_w < 20 { break; }

                // Hover background (only for URL items — folders look seamless)
                if item.item_type != "folder" {
                    let item_rect = RECT { left: x, top: bar_y + 1, right: x + item_w, bottom: bar_y + BOOKMARK_BAR_HEIGHT - 1 };
                    let item_bg = CreateSolidBrush(hex_rgb(C_BKMK_ITEM));
                    FillRect(hdc, &item_rect, item_bg);
                    let _ = DeleteObject(item_bg.into());
                }

                // Icon area centered vertically
                let icon_x = x + 3;
                let icon_y = bar_y + (BOOKMARK_BAR_HEIGHT - BOOKMARK_ICON_H) / 2;

                if item.item_type == "folder" {
                    // PNG-based folder icon tinted with the profile color. Falls back
                    // to a tab+body rect drawing if the PNG can't be loaded.
                    if !draw_folder_icon(hdc, icon_x, icon_y, BOOKMARK_ICON_W, BOOKMARK_ICON_H, bar_profile_color) {
                        let body_top = icon_y + 3;
                        let body_bottom = icon_y + BOOKMARK_ICON_H;
                        FillRect(hdc, &RECT { left: icon_x, top: icon_y,    right: icon_x + 9, bottom: icon_y + 4 }, folder_tab_brush);
                        FillRect(hdc, &RECT { left: icon_x, top: body_top,  right: icon_x + BOOKMARK_ICON_W, bottom: body_bottom }, folder_body_brush);
                    }
                } else {
                    // URL: favicon from cache, or placeholder square
                    let domain_opt = item.url.as_deref().and_then(|u| url_domain(u));
                    let fav_size = BOOKMARK_ICON_H; // square favicon, fills the icon row
                    let fav_x = icon_x + (BOOKMARK_ICON_W - fav_size) / 2;
                    let drawn = if let Some(ref domain) = domain_opt {
                        if let Some(&hbm_raw) = state.favicon_cache.get(domain) {
                            let hbm = windows::Win32::Graphics::Gdi::HBITMAP(hbm_raw as *mut _);
                            let mem_dc = CreateCompatibleDC(Some(hdc));
                            let old_bm = SelectObject(mem_dc, hbm.into());
                            let mut bm_info = BITMAP::default();
                            GetObjectW(hbm.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm_info as *mut _ as *mut _));
                            let src_w = if bm_info.bmWidth > 0 { bm_info.bmWidth } else { 16 };
                            let src_h = if bm_info.bmHeight > 0 { bm_info.bmHeight } else { 16 };
                            SetStretchBltMode(mem_dc, STRETCH_BLT_MODE(4));
                            SetBrushOrgEx(mem_dc, 0, 0, None);
                            StretchBlt(hdc, fav_x, icon_y, fav_size, fav_size, Some(mem_dc), 0, 0, src_w, src_h, SRCCOPY);
                            SelectObject(mem_dc, old_bm);
                            DeleteDC(mem_dc);
                            true
                        } else { false }
                    } else { false };
                    if !drawn {
                        FillRect(hdc, &RECT { left: fav_x + 2, top: icon_y + 2, right: fav_x + fav_size - 2, bottom: icon_y + fav_size - 2 }, url_dot_brush);
                    }
                }

                // Title text
                SetTextColor(hdc, hex_rgb(C_TEXT));
                let text_start = x + 3 + BOOKMARK_ICON_W + 3;
                let text_end   = (x + item_w - 3).max(text_start + 4);
                let mut text_wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
                let mut text_rect = RECT { left: text_start, top: bar_y, right: text_end, bottom: bar_y + BOOKMARK_BAR_HEIGHT };
                DrawTextW(hdc, &mut text_wide, &mut text_rect, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);

                x += item_w + BOOKMARK_ITEM_GAP;
            }

            let _ = DeleteObject(folder_body_brush.into());
            let _ = DeleteObject(folder_tab_brush.into());
            let _ = DeleteObject(url_dot_brush.into());
        }

        SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont.into());
    }
}

// ---------------------------------------------------------------------------
// Tab click hit-testing
// ---------------------------------------------------------------------------

fn handle_tab_click(hwnd: HWND, state_ptr: *mut WindowState, x: i32, y: i32) {
    let s = unsafe { &mut *state_ptr };
    match s.tab_position {
        TabPosition::Top => handle_tab_click_top(hwnd, state_ptr, x, y),
        TabPosition::Side => handle_tab_click_side(hwnd, state_ptr, x, y),
    }
}

fn handle_tab_click_top(hwnd: HWND, state_ptr: *mut WindowState, x: i32, y: i32) {
    if y < TOOLBAR_HEIGHT || y >= TOOLBAR_HEIGHT + TAB_BAR_HEIGHT { return; }
    let s = unsafe { &mut *state_ptr };
    let tab_count = s.tabs.tabs.len();

    let new_x = tab_count as i32 * TAB_WIDTH;
    if x >= new_x && x < new_x + NEW_TAB_BTN_W {
        start_new_tab(hwnd, state_ptr, None);
        return;
    }

    let tab_idx = x / TAB_WIDTH;
    if tab_idx < 0 || tab_idx as usize >= tab_count { return; }
    let tab_idx = tab_idx as usize;

    let tab_x = tab_idx as i32 * TAB_WIDTH;
    let close_left = tab_x + TAB_WIDTH - TAB_CLOSE_W;
    if x >= close_left {
        close_tab_at(hwnd, state_ptr, tab_idx);
        return;
    }

    let s = unsafe { &mut *state_ptr };
    s.drag = Some(DragState {
        tab_idx, start_x: x, start_y: y,
        tearing: false, dragging: false, ghost_hwnd: HWND::default(), reordering: false,
    });
    unsafe { SetCapture(hwnd); }
    select_tab(hwnd, state_ptr, tab_idx);
}

fn handle_tab_click_side(hwnd: HWND, state_ptr: *mut WindowState, x: i32, y: i32) {
    let stw = side_tab_w();
    // Right-edge resize gutter — claim the click before tab-hit-test.
    if y >= TOOLBAR_HEIGHT
        && x >= stw - SIDE_TAB_RESIZE_GUTTER
        && x <= stw + SIDE_TAB_RESIZE_GUTTER
    {
        let s = unsafe { &mut *state_ptr };
        s.side_resize_dragging = true;
        unsafe { SetCapture(hwnd); }
        return;
    }
    if x < 0 || x >= stw || y < TOOLBAR_HEIGHT { return; }
    let s = unsafe { &mut *state_ptr };
    let tab_count = s.tabs.tabs.len();
    let rel_y = y - TOOLBAR_HEIGHT;
    let tab_idx = rel_y / SIDE_TAB_H;

    if tab_idx as usize >= tab_count {
        let new_y = TOOLBAR_HEIGHT + tab_count as i32 * SIDE_TAB_H;
        if y >= new_y && y < new_y + SIDE_TAB_H {
            start_new_tab(hwnd, state_ptr, None);
        }
        return;
    }

    let tab_idx = tab_idx as usize;
    let close_left = side_tab_w() - TAB_CLOSE_W;
    if x >= close_left {
        close_tab_at(hwnd, state_ptr, tab_idx);
        return;
    }

    let s = unsafe { &mut *state_ptr };
    s.drag = Some(DragState {
        tab_idx, start_x: x, start_y: y,
        tearing: false, dragging: false, ghost_hwnd: HWND::default(), reordering: false,
    });
    unsafe { SetCapture(hwnd); }
    select_tab(hwnd, state_ptr, tab_idx);
}

fn close_tab_at(hwnd: HWND, state_ptr: *mut WindowState, tab_idx: usize) {
    let s = unsafe { &mut *state_ptr };

    {
        let url = s.tabs.tabs.get(tab_idx).map(|t| t.url.clone()).unwrap_or_default();
        if !url.is_empty() && url != "about:blank" {
            s.recently_closed.push(url);
        }
    }

    if let Some(ctrl) = s.tabs.tabs.get(tab_idx).and_then(|t| t.controller.as_ref()) {
        unsafe { let _ = ctrl.SetIsVisible(false); }
    }
    match s.tabs.close_tab(tab_idx) {
        None => {
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_POLL);
                let _ = DestroyWindow(hwnd);
            }
        }
        Some(_new_active) => {
            let s2 = unsafe { &mut *state_ptr };
            if let Some(tab) = s2.tabs.active_tab() {
                if let Some(ctrl) = &tab.controller {
                    unsafe { let _ = ctrl.SetIsVisible(true); }
                }
            }
            resize_active_webview(hwnd, unsafe { &mut *state_ptr });
            unsafe { InvalidateRect(Some(hwnd), None, true); }
            // smoke: case "close-tab-on-ctrl-w" asserts on this line.
            let s3 = unsafe { &*state_ptr };
            crate::log::dbg_log(&format!("close_tab_at: tab_count={} active={}", s3.tabs.tabs.len(), s3.tabs.active));
        }
    }
}

fn select_tab(hwnd: HWND, state_ptr: *mut WindowState, tab_idx: usize) {
    let s = unsafe { &mut *state_ptr };
    // smoke: case "tab-switch-on-ctrl-1-2" asserts on this line.
    crate::log::dbg_log(&format!("select_tab: requested={} prev_active={} tab_count={}", tab_idx, s.tabs.active, s.tabs.tabs.len()));
    if tab_idx != s.tabs.active {
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(ctrl) = &tab.controller {
                unsafe { let _ = ctrl.SetIsVisible(false); }
            }
        }
        s.tabs.active = tab_idx;
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(ctrl) = &tab.controller {
                unsafe { let _ = ctrl.SetIsVisible(true); }
            }
        }
        // If this tab has a controller but was never successfully navigated
        // (WebView2 can throttle background-tab navigation when SetIsVisible(false)
        // is set right after Navigate), kick off the navigation now that the tab
        // is becoming visible.
        if let Some(tab) = s.tabs.active_tab() {
            if tab.webview.is_some() && !tab.navigated {
                let url = tab.url.clone();
                let wv = tab.webview.as_ref().unwrap().clone();
                navigate_webview(&wv, &url);
                s.tabs.tabs[tab_idx].navigated = true;
            }
        }
        if let Some(tab) = s.tabs.active_tab() {
            let url = tab.url.clone();
            if !url.is_empty() {
                s.toolbar.set_address(&url);
            }
        }
        resize_active_webview(hwnd, s);
        unsafe { InvalidateRect(Some(hwnd), None, true); }
    }
}

// ---------------------------------------------------------------------------
// Middle-mouse-button close
// ---------------------------------------------------------------------------

fn handle_middle_click(hwnd: HWND, state_ptr: *mut WindowState, x: i32, y: i32) {
    let s = unsafe { &mut *state_ptr };

    // Middle-click on bookmark bar: open URL in new tab
    let bm_bar_y = match s.tab_position {
        TabPosition::Top => TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
        TabPosition::Side => TOOLBAR_HEIGHT,
    };
    let bm_bar_left = match s.tab_position {
        TabPosition::Top => 0,
        TabPosition::Side => side_tab_w(),
    };
    if s.show_bookmark_bar && y >= bm_bar_y && y < bm_bar_y + BOOKMARK_BAR_HEIGHT && x >= bm_bar_left {
        let url_opt = bm_item_at_x(hwnd, s, x - bm_bar_left);
        if let Some(url) = url_opt {
            open_tab_background(hwnd, state_ptr, url);
            return;
        }
    }

    // Middle-click on tab: close it
    let tab_idx_opt = match s.tab_position {
        TabPosition::Top => {
            if y < TOOLBAR_HEIGHT || y >= TOOLBAR_HEIGHT + TAB_BAR_HEIGHT { None }
            else {
                let idx = x / TAB_WIDTH;
                if idx >= 0 && (idx as usize) < s.tabs.tabs.len() { Some(idx as usize) }
                else { None }
            }
        }
        TabPosition::Side => {
            if x < 0 || x >= side_tab_w() || y < TOOLBAR_HEIGHT { None }
            else {
                let idx = (y - TOOLBAR_HEIGHT) / SIDE_TAB_H;
                if idx >= 0 && (idx as usize) < s.tabs.tabs.len() { Some(idx as usize) }
                else { None }
            }
        }
    };

    if let Some(tab_idx) = tab_idx_opt {
        close_tab_at(hwnd, state_ptr, tab_idx);
    }
}

/// Return the URL of the bookmark bar item at pixel offset `x_offset` from the bar's left edge.
/// Returns `None` if the item is a folder or no item is at that position.
fn bm_item_at_x(hwnd: HWND, state: &WindowState, x_offset: i32) -> Option<String> {
    let bar_items = state.bookmarks.as_ref().map(|b| b.list_bar()).unwrap_or_default();

    let hdc = unsafe { GetDC(Some(hwnd)) };
    let hfont: HFONT = unsafe { CreateFontW(
        -12, 0, 0, 0, 400, 0, 0, 0,
        FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
        FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
        0, w!("Segoe UI Variable Text"),
    ) };
    let old_font = unsafe { SelectObject(hdc, hfont.into()) };

    let mut x = BOOKMARK_ITEM_START_X;
    let mut result = None;
    for item in &bar_items {
        let text_w = unsafe { bm_measure_text(hdc, &item.title).min(BOOKMARK_TEXT_MAX) };
        let item_w = bm_item_w(text_w);
        if x_offset >= x && x_offset < x + item_w {
            if item.item_type == "url" {
                result = item.url.clone();
            }
            break;
        }
        x += item_w + BOOKMARK_ITEM_GAP;
        if x > 2000 { break; }
    }

    unsafe {
        SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont.into());
        ReleaseDC(Some(hwnd), hdc);
    }
    result
}

// ---------------------------------------------------------------------------
// Tab hover tracking
// ---------------------------------------------------------------------------

fn update_tab_hover(hwnd: HWND, state: &mut WindowState, x: i32, y: i32) {
    let new_hover = match state.tab_position {
        TabPosition::Top => {
            if y >= TOOLBAR_HEIGHT && y < TOOLBAR_HEIGHT + TAB_BAR_HEIGHT {
                let idx = (x / TAB_WIDTH) as usize;
                if idx < state.tabs.tabs.len() { Some(idx) } else { None }
            } else {
                None
            }
        }
        TabPosition::Side => {
            if x >= 0 && x < side_tab_w() && y >= TOOLBAR_HEIGHT {
                let idx = ((y - TOOLBAR_HEIGHT) / SIDE_TAB_H) as usize;
                if idx < state.tabs.tabs.len() { Some(idx) } else { None }
            } else {
                None
            }
        }
    };
    if new_hover != state.hover_tab {
        state.hover_tab = new_hover;
        unsafe { let _ = InvalidateRect(Some(hwnd), None, false); }
    }
}

// ---------------------------------------------------------------------------
// Mouse-move / drag detection
// ---------------------------------------------------------------------------

fn handle_mouse_move(hwnd: HWND, state_ptr: *mut WindowState, x: i32, y: i32) {
    let s = unsafe { &mut *state_ptr };

    // Side-tab resize drag takes priority over everything else.
    if s.side_resize_dragging {
        let new_w = x.clamp(SIDE_TAB_W_MIN, SIDE_TAB_W_MAX);
        if new_w != side_tab_w() {
            set_side_tab_w(new_w);
            resize_active_webview(hwnd, s);
            unsafe { InvalidateRect(Some(hwnd), None, false); }
        }
        return;
    }

    let (tab_idx, start_x, start_y, tearing, dragging, ghost_hwnd, reordering) = match &s.drag {
        Some(d) => (d.tab_idx, d.start_x, d.start_y, d.tearing, d.dragging, d.ghost_hwnd, d.reordering),
        None => return,
    };

    if tearing { return; }

    if dragging {
        let mut pt = POINT::default();
        unsafe { let _ = GetCursorPos(&mut pt); }
        let ghost_x = pt.x - GHOST_W / 2;
        let ghost_y = pt.y - GHOST_H / 2;
        if !ghost_hwnd.is_invalid() {
            unsafe {
                let _ = SetWindowPos(ghost_hwnd, Some(HWND_TOPMOST),
                    ghost_x, ghost_y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        return;
    }

    let dx = (x - start_x).abs();
    let dy = (y - start_y).abs();

    // In-strip reorder: swap tabs live as the dragged tab crosses slot boundaries.
    let inside_strip = match s.tab_position {
        TabPosition::Top => y >= TOOLBAR_HEIGHT && y < TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
        TabPosition::Side => x >= 0 && x < side_tab_w() && y >= TOOLBAR_HEIGHT,
    };

    if inside_strip && (dx > 4 || dy > 4) {
        let tab_count = s.tabs.tabs.len();
        let new_idx = match s.tab_position {
            TabPosition::Top => {
                let i = x / TAB_WIDTH;
                (i.max(0) as usize).min(tab_count.saturating_sub(1))
            }
            TabPosition::Side => {
                let i = (y - TOOLBAR_HEIGHT) / SIDE_TAB_H;
                (i.max(0) as usize).min(tab_count.saturating_sub(1))
            }
        };
        if new_idx != tab_idx && new_idx < tab_count {
            s.tabs.tabs.swap(tab_idx, new_idx);
            if s.tabs.active == tab_idx {
                s.tabs.active = new_idx;
            } else if s.tabs.active == new_idx {
                s.tabs.active = tab_idx;
            }
            if let Some(d) = &mut s.drag {
                d.tab_idx = new_idx;
                d.reordering = true;
            }
            unsafe { InvalidateRect(Some(hwnd), None, false); }
        }
        return;
    }

    // Tear-off drag: only if we haven't already started an in-strip reorder.
    let outside_strip = !inside_strip;
    if !reordering && (dx > DRAG_THRESHOLD || dy > DRAG_THRESHOLD) && outside_strip {
        let title = s.tabs.tabs.get(tab_idx)
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "Tab".to_string());
        let mut pt = POINT::default();
        unsafe { let _ = GetCursorPos(&mut pt); }
        let ghost = unsafe { create_ghost_window(&title, pt) };
        if let Some(d) = &mut s.drag {
            d.dragging = true;
            d.ghost_hwnd = ghost;
        }
    }
}

// ---------------------------------------------------------------------------
// LButtonUp — complete the drag
// ---------------------------------------------------------------------------

fn handle_lbuttonup(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };

    // End side-tab resize first, persist the new width to settings.
    if s.side_resize_dragging {
        s.side_resize_dragging = false;
        unsafe { let _ = ReleaseCapture(); }
        let mut app_settings = settings::load();
        app_settings.tab_position = s.tab_position;
        app_settings.show_bookmark_bar = s.show_bookmark_bar;
        app_settings.side_tab_w = side_tab_w();
        app_settings.active_profile_id = None;
        settings::save(&app_settings);
        return;
    }

    let drag = match s.drag.take() {
        Some(d) => d,
        None => { unsafe { let _ = ReleaseCapture(); } return; }
    };

    unsafe { let _ = ReleaseCapture(); }

    if !drag.ghost_hwnd.is_invalid() {
        unsafe { let _ = DestroyWindow(drag.ghost_hwnd); }
    }

    if !drag.dragging { return; }

    let mut pt = POINT::default();
    unsafe { let _ = GetCursorPos(&mut pt); }

    let target_root = unsafe {
        let win_under = WindowFromPoint(pt);
        if win_under.is_invalid() || win_under == HWND::default() {
            HWND::default()
        } else {
            GetAncestor(win_under, GA_ROOT)
        }
    };

    let is_monster_browser = if !target_root.is_invalid() && target_root != hwnd {
        let mut class_buf = [0u16; 64];
        let len = unsafe { GetClassNameW(target_root, &mut class_buf) };
        if len > 0 {
            let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
            class_name == "MonsterBrowserWnd"
        } else { false }
    } else { false };

    if is_monster_browser {
        let tab_idx = drag.tab_idx;
        let s = unsafe { &mut *state_ptr };
        if tab_idx >= s.tabs.tabs.len() { return; }
        let tab = s.tabs.tabs.remove(tab_idx);
        if !s.tabs.tabs.is_empty() && s.tabs.active >= s.tabs.tabs.len() {
            s.tabs.active = s.tabs.tabs.len() - 1;
        }

        let target_ptr = unsafe { GetWindowLongPtrW(target_root, GWLP_USERDATA) as *mut WindowState };
        if target_ptr.is_null() {
            s.tabs.tabs.insert(tab_idx.min(s.tabs.tabs.len()), tab);
            return;
        }

        let ts = unsafe { &mut *target_ptr };
        if let Some(prev_tab) = ts.tabs.active_tab() {
            if let Some(ctrl) = &prev_tab.controller {
                unsafe { let _ = ctrl.SetIsVisible(false); }
            }
        }

        if let Some(ctrl) = &tab.controller {
            let mut target_rect = RECT::default();
            unsafe { let _ = GetClientRect(target_root, &mut target_rect); }
            let content = content_rect_for_state(ts, target_rect.right, target_rect.bottom);
            unsafe {
                let _ = ctrl.SetParentWindow(target_root);
                let _ = ctrl.SetBounds(content);
                let _ = ctrl.SetIsVisible(true);
            }
        }

        let new_idx = ts.tabs.tabs.len();
        ts.tabs.tabs.push(tab);
        ts.tabs.active = new_idx;
        unsafe { InvalidateRect(Some(target_root), None, true); }

        if s.tabs.tabs.is_empty() {
            unsafe { let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); }
        } else {
            if let Some(tab) = s.tabs.active_tab() {
                if let Some(ctrl) = &tab.controller {
                    unsafe { let _ = ctrl.SetIsVisible(true); }
                }
            }
            resize_active_webview(hwnd, s);
            unsafe { InvalidateRect(Some(hwnd), None, true); }
        }
    } else {
        let tab_idx = drag.tab_idx;
        tear_off_tab(hwnd, state_ptr, tab_idx);
    }
}

// ---------------------------------------------------------------------------
// Tab tear-off into new window
// ---------------------------------------------------------------------------

fn tear_off_tab(hwnd: HWND, state_ptr: *mut WindowState, tab_idx: usize) {
    unsafe {
        let s = &mut *state_ptr;
        if tab_idx >= s.tabs.tabs.len() { s.drag = None; return; }

        let tab = s.tabs.tabs.remove(tab_idx);
        if !s.tabs.tabs.is_empty() && s.tabs.active >= s.tabs.tabs.len() {
            s.tabs.active = s.tabs.tabs.len() - 1;
        }

        let env_clone = match &s.environment {
            Some(e) => e.clone(),
            None => {
                s.tabs.tabs.insert(tab_idx, tab);
                s.drag = None;
                return;
            }
        };

        let initial_url = tab.url.clone();
        let tab_title = tab.title.clone();
        let profiles_clone: Vec<crate::profiles::Profile> = s.profiles.clone();
        let active_profile_id = s.active_profile_id;
        let tab_position = s.tab_position;
        let policies_clone = s.policies.clone();

        let mut new_tabs = TabBar::new();
        new_tabs.tabs.push(tab);
        new_tabs.active = 0;

        let new_profile_dir = profiles::data_dir(&active_profile_id)
            .parent().map(|p| p.to_path_buf())
            .unwrap_or_else(|| profiles::data_dir(&active_profile_id));
        let new_bookmark_store = BookmarkStore::open(&new_profile_dir).ok();
        let new_show_bookmark_bar = s.show_bookmark_bar;

        let new_history_store = crate::history::HistoryStore::open(&new_profile_dir).ok();
        let new_state = Box::new(WindowState {
            toolbar: Toolbar::empty(),
            tabs: new_tabs,
            tab_position,
            environment: Some(env_clone),
            initial_url: initial_url.clone(),
            profiles: profiles_clone,
            active_profile_id,
            drag: None,
            recently_closed: Vec::new(),
            bookmarks: new_bookmark_store,
            history: new_history_store,
            show_bookmark_bar: new_show_bookmark_bar,
            is_incognito: false,
            incognito_data_dir: None,
            policies: policies_clone,
            pending_session: Some((vec![], 0)), // suppress start_new_tab in WM_CREATE — tab already present
            downloads: crate::downloads::DownloadManager::new(),
            autocomplete_hwnd: HWND::default(),
            downloads_panel_hwnd: HWND::default(),
            download_notice: None,
            spinner_frame: 0,
            favicon_cache: std::collections::HashMap::new(),
            favicon_fetch_requested: std::collections::HashSet::new(),
            side_resize_dragging: false,
            pending_permissions: std::collections::VecDeque::new(),
            permission_menu_open: false,
            hover_tab: None,
            find_bar_visible: false,
            find_bar_edit: HWND::default(),
            find_query: String::new(),
            zoom_memory: std::collections::HashMap::new(),
            permissions: None,
            loaded_extensions: Vec::new(),
            downloads_page_tab: None,
        });
        let new_state_ptr = Box::into_raw(new_state);

        let hinstance = match GetModuleHandleW(None) {
            Ok(h) => h,
            Err(_) => {
                let recovered_tab = Box::from_raw(new_state_ptr);
                let moved_tab = recovered_tab.tabs.tabs.into_iter().next();
                if let Some(t) = moved_tab {
                    s.tabs.tabs.insert(tab_idx.min(s.tabs.tabs.len()), t);
                }
                s.drag = None;
                return;
            }
        };

        let title_wide: Vec<u16> = format!("{} \u{2014} MonsterBrowser", tab_title)
            .encode_utf16().chain(std::iter::once(0)).collect();

        let new_hwnd = match CreateWindowExW(
            Default::default(), CLASS_NAME,
            PCWSTR::from_raw(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT, CW_USEDEFAULT, 1280, 800,
            None, None, Some(hinstance.into()), Some(new_state_ptr as *const _),
        ) {
            Ok(h) => h,
            Err(_) => {
                let recovered_tab = Box::from_raw(new_state_ptr);
                let moved_tab = recovered_tab.tabs.tabs.into_iter().next();
                if let Some(t) = moved_tab {
                    s.tabs.tabs.insert(tab_idx.min(s.tabs.tabs.len()), t);
                }
                s.drag = None;
                return;
            }
        };

        SetWindowLongPtrW(new_hwnd, GWLP_USERDATA, new_state_ptr as isize);

        {
            let ns = &mut *new_state_ptr;
            ns.toolbar = Toolbar::create(new_hwnd, 1280);
            if let Some(p) = ns.profiles.iter().find(|p| p.id == ns.active_profile_id) {
                ns.toolbar.set_profile_name(&p.name.clone());
                ns.toolbar.set_profile_color(p.color);
                let av = p.avatar_path.as_deref()
                    .map(|ap| ap.to_string())
                    .unwrap_or_else(|| avatar_path_for_profile(p.id)
                        .to_string_lossy().into_owned());
                if std::path::Path::new(&av).exists() {
                    ns.toolbar.set_avatar(Some(&av));
                }
            }
            if !initial_url.is_empty() {
                ns.toolbar.set_address(&initial_url);
            }
        }

        {
            let ns = &mut *new_state_ptr;
            if let Some(tab) = ns.tabs.tabs.first() {
                if let Some(ctrl) = &tab.controller {
                    let mut new_rect = RECT::default();
                    let _ = GetClientRect(new_hwnd, &mut new_rect);
                    let content_rect = content_rect_for_state(ns, new_rect.right, new_rect.bottom);
                    let _ = ctrl.SetParentWindow(new_hwnd);
                    let _ = ctrl.SetBounds(content_rect);
                    let _ = ctrl.SetIsVisible(true);
                }
            }
        }

        apply_mica(new_hwnd);
        ShowWindow(new_hwnd, SW_SHOW);
        SetTimer(Some(new_hwnd), TIMER_POLL, POLL_MS, None);

        s.drag = None;
        let _ = ReleaseCapture();

        if s.tabs.tabs.is_empty() {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        } else {
            if let Some(tab) = s.tabs.active_tab() {
                if let Some(ctrl) = &tab.controller {
                    let _ = ctrl.SetIsVisible(true);
                }
            }
            resize_active_webview(hwnd, s);
            InvalidateRect(Some(hwnd), None, true);
        }
    }
}

// ---------------------------------------------------------------------------
// WebView2 bounds helpers
// ---------------------------------------------------------------------------

fn content_top(state: &WindowState) -> i32 {
    let find_h = if state.find_bar_visible { FIND_BAR_H } else { 0 };
    TOOLBAR_HEIGHT + TAB_BAR_HEIGHT + BOOKMARK_BAR_HEIGHT + find_h
}

fn content_rect_for_state(state: &WindowState, client_w: i32, client_h: i32) -> RECT {
    let find_h = if state.find_bar_visible { FIND_BAR_H } else { 0 };
    match state.tab_position {
        TabPosition::Top => RECT {
            left: 0,
            top: content_top(state),
            right: client_w,
            bottom: client_h,
        },
        TabPosition::Side => RECT {
            left: side_tab_w(),
            top: TOOLBAR_HEIGHT + BOOKMARK_BAR_HEIGHT + find_h,
            right: client_w,
            bottom: client_h,
        },
    }
}

fn resize_active_webview(hwnd: HWND, state: &mut WindowState) {
    let mut rect = RECT::default();
    unsafe { let _ = GetClientRect(hwnd, &mut rect); }
    resize_active_webview_dims(state, rect.right, rect.bottom);
}

fn resize_active_webview_dims(state: &mut WindowState, w: i32, h: i32) {
    if let Some(tab) = state.tabs.active_tab() {
        if let Some(ctrl) = &tab.controller {
            let bounds = content_rect_for_state(state, w, h);
            unsafe { let _ = ctrl.SetBounds(bounds); }
        }
    }
}

// ---------------------------------------------------------------------------
// WebView2 init
// ---------------------------------------------------------------------------

/// Open a URL in a new tab without switching to it (middle-click / background open).
fn open_tab_background(hwnd: HWND, state_ptr: *mut WindowState, url: String) {
    let s = unsafe { &mut *state_ptr };
    let tab_idx = s.tabs.new_tab_background(&url);
    unsafe { InvalidateRect(Some(hwnd), None, false); }
    if let Some(env) = s.environment.clone() {
        create_controller_for_tab(hwnd, state_ptr, tab_idx, url, env);
    } else {
        start_webview_init_with_env(hwnd, state_ptr, tab_idx, url);
    }
}

fn start_new_tab(hwnd: HWND, state_ptr: *mut WindowState, url: Option<String>) {
    let s = unsafe { &mut *state_ptr };
    let tab_url = url.unwrap_or_else(|| s.initial_url.clone());
    let tab_idx = s.tabs.new_tab(&tab_url);
    // smoke: case "new-tab-on-ctrl-t" asserts on this line.
    crate::log::dbg_log(&format!("start_new_tab: tab_count={} active={}", s.tabs.tabs.len(), s.tabs.active));

    for (i, tab) in s.tabs.tabs.iter().enumerate() {
        if i != tab_idx {
            if let Some(ctrl) = &tab.controller {
                unsafe { let _ = ctrl.SetIsVisible(false); }
            }
        }
    }

    unsafe { InvalidateRect(Some(hwnd), None, true); }

    // Focus the address bar and select all text so the user can type a URL immediately
    unsafe {
        let _ = SetFocus(Some(s.toolbar.hwnd_address));
        let _ = SendMessageW(s.toolbar.hwnd_address, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1isize)));
    }

    if let Some(env) = s.environment.clone() {
        create_controller_for_tab(hwnd, state_ptr, tab_idx, tab_url, env);
    } else {
        start_webview_init_with_env(hwnd, state_ptr, tab_idx, tab_url);
    }
}

fn start_webview_init_with_env(
    hwnd: HWND,
    state_ptr: *mut WindowState,
    tab_idx: usize,
    tab_url: String,
) {
    let data_dir = {
        let s = unsafe { &*state_ptr };
        if let Some(ref d) = s.incognito_data_dir {
            d.to_string_lossy().into_owned()
        } else {
            profiles::data_dir(&s.active_profile_id)
                .to_string_lossy()
                .into_owned()
        }
    };
    let data_wide: Vec<u16> = data_dir.encode_utf16().chain(std::iter::once(0)).collect();

    let env_handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |_hr, env: Option<ICoreWebView2Environment>| {
            let env = match env {
                Some(e) => e,
                None => return Ok(()),
            };

            let sp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState };
            if !sp.is_null() {
                let s = unsafe { &mut *sp };
                s.environment = Some(env.clone());
            }

            create_controller_for_tab(hwnd, state_ptr, tab_idx, tab_url.clone(), env);
            Ok(())
        },
    ));

    // Build environment options with browser extensions enabled.
    let env_opts = webview2_com::CoreWebView2EnvironmentOptions::default();
    unsafe { env_opts.set_are_browser_extensions_enabled(true) };
    let env_opts_com: ICoreWebView2EnvironmentOptions = env_opts.into();

    unsafe {
        let _ = CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR::from_raw(data_wide.as_ptr()),
            &env_opts_com,
            &env_handler,
        );
    }
}

fn create_controller_for_tab(
    hwnd: HWND,
    state_ptr: *mut WindowState,
    tab_idx: usize,
    tab_url: String,
    env: ICoreWebView2Environment,
) {
    let ctrl_handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |_hr, controller: Option<ICoreWebView2Controller>| {
            let controller = match controller {
                Some(c) => c,
                None => return Ok(()),
            };
            let webview = unsafe { controller.CoreWebView2()? };

            let sp = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState };
            if sp.is_null() { return Ok(()); }
            let s = unsafe { &mut *sp };

            if tab_idx >= s.tabs.tabs.len() {
                unsafe { let _ = controller.Close(); }
                return Ok(());
            }

            let mut rect = RECT::default();
            unsafe { let _ = GetClientRect(hwnd, &mut rect); }

            let is_active = s.tabs.active == tab_idx;
            let bounds = content_rect_for_state(s, rect.right, rect.bottom);
            unsafe { let _ = controller.SetBounds(bounds); }

            // Register per-document script BEFORE the first navigation so it fires
            // for the very first page load (and all subsequent ones, including sub-frames).
            // Placing this after navigate_webview is too late: AddScriptToExecuteOnDocumentCreated
            // only applies to future document creations, so the first page would miss it.
            {
                let cws_all_frames = r#"
(function(){
    // Capture webview reference NOW, before any page script can override window.chrome
    var _wv = null;
    try { if(window.chrome && window.chrome.webview) _wv = window.chrome.webview; } catch(e){}
    if(!_wv) try { _wv = window.top.chrome.webview; } catch(e){}

    console.log('[MB] init frame=' + location.href.substring(0,100) + ' wv=' + !!_wv);

    function getExtId(){
        var m = location.href.match(/\/detail\/[^\/]+\/([a-z]{32})/);
        if(m) return m[1];
        try { m = window.top.location.href.match(/\/detail\/[^\/]+\/([a-z]{32})/); if(m) return m[1]; } catch(e){}
        return null;
    }
    function doInstall(id){
        console.log('[MB] doInstall id=' + id + ' wv=' + !!_wv);
        try {
            if(_wv) _wv.postMessage(JSON.stringify({type:'install_ext',id:id}));
            else     window.chrome.webview.postMessage(JSON.stringify({type:'install_ext',id:id}));
            console.log('[MB] postMessage sent OK');
        } catch(e) {
            console.log('[MB] postMessage ERROR:', String(e));
        }
    }
    if(window.chrome && !window.chrome.webstore){
        window.chrome.webstore = {
            install: function(url, ok, fail){
                var id = getExtId();
                console.log('[MB] chrome.webstore.install called, id=' + id);
                if(id){ doInstall(id); if(ok) setTimeout(ok, 500); }
                else if(fail) fail('no ext id');
            }
        };
    }
    function isAddLike(el){
        if(!el || !el.tagName) return false;
        var txt = (el.textContent || el.innerText || '').toLowerCase().substring(0, 80);
        var lbl = (el.getAttribute ? (el.getAttribute('aria-label') || '') : '').toLowerCase();
        var c = txt + ' ' + lbl;
        if(/remove|ta bort|entfernen|supprimer|eliminar|cancel|avbryt|abbrechen|annuler|cancelar/.test(c)) return false;
        return c.indexOf('add to')>=0 || c.indexOf('install')>=0
            || c.indexOf('lägg till')>=0 || c.indexOf('hinzufügen')>=0
            || c.indexOf('ajouter')>=0   || c.indexOf('aggiungi')>=0
            || c.indexOf('añadir')>=0    || c.indexOf('agregar')>=0
            || c.indexOf('adicionar')>=0 || c.indexOf('toevoegen')>=0
            || c.indexOf('追加')>=0      || c.indexOf('添加')>=0 || c.indexOf('추가')>=0;
    }
    if(!window.__mbCwsInstalled){
        window.__mbCwsInstalled = true;
        document.addEventListener('click', function(e){
            var id = getExtId();
            var path = e.composedPath ? e.composedPath() : (e.target ? [e.target] : []);
            var firstTag = path[0] && path[0].tagName ? path[0].tagName : '?';
            console.log('[MB] click firstTag=' + firstTag + ' id=' + id);
            if(!id) return;
            for(var i = 0; i < Math.min(path.length, 12); i++){
                var el = path[i];
                if(!el || !el.tagName) continue;
                var role = el.getAttribute ? (el.getAttribute('role') || '') : '';
                if(el.tagName === 'BUTTON' || role === 'button' || el.tagName === 'A'){
                    console.log('[MB] button candidate tag=' + el.tagName + ' text=' + (el.textContent||'').substring(0,40));
                    if(isAddLike(el)){
                        e.preventDefault();
                        e.stopImmediatePropagation();
                        doInstall(id);
                        return;
                    }
                    break;
                }
            }
        }, true);
    }
})();
"#;
                let wide: Vec<u16> = cws_all_frames.encode_utf16().chain(std::iter::once(0)).collect();
                let h = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(())));
                unsafe { let _ = webview.AddScriptToExecuteOnDocumentCreated(
                    windows::core::PCWSTR::from_raw(wide.as_ptr()), &h,
                ); }
            }

            // Navigate before hiding so WebView2 receives the request while
            // the controller is still in its default (visible) state.
            // Setting IsVisible(false) afterwards only suppresses rendering —
            // the page continues to load in the background.
            // Mark navigated=true so select_tab knows not to re-navigate when
            // this tab is first shown (background tab was already kicked off).
            navigate_webview(&webview, &tab_url);
            s.tabs.tabs[tab_idx].navigated = true;
            unsafe { let _ = controller.SetIsVisible(is_active); }

            // Register AcceleratorKeyPressed handler — intercept browser hotkeys before
            // WebView2 swallows them. This fires synchronously on every key-down in the
            // WebView and is the ONLY reliable way to capture Ctrl+T/W/D etc. when the
            // web content has focus.
            let hwnd_ak = hwnd;
            let ak_handler = AcceleratorKeyPressedEventHandler::create(Box::new(
                move |_ctrl: Option<ICoreWebView2Controller>,
                      args: Option<ICoreWebView2AcceleratorKeyPressedEventArgs>| {
                    if let Some(args) = args {
                        unsafe {
                            let mut kind = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_KEY_EVENT_KIND(0);
                            let _ = args.KeyEventKind(&mut kind);
                            // Only handle key-down (0) and system-key-down (2)
                            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                                && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                            {
                                return Ok(());
                            }
                            let mut vk = 0u32;
                            let _ = args.VirtualKey(&mut vk);
                            let ctrl = (GetKeyState(VK_CONTROL as i32) & 0x8000u16 as i16) != 0;
                            let alt  = (GetKeyState(0x12i32)           & 0x8000u16 as i16) != 0;
                            let is_hotkey = match vk {
                                0x74 | 0x7B | 0x1B => true,           // F5, F12, Esc
                                0x54 | 0x57 | 0x52 | 0x4E | 0x4C
                                | 0x44 | 0x42 | 0x4F | 0x09 | 0x30 if ctrl => true, // T,W,R,N,L,D,B,O,Tab,0
                                0x4A | 0x50 if ctrl => true,           // Ctrl+J, Ctrl+P
                                0xBB | 0xBD if ctrl => true,           // Ctrl+=/-
                                0x31..=0x39 if ctrl => true,           // Ctrl+1-9
                                0x25 | 0x27 if alt  => true,           // Alt+Left/Right
                                _ => false,
                            };
                            if is_hotkey {
                                let _ = args.SetHandled(true);
                                let mut lp = 0i32;
                                let _ = args.KeyEventLParam(&mut lp);
                                let _ = PostMessageW(
                                    Some(hwnd_ak),
                                    WM_KEYDOWN,
                                    WPARAM(vk as usize),
                                    LPARAM(lp as isize),
                                );
                            }
                        }
                    }
                    Ok(())
                },
            ));
            unsafe { let _ = controller.add_AcceleratorKeyPressed(&ak_handler, &mut 0i64); }

            // Register NewWindowRequested handler — middle-click / Ctrl+click opens new tab
            let hwnd_nw = hwnd;
            let nw_handler = NewWindowRequestedEventHandler::create(Box::new(
                move |_sender, args: Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2NewWindowRequestedEventArgs>| {
                    if let Some(args) = args {
                        unsafe {
                            let _ = args.SetHandled(true);
                            let mut uri_ptr = windows::core::PWSTR::null();
                            if args.Uri(&mut uri_ptr as *mut _).is_ok() {
                                let uri = pwstr_to_string(uri_ptr);
                                if !uri.is_empty() {
                                    let url_box: Box<String> = Box::new(uri);
                                    let url_raw = Box::into_raw(url_box);
                                    let _ = PostMessageW(Some(hwnd_nw), WM_NEW_TAB_URL, WPARAM(url_raw as usize), LPARAM(0));
                                }
                            }
                        }
                    }
                    Ok(())
                }
            ));
            unsafe { let _ = webview.add_NewWindowRequested(&nw_handler, &mut 0i64); }

            // Register NavigationStarting handler — intercept monsterbrowser:// URLs and CRX downloads
            let hwnd_ns = hwnd;
            let profile_id_ns = s.active_profile_id;
            let tab_idx_ns = tab_idx;
            let ns_handler = NavigationStartingEventHandler::create(Box::new(
                move |_sender, args: Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2NavigationStartingEventArgs>| {
                    // Signal UI thread that navigation started
                    unsafe { let _ = PostMessageW(Some(hwnd_ns), WM_NAV_STARTED, WPARAM(tab_idx_ns), LPARAM(0)); }
                    if let Some(args) = args {
                        unsafe {
                            let mut uri_ptr = windows::core::PWSTR::null();
                            if args.Uri(&mut uri_ptr as *mut _).is_ok() {
                                let uri = pwstr_to_string(uri_ptr);
                                if uri.starts_with("monsterbrowser://") {
                                    let _ = args.SetCancel(true);
                                    let action = uri.trim_start_matches("monsterbrowser://").to_string();
                                    let action_box: Box<String> = Box::new(action);
                                    let action_raw = Box::into_raw(action_box);
                                    let _ = PostMessageW(Some(hwnd_ns), WM_SETTINGS_ACTION, WPARAM(action_raw as usize), LPARAM(0));
                                } else if uri.contains("/service/update2/crx") || uri.ends_with(".crx") {
                                    // Cancel CRX navigation — the JS WebMessageReceived handler is the
                                    // canonical install path and already uses INSTALLING_EXTS to deduplicate.
                                    // We cancel the navigation here to prevent WebView2 from also trying
                                    // to download it, but we do NOT spawn a second install thread.
                                    let _ = args.SetCancel(true);
                                }
                            }
                        }
                    }
                    Ok(())
                }
            ));
            unsafe { let _ = webview.add_NavigationStarting(&ns_handler, &mut 0i64); }

            // Register WebMessageReceived handler — receives messages from JS
            let profile_id_msg = s.active_profile_id;
            let hwnd_msg = hwnd;
            let msg_handler = WebMessageReceivedEventHandler::create(Box::new(
                move |_sender, args: Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2WebMessageReceivedEventArgs>| {
                    if let Some(args) = args {
                        unsafe {
                            let mut json_ptr = windows::core::PWSTR::null();
                            if args.WebMessageAsJson(&mut json_ptr).is_ok() {
                                let raw = pwstr_to_string(json_ptr);
                                // WebMessageAsJson double-encodes string messages: the whole
                                // object arrives wrapped in outer JSON string quotes with inner
                                // quotes escaped as \". Decode one layer so our checks work.
                                let json_owned: String;
                                let json: &str = if raw.starts_with('"') {
                                    match serde_json::from_str::<String>(&raw) {
                                        Ok(s) => { json_owned = s; &json_owned }
                                        Err(_) => &raw,
                                    }
                                } else {
                                    &raw
                                };
                                if json.contains("\"avatar\"") {
                                    if let Some(url) = extract_json_string(json, "url") {
                                        let profile_id_copy = profile_id_msg;
                                        let hwnd_raw = hwnd_msg.0 as isize;
                                        std::thread::spawn(move || {
                                            download_avatar(profile_id_copy, &url, hwnd_raw);
                                        });
                                    }
                                } else if json.contains("\"install_ext\"") {
                                    if let Some(ext_id) = extract_json_string(&json, "id") {
                                        // Guard: skip if this extension ID is already being installed.
                                        let already = {
                                            let set = INSTALLING_EXTS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
                                            let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
                                            !guard.insert(ext_id.clone())
                                        };
                                        if !already {
                                            let hwnd_raw = hwnd_msg.0 as isize;
                                            let profile_id_copy = profile_id_msg;
                                            std::thread::spawn(move || {
                                                let ext_base = crate::profiles::data_dir(&profile_id_copy)
                                                    .parent()
                                                    .map(|p| p.join("extensions"))
                                                    .unwrap_or_else(|| std::path::PathBuf::from("extensions"));
                                                let result = ext::download_and_unpack_crx(&ext_id, &ext_base);
                                                // Always remove from in-flight set, success or failure.
                                                {
                                                    let set = INSTALLING_EXTS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
                                                    let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
                                                    guard.remove(&ext_id);
                                                }
                                                match result {
                                                    Ok(folder) => {
                                                        let s = folder.to_string_lossy().into_owned();
                                                        let b: Box<String> = Box::new(s);
                                                        let hwnd_t = HWND(hwnd_raw as *mut _);
                                                        let _ = unsafe { PostMessageW(Some(hwnd_t), WM_INSTALL_EXT, WPARAM(Box::into_raw(b) as usize), LPARAM(0)) };
                                                    }
                                                    Err(e) => {
                                                        let msg: Vec<u16> = format!("Extension download failed:\n{}", e)
                                                            .encode_utf16().chain(std::iter::once(0)).collect();
                                                        let cap: Vec<u16> = "Extension Error"
                                                            .encode_utf16().chain(std::iter::once(0)).collect();
                                                        unsafe {
                                                            windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                                                                Some(HWND(hwnd_raw as *mut _)),
                                                                windows::core::PCWSTR::from_raw(msg.as_ptr()),
                                                                windows::core::PCWSTR::from_raw(cap.as_ptr()),
                                                                windows::Win32::UI::WindowsAndMessaging::MB_OK
                                                                    | windows::Win32::UI::WindowsAndMessaging::MB_ICONWARNING,
                                                            );
                                                        }
                                                    }
                                                }
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Ok(())
                }
            ));
            unsafe { let _ = webview.add_WebMessageReceived(&msg_handler, &mut 0i64); }

            // Register NavigationCompleted handler — check success, inject JS, show error page
            let wv_for_nav = webview.clone();
            let hwnd_nav = hwnd;
            let tab_idx_nav = tab_idx;
            let nav_handler = NavigationCompletedEventHandler::create(Box::new(
                move |_sender, args: Option<ICoreWebView2NavigationCompletedEventArgs>| {
                    // Check navigation success via WebErrorStatus (0 = no error = success)
                    let (nav_ok, error_status) = args.as_ref().map(|a| {
                        let mut status = COREWEBVIEW2_WEB_ERROR_STATUS(0);
                        if unsafe { a.WebErrorStatus(&mut status) }.is_ok() {
                            (status.0 == 0, status.0)
                        } else { (true, 0i32) }
                    }).unwrap_or((true, 0i32));

                    // Signal UI thread nav is done
                    unsafe { let _ = PostMessageW(Some(hwnd_nav), WM_NAV_DONE, WPARAM(tab_idx_nav), LPARAM(if nav_ok { 1 } else { 0 })); }

                    // On failure, try HTTP fallback for HTTPS connection errors, else show error page.
                    if !nav_ok {
                        // 14 = OperationCanceled, 9 = ConnectionAborted. Both fire when
                        // WebView2 cancels the originating navigation because the response
                        // turned into a download (Content-Disposition: attachment, etc.).
                        // The DownloadStarting handler is taking over — leave the page intact.
                        if error_status == 14 || error_status == 9 { return Ok(()); }

                        let mut src_ptr2 = windows::core::PWSTR::null();
                        let url2 = if unsafe { wv_for_nav.Source(&mut src_ptr2) }.is_ok() {
                            pwstr_to_string(src_ptr2)
                        } else { String::new() };
                        // Certificate errors (1-5) should NOT fall back silently; show error page.
                        let is_cert_error = matches!(error_status, 1i32 | 2 | 3 | 4 | 5);
                        if url2.starts_with("https://") && !is_cert_error {
                            // Connection-level failure on HTTPS — retry with HTTP.
                            let http_url = format!("http://{}", &url2["https://".len()..]);
                            let wide: Vec<u16> = http_url.encode_utf16().chain(std::iter::once(0)).collect();
                            unsafe { let _ = wv_for_nav.Navigate(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
                            return Ok(());
                        }
                        if !url2.is_empty() && !url2.starts_with("about:") {
                            // smoke: case "nav-error-page" asserts on this line.
                            crate::log::dbg_log(&format!("nav_error_html: shown for url={}", url2));
                            let html = nav_error_html();
                            let html_wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                            unsafe { let _ = wv_for_nav.NavigateToString(windows::core::PCWSTR::from_raw(html_wide.as_ptr())); }
                        }
                        return Ok(());
                    }

                    let mut src_ptr = windows::core::PWSTR::null();
                    if unsafe { wv_for_nav.Source(&mut src_ptr) }.is_ok() {
                        let url = pwstr_to_string(src_ptr);
                        let is_google = url.contains(".google.com")
                            || url.contains("accounts.google.com")
                            || url.contains("gmail.com")
                            || url.contains("youtube.com");
                        let is_webstore = url.contains("chromewebstore.google.com")
                            || url.contains("chrome.google.com/webstore");
                        if is_google {
                            let js = r#"
(function(){
    var img = document.querySelector('img[src*="googleusercontent.com/a/"]');
    if(!img) img = document.querySelector('[aria-label*="Account"] img, [data-email] img');
    if(!img) {
        var all = document.querySelectorAll('img');
        for(var i=0;i<all.length;i++){
            if(all[i].src && all[i].src.indexOf('googleusercontent.com')>=0 && all[i].naturalWidth>=24){
                img = all[i]; break;
            }
        }
    }
    if(img && img.src) {
        window.chrome.webview.postMessage(JSON.stringify({type:'avatar',url:img.src}));
    }
})();
"#;
                            let js_wide: Vec<u16> = js.encode_utf16().chain(std::iter::once(0)).collect();
                            unsafe {
                                let _ = wv_for_nav.ExecuteScript(
                                    windows::core::PCWSTR::from_raw(js_wide.as_ptr()),
                                    None,
                                );
                            }
                        }
                        if is_webstore {
                            // Intercept "Add to Chrome" / "Add to browser" button clicks
                            // and extract the extension ID for native CRX download + install.
                            // Uses text-content matching (robust against class name churn) plus
                            // a periodic poll to handle CWS's SPA navigation.
                            let js = r#"
(function(){
    function getExtId(){
        var m = location.href.match(/\/detail\/[^\/]+\/([a-z]{32})/);
        return m ? m[1] : null;
    }
    function doInstall(id){
        window.chrome.webview.postMessage(JSON.stringify({type:'install_ext',id:id}));
    }

    // Polyfill chrome.webstore.install so the CWS can trigger installs via its own API.
    if(window.chrome && !window.chrome.webstore){
        window.chrome.webstore = {
            install: function(url, onSuccess, onFailure){
                var id = getExtId();
                if(id){ doInstall(id); if(onSuccess) setTimeout(onSuccess, 500); }
                else if(onFailure) onFailure('no extension id');
            }
        };
    }

    // Checks whether an element looks like an "Add to Chrome / install" button.
    // Kept deliberately broad; the real guard is being on a /detail/ page.
    function isAddLike(el){
        if(!el || !el.tagName) return false;
        var txt = ((el.textContent || el.innerText || '')).toLowerCase().substring(0, 80);
        var lbl = (el.getAttribute ? (el.getAttribute('aria-label') || '') : '').toLowerCase();
        var combined = txt + ' ' + lbl;
        // Skip remove / cancel / manage buttons
        if(/remove|ta bort|entfernen|supprimer|eliminar|cancel|avbryt|abbrechen|annuler|cancelar/.test(combined)) return false;
        return combined.indexOf('add to') >= 0
            || combined.indexOf('install') >= 0
            || combined.indexOf('lägg till') >= 0
            || combined.indexOf('hinzufügen') >= 0
            || combined.indexOf('ajouter') >= 0
            || combined.indexOf('aggiungi') >= 0
            || combined.indexOf('añadir') >= 0
            || combined.indexOf('agregar') >= 0
            || combined.indexOf('adicionar') >= 0
            || combined.indexOf('toevoegen') >= 0
            || combined.indexOf('追加') >= 0
            || combined.indexOf('添加') >= 0
            || combined.indexOf('추가') >= 0;
    }

    // Use a document-level capture listener so we catch clicks even inside
    // Shadow DOM (the CWS uses Web Components / Lit). composedPath() returns
    // the full event path including elements inside shadow roots.
    if(!window.__mbClickInstalled){
        window.__mbClickInstalled = true;
        document.addEventListener('click', function(e){
            var id = getExtId();
            if(!id) return; // not on an extension detail page
            var path = e.composedPath ? e.composedPath() : (e.target ? [e.target] : []);
            for(var i = 0; i < Math.min(path.length, 12); i++){
                var el = path[i];
                if(!el || !el.tagName) continue;
                var tag = el.tagName;
                var role = el.getAttribute ? (el.getAttribute('role') || '') : '';
                // Only act when a button-like element is in the click path
                if(tag === 'BUTTON' || role === 'button' || tag === 'A'){
                    if(isAddLike(el)){
                        e.preventDefault();
                        e.stopImmediatePropagation();
                        doInstall(id);
                        return;
                    }
                    break; // found a button but it didn't match — stop looking
                }
            }
        }, true); // capture phase
    }
})();
"#;
                            let js_wide: Vec<u16> = js.encode_utf16().chain(std::iter::once(0)).collect();
                            unsafe {
                                let _ = wv_for_nav.ExecuteScript(
                                    windows::core::PCWSTR::from_raw(js_wide.as_ptr()),
                                    None,
                                );
                            }
                        }
                    }
                    Ok(())
                }
            ));
            unsafe { let _ = webview.add_NavigationCompleted(&nav_handler, &mut 0i64); }

            // Register download handler — intercept CRX extension downloads; save others to Downloads.
            let hwnd_dl = hwnd;
            let profile_id_dl = s.active_profile_id;
            let dl_handler = DownloadStartingEventHandler::create(Box::new(
                move |_sender, args: Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadStartingEventArgs>| {
                    if let Some(args) = args {
                        unsafe {
                            // Always mark the download as handled so WebView2 never tries to
                            // navigate to the download URL itself (which shows "Can't reach page").
                            let _ = args.SetHandled(true);
                            if let Ok(op) = args.DownloadOperation() {
                                // Check the download URI first to detect CRX installs.
                                let mut uri_ptr = windows::core::PWSTR::null();
                                let dl_uri = if op.Uri(&mut uri_ptr).is_ok() {
                                    pwstr_to_string(uri_ptr)
                                } else {
                                    String::new()
                                };

                                // Also check suggested filename via ResultFilePath (it holds the
                                // suggested name before we override it).
                                let mut fname_ptr = windows::core::PWSTR::null();
                                let filename = if op.ResultFilePath(&mut fname_ptr).is_ok() {
                                    pwstr_to_string(fname_ptr)
                                } else {
                                    String::new()
                                };
                                let fname_only = std::path::Path::new(&filename)
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_default();

                                // Detect CRX downloads by URL pattern or file extension.
                                let is_crx = dl_uri.contains("/service/update2/crx")
                                    || dl_uri.ends_with(".crx")
                                    || fname_only.ends_with(".crx");

                                if is_crx {
                                    // Cancel the WebView2 download — we handle CRX installs natively.
                                    let _ = args.SetCancel(true);
                                    let _ = args.SetHandled(true);

                                    // Extract extension ID from the URL and trigger our pipeline,
                                    // but only if not already being installed via the JS path.
                                    if let Some(ext_id) = extract_crx_ext_id(&dl_uri) {
                                        let already = {
                                            let set = INSTALLING_EXTS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
                                            let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
                                            !guard.insert(ext_id.clone())
                                        };
                                        if !already {
                                            let hwnd_raw = hwnd_dl.0 as isize;
                                            let pid = profile_id_dl;
                                            std::thread::spawn(move || {
                                                let ext_base = crate::profiles::data_dir(&pid)
                                                    .parent()
                                                    .map(|p| p.join("extensions"))
                                                    .unwrap_or_else(|| std::path::PathBuf::from("extensions"));
                                                let result = ext::download_and_unpack_crx(&ext_id, &ext_base);
                                                {
                                                    let set = INSTALLING_EXTS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
                                                    let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
                                                    guard.remove(&ext_id);
                                                }
                                                if let Ok(folder) = result {
                                                    let s = folder.to_string_lossy().into_owned();
                                                    let b: Box<String> = Box::new(s);
                                                    let _ = PostMessageW(Some(HWND(hwnd_raw as *mut _)), WM_INSTALL_EXT, WPARAM(Box::into_raw(b) as usize), LPARAM(0));
                                                }
                                            });
                                        }
                                    }
                                } else {
                                    // Normal download: redirect to user's Downloads folder.
                                    let fname_final = if fname_only.is_empty() {
                                        "download".to_string()
                                    } else {
                                        fname_only.clone()
                                    };
                                    let downloads = std::env::var("USERPROFILE")
                                        .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                                        .unwrap_or_else(|_| std::path::PathBuf::from("."));
                                    let dest = downloads.join(&fname_final);
                                    let dest_str = dest.to_string_lossy().into_owned();
                                    let dest_wide: Vec<u16> = dest_str.encode_utf16().chain(std::iter::once(0)).collect();
                                    let _ = args.SetResultFilePath(windows::core::PCWSTR::from_raw(dest_wide.as_ptr()));

                                    // Assign a pre-computed ID so progress callbacks can reference it.
                                    let dl_id = DL_NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                    let hwnd_t = hwnd_dl;
                                    // Stash the operation so WM_DL_PAUSE/RESUME can reach it.
                                    DOWNLOAD_OPS.with(|m| { m.borrow_mut().insert(dl_id, op.clone()); });

                                    // BytesReceivedChanged — fires frequently as data arrives.
                                    let bytes_handler = BytesReceivedChangedEventHandler::create(Box::new(
                                        move |sender: Option<ICoreWebView2DownloadOperation>, _| {
                                            // Check cancel flag before updating progress.
                                            let should_cancel = CANCEL_PENDING
                                                .get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
                                                .lock().ok()
                                                .map(|g| g.contains(&dl_id))
                                                .unwrap_or(false);
                                            if should_cancel {
                                                if let Some(op) = &sender {
                                                    unsafe { let _ = op.Cancel(); }
                                                }
                                                CANCEL_PENDING.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
                                                    .lock().ok().map(|mut g| g.remove(&dl_id));
                                                return Ok(());
                                            }
                                            if let Some(op) = sender {
                                                let mut bytes = 0i64;
                                                let mut total = 0i64;
                                                unsafe { let _ = op.BytesReceived(&mut bytes); }
                                                unsafe { let _ = op.TotalBytesToReceive(&mut total); }
                                                let b: Box<(usize, u64, u64)> = Box::new((dl_id, bytes.max(0) as u64, total.max(0) as u64));
                                                unsafe { let _ = PostMessageW(Some(hwnd_t), WM_DOWNLOAD_PROGRESS, WPARAM(Box::into_raw(b) as usize), LPARAM(0)); }
                                            }
                                            Ok(())
                                        }
                                    ));
                                    let _ = op.add_BytesReceivedChanged(&bytes_handler, &mut 0i64);

                                    // StateChanged — fires when download completes, fails, pauses,
                                    // resumes, or is cancelled.
                                    let state_handler = StateChangedEventHandler::create(Box::new(
                                        move |sender: Option<ICoreWebView2DownloadOperation>, _| {
                                            if let Some(op) = sender {
                                                let mut state = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_DOWNLOAD_STATE(0);
                                                unsafe { let _ = op.State(&mut state); }
                                                let wm = if state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                                                    Some(WM_DOWNLOAD_COMPLETE)
                                                } else if state == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                                                    // Distinguish UserPaused from actual failure.
                                                    let mut reason = webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON(0);
                                                    unsafe { let _ = op.InterruptReason(&mut reason); }
                                                    // 1 = UserPaused, 40 = UserCanceled.
                                                    if reason.0 == 1 { Some(WM_DL_PAUSED) }
                                                    else { Some(WM_DOWNLOAD_FAILED) }
                                                } else if state == webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_DOWNLOAD_STATE(0) /* InProgress */ {
                                                    // Resumed from pause. Let the wndproc flip state back.
                                                    Some(WM_DL_RESUMED)
                                                } else {
                                                    None
                                                };
                                                if let Some(m) = wm {
                                                    let b: Box<usize> = Box::new(dl_id);
                                                    unsafe { let _ = PostMessageW(Some(hwnd_t), m, WPARAM(Box::into_raw(b) as usize), LPARAM(0)); }
                                                }
                                            }
                                            Ok(())
                                        }
                                    ));
                                    let _ = op.add_StateChanged(&state_handler, &mut 0i64);

                                    // Notify UI thread: new download started (id, filename, url).
                                    let b: Box<(usize, String, String)> = Box::new((dl_id, fname_final, dl_uri.clone()));
                                    let _ = PostMessageW(Some(hwnd_dl), WM_DOWNLOAD_NOTIFY, WPARAM(Box::into_raw(b) as usize), LPARAM(0));
                                }
                            }
                        }
                    }
                    Ok(())
                }
            ));
            unsafe {
                if let Ok(wv4) = webview.cast::<ICoreWebView2_4>() {
                    let _ = wv4.add_DownloadStarting(&dl_handler, &mut 0i64);
                }
            }

            // Context menu — suppress default, show custom Win32 popup
            let hwnd_cm = hwnd;
            let cm_handler = ContextMenuRequestedEventHandler::create(Box::new(
                move |_sender, args: Option<ICoreWebView2ContextMenuRequestedEventArgs>| {
                    if let Some(args) = args {
                        unsafe {
                            let _ = args.SetHandled(true);
                            let link_uri: Option<String> = args.ContextMenuTarget().ok().and_then(|target| {
                                let mut has_link = windows::core::BOOL(0);
                                if target.HasLinkUri(&mut has_link).is_ok() && has_link.as_bool() {
                                    let mut uri_ptr = windows::core::PWSTR::null();
                                    if target.LinkUri(&mut uri_ptr).is_ok() {
                                        Some(pwstr_to_string(uri_ptr))
                                    } else { None }
                                } else { None }
                            });
                            let b: Box<Option<String>> = Box::new(link_uri);
                            let _ = PostMessageW(Some(hwnd_cm), WM_SHOW_CONTEXT_MENU, WPARAM(Box::into_raw(b) as usize), LPARAM(0));
                        }
                    }
                    Ok(())
                }
            ));
            unsafe {
                if let Ok(wv11) = webview.cast::<ICoreWebView2_11>() {
                    let _ = wv11.add_ContextMenuRequested(&cm_handler, &mut 0i64);
                }
            }

            // Register PermissionRequested handler — check store first, else ask user
            let hwnd_perm = hwnd;
            let perm_handler = PermissionRequestedEventHandler::create(Box::new(
                move |_sender, args: Option<ICoreWebView2PermissionRequestedEventArgs>| {
                    if let Some(args) = args {
                        unsafe {
                            let mut kind = COREWEBVIEW2_PERMISSION_KIND(0);
                            let _ = args.PermissionKind(&mut kind);
                            let mut uri_ptr = windows::core::PWSTR::null();
                            let _ = args.Uri(&mut uri_ptr);
                            let site = pwstr_to_string(uri_ptr);
                            // Only store "named" permission kinds
                            let kind_name = match kind.0 {
                                1 => "microphone",
                                2 => "camera",
                                3 => "geolocation",
                                4 => "notifications",
                                _ => "",
                            };

                            // Check store for previously saved answer
                            if !kind_name.is_empty() {
                                let sp = GetWindowLongPtrW(hwnd_perm, GWLP_USERDATA) as *mut WindowState;
                                if !sp.is_null() {
                                    if let Some(stored) = (*sp).permissions.as_ref().and_then(|p| p.get(&site, kind_name)) {
                                        let perm_state = if stored { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY };
                                        let _ = args.SetState(perm_state);
                                        return Ok(());
                                    }
                                }
                            }

                            // No stored answer — defer the response and surface the
                            // request via the inline toolbar indicator. The user
                            // approves/denies from a context menu, then we resume
                            // via PERM_DEFERRALS.
                            let display_kind: &'static str = match kind.0 {
                                1 => "microphone",
                                2 => "camera",
                                3 => "geolocation",
                                4 => "notifications",
                                6 => "clipboard",
                                _ => "other",
                            };
                            let deferral = match args.GetDeferral() {
                                Ok(d) => d,
                                Err(_) => {
                                    // No deferral available — fall back to deny.
                                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                                    return Ok(());
                                }
                            };
                            let perm_id = PERM_NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            PERM_DEFERRALS.with(|m| {
                                m.borrow_mut().insert(perm_id, (args.clone(), deferral));
                            });
                            let pending = Box::new(PendingPermission {
                                id: perm_id,
                                origin: site,
                                kind_name: display_kind,
                            });
                            let _ = PostMessageW(
                                Some(hwnd_perm),
                                WM_PERMISSION_REQUEST,
                                WPARAM(Box::into_raw(pending) as usize),
                                LPARAM(0),
                            );
                        }
                    }
                    Ok(())
                }
            ));
            unsafe { let _ = webview.add_PermissionRequested(&perm_handler, &mut 0i64); }

            s.tabs.tabs[tab_idx].controller = Some(controller);
            s.tabs.tabs[tab_idx].webview = Some(webview);
            s.tabs.tabs[tab_idx].url = tab_url.clone();

            unsafe { SetTimer(Some(hwnd), TIMER_POLL, POLL_MS, None) };

            Ok(())
        },
    ));

    unsafe { let _ = env.CreateCoreWebView2Controller(hwnd, &ctrl_handler); }
}

// ---------------------------------------------------------------------------
// Profile menu
// ---------------------------------------------------------------------------

fn profile_color_emoji(color: u32) -> &'static str {
    match color {
        0x0078D4 => "\u{1F535}", // 🔵 blue
        0x107C10 => "\u{1F7E2}", // 🟢 green
        0x5C2D91 => "\u{1F7E3}", // 🟣 purple
        0xD13438 => "\u{1F534}", // 🔴 red
        0xFF8C00 => "\u{1F7E0}", // 🟠 orange
        0x038387 => "\u{1FA75}", // 🩵 teal/light blue
        _        => "\u{26AA}",  // ⚪ other
    }
}

fn show_extensions_menu(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };
    if s.loaded_extensions.is_empty() { return; }

    // Build a list of (name, popup_url) pairs.

    let entries: Vec<(String, Option<String>)> = s.loaded_extensions.iter().map(|ext| {
        let popup_url = ext.popup_path.as_ref().map(|p| {
            // chrome-extension://<id>/<popup> URL
            format!("chrome-extension://{}/{}", ext.id, p.trim_start_matches('/'))
        });
        (ext.name.clone(), popup_url)
    }).collect();

    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let Ok(menu) = CreatePopupMenu() else { return };
        let menu_brush = apply_menu_tint(menu, s);
        let mut wstrings: Vec<Vec<u16>> = Vec::new();
        for (i, (name, popup_url)) in entries.iter().enumerate() {
            let label = if popup_url.is_some() {
                name.clone()
            } else {
                format!("{} (no popup)", name)
            };
            let flags = if popup_url.is_some() { MF_STRING } else { MF_STRING | MF_GRAYED };
            let w: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
            let _ = AppendMenuW(menu, flags, i + 1, PCWSTR::from_raw(w.as_ptr()));
            wstrings.push(w);
        }
        let cmd = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                                 pt.x, pt.y, Some(0), hwnd, None);
        let _ = DestroyMenu(menu);
        let _ = DeleteObject(menu_brush.into());
        let idx = cmd.0 as usize;
        if idx > 0 && idx <= entries.len() {
            if let Some(url) = &entries[idx - 1].1 {
                start_new_tab(hwnd, state_ptr, Some(url.clone()));
            }
        }
    }
}

fn show_profile_menu(hwnd: HWND, state_ptr: *mut WindowState) {
    let (profile_names, profile_ids, active_id, profiles_snapshot) = {
        let s = unsafe { &*state_ptr };
        let names: Vec<String> = s.profiles.iter().map(|p| p.name.clone()).collect();
        let ids: Vec<Uuid> = s.profiles.iter().map(|p| p.id).collect();
        (names, ids, s.active_profile_id, s.profiles.clone())
    };

    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let menu_brush = apply_menu_tint(menu, &*state_ptr);

        let mut wide_strings: Vec<Vec<u16>> = Vec::new();
        let mut avatar_bitmaps: Vec<HBITMAP> = Vec::new();

        for (i, name) in profile_names.iter().enumerate() {
            // "  name" — leading spaces give breathing room next to the bitmap
            let label = format!("  {}", name);
            let wide: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
            let flags = if profile_ids[i] == active_id { MF_STRING | MF_CHECKED } else { MF_STRING };
            let _ = AppendMenuW(menu, flags, ID_PROFILE_BASE + i, PCWSTR(wide.as_ptr()));

            // Create 28×28 avatar bitmap and attach it to the item
            let hbm = make_profile_menu_bitmap(&profiles_snapshot[i]);
            let mii = MENUITEMINFOW {
                cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_BITMAP,
                hbmpItem: hbm,
                ..Default::default()
            };
            let _ = SetMenuItemInfoW(menu, (ID_PROFILE_BASE + i) as u32, false, &mii);
            avatar_bitmaps.push(hbm);
            wide_strings.push(wide);
        }

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let new_wide: Vec<u16> = "\u{FF0B}  New Profile".encode_utf16().chain(std::iter::once(0)).collect();
        let _ = AppendMenuW(menu, MF_STRING, ID_NEW_PROFILE, PCWSTR(new_wide.as_ptr()));
        wide_strings.push(new_wide);

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let settings_wide: Vec<u16> = "\u{2699}  Settings".encode_utf16().chain(std::iter::once(0)).collect();
        let _ = AppendMenuW(menu, MF_STRING, ID_SETTINGS, PCWSTR(settings_wide.as_ptr()));
        wide_strings.push(settings_wide);

        let manage_wide: Vec<u16> = "\u{1F464}  Manage Profiles\u{2026}".encode_utf16().chain(std::iter::once(0)).collect();
        let _ = AppendMenuW(menu, MF_STRING, ID_MANAGE_PROFILES, PCWSTR(manage_wide.as_ptr()));
        wide_strings.push(manage_wide);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);

        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
            pt.x, pt.y, None, hwnd, None,
        );
        let _ = DestroyMenu(menu);
        let _ = DeleteObject(menu_brush.into());
        for hbm in avatar_bitmaps {
            let _ = DeleteObject(hbm.into());
        }
        drop(wide_strings);

        let cmd_id = cmd.0 as usize;
        let num_profiles = profile_ids.len();
        if cmd_id == ID_NEW_PROFILE {
            create_new_profile(hwnd, state_ptr);
        } else if cmd_id == ID_SETTINGS {
            open_settings_tab(hwnd, state_ptr);
        } else if cmd_id == ID_MANAGE_PROFILES {
            open_profiles_tab(hwnd, state_ptr);
        } else if cmd_id >= ID_PROFILE_BASE && cmd_id < ID_PROFILE_BASE + num_profiles {
            let idx = cmd_id - ID_PROFILE_BASE;
            let new_id = profile_ids[idx];
            if new_id != active_id {
                switch_profile(hwnd, state_ptr, new_id);
            }
        }
    }
}

fn switch_profile(_hwnd: HWND, state_ptr: *mut WindowState, new_id: Uuid) {
    let (profiles, initial_url, policies) = {
        let s = unsafe { &*state_ptr };
        (s.profiles.clone(), s.initial_url.clone(), s.policies.clone())
    };

    profiles::save(&profiles, new_id);

    open_profile_window(new_id, profiles, initial_url, policies);
}

fn create_new_profile(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };
    let name = format!("Profile {}", s.profiles.len() + 1);
    let profile = Profile::new(&name);
    let new_id = profile.id;
    s.profiles.push(profile);
    profiles::save(&s.profiles, new_id);
    let profiles = s.profiles.clone();
    let initial_url = s.initial_url.clone();
    let policies = s.policies.clone();
    drop(s);
    open_profile_window(new_id, profiles, initial_url, policies);
    let _ = hwnd;
}

fn open_profile_window(profile_id: Uuid, profiles: Vec<Profile>, initial_url: String, policies: PolicySet) {
    let profile_dir = profiles::data_dir(&profile_id)
        .parent().map(|p| p.to_path_buf())
        .unwrap_or_else(|| profiles::data_dir(&profile_id));
    let bookmark_store = BookmarkStore::open(&profile_dir).ok();
    let history_store = crate::history::HistoryStore::open(&profile_dir).ok();
    let app_settings = settings::load();
    let show_bookmark_bar = policies.bookmark_bar_enabled
        .unwrap_or(app_settings.show_bookmark_bar);
    let pending_session = crate::session::load(profile_id);

    let state = Box::new(WindowState {
        toolbar: Toolbar::empty(),
        tabs: TabBar::new(),
        tab_position: app_settings.tab_position,
        environment: None,
        initial_url: initial_url.clone(),
        profiles,
        active_profile_id: profile_id,
        drag: None,
        recently_closed: Vec::new(),
        bookmarks: bookmark_store,
        history: history_store,
        show_bookmark_bar,
        is_incognito: false,
        incognito_data_dir: None,
        policies,
        pending_session,
        downloads: crate::downloads::DownloadManager::new(),
        autocomplete_hwnd: HWND::default(),
        downloads_panel_hwnd: HWND::default(),
        download_notice: None,
        spinner_frame: 0,
        favicon_cache: std::collections::HashMap::new(),
            favicon_fetch_requested: std::collections::HashSet::new(),
            side_resize_dragging: false,
            pending_permissions: std::collections::VecDeque::new(),
            permission_menu_open: false,
        hover_tab: None,
        find_bar_visible: false,
        find_bar_edit: HWND::default(),
        find_query: String::new(),
        zoom_memory: std::collections::HashMap::new(),
        permissions: None,
        loaded_extensions: Vec::new(),
            downloads_page_tab: None,
    });
    let state_ptr = Box::into_raw(state);

    unsafe {
        let hinstance = match GetModuleHandleW(None) {
            Ok(h) => h,
            Err(_) => { drop(Box::from_raw(state_ptr)); return; }
        };
        let title_wide: Vec<u16> = "MonsterBrowser"
            .encode_utf16().chain(std::iter::once(0)).collect();
        let hwnd = match CreateWindowExW(
            Default::default(), CLASS_NAME,
            PCWSTR::from_raw(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT, CW_USEDEFAULT, 1280, 800,
            None, None, Some(hinstance.into()), Some(state_ptr as *const _),
        ) {
            Ok(h) => h,
            Err(_) => { drop(Box::from_raw(state_ptr)); return; }
        };
        apply_mica(hwnd);
        ShowWindow(hwnd, SW_SHOW);
    }
}

// ---------------------------------------------------------------------------
// Settings HTML tab
// ---------------------------------------------------------------------------

fn open_settings_tab(hwnd: HWND, state_ptr: *mut WindowState) {
    start_new_tab(hwnd, state_ptr, Some("monsterbrowser://settings".to_string()));
}

fn open_profiles_tab(hwnd: HWND, state_ptr: *mut WindowState) {
    let html = {
        let s = unsafe { &*state_ptr };
        profiles_page_html(&s.profiles, s.active_profile_id)
    };
    let sp = unsafe { &mut *state_ptr };
    if let Some(tab) = sp.tabs.active_tab() {
        if let Some(wv) = tab.webview.clone() {
            let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = wv.NavigateToString(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
        }
    }
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 0x3F) as usize] as char);
        out.push(T[((n >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 0x3F) as usize] as char } else { '=' });
    }
    out
}

fn avatar_data_url(p: &crate::profiles::Profile) -> Option<String> {
    let path = p.avatar_path.as_deref()
        .map(|s| s.to_string())
        .unwrap_or_else(|| avatar_path_for_profile(p.id).to_string_lossy().into_owned());
    let data = std::fs::read(&path).ok()?;
    let mime = if path.to_ascii_lowercase().ends_with(".png") { "image/png" }
               else if path.to_ascii_lowercase().ends_with(".gif") { "image/gif" }
               else { "image/jpeg" };
    Some(format!("data:{};base64,{}", mime, base64_encode(&data)))
}

// ---------------------------------------------------------------------------
// Shared CSS theme — used by every embedded HTML page (profiles, settings,
// permissions, bookmark manager, nav error). Page-specific layout CSS is
// concatenated after this in each page's <style> block.
//
// Design tokens:
//   body bg #1e1e1e · card bg #2a2a2a · border #333
//   text #e8e8e8 / #a0a0a0 / #888
//   accent #0078d4 (hover #106ebe)
//   font 'Segoe UI Variable Text' · 6px controls / 10px cards / 50% avatars
// ---------------------------------------------------------------------------
const THEME_CSS: &str = "
*{box-sizing:border-box;margin:0;padding:0}
body{background:#1e1e1e;color:#e8e8e8;font-family:'Segoe UI Variable Text','Segoe UI',system-ui,sans-serif;font-size:14px;-webkit-font-smoothing:antialiased}
h1{font-size:22px;font-weight:600;color:#fff;margin:0}
h2{font-size:13px;font-weight:600;color:#a0a0a0;text-transform:uppercase;letter-spacing:0.06em;margin:0}
p{line-height:1.5}
a{color:#0078d4;text-decoration:none}
a:hover{text-decoration:underline}
.section,.card{background:#2a2a2a;border-radius:10px;border:1px solid #333;padding:18px 20px;margin-bottom:12px}
.btn,a.btn,button.btn{display:inline-block;padding:6px 16px;background:#383838;color:#d0d0d0;text-decoration:none;border-radius:6px;border:1px solid #4a4a4a;font-size:13px;font-family:inherit;cursor:pointer;transition:background 0.12s,border-color 0.12s,color 0.12s;user-select:none;line-height:1.3;outline:none}
.btn:hover,a.btn:hover,button.btn:hover{background:#464646;border-color:#5a5a5a;color:#fff;text-decoration:none}
.btn.primary,a.btn.primary,button.btn.primary{background:#0078d4;border-color:#0078d4;color:#fff}
.btn.primary:hover,a.btn.primary:hover,button.btn.primary:hover{background:#106ebe;border-color:#106ebe;color:#fff}
.btn.active,a.btn.active,button.btn.active{background:#0078d4;border-color:#0078d4;color:#fff}
.btn.danger,a.btn.danger,button.btn.danger{background:#383838;border-color:#7a2020;color:#e06060}
.btn.danger:hover,a.btn.danger:hover,button.btn.danger:hover{background:#3a1a1a;border-color:#c0392b;color:#e74c3c}
input,select,textarea{background:#333;border:1px solid #444;border-radius:6px;color:#e8e8e8;font-size:14px;padding:5px 10px;outline:none;font-family:inherit}
input:focus,select:focus,textarea:focus{border-color:#0078d4}
::selection{background:#0078d4;color:#fff}
::-webkit-scrollbar{width:10px;height:10px}
::-webkit-scrollbar-track{background:#1e1e1e}
::-webkit-scrollbar-thumb{background:#3a3a3a;border-radius:5px;border:2px solid #1e1e1e}
::-webkit-scrollbar-thumb:hover{background:#4a4a4a}
";

fn profiles_page_html(profiles: &[crate::profiles::Profile], active_id: uuid::Uuid) -> String {
    fn html_escape(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }
    const SWATCH_COLORS_HEX: &[(u32, &str)] = &[
        (0x0078D4, "Blue"), (0x107C10, "Green"), (0x5C2D91, "Purple"),
        (0xD13438, "Red"),  (0xFF8C00, "Orange"),(0x038387, "Teal"),
    ];

    let mut cards = String::new();
    for p in profiles {
        let id_str = p.id.to_string();
        let is_active = p.id == active_id;
        let color_hex = format!("{:06X}", p.color);
        let initial: char = p.name.chars().next().unwrap_or('P');
        let avatar_html = if let Some(data_url) = avatar_data_url(p) {
            format!(r#"<a class="avatar photo" href="monsterbrowser://profilePickAvatar?id={id}" title="Click to change photo"><img src="{url}" alt=""></a>"#,
                id = id_str, url = data_url)
        } else {
            format!(r#"<a class="avatar" href="monsterbrowser://profilePickAvatar?id={id}" title="Click to change photo" style="background:#{color};">{initial}</a>"#,
                id = id_str, color = color_hex, initial = initial)
        };
        let swatches: String = SWATCH_COLORS_HEX.iter().map(|(c, label)| {
            let sel = if *c == p.color { " sel" } else { "" };
            format!("<a class='swatch{sel}' href='monsterbrowser://profileSetColor?id={id}&color={c:06X}' style='background:#{c:06X}' title='{label}'></a>",
                sel=sel, id=id_str, c=c, label=label)
        }).collect();
        let actions = if is_active {
            format!("<a class='btn' href='#' onclick='return saveName(\"{id}\")'>Save</a>",
                id=id_str)
        } else {
            format!("<a class='btn' href='#' onclick='return saveName(\"{id}\")'>Save</a>\
                     <a class='btn primary' href='monsterbrowser://profileSwitch?id={id}'>Open</a>\
                     <a class='btn danger' href='monsterbrowser://profileDelete?id={id}'>Delete</a>",
                id=id_str)
        };
        let badge = if is_active { "<span class='badge'>Active</span>" } else { "" };
        cards.push_str(&format!(r#"<div class="card">
  {avatar_html}
  <div class="body">
    <div class="name-row">
      <input class="name-input" id="name-{id}" type="text" value="{name}">
      {badge}
    </div>
    <div class="color-row">{swatches}</div>
    <div class="btn-row">{actions}</div>
  </div>
</div>"#, avatar_html=avatar_html, id=id_str,
            name=html_escape(&p.name), badge=badge,
            swatches=swatches, actions=actions));
    }

    format!(r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><title>Profiles</title>
<style>
{theme}
body{{padding:32px;max-width:680px}}
h1{{margin-bottom:24px}}
.card{{display:flex;align-items:flex-start;gap:16px}}
.avatar{{width:52px;height:52px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:22px;font-weight:700;color:#fff;flex-shrink:0;text-transform:uppercase;cursor:pointer;text-decoration:none;overflow:hidden}}
.avatar:hover{{opacity:0.8;text-decoration:none}}
.avatar img{{width:100%;height:100%;border-radius:50%;object-fit:cover;display:block}}
.body{{flex:1;min-width:0}}
.name-row{{display:flex;align-items:center;gap:10px;margin-bottom:10px}}
.name-input{{width:180px}}
.badge{{background:#0078d4;color:#fff;border-radius:4px;padding:2px 8px;font-size:11px;font-weight:600;white-space:nowrap}}
.color-row{{display:flex;gap:8px;align-items:center;margin-bottom:10px}}
.swatch{{width:22px;height:22px;border-radius:50%;display:inline-block;text-decoration:none;border:2px solid transparent;transition:transform 0.1s}}
.swatch:hover{{transform:scale(1.2);text-decoration:none}}
.swatch.sel{{border-color:#fff}}
.btn-row{{display:flex;gap:8px;flex-wrap:wrap}}
.add{{margin-top:8px}}
</style></head><body>
<h1>Profiles</h1>
{cards}
<div class="add"><a class="btn primary" href="monsterbrowser://profileAdd">+ New Profile</a></div>
<script>
function saveName(id){{
  var el=document.getElementById('name-'+id);
  if(el&&el.value.trim())window.location.href='monsterbrowser://profileSave?id='+id+'&name='+encodeURIComponent(el.value.trim());
  return false;
}}
</script>
</body></html>"#, theme=THEME_CSS, cards=cards)
}

fn handle_settings_action(hwnd: HWND, state_ptr: *mut WindowState, action: &str) {
    let s = unsafe { &mut *state_ptr };
    if action == "settings" {
        // Re-navigate the active tab to the settings page
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = &tab.webview {
                let html = settings_page_html();
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if action == "clearCookies" {
        // Use DevTools protocol to clear cookies only
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = &tab.webview {
                let method: Vec<u16> = "Network.clearBrowserCookies".encode_utf16().chain(std::iter::once(0)).collect();
                let params: Vec<u16> = "{}".encode_utf16().chain(std::iter::once(0)).collect();
                unsafe {
                    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                        |_, _| Ok(())
                    ));
                    let _ = wv.CallDevToolsProtocolMethod(
                        PCWSTR::from_raw(method.as_ptr()),
                        PCWSTR::from_raw(params.as_ptr()),
                        &handler,
                    );
                }
                navigate_webview(wv, "monsterbrowser://settings");
            }
        }
    } else if action == "clearBrowsingData" {
        // Use DevTools protocol to clear cookies AND cache
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = &tab.webview {
                for method_str in &["Network.clearBrowserCookies", "Network.clearBrowserCache"] {
                    let method: Vec<u16> = method_str.encode_utf16().chain(std::iter::once(0)).collect();
                    let params: Vec<u16> = "{}".encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe {
                        let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                            |_, _| Ok(())
                        ));
                        let _ = wv.CallDevToolsProtocolMethod(
                            PCWSTR::from_raw(method.as_ptr()),
                            PCWSTR::from_raw(params.as_ptr()),
                            &handler,
                        );
                    }
                }
                navigate_webview(wv, "monsterbrowser://settings");
            }
        }
    } else if let Some(engine) = action.strip_prefix("setSearchEngine?engine=") {
        let mut app_settings = settings::load();
        app_settings.search_engine = engine.to_lowercase();
        settings::save(&app_settings);
    } else if let Some(pos) = action.strip_prefix("setTabPosition?pos=") {
        let new_pos = if pos == "side" { settings::TabPosition::Side } else { settings::TabPosition::Top };
        s.tab_position = new_pos;
        let mut app_settings = settings::load();
        app_settings.tab_position = new_pos;
        settings::save(&app_settings);
        resize_active_webview(hwnd, s);
        unsafe { InvalidateRect(Some(hwnd), None, true); }
    } else if let Some(mode) = action.strip_prefix("setStartup?mode=") {
        let mut app_settings = settings::load();
        app_settings.startup_mode = mode.to_string();
        settings::save(&app_settings);
    } else if action == "zoomIn" {
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(ctrl) = &tab.controller {
                let mut z = 1.0f64;
                unsafe { let _ = ctrl.ZoomFactor(&mut z); let _ = ctrl.SetZoomFactor((z + 0.1).min(5.0)); }
            }
        }
    } else if action == "zoomOut" {
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(ctrl) = &tab.controller {
                let mut z = 1.0f64;
                unsafe { let _ = ctrl.ZoomFactor(&mut z); let _ = ctrl.SetZoomFactor((z - 0.1).max(0.25)); }
            }
        }
    } else if action == "zoomReset" {
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(ctrl) = &tab.controller {
                unsafe { let _ = ctrl.SetZoomFactor(1.0); }
            }
        }
    } else if action == "loadExtension" {
        if let Some(folder) = pick_folder(hwnd) {
            install_extension_from_path(hwnd, state_ptr, &folder);
        }
    } else if action == "openBookmarkManager" {
        let html = s.bookmarks.as_mut()
            .map(|st| bookmark_mgr_html(st, "bookmark_bar", "Bookmarks", ""))
            .unwrap_or_default();
        if !html.is_empty() {
            if let Some(tab) = s.tabs.active_tab() {
                if let Some(wv) = tab.webview.clone() {
                    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                }
            }
        }
    } else if action == "toggleBookmarkBar" {
        toggle_bookmark_bar(hwnd, state_ptr);
    } else if action == "importChrome" {
        if let Some(ref mut store) = s.bookmarks {
            let (_, count) = crate::bookmarks::import_chrome_with_count(store);
            let msg = format!("Imported {} bookmarks.", count);
            let msg_wide: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
            let cap_wide: Vec<u16> = "Import Complete".encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    Some(hwnd),
                    PCWSTR::from_raw(msg_wide.as_ptr()),
                    PCWSTR::from_raw(cap_wide.as_ptr()),
                    windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE(0),
                );
                InvalidateRect(Some(hwnd), None, false);
            }
        }
        // Fetch favicons in the background
        if let Some(ref store) = s.bookmarks {
            let all_urls = store.list_all_urls();
            let domains: Vec<String> = {
                let mut seen = std::collections::HashSet::new();
                all_urls.iter()
                    .filter_map(|b| b.url.as_deref().and_then(url_domain))
                    .filter(|d| seen.insert(d.clone()))
                    .collect()
            };
            if !domains.is_empty() {
                let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
                    .parent().map(|p| p.to_path_buf())
                    .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
                let favicons_dir = profile_dir.join("favicons");
                fetch_favicons_for_import(domains, favicons_dir, hwnd.0 as isize);
            }
        }
    } else if action == "showPermissions" {
        let html = permissions_page_html(s.permissions.as_ref());
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = &tab.webview {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if let Some(encoded_origin) = action.strip_prefix("revokePermission?origin=") {
        let origin = percent_decode(encoded_origin);
        if let Some(store) = s.permissions.as_mut() {
            store.revoke_all(&origin);
            let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
                .parent().map(|p| p.to_path_buf())
                .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
            store.save(&profile_dir);
        }
        // Reload permissions page with updated data
        let html = permissions_page_html(s.permissions.as_ref());
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = &tab.webview {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if action == "manageProfiles" {
        open_profiles_tab(hwnd, state_ptr);
    } else if let Some(rest) = action.strip_prefix("profileSave?") {
        let id_part = rest.split('&').find(|p| p.starts_with("id=")).and_then(|p| p.strip_prefix("id=")).unwrap_or("");
        let name_part = rest.split('&').find(|p| p.starts_with("name=")).and_then(|p| p.strip_prefix("name=")).unwrap_or("");
        let new_name = percent_decode(name_part);
        if !id_part.is_empty() && !new_name.is_empty() {
            if let Ok(target_id) = uuid::Uuid::parse_str(id_part) {
                if let Some(p) = s.profiles.iter_mut().find(|p| p.id == target_id) {
                    p.name = new_name.clone();
                    if target_id == s.active_profile_id {
                        s.toolbar.set_profile_name(&new_name);
                    }
                }
                crate::profiles::save(&s.profiles, s.active_profile_id);
                unsafe { InvalidateRect(Some(hwnd), None, false); }
            }
        }
        let html = profiles_page_html(&s.profiles, s.active_profile_id);
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = tab.webview.clone() {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if let Some(rest) = action.strip_prefix("profileSetColor?") {
        let id_part = rest.split('&').find(|p| p.starts_with("id=")).and_then(|p| p.strip_prefix("id=")).unwrap_or("");
        let color_part = rest.split('&').find(|p| p.starts_with("color=")).and_then(|p| p.strip_prefix("color=")).unwrap_or("");
        if let (Ok(target_id), Ok(color_val)) = (uuid::Uuid::parse_str(id_part), u32::from_str_radix(color_part, 16)) {
            if let Some(p) = s.profiles.iter_mut().find(|p| p.id == target_id) {
                p.color = color_val;
            }
            crate::profiles::save(&s.profiles, s.active_profile_id);
            unsafe { InvalidateRect(Some(hwnd), None, false); }
        }
        let html = profiles_page_html(&s.profiles, s.active_profile_id);
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = tab.webview.clone() {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if let Some(rest) = action.strip_prefix("profileDelete?id=") {
        if let Ok(target_id) = uuid::Uuid::parse_str(rest) {
            if target_id != s.active_profile_id && s.profiles.len() > 1 {
                s.profiles.retain(|p| p.id != target_id);
                crate::profiles::save(&s.profiles, s.active_profile_id);
            }
        }
        let html = profiles_page_html(&s.profiles, s.active_profile_id);
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = tab.webview.clone() {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if action == "profileAdd" {
        let name = format!("Profile {}", s.profiles.len() + 1);
        let new_profile = crate::profiles::Profile::new(&name);
        s.profiles.push(new_profile);
        crate::profiles::save(&s.profiles, s.active_profile_id);
        let html = profiles_page_html(&s.profiles, s.active_profile_id);
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = tab.webview.clone() {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if let Some(rest) = action.strip_prefix("profilePickAvatar?id=") {
        if let Ok(target_id) = uuid::Uuid::parse_str(rest) {
            if let Some(src) = pick_image_file(hwnd) {
                let dest = avatar_path_for_profile(target_id);
                if std::fs::copy(&src, &dest).is_ok() {
                    let dest_str = dest.to_string_lossy().into_owned();
                    if let Some(p) = s.profiles.iter_mut().find(|p| p.id == target_id) {
                        p.avatar_path = Some(dest_str.clone());
                    }
                    if target_id == s.active_profile_id {
                        s.toolbar.set_avatar(Some(&dest_str));
                        unsafe { InvalidateRect(Some(hwnd), None, false); }
                    }
                    crate::profiles::save(&s.profiles, s.active_profile_id);
                }
            }
        }
        let html = profiles_page_html(&s.profiles, s.active_profile_id);
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = tab.webview.clone() {
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(windows::core::PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
    } else if let Some(rest) = action.strip_prefix("profileSwitch?id=") {
        if let Ok(target_id) = uuid::Uuid::parse_str(rest) {
            if target_id != s.active_profile_id {
                switch_profile(hwnd, state_ptr, target_id);
            }
        }
    } else if let Some(bk_sub) = action.strip_prefix("bookmarks") {
        handle_bookmark_action(hwnd, state_ptr, bk_sub.trim_start_matches('/'));
    } else if action == "downloads" {
        navigate_active_tab_to_downloads(s);
    } else if let Some(rest) = action.strip_prefix("download/cancel?id=") {
        if let Ok(id) = rest.parse::<usize>() {
            unsafe { let _ = PostMessageW(Some(hwnd), WM_DL_CANCEL, WPARAM(id), LPARAM(0)); }
        }
        navigate_active_tab_to_downloads(s);
    } else if let Some(rest) = action.strip_prefix("download/pause?id=") {
        if let Ok(id) = rest.parse::<usize>() {
            unsafe { let _ = PostMessageW(Some(hwnd), WM_DL_PAUSE_REQ, WPARAM(id), LPARAM(0)); }
        }
        navigate_active_tab_to_downloads(s);
    } else if let Some(rest) = action.strip_prefix("download/resume?id=") {
        if let Ok(id) = rest.parse::<usize>() {
            unsafe { let _ = PostMessageW(Some(hwnd), WM_DL_RESUME_REQ, WPARAM(id), LPARAM(0)); }
        }
        navigate_active_tab_to_downloads(s);
    } else if let Some(rest) = action.strip_prefix("download/openFile?id=") {
        if let Ok(id) = rest.parse::<usize>() {
            let downloads_dir = std::env::var("USERPROFILE")
                .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            if let Some(item) = s.downloads.items().iter().find(|i| i.id == id) {
                let path = downloads_dir.join(&item.filename);
                if path.exists() {
                    dl_open_folder(hwnd, &path.to_string_lossy());
                }
            }
        }
    } else if let Some(rest) = action.strip_prefix("download/showInFolder?id=") {
        if let Ok(id) = rest.parse::<usize>() {
            let downloads_dir = std::env::var("USERPROFILE")
                .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            if let Some(item) = s.downloads.items().iter().find(|i| i.id == id) {
                let path = downloads_dir.join(&item.filename);
                if path.exists() {
                    // explorer.exe /select,<path> opens the parent folder with
                    // the file highlighted. ShellExecute won't do this — only
                    // a fresh explorer.exe instance with the /select arg does.
                    let _ = std::process::Command::new("explorer.exe")
                        .arg(format!("/select,{}", path.to_string_lossy()))
                        .spawn();
                } else {
                    dl_open_folder(hwnd, &downloads_dir.to_string_lossy());
                }
            }
        }
    } else if action == "download/openFolder" {
        let downloads_dir = std::env::var("USERPROFILE")
            .map(|p| std::path::PathBuf::from(p).join("Downloads"))
            .unwrap_or_else(|_| std::path::PathBuf::from("."));
        dl_open_folder(hwnd, &downloads_dir.to_string_lossy());
    } else if action == "download/clear" {
        s.downloads.clear();
        navigate_active_tab_to_downloads(s);
    }
}

/// Show a popup menu under the address-bar permission indicator with
/// Allow / Allow always / Deny / Deny always. All pending requests for the
/// front origin are batched into a single menu so that simultaneous
/// camera+mic prompts resolve together. After dismissal the queue is
/// drained for the next origin via WM_SHOW_PERM_MENU.
fn show_permission_menu(hwnd: HWND, state_ptr: *mut WindowState) {
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, TrackPopupMenu,
        MF_STRING, MF_SEPARATOR, MF_GRAYED,
        TPM_LEFTALIGN, TPM_TOPALIGN, TPM_RETURNCMD, TPM_NONOTIFY,
    };
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    let s = unsafe { &mut *state_ptr };
    if s.permission_menu_open { return; }

    // Drain all leading entries that share an origin into a batch.
    let front_origin = match s.pending_permissions.front() {
        Some(p) => p.origin.clone(),
        None => return,
    };
    let mut batch: Vec<PendingPermission> = Vec::new();
    while let Some(front) = s.pending_permissions.front() {
        if front.origin == front_origin {
            batch.push(s.pending_permissions.pop_front().unwrap());
        } else {
            break;
        }
    }

    // Build a human-readable list of unique kinds in request order.
    let mut seen: std::collections::HashSet<&'static str> = std::collections::HashSet::new();
    let kinds_unique: Vec<&'static str> = batch
        .iter()
        .map(|p| p.kind_name)
        .filter(|k| seen.insert(*k))
        .collect();
    let kinds_str = match kinds_unique.len() {
        0 => String::new(),
        1 => kinds_unique[0].to_string(),
        2 => format!("{} and {}", kinds_unique[0], kinds_unique[1]),
        _ => {
            let (last, rest) = kinds_unique.split_last().unwrap();
            format!("{}, and {}", rest.join(", "), last)
        }
    };

    s.permission_menu_open = true;
    crate::log::dbg_log(&format!(
        "permission: menu-open origin={} kinds={} batch={}",
        front_origin, kinds_str, batch.len()
    ));

    let mut pt = windows::Win32::Foundation::POINT { x: 124, y: 44 };
    let cmd = unsafe {
        let _ = ClientToScreen(hwnd, &mut pt);
        let menu = match CreatePopupMenu() {
            Ok(m) => m,
            Err(_) => {
                // Couldn't even create the menu — push the batch back so the
                // user can retry via the toolbar indicator.
                for p in batch.into_iter().rev() {
                    s.pending_permissions.push_front(p);
                }
                s.permission_menu_open = false;
                return;
            }
        };
        let menu_brush = apply_menu_tint(menu, s);
        let header = format!("{} wants {}", front_origin, kinds_str);
        let header_w: Vec<u16> = header.encode_utf16().chain(std::iter::once(0)).collect();
        let allow_once_w: Vec<u16> = "Allow".encode_utf16().chain(std::iter::once(0)).collect();
        let allow_always_w: Vec<u16> = "Allow always for this site".encode_utf16().chain(std::iter::once(0)).collect();
        let deny_once_w: Vec<u16> = "Deny".encode_utf16().chain(std::iter::once(0)).collect();
        let deny_always_w: Vec<u16> = "Deny always for this site".encode_utf16().chain(std::iter::once(0)).collect();
        let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR::from_raw(header_w.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, 1001, PCWSTR::from_raw(allow_once_w.as_ptr()));
        let _ = AppendMenuW(menu, MF_STRING, 1002, PCWSTR::from_raw(allow_always_w.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, 2001, PCWSTR::from_raw(deny_once_w.as_ptr()));
        let _ = AppendMenuW(menu, MF_STRING, 2002, PCWSTR::from_raw(deny_always_w.as_ptr()));

        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD | TPM_NONOTIFY,
            pt.x, pt.y, Some(0), hwnd, None,
        );
        let _ = DestroyMenu(menu);
        let _ = DeleteObject(menu_brush.into());
        cmd
    };

    s.permission_menu_open = false;

    let (allowed, persist) = match cmd.0 {
        1001 => (true, false),
        1002 => (true, true),
        2001 => (false, false),
        2002 => (false, true),
        _ => {
            // Dismissed without a choice — put the batch back at the front so
            // the indicator stays lit and the user can retry by clicking it.
            for p in batch.into_iter().rev() {
                s.pending_permissions.push_front(p);
            }
            return;
        }
    };

    for pending in &batch {
        resolve_pending_permission(s, pending, allowed, persist);
    }

    if s.pending_permissions.is_empty() {
        s.toolbar.set_permission_pending(false);
    } else {
        // More requests waiting (different origin) — chain to the next menu.
        unsafe { let _ = PostMessageW(Some(hwnd), WM_SHOW_PERM_MENU, WPARAM(0), LPARAM(0)); }
    }
    unsafe { let _ = InvalidateRect(Some(hwnd), None, false); }
}

/// Apply the user's choice to one deferred WV2 request, complete the
/// deferral, and optionally persist the answer.
fn resolve_pending_permission(s: &mut WindowState, pending: &PendingPermission, allowed: bool, persist: bool) {
    let perm_state = if allowed {
        webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PERMISSION_STATE_ALLOW
    } else {
        webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PERMISSION_STATE_DENY
    };
    PERM_DEFERRALS.with(|m| {
        if let Some((args, deferral)) = m.borrow_mut().remove(&pending.id) {
            unsafe {
                let _ = args.SetState(perm_state);
                let _ = deferral.Complete();
            }
        }
    });
    if persist
        && (pending.kind_name == "camera"
            || pending.kind_name == "microphone"
            || pending.kind_name == "geolocation"
            || pending.kind_name == "notifications")
    {
        let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
            .parent().map(|p| p.to_path_buf())
            .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
        if let Some(store) = s.permissions.as_mut() {
            store.set(&pending.origin, pending.kind_name, allowed);
            store.save(&profile_dir);
        }
    }
}

fn navigate_active_tab_to_downloads(s: &mut WindowState) {
    let html = downloads_page_html(&s.downloads);
    let active_idx = s.tabs.active;
    if let Some(tab) = s.tabs.active_tab() {
        if let Some(wv) = &tab.webview {
            let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
            s.downloads_page_tab = Some(active_idx);
        }
    }
}

/// Re-render the in-tab downloads page when one is showing so progress
/// updates appear without the user pressing Ctrl+J again. Tracks the tab
/// index that last received a downloads render via downloads_page_tab.
fn refresh_downloads_page_if_active(s: &mut WindowState) {
    let Some(tab_idx) = s.downloads_page_tab else { return; };
    if tab_idx >= s.tabs.tabs.len() { s.downloads_page_tab = None; return; }
    let html = downloads_page_html(&s.downloads);
    let wv = match s.tabs.tabs.get(tab_idx).and_then(|t| t.webview.clone()) {
        Some(w) => w,
        None => return,
    };
    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
}

/// Aggregate progress across all active downloads for the toolbar ring.
/// Returns Some(0..1) when every active download has a known total size,
/// None when any active download is size-unknown (indeterminate spinner)
/// or when there are no active downloads (which the caller handles via
/// `set_download_count(0)` independently).
fn aggregate_dl_progress(dl: &crate::downloads::DownloadManager) -> Option<f32> {
    let mut total_bytes: u64 = 0;
    let mut received_bytes: u64 = 0;
    let active = dl.active();
    if active.is_empty() { return Some(0.0); }
    for item in &active {
        if item.total_bytes == 0 { return None; }
        total_bytes += item.total_bytes;
        received_bytes += item.bytes_received;
    }
    if total_bytes == 0 { return Some(0.0); }
    Some((received_bytes as f64 / total_bytes as f64) as f32)
}

fn downloads_page_html(dl: &crate::downloads::DownloadManager) -> String {
    use crate::downloads::DownloadState;
    let items = dl.items();
    let body = if items.is_empty() {
        r#"<div class="empty">No downloads yet. Files you download will appear here.</div>"#.to_string()
    } else {
        let mut rows = String::new();
        for item in items.iter() {
            let title = bm_html_escape(&item.filename);
            let size = bm_html_escape(&item.size_label());
            let (status_text, status_class, action_html) = match item.state {
                DownloadState::InProgress => {
                    let pct = (item.progress() * 100.0) as i32;
                    (
                        format!("Downloading… {}%", pct),
                        "progress",
                        format!(
                            r#"<a class="btn" href="monsterbrowser://download/pause?id={id}">Pause</a> <a class="btn danger" href="monsterbrowser://download/cancel?id={id}">Cancel</a>"#,
                            id = item.id),
                    )
                }
                DownloadState::Paused => {
                    let pct = (item.progress() * 100.0) as i32;
                    (
                        format!("Paused — {}%", pct),
                        "progress",
                        format!(
                            r#"<a class="btn primary" href="monsterbrowser://download/resume?id={id}">Resume</a> <a class="btn danger" href="monsterbrowser://download/cancel?id={id}">Cancel</a>"#,
                            id = item.id),
                    )
                }
                DownloadState::Complete => (
                    "Complete".to_string(), "ok",
                    format!(
                        r#"<a class="btn primary" href="monsterbrowser://download/openFile?id={id}">Open file</a> <a class="btn" href="monsterbrowser://download/showInFolder?id={id}">Show in folder</a>"#,
                        id = item.id),
                ),
                DownloadState::Failed => (
                    "Failed".to_string(), "fail",
                    format!(r#"<a class="btn" href="monsterbrowser://download/showInFolder?id={}">Show in folder</a>"#, item.id),
                ),
                DownloadState::Cancelled => (
                    "Cancelled".to_string(), "fail",
                    String::new(),
                ),
            };
            let pct_bar = if matches!(item.state, DownloadState::InProgress | DownloadState::Paused) {
                let pct = (item.progress() * 100.0) as i32;
                format!(r#"<div class="bar"><div class="bar-fill" style="width:{}%"></div></div>"#, pct)
            } else {
                String::new()
            };
            rows.push_str(&format!(r#"<div class="row">
  <div class="meta">
    <div class="name" title="{title}">{title}</div>
    <div class="status {status_class}">{status_text}</div>
    <div class="size">{size}</div>
    {pct_bar}
  </div>
  <div class="actions">{action_html}</div>
</div>"#));
        }
        rows
    };

    format!(r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><title>Downloads</title>
<style>
{theme}
body{{padding:32px;max-width:760px}}
.header{{display:flex;align-items:center;justify-content:space-between;margin-bottom:18px;gap:12px}}
.header-actions{{display:flex;gap:8px}}
h1{{margin:0}}
.row{{display:flex;align-items:center;gap:18px;background:#2a2a2a;border:1px solid #333;border-radius:10px;padding:14px 18px;margin-bottom:10px}}
.row .meta{{flex:1;min-width:0}}
.row .name{{color:#e8e8e8;font-size:14px;font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}
.row .status{{font-size:12px;color:#a0a0a0;margin-top:3px}}
.row .status.ok{{color:#4caf50}}
.row .status.fail{{color:#e06060}}
.row .status.progress{{color:#0078d4}}
.row .size{{font-size:11px;color:#777;margin-top:1px}}
.row .actions{{flex-shrink:0}}
.bar{{margin-top:8px;background:#1e1e1e;height:4px;border-radius:2px;overflow:hidden}}
.bar-fill{{height:100%;background:#0078d4;transition:width 0.2s}}
.empty{{text-align:center;color:#888;padding:60px 20px;background:#2a2a2a;border:1px solid #333;border-radius:10px}}
</style></head><body>
<div class="header">
  <h1>Downloads</h1>
  <div class="header-actions">
    <a class="btn" href="monsterbrowser://download/openFolder">Open Downloads folder</a>
    <a class="btn danger" href="monsterbrowser://download/clear">Clear downloads</a>
  </div>
</div>
{body}
</body></html>"#, theme = THEME_CSS, body = body)
}

fn percent_decode(s: &str) -> String {
    let mut out = String::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (
                (bytes[i+1] as char).to_digit(16),
                (bytes[i+2] as char).to_digit(16),
            ) {
                out.push((h * 16 + l) as u8 as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn permissions_page_html(store: Option<&crate::permissions::PermissionStore>) -> String {
    let mut rows = String::new();
    if let Some(store) = store {
        let mut sites: Vec<_> = store.sites.iter().collect();
        sites.sort_by_key(|(k, _)| k.as_str());
        for (origin, perms) in &sites {
            let check = |b: bool| if b { "✓" } else { "" };
            // URL-encode origin for the revoke link
            let encoded: String = origin.bytes().map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                _ => format!("%{:02X}", b),
            }).collect();
            rows.push_str(&format!(
                r#"<tr>
  <td class="origin">{origin}</td>
  <td class="perm">{cam}</td>
  <td class="perm">{mic}</td>
  <td class="perm">{geo}</td>
  <td class="perm">{notif}</td>
  <td><a class="btn danger" href="monsterbrowser://revokePermission?origin={encoded}">Revoke</a></td>
</tr>"#,
                origin = origin,
                cam = check(perms.camera),
                mic = check(perms.microphone),
                geo = check(perms.geolocation),
                notif = check(perms.notifications),
                encoded = encoded,
            ));
        }
    }
    let body = if rows.is_empty() {
        r#"<p style="color:#888;padding:12px 0;">No site permissions stored yet.</p>"#.to_string()
    } else {
        format!(r#"<table>
<thead><tr>
  <th>Site</th><th>Camera</th><th>Microphone</th><th>Location</th><th>Notifications</th><th></th>
</tr></thead>
<tbody>{rows}</tbody>
</table>"#)
    };
    format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>Site Permissions</title>
<style>
{theme}
body {{ padding: 32px; max-width: 760px; }}
h1 {{ margin-bottom: 8px; }}
.back {{ display: inline-block; margin-bottom: 24px; font-size: 13px; }}
table {{ width: 100%; border-collapse: collapse; background: #2a2a2a;
         border-radius: 10px; overflow: hidden; border: 1px solid #333; }}
th {{ text-align: left; padding: 10px 14px; color: #888; font-size: 12px;
      text-transform: uppercase; letter-spacing: 0.05em; border-bottom: 1px solid #333; font-weight: 600; }}
td {{ padding: 10px 14px; border-bottom: 1px solid #2f2f2f; }}
tr:last-child td {{ border-bottom: none; }}
td.origin {{ color: #e8e8e8; font-size: 13px; }}
td.perm {{ text-align: center; color: #4caf50; font-size: 15px; }}
.intro {{ color: #888; font-size: 13px; margin-bottom: 20px; }}
</style>
</head>
<body>
<a class="back" href="monsterbrowser://settings">← Back to Settings</a>
<h1>Site Permissions</h1>
<p class="intro">
  Sites that have been granted access to your camera, microphone, location, or notifications.
  Click Revoke to remove all permissions for a site.
</p>
{body}
</body>
</html>"#, theme = THEME_CSS, body = body)
}

fn settings_page_html() -> String {
    format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Settings</title>
<style>
{theme}
body {{ padding: 32px; max-width: 720px; }}
h1 {{ margin-bottom: 28px; }}
h2 {{ margin-bottom: 14px; }}
.section {{ padding: 20px 24px; margin-bottom: 16px; }}
.row {{ display: flex; align-items: center; gap: 10px; margin-bottom: 10px; flex-wrap: wrap; }}
.row:last-child {{ margin-bottom: 0; }}
.label {{ color: #888; min-width: 150px; font-size: 13px; }}
.hint {{ color: #666; font-size: 12px; min-width: 0; }}
a.btn.zoom {{ font-size: 16px; padding: 4px 14px; font-weight: 600; }}
.shortcut-grid {{ display: grid; grid-template-columns: 1fr 1fr; gap: 6px 24px; }}
.shortcut-row {{ display: flex; justify-content: space-between; align-items: center;
                padding: 5px 0; border-bottom: 1px solid #333; }}
.shortcut-row:last-child {{ border-bottom: none; }}
.shortcut-key {{ font-family: 'Cascadia Mono','Consolas',monospace; font-size: 12px; background: #333;
                border: 1px solid #4a4a4a; border-radius: 4px; padding: 2px 7px;
                color: #ccc; white-space: nowrap; }}
.shortcut-desc {{ color: #a0a0a0; font-size: 12px; }}
.zoom-row {{ display: flex; align-items: center; gap: 12px; }}
.zoom-label {{ color: #888; font-size: 13px; min-width: 150px; }}
.tip {{ color: #666; font-size: 12px; margin-top: 10px; line-height: 1.5; }}
</style>
</head>
<body>
<h1>Settings</h1>

<div class="section">
  <h2>Search Engine</h2>
  <div class="row">
    <span class="label">Default search engine:</span>
    <a class="btn" href="monsterbrowser://setSearchEngine?engine=google">Google</a>
    <a class="btn" href="monsterbrowser://setSearchEngine?engine=bing">Bing</a>
    <a class="btn" href="monsterbrowser://setSearchEngine?engine=duckduckgo">DuckDuckGo</a>
  </div>
</div>

<div class="section">
  <h2>Tab Layout</h2>
  <div class="row">
    <span class="label">Tab bar position:</span>
    <a class="btn" href="monsterbrowser://setTabPosition?pos=top">Top tabs</a>
    <a class="btn" href="monsterbrowser://setTabPosition?pos=side">Side tabs</a>
  </div>
</div>

<div class="section">
  <h2>Startup</h2>
  <div class="row">
    <span class="label">On launch, open:</span>
    <a class="btn" href="monsterbrowser://setStartup?mode=ntp">New Tab Page</a>
    <a class="btn" href="monsterbrowser://setStartup?mode=lastSession">Restore last session</a>
  </div>
</div>

<div class="section">
  <h2>Zoom</h2>
  <div class="zoom-row">
    <span class="zoom-label">Page zoom:</span>
    <a class="btn zoom" href="monsterbrowser://zoomOut" title="Ctrl+-">&#8722;</a>
    <a class="btn zoom" href="monsterbrowser://zoomReset" title="Ctrl+0">Reset</a>
    <a class="btn zoom" href="monsterbrowser://zoomIn" title="Ctrl+=">&plus;</a>
    <span class="label" style="min-width:0;color:#666;font-size:12px;">(or use Ctrl+= / Ctrl+- / Ctrl+0)</span>
  </div>
</div>

<div class="section">
  <h2>Privacy &amp; Data</h2>
  <div class="row">
    <a class="btn danger" href="monsterbrowser://clearCookies">Clear cookies</a>
    <a class="btn danger" href="monsterbrowser://clearBrowsingData">Clear cookies &amp; cache</a>
  </div>
  <div class="row" style="margin-top:10px;">
    <a class="btn" href="monsterbrowser://showPermissions">Manage site permissions…</a>
    <span class="label" style="min-width:0;color:#666;font-size:12px;">Camera, microphone, location, notifications</span>
  </div>
</div>

<div class="section">
  <h2>Profiles</h2>
  <div class="row">
    <a class="btn" href="monsterbrowser://manageProfiles">Manage Profiles…</a>
    <span class="label" style="min-width:0;color:#666;font-size:12px;">Rename, recolor, add or remove profiles</span>
  </div>
</div>

<div class="section">
  <h2>Bookmarks</h2>
  <div class="row">
    <a class="btn" href="monsterbrowser://openBookmarkManager">Open Bookmark Manager</a>
    <span class="label" style="min-width:0;color:#666;font-size:12px;">or press Ctrl+Shift+O</span>
  </div>
  <div class="row">
    <span class="label">Bookmark bar:</span>
    <a class="btn" href="monsterbrowser://toggleBookmarkBar">Toggle</a>
    <span class="label" style="min-width:0;color:#666;font-size:12px;">or press Ctrl+Shift+B</span>
  </div>
  <div class="row">
    <a class="btn" href="monsterbrowser://importChrome">Import from Chrome/Edge</a>
  </div>
</div>

<div class="section">
  <h2>Extensions</h2>
  <div class="row">
    <span class="label">Load unpacked:</span>
    <a class="btn" href="monsterbrowser://loadExtension">Load unpacked extension…</a>
  </div>
  <div class="row">
    <span class="label">Chrome Web Store:</span>
    <a class="btn" href="https://chromewebstore.google.com">Browse extensions</a>
  </div>
  <p style="color:#666;font-size:12px;margin-top:10px;">
    On the Web Store, click "Add to Chrome" — MonsterBrowser will intercept the click
    and install the extension automatically.
  </p>
</div>

<div class="section">
  <h2>Keyboard Shortcuts</h2>
  <div class="shortcut-grid">
    <div class="shortcut-row"><span class="shortcut-desc">New tab</span><span class="shortcut-key">Ctrl+T</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Reopen closed tab</span><span class="shortcut-key">Ctrl+Shift+T</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Close tab</span><span class="shortcut-key">Ctrl+W</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Next tab</span><span class="shortcut-key">Ctrl+Tab</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Previous tab</span><span class="shortcut-key">Ctrl+Shift+Tab</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Switch to tab 1–9</span><span class="shortcut-key">Ctrl+1–9</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Focus address bar</span><span class="shortcut-key">Ctrl+L</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Reload page</span><span class="shortcut-key">Ctrl+R / F5</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Hard reload</span><span class="shortcut-key">Ctrl+Shift+R</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Stop loading</span><span class="shortcut-key">Esc</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Back</span><span class="shortcut-key">Alt+Left</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Forward</span><span class="shortcut-key">Alt+Right</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Zoom in</span><span class="shortcut-key">Ctrl+=</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Zoom out</span><span class="shortcut-key">Ctrl+-</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Reset zoom</span><span class="shortcut-key">Ctrl+0</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Open DevTools</span><span class="shortcut-key">F12</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Bookmark page</span><span class="shortcut-key">Ctrl+D</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Toggle bookmark bar</span><span class="shortcut-key">Ctrl+Shift+B</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Bookmark manager</span><span class="shortcut-key">Ctrl+Shift+O</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Downloads</span><span class="shortcut-key">Ctrl+J</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">Print</span><span class="shortcut-key">Ctrl+P</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">New window</span><span class="shortcut-key">Ctrl+N</span></div>
    <div class="shortcut-row"><span class="shortcut-desc">New incognito window</span><span class="shortcut-key">Ctrl+Shift+N</span></div>
  </div>
</div>
</body>
</html>"#, theme = THEME_CSS)
}

// ---------------------------------------------------------------------------
// Settings window (legacy Win32 dialog — kept for reference)
// ---------------------------------------------------------------------------

struct SettingsParams {
    parent_hwnd: HWND,
    tab_position: TabPosition,
    show_bookmark_bar: bool,
    parent_state_ptr: isize,
}

struct SettingsWindowData {
    parent_hwnd_raw: isize,
    parent_state_ptr: isize,
}

unsafe extern "system" fn settings_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let params_ptr = cs.lpCreateParams as *mut SettingsParams;
            let (parent_hwnd, tab_position, show_bookmark_bar, parent_state_ptr) = {
                let p = &*params_ptr;
                (p.parent_hwnd, p.tab_position, p.show_bookmark_bar, p.parent_state_ptr)
            };
            drop(Box::from_raw(params_ptr));

            let data = Box::new(SettingsWindowData {
                parent_hwnd_raw: parent_hwnd.0 as isize,
                parent_state_ptr,
            });
            let data_ptr = Box::into_raw(data);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, data_ptr as isize);

            let hinstance = GetModuleHandleW(None).unwrap_or_default();

            let label_wide: Vec<u16> = "Tab position:".encode_utf16().chain(std::iter::once(0)).collect();
            let _ = CreateWindowExW(
                Default::default(), w!("STATIC"), PCWSTR::from_raw(label_wide.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                20, 20, 150, 20, Some(hwnd), None, Some(hinstance.into()), None,
            );

            let top_wide: Vec<u16> = "Top tabs".encode_utf16().chain(std::iter::once(0)).collect();
            let _ = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(top_wide.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x0009 | 0x20000),
                20, 50, 150, 24, Some(hwnd),
                Some(HMENU(ID_RADIO_TOP as *mut _)), Some(hinstance.into()), None,
            );

            let side_wide: Vec<u16> = "Side tabs".encode_utf16().chain(std::iter::once(0)).collect();
            let _ = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(side_wide.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x0009),
                20, 80, 150, 24, Some(hwnd),
                Some(HMENU(ID_RADIO_SIDE as *mut _)), Some(hinstance.into()), None,
            );

            let bbar_wide: Vec<u16> = "Show bookmark bar".encode_utf16().chain(std::iter::once(0)).collect();
            let _ = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(bbar_wide.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x0003),
                20, 112, 180, 24, Some(hwnd),
                Some(HMENU(ID_CHK_BOOKMARK_BAR as *mut _)), Some(hinstance.into()), None,
            );

            let save_wide: Vec<u16> = "Save && Close".encode_utf16().chain(std::iter::once(0)).collect();
            let _ = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(save_wide.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                20, 148, 120, 28, Some(hwnd),
                Some(HMENU(ID_BTN_SAVE as *mut _)), Some(hinstance.into()), None,
            );

            let (check_top, check_side) = match tab_position {
                TabPosition::Top => (BST_CHECKED.0 as usize, 0usize),
                TabPosition::Side => (0usize, BST_CHECKED.0 as usize),
            };
            if let Ok(radio_top) = GetDlgItem(Some(hwnd), ID_RADIO_TOP) {
                let _ = SendMessageW(radio_top, BM_SETCHECK, Some(WPARAM(check_top)), Some(LPARAM(0)));
            }
            if let Ok(radio_side) = GetDlgItem(Some(hwnd), ID_RADIO_SIDE) {
                let _ = SendMessageW(radio_side, BM_SETCHECK, Some(WPARAM(check_side)), Some(LPARAM(0)));
            }
            if let Ok(chk_bar) = GetDlgItem(Some(hwnd), ID_CHK_BOOKMARK_BAR) {
                let chk_val = if show_bookmark_bar { BST_CHECKED.0 as usize } else { 0 };
                let _ = SendMessageW(chk_bar, BM_SETCHECK, Some(WPARAM(chk_val)), Some(LPARAM(0)));
            }

            LRESULT(0)
        }

        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            if id == ID_BTN_SAVE {
                let data_raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWindowData;
                if !data_raw.is_null() {
                    let data = &*data_raw;
                    let parent_hwnd = HWND(data.parent_hwnd_raw as *mut _);
                    let parent_state = data.parent_state_ptr as *mut WindowState;

                    if !parent_state.is_null() {
                        let new_pos = if let Ok(radio_top) = GetDlgItem(Some(hwnd), ID_RADIO_TOP) {
                            let checked = SendMessageW(radio_top, BM_GETCHECK, Some(WPARAM(0)), Some(LPARAM(0)));
                            if checked == BST_CHECKED { TabPosition::Top } else { TabPosition::Side }
                        } else { TabPosition::Top };

                        let new_show_bar = if let Ok(chk_bar) = GetDlgItem(Some(hwnd), ID_CHK_BOOKMARK_BAR) {
                            let checked = SendMessageW(chk_bar, BM_GETCHECK, Some(WPARAM(0)), Some(LPARAM(0)));
                            checked == BST_CHECKED
                        } else { false };

                        let ps = &mut *parent_state;
                        ps.tab_position = new_pos;
                        ps.show_bookmark_bar = new_show_bar;

                        let mut app_settings = settings::load();
                        app_settings.tab_position = new_pos;
                        app_settings.show_bookmark_bar = new_show_bar;
                        app_settings.active_profile_id = None;
                        settings::save(&app_settings);

                        resize_active_webview(parent_hwnd, ps);
                        InvalidateRect(Some(parent_hwnd), None, true);
                    }

                    drop(Box::from_raw(data_raw));
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                }
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }

        WM_DESTROY => {
            let data_raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWindowData;
            if !data_raw.is_null() {
                drop(Box::from_raw(data_raw));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn ensure_settings_class_registered() {
    SETTINGS_CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(settings_wndproc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            lpszClassName: SETTINGS_CLASS_NAME,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });
}

pub fn open_settings_window(parent: HWND, state_ptr: *mut WindowState) {
    ensure_settings_class_registered();

    let (tab_position, show_bookmark_bar) = unsafe {
        let s = &*state_ptr;
        (s.tab_position, s.show_bookmark_bar)
    };

    let params = Box::new(SettingsParams {
        parent_hwnd: parent,
        tab_position,
        show_bookmark_bar,
        parent_state_ptr: state_ptr as isize,
    });
    let params_ptr = Box::into_raw(params);

    let title_wide: Vec<u16> = "Settings \u{2014} MonsterBrowser"
        .encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let _ = CreateWindowExW(
            Default::default(), SETTINGS_CLASS_NAME,
            PCWSTR::from_raw(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 400, 240,
            None, None, Some(hinstance.into()), Some(params_ptr as *const _),
        );
    }
}

// ---------------------------------------------------------------------------
// Profile management window
// ---------------------------------------------------------------------------

struct ProfilesWindowState {
    parent_hwnd: HWND,
    parent_state_ptr: *mut WindowState,
    selected_idx: usize,
    list_hwnd: HWND,
    name_edit: HWND,
    btn_save: HWND,
    btn_delete: HWND,
    btn_add: HWND,
    color_rects: [RECT; 6],
    selected_color: u32,
}

fn ensure_profiles_class_registered() {
    PROFILES_CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(profiles_wndproc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(GetStockObject(NULL_BRUSH).0),
            lpszClassName: PROFILES_CLASS_NAME,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });
}

fn profiles_list_populate(psw: &ProfilesWindowState, profiles: &[Profile]) {
    unsafe {
        // Clear list
        SendMessageW(psw.list_hwnd, 0x0184 /* LB_RESETCONTENT */, Some(WPARAM(0)), Some(LPARAM(0)));
        for p in profiles {
            let mut wide: Vec<u16> = p.name.encode_utf16().chain(std::iter::once(0)).collect();
            SendMessageW(psw.list_hwnd, LB_ADDSTRING, Some(WPARAM(0)), Some(LPARAM(wide.as_mut_ptr() as isize)));
        }
    }
}

unsafe extern "system" fn profiles_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let raw = cs.lpCreateParams as *mut ProfilesWindowState;
            let psw = &mut *raw;

            let hinstance = GetModuleHandleW(None).unwrap_or_default();

            // ListBox
            psw.list_hwnd = CreateWindowExW(
                Default::default(), w!("LISTBOX"), PCWSTR::null(),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | LBS_NOTIFY | 0x800000 /* WS_BORDER */),
                10, 10, 180, 210,
                Some(hwnd), Some(HMENU(ID_PROFILES_LIST as *mut _)),
                Some(hinstance.into()), None,
            ).unwrap_or_default();

            // "Name:" static
            let name_lbl: Vec<u16> = "Name:".encode_utf16().chain(std::iter::once(0)).collect();
            let _ = CreateWindowExW(
                Default::default(), w!("STATIC"), PCWSTR::from_raw(name_lbl.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                210, 10, 180, 20,
                Some(hwnd), None, Some(hinstance.into()), None,
            );

            // Name edit
            psw.name_edit = CreateWindowExW(
                Default::default(), w!("EDIT"), PCWSTR::null(),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x800000 /* WS_BORDER */ | 0x0080 /* ES_AUTOHSCROLL */),
                210, 32, 180, 26,
                Some(hwnd), Some(HMENU(ID_PROFILES_NAME_EDIT as *mut _)),
                Some(hinstance.into()), None,
            ).unwrap_or_default();

            // Color swatches — 6 squares, 24×24, y=70, starting x=210, spaced 30px apart
            for i in 0..6usize {
                let sx = 210 + (i as i32) * 30;
                psw.color_rects[i] = RECT { left: sx, top: 70, right: sx + 24, bottom: 94 };
            }

            // Save button
            let save_lbl: Vec<u16> = "Save".encode_utf16().chain(std::iter::once(0)).collect();
            psw.btn_save = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(save_lbl.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                210, 136, 90, 26,
                Some(hwnd), Some(HMENU(ID_PROFILES_BTN_SAVE as *mut _)),
                Some(hinstance.into()), None,
            ).unwrap_or_default();

            // Delete button
            let del_lbl: Vec<u16> = "Delete".encode_utf16().chain(std::iter::once(0)).collect();
            psw.btn_delete = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(del_lbl.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                310, 136, 80, 26,
                Some(hwnd), Some(HMENU(ID_PROFILES_BTN_DELETE as *mut _)),
                Some(hinstance.into()), None,
            ).unwrap_or_default();

            // Add Profile button
            let add_lbl: Vec<u16> = "Add Profile".encode_utf16().chain(std::iter::once(0)).collect();
            psw.btn_add = CreateWindowExW(
                Default::default(), w!("BUTTON"), PCWSTR::from_raw(add_lbl.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                10, 230, 180, 26,
                Some(hwnd), Some(HMENU(ID_PROFILES_BTN_ADD as *mut _)),
                Some(hinstance.into()), None,
            ).unwrap_or_default();

            // Populate list
            let parent_state = &*psw.parent_state_ptr;
            profiles_list_populate(psw, &parent_state.profiles);
            // Select first item and load its data
            if !parent_state.profiles.is_empty() {
                SendMessageW(psw.list_hwnd, LB_SETCURSEL, Some(WPARAM(0)), Some(LPARAM(0)));
                let first = &parent_state.profiles[0];
                let mut name_wide: Vec<u16> = first.name.encode_utf16().chain(std::iter::once(0)).collect();
                SetWindowTextW(psw.name_edit, PCWSTR::from_raw(name_wide.as_ptr())).ok();
                psw.selected_color = first.color;
                psw.selected_idx = 0;
            }

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw as isize);
            LRESULT(0)
        }

        WM_PAINT => {
            let raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ProfilesWindowState;
            if raw.is_null() {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
                let _ = hdc;
                return LRESULT(0);
            }
            let psw = &*raw;

            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);

            // Background
            let bg_brush = CreateSolidBrush(hex_rgb(C_SURFACE));
            FillRect(hdc, &client, bg_brush);
            let _ = DeleteObject(bg_brush.into());

            // Draw swatches
            for (i, &color) in SWATCH_COLORS.iter().enumerate() {
                let r = psw.color_rects[i];
                let swatch_brush = CreateSolidBrush(hex_rgb(color));
                FillRect(hdc, &r, swatch_brush);
                let _ = DeleteObject(swatch_brush.into());

                // White border if selected
                if color == psw.selected_color {
                    use windows::Win32::Graphics::Gdi::{FrameRect, GetStockObject, WHITE_BRUSH};
                    let border_brush = HBRUSH(GetStockObject(WHITE_BRUSH).0);
                    let mut border = r;
                    // inflate 2px
                    border.left -= 2; border.top -= 2;
                    border.right += 2; border.bottom += 2;
                    FrameRect(hdc, &border, border_brush);
                }
            }

            EndPaint(hwnd, &ps);
            LRESULT(0)
        }

        WM_LBUTTONDOWN => {
            let raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ProfilesWindowState;
            if raw.is_null() { return LRESULT(0); }
            let psw = &mut *raw;
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            for (i, &color) in SWATCH_COLORS.iter().enumerate() {
                let r = psw.color_rects[i];
                if x >= r.left && x < r.right && y >= r.top && y < r.bottom {
                    psw.selected_color = color;
                    InvalidateRect(Some(hwnd), None, true);
                    break;
                }
            }
            LRESULT(0)
        }

        WM_COMMAND => {
            let raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ProfilesWindowState;
            if raw.is_null() { return LRESULT(0); }
            let psw = &mut *raw;

            let ctrl_id = (wparam.0 & 0xFFFF) as i32;
            let notif = ((wparam.0 >> 16) & 0xFFFF) as u32;

            if ctrl_id == ID_PROFILES_LIST && notif == LBN_SELCHANGE {
                // List selection changed — load profile into edit
                let sel = SendMessageW(psw.list_hwnd, LB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0)));
                let idx = sel.0 as usize;
                let parent_state = &*psw.parent_state_ptr;
                if idx < parent_state.profiles.len() {
                    psw.selected_idx = idx;
                    let p = &parent_state.profiles[idx];
                    let mut wide: Vec<u16> = p.name.encode_utf16().chain(std::iter::once(0)).collect();
                    SetWindowTextW(psw.name_edit, PCWSTR::from_raw(wide.as_ptr())).ok();
                    psw.selected_color = p.color;
                    InvalidateRect(Some(hwnd), None, true);
                }
            } else if ctrl_id == ID_PROFILES_BTN_SAVE {
                // Read name from edit
                let len = GetWindowTextLengthW(psw.name_edit) as usize;
                let mut buf = vec![0u16; len + 1];
                GetWindowTextW(psw.name_edit, &mut buf);
                let new_name = String::from_utf16_lossy(&buf[..len]).to_string();
                let parent_state = &mut *psw.parent_state_ptr;
                let idx = psw.selected_idx;
                if idx < parent_state.profiles.len() {
                    parent_state.profiles[idx].name = new_name.clone();
                    parent_state.profiles[idx].color = psw.selected_color;
                    profiles::save(&parent_state.profiles, parent_state.active_profile_id);
                    // Update toolbar if current profile changed
                    if parent_state.profiles[idx].id == parent_state.active_profile_id {
                        parent_state.toolbar.set_profile_name(&new_name);
                        parent_state.toolbar.set_profile_color(psw.selected_color);
                    }
                    InvalidateRect(Some(psw.parent_hwnd), None, true);
                    // Repopulate list to reflect new name
                    profiles_list_populate(psw, &parent_state.profiles);
                    SendMessageW(psw.list_hwnd, LB_SETCURSEL, Some(WPARAM(idx)), Some(LPARAM(0)));
                }
            } else if ctrl_id == ID_PROFILES_BTN_DELETE {
                let parent_state = &mut *psw.parent_state_ptr;
                if parent_state.profiles.len() <= 1 {
                    // Can't delete last profile — ignore
                } else {
                    let idx = psw.selected_idx;
                    if idx < parent_state.profiles.len() {
                        parent_state.profiles.remove(idx);
                        let new_idx = if idx >= parent_state.profiles.len() {
                            parent_state.profiles.len().saturating_sub(1)
                        } else { idx };
                        // If we deleted the active profile, switch to first
                        if !parent_state.profiles.iter().any(|p| p.id == parent_state.active_profile_id) {
                            parent_state.active_profile_id = parent_state.profiles[0].id;
                        }
                        profiles::save(&parent_state.profiles, parent_state.active_profile_id);
                        profiles_list_populate(psw, &parent_state.profiles);
                        psw.selected_idx = new_idx;
                        SendMessageW(psw.list_hwnd, LB_SETCURSEL, Some(WPARAM(new_idx)), Some(LPARAM(0)));
                        // Load newly selected profile
                        if new_idx < parent_state.profiles.len() {
                            let p = &parent_state.profiles[new_idx];
                            let mut wide: Vec<u16> = p.name.encode_utf16().chain(std::iter::once(0)).collect();
                            SetWindowTextW(psw.name_edit, PCWSTR::from_raw(wide.as_ptr())).ok();
                            psw.selected_color = p.color;
                        }
                        InvalidateRect(Some(psw.parent_hwnd), None, true);
                        InvalidateRect(Some(hwnd), None, true);
                    }
                }
            } else if ctrl_id == ID_PROFILES_BTN_ADD {
                let parent_state = &mut *psw.parent_state_ptr;
                let name = format!("Profile {}", parent_state.profiles.len() + 1);
                let new_profile = Profile::new(&name);
                parent_state.profiles.push(new_profile);
                profiles::save(&parent_state.profiles, parent_state.active_profile_id);
                profiles_list_populate(psw, &parent_state.profiles);
                let new_idx = parent_state.profiles.len() - 1;
                psw.selected_idx = new_idx;
                SendMessageW(psw.list_hwnd, LB_SETCURSEL, Some(WPARAM(new_idx)), Some(LPARAM(0)));
                let p = &parent_state.profiles[new_idx];
                let mut wide: Vec<u16> = p.name.encode_utf16().chain(std::iter::once(0)).collect();
                SetWindowTextW(psw.name_edit, PCWSTR::from_raw(wide.as_ptr())).ok();
                psw.selected_color = p.color;
                InvalidateRect(Some(hwnd), None, true);
            }

            LRESULT(0)
        }

        WM_DESTROY => {
            let raw = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ProfilesWindowState;
            if !raw.is_null() {
                drop(Box::from_raw(raw));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn open_profiles_window(parent: HWND, state_ptr: *mut WindowState) {
    ensure_profiles_class_registered();

    // Get color of first profile for initial selected_color
    let initial_color = unsafe {
        let s = &*state_ptr;
        s.profiles.first().map(|p| p.color).unwrap_or(0x0078D4)
    };

    let psw = Box::new(ProfilesWindowState {
        parent_hwnd: parent,
        parent_state_ptr: state_ptr,
        selected_idx: 0,
        list_hwnd: HWND::default(),
        name_edit: HWND::default(),
        btn_save: HWND::default(),
        btn_delete: HWND::default(),
        btn_add: HWND::default(),
        color_rects: [RECT::default(); 6],
        selected_color: initial_color,
    });
    let psw_ptr = Box::into_raw(psw);

    let title_wide: Vec<u16> = "Manage Profiles \u{2014} MonsterBrowser"
        .encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let _ = CreateWindowExW(
            Default::default(), PROFILES_CLASS_NAME,
            PCWSTR::from_raw(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 410, 300,
            None, None, Some(hinstance.into()), Some(psw_ptr as *const _),
        );
    }
}

// ---------------------------------------------------------------------------
// Bookmark helpers
// ---------------------------------------------------------------------------

fn bookmark_current_page(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };
    let (url, title) = match s.tabs.active_tab() {
        Some(tab) => (tab.url.clone(), tab.title.clone()),
        None => return,
    };
    if url.is_empty() || url == "about:blank" { return; }
    let bm_title = if title.is_empty() { url.clone() } else { title };

    // Build folder list: root folders + sub-folders
    let mut folders: Vec<(String, String)> = vec![
        ("Bookmarks bar".to_string(), "bookmark_bar".to_string()),
        ("Other bookmarks".to_string(), "other".to_string()),
    ];
    if let Some(store) = &s.bookmarks {
        for bm in store.list_children("bookmark_bar") {
            if bm.item_type == "folder" {
                folders.push((format!("  \u{25B6} {}", bm.title), bm.id));
            }
        }
        for bm in store.list_children("other") {
            if bm.item_type == "folder" {
                folders.push((format!("  \u{25B6} {}", bm.title), bm.id));
            }
        }
    }

    open_bookmark_dialog(hwnd, state_ptr, &url, &bm_title, folders);
}

struct BookmarkDlgState {
    url: String,
    hwnd_title: HWND,
    hwnd_folder: HWND,
    folder_ids: Vec<String>,
    parent_hwnd: HWND,
    parent_state: *mut WindowState,
    hfont: isize, // HFONT for all controls; deleted on WM_DESTROY
}

// Process-lifetime brush used to paint dialog backgrounds dark.
// Created once, never freed (valid for process lifetime — small leak is fine).
static DLG_BG_BRUSH: OnceLock<isize> = OnceLock::new();
fn dlg_bg_brush() -> isize {
    *DLG_BG_BRUSH.get_or_init(|| {
        unsafe { CreateSolidBrush(hex_rgb(0x1E1E1E)).0 as isize }
    })
}
static DLG_CARD_BRUSH: OnceLock<isize> = OnceLock::new();
fn dlg_card_brush() -> isize {
    *DLG_CARD_BRUSH.get_or_init(|| {
        unsafe { CreateSolidBrush(hex_rgb(0x2A2A2A)).0 as isize }
    })
}

fn open_bookmark_dialog(
    owner: HWND,
    state_ptr: *mut WindowState,
    url: &str,
    title: &str,
    folders: Vec<(String, String)>,
) {
    // Register the dialog class once
    BOOKMARK_DLG_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(bookmark_dlg_proc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(dlg_bg_brush() as *mut _),
            lpszClassName: BOOKMARK_DLG_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });

    let folder_ids: Vec<String> = folders.iter().map(|(_, id)| id.clone()).collect();

    let dlg_state = Box::new(BookmarkDlgState {
        url: url.to_string(),
        hwnd_title: HWND::default(),
        hwnd_folder: HWND::default(),
        folder_ids,
        parent_hwnd: owner,
        parent_state: state_ptr,
        hfont: 0,
    });
    let dlg_ptr = Box::into_raw(dlg_state);

    // Build the title for the window — we'll pass url+title to the dialog via a box
    let create_data = Box::new((title.to_string(), url.to_string(), folders));
    let data_ptr = Box::into_raw(create_data);

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let caption: Vec<u16> = "Add Bookmark"
            .encode_utf16().chain(std::iter::once(0)).collect();
        // Store dlg_state in the upper bits of lpCreateParams — we use a tuple
        // Actually we'll pass (dlg_ptr, data_ptr) as a Box<(*mut _, *mut _)>
        let combined = Box::new((dlg_ptr, data_ptr));
        let combined_ptr = Box::into_raw(combined);

        let bm_hwnd = CreateWindowExW(
            Default::default(),
            BOOKMARK_DLG_CLASS,
            PCWSTR::from_raw(caption.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 380, 210,
            Some(owner), None, Some(hinstance.into()),
            Some(combined_ptr as *const _),
        );
        if let Ok(h) = bm_hwnd {
            let _ = ShowWindow(h, SW_SHOW);
            let _ = SetForegroundWindow(h);
        }
    }
}

unsafe extern "system" fn bookmark_dlg_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{WM_CREATE, WM_DESTROY, WM_COMMAND, CREATESTRUCTW};

    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let combined = Box::from_raw(cs.lpCreateParams as *mut (*mut BookmarkDlgState, *mut (String, String, Vec<(String, String)>)));
            let (dlg_ptr, data_ptr) = *combined;
            let data = Box::from_raw(data_ptr);
            let (page_title, _url, folders) = *data;
            let dlg = &mut *dlg_ptr;

            let hinstance = GetModuleHandleW(None).unwrap_or_default();

            // Shared font for every control in this dialog (matches the rest
            // of the native chrome and the embedded HTML pages).
            let hfont: HFONT = CreateFontW(
                -13, 0, 0, 0, 400, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
                FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
                0, w!("Segoe UI Variable Text"),
            );
            const WM_SETFONT_LOCAL: u32 = 0x0030;

            let edit_style = WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | 0x0080 | 0x0800);
            // "Name:" label
            let lbl1: Vec<u16> = "Name:".encode_utf16().chain(std::iter::once(0)).collect();
            let lbl1_hwnd = CreateWindowExW(Default::default(), w!("STATIC"), PCWSTR::from_raw(lbl1.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                12, 18, 60, 20, Some(hwnd), None, Some(hinstance.into()), None)
                .unwrap_or_default();
            // Title edit
            let title_wide: Vec<u16> = page_title.encode_utf16().chain(std::iter::once(0)).collect();
            let hwnd_title = CreateWindowExW(Default::default(), w!("EDIT"),
                PCWSTR::from_raw(title_wide.as_ptr()),
                edit_style, 76, 14, 280, 24,
                Some(hwnd), Some(HMENU(ID_BM_TITLE as _)), Some(hinstance.into()), None)
                .unwrap_or_default();
            // "Folder:" label
            let lbl2: Vec<u16> = "Folder:".encode_utf16().chain(std::iter::once(0)).collect();
            let lbl2_hwnd = CreateWindowExW(Default::default(), w!("STATIC"), PCWSTR::from_raw(lbl2.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                12, 54, 60, 20, Some(hwnd), None, Some(hinstance.into()), None)
                .unwrap_or_default();
            // Folder combobox (CBS_DROPDOWNLIST = 3, CBS_HASSTRINGS = 0x200)
            // Note: combobox dropdown chrome is OS-owned; we dark-theme it best-effort
            // via WM_CTLCOLORLISTBOX below, but the closed-state arrow stays light on
            // some Windows builds — known limitation we accept rather than owner-draw.
            let combo_style = WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | 3 | 0x200);
            let hwnd_folder = CreateWindowExW(Default::default(), w!("COMBOBOX"),
                PCWSTR::null(), combo_style,
                76, 50, 200, 200,
                Some(hwnd), Some(HMENU(ID_BM_FOLDER as _)), Some(hinstance.into()), None)
                .unwrap_or_default();
            // Populate folders
            for (label, _id) in &folders {
                let wide: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                SendMessageW(hwnd_folder, CB_ADDSTRING, Some(WPARAM(0)),
                    Some(LPARAM(wide.as_ptr() as isize)));
            }
            SendMessageW(hwnd_folder, CB_SETCURSEL, Some(WPARAM(0)), Some(LPARAM(0)));

            // BS_OWNERDRAW (0x000B) — buttons painted via WM_DRAWITEM. Save is
            // the implicit "primary" (matched by ID_BM_SAVE in the draw handler);
            // there's no BS_DEFPUSHBUTTON because owner-draw + default conflict.
            // Enter-key auto-submit was never wired (this isn't a true dialog
            // and there's no IsDialogMessage in the loop), so no regression.
            const BS_OWNERDRAW: u32 = 0x000B;

            // "New folder" button
            let nf_label: Vec<u16> = "New folder".encode_utf16().chain(std::iter::once(0)).collect();
            let nf_hwnd = CreateWindowExW(Default::default(), w!("BUTTON"),
                PCWSTR::from_raw(nf_label.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | BS_OWNERDRAW),
                282, 48, 84, 28, Some(hwnd), Some(HMENU(ID_BM_NEW_FOLDER as _)),
                Some(hinstance.into()), None)
                .unwrap_or_default();

            // Buttons row
            let save_label: Vec<u16> = "Save".encode_utf16().chain(std::iter::once(0)).collect();
            let save_hwnd = CreateWindowExW(Default::default(), w!("BUTTON"),
                PCWSTR::from_raw(save_label.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | BS_OWNERDRAW),
                192, 144, 80, 28, Some(hwnd), Some(HMENU(ID_BM_SAVE as _)),
                Some(hinstance.into()), None)
                .unwrap_or_default();
            let cancel_label: Vec<u16> = "Cancel".encode_utf16().chain(std::iter::once(0)).collect();
            let cancel_hwnd = CreateWindowExW(Default::default(), w!("BUTTON"),
                PCWSTR::from_raw(cancel_label.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | BS_OWNERDRAW),
                284, 144, 80, 28, Some(hwnd), Some(HMENU(ID_BM_CANCEL as _)),
                Some(hinstance.into()), None)
                .unwrap_or_default();

            // Apply the unified font to every control.
            for h in [lbl1_hwnd, hwnd_title, lbl2_hwnd, hwnd_folder, nf_hwnd, save_hwnd, cancel_hwnd] {
                if !h.is_invalid() {
                    let _ = SendMessageW(h, WM_SETFONT_LOCAL,
                        Some(WPARAM(hfont.0 as usize)), Some(LPARAM(1)));
                }
            }

            dlg.hwnd_title = hwnd_title;
            dlg.hwnd_folder = hwnd_folder;
            dlg.folder_ids = folders.into_iter().map(|(_, id)| id).collect();
            dlg.hfont = hfont.0 as isize;

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, dlg_ptr as isize);
            // Focus the title edit so user can immediately edit
            let _ = SetFocus(Some(hwnd_title));
            LRESULT(0)
        }

        // Dark-theme labels: light text on dark dialog bg.
        x if x == 0x0138 /* WM_CTLCOLORSTATIC */ => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(0xE8E8E8));
            SetBkColor(hdc, hex_rgb(0x1E1E1E));
            LRESULT(dlg_bg_brush())
        }

        // Dark-theme the title edit field. Slightly elevated bg so it reads as
        // a control vs. the dialog body.
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(0xE8E8E8));
            SetBkColor(hdc, hex_rgb(0x333333));
            LRESULT(*EDIT_BG_BRUSH.get_or_init(|| {
                CreateSolidBrush(hex_rgb(0x333333)).0 as isize
            }) as _)
        }

        // Combobox dropdown list interior (when expanded).
        x if x == 0x0134 /* WM_CTLCOLORLISTBOX */ => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(0xE8E8E8));
            SetBkColor(hdc, hex_rgb(0x2A2A2A));
            LRESULT(dlg_card_brush())
        }

        // Owner-draw the buttons (BS_OWNERDRAW). Save is the primary; the
        // other two are neutral. We mimic the .btn style from the HTML pages.
        WM_DRAWITEM => {
            let dis = lparam.0 as *const DrawItemStruct;
            if !dis.is_null() {
                let item = &*dis;
                if item.ctl_type == 4 /* ODT_BUTTON */ {
                    draw_dialog_button(item, item.ctl_id == ID_BM_SAVE as u32);
                }
            }
            LRESULT(1)
        }

        WM_COMMAND => {
            let cmd_id = (wparam.0 & 0xFFFF) as i32;
            let dlg_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BookmarkDlgState;
            if dlg_ptr.is_null() { return DefWindowProcW(hwnd, msg, wparam, lparam); }
            let dlg = &mut *dlg_ptr;

            match cmd_id {
                x if x == ID_BM_SAVE => {
                    // Read title from edit control
                    let len = GetWindowTextLengthW(dlg.hwnd_title) as usize;
                    let mut title_buf = vec![0u16; len + 1];
                    GetWindowTextW(dlg.hwnd_title, &mut title_buf);
                    let title = String::from_utf16_lossy(&title_buf[..len]);

                    // Get selected folder
                    let sel = SendMessageW(dlg.hwnd_folder, CB_GETCURSEL, None, None).0 as usize;
                    let folder_id = dlg.folder_ids.get(sel)
                        .cloned()
                        .unwrap_or_else(|| "bookmark_bar".to_string());

                    // Add to bookmark store
                    let s = &mut *dlg.parent_state;
                    if s.bookmarks.is_none() {
                        let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
                            .parent().map(|p| p.to_path_buf())
                            .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
                        s.bookmarks = crate::bookmarks::BookmarkStore::open(&profile_dir).ok();
                    }
                    if let Some(store) = &mut s.bookmarks {
                        let _ = store.add_url(&folder_id, &title, &dlg.url);
                    }
                    let _ = PostMessageW(Some(dlg.parent_hwnd), WM_BOOKMARK_SAVED, WPARAM(0), LPARAM(0));
                    let _ = DestroyWindow(hwnd);
                }
                x if x == ID_BM_CANCEL => {
                    let _ = DestroyWindow(hwnd);
                }
                x if x == ID_BM_NEW_FOLDER => {
                    // Prompt for folder name, create folder, add to combo
                    let folder_name = prompt_folder_name(hwnd);
                    if let Some(name) = folder_name {
                        // Get selected parent folder
                        let sel = SendMessageW(dlg.hwnd_folder, CB_GETCURSEL, None, None).0 as usize;
                        let parent_id = dlg.folder_ids.get(sel)
                            .cloned()
                            .unwrap_or_else(|| "bookmark_bar".to_string());
                        // Use root bookmark_bar as parent if selected is itself a sub-folder
                        let actual_parent = if parent_id == "bookmark_bar" || parent_id == "other" {
                            parent_id.clone()
                        } else {
                            "bookmark_bar".to_string()
                        };
                        let s = &mut *dlg.parent_state;
                        if let Some(store) = &mut s.bookmarks {
                            let _ = store.add_folder(&actual_parent, &name);
                            // Re-query folders and get the new folder's id
                            let new_folders = store.list_children(&actual_parent);
                            if let Some(new_f) = new_folders.last() {
                                let label = format!("  \u{25B6} {}", new_f.title);
                                let label_wide: Vec<u16> = label.encode_utf16()
                                    .chain(std::iter::once(0)).collect();
                                let new_idx = SendMessageW(dlg.hwnd_folder, CB_ADDSTRING,
                                    Some(WPARAM(0)),
                                    Some(LPARAM(label_wide.as_ptr() as isize))).0 as usize;
                                dlg.folder_ids.push(new_f.id.clone());
                                // Select the newly created folder
                                SendMessageW(dlg.hwnd_folder, CB_SETCURSEL,
                                    Some(WPARAM(new_idx)), Some(LPARAM(0)));
                            }
                        }
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }

        WM_DESTROY => {
            let dlg_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BookmarkDlgState;
            if !dlg_ptr.is_null() {
                let hfont = (*dlg_ptr).hfont;
                if hfont != 0 {
                    let _ = DeleteObject(HFONT(hfont as *mut _).into());
                }
                drop(Box::from_raw(dlg_ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Owner-draw a dialog button matching the .btn / .btn.primary HTML styling.
/// `is_primary` flips it to the accent-blue look; otherwise neutral dark.
unsafe fn draw_dialog_button(item: &DrawItemStruct, is_primary: bool) {
    let hdc = HDC(item.hDC as _);
    let rc = item.rcItem;
    // ODS_SELECTED = 0x0001, ODS_FOCUS = 0x0010, ODS_DISABLED = 0x0004
    let pressed = (item.item_state & 0x0001) != 0;
    let disabled = (item.item_state & 0x0004) != 0;

    // Fill bg with dialog bg first to clear any prior content outside the rounded rect.
    let bg = HBRUSH(dlg_bg_brush() as *mut _);
    FillRect(hdc, &rc, bg);

    let (fill, border, text_color) = if disabled {
        (0x2A2A2A_u32, 0x3A3A3A_u32, 0x666666_u32)
    } else if is_primary {
        let f = if pressed { 0x0E5FA8 } else { 0x0078D4 };
        (f, f, 0xFFFFFF_u32)
    } else {
        let f = if pressed { 0x4A4A4A } else { 0x383838 };
        let b = if pressed { 0x5A5A5A } else { 0x4A4A4A };
        (f, b, 0xE8E8E8_u32)
    };

    let fill_brush = CreateSolidBrush(hex_rgb(fill));
    let border_pen = windows::Win32::Graphics::Gdi::CreatePen(
        windows::Win32::Graphics::Gdi::PS_SOLID, 1, hex_rgb(border));
    let null_brush = GetStockObject(NULL_BRUSH);

    // Filled rounded rect for the body
    let old_brush = SelectObject(hdc, fill_brush.into());
    let old_pen = SelectObject(hdc, border_pen.into());
    let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, 8, 8);
    // Draw border on top with no fill
    SelectObject(hdc, null_brush);
    let _ = RoundRect(hdc, rc.left, rc.top, rc.right - 1, rc.bottom - 1, 8, 8);
    SelectObject(hdc, old_brush);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(fill_brush.into());
    let _ = DeleteObject(border_pen.into());

    // Caption text — read directly from the button HWND.
    let mut buf = [0u16; 64];
    let len = GetWindowTextW(HWND(item.hwnd_item as *mut _), &mut buf) as usize;
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, hex_rgb(text_color));
    let mut text_rc = rc;
    DrawTextW(hdc, &mut buf[..len], &mut text_rc,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER);
}

/// Simple single-line input dialog — returns the entered string or None if cancelled.
fn prompt_folder_name(owner: HWND) -> Option<String> {
    // Use a temporary small window for folder name input
    static CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();
    const PROMPT_CLASS: PCWSTR = w!("MonsterFolderPrompt");
    const ID_PROMPT_EDIT: i32 = 6001;
    const ID_PROMPT_OK: i32 = 6002;
    const ID_PROMPT_CANCEL: i32 = 6003;

    CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(folder_prompt_proc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(dlg_bg_brush() as *mut _),
            lpszClassName: PROMPT_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });

    // Store result via thread-local Box<Option<String>>
    let result: Box<Option<String>> = Box::new(None);
    let result_ptr = Box::into_raw(result);

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let caption: Vec<u16> = "New Folder".encode_utf16().chain(std::iter::once(0)).collect();
        let data = Box::new((result_ptr, ID_PROMPT_EDIT as usize, ID_PROMPT_OK as usize, ID_PROMPT_CANCEL as usize));
        let data_ptr = Box::into_raw(data);

        if let Ok(prompt_hwnd) = CreateWindowExW(
            Default::default(), PROMPT_CLASS,
            PCWSTR::from_raw(caption.as_ptr()),
            WINDOW_STYLE(0x00CF0000 | 0x00010000),
            CW_USEDEFAULT, CW_USEDEFAULT, 300, 140,
            Some(owner), None, Some(hinstance.into()),
            Some(data_ptr as *const _),
        ) {
            // Run a mini message loop until the prompt closes
            let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
            while windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(prompt_hwnd)).as_bool() {
                if windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
                    windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
                } else {
                    break;
                }
            }
        }

        let res = Box::from_raw(result_ptr);
        *res
    }
}

unsafe extern "system" fn folder_prompt_proc(
    hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{WM_CREATE, WM_DESTROY, WM_COMMAND, CREATESTRUCTW};
    const ID_EDIT: i32 = 6001;
    const ID_OK: i32 = 6002;
    const ID_CANCEL: i32 = 6003;

    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let data_ptr = cs.lpCreateParams as *mut (*mut Option<String>, usize, usize, usize);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, data_ptr as isize);

            let hinstance = GetModuleHandleW(None).unwrap_or_default();

            // Shared font matching the rest of the app.
            let hfont: HFONT = CreateFontW(
                -13, 0, 0, 0, 400, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
                FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
                0, w!("Segoe UI Variable Text"),
            );
            const WM_SETFONT_LOCAL: u32 = 0x0030;
            const BS_OWNERDRAW: u32 = 0x000B;

            let lbl: Vec<u16> = "Folder name:".encode_utf16().chain(std::iter::once(0)).collect();
            let lbl_hwnd = CreateWindowExW(Default::default(), w!("STATIC"),
                PCWSTR::from_raw(lbl.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                10, 14, 100, 20, Some(hwnd), None, Some(hinstance.into()), None)
                .unwrap_or_default();
            let default_name: Vec<u16> = "New folder".encode_utf16().chain(std::iter::once(0)).collect();
            let edit_hwnd = CreateWindowExW(Default::default(), w!("EDIT"),
                PCWSTR::from_raw(default_name.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | 0x0080 | 0x0800),
                10, 38, 264, 24, Some(hwnd), Some(HMENU(ID_EDIT as _)),
                Some(hinstance.into()), None)
                .unwrap_or_default();
            let ok_label: Vec<u16> = "OK".encode_utf16().chain(std::iter::once(0)).collect();
            let ok_hwnd = CreateWindowExW(Default::default(), w!("BUTTON"),
                PCWSTR::from_raw(ok_label.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | BS_OWNERDRAW),
                118, 76, 72, 28, Some(hwnd), Some(HMENU(ID_OK as _)),
                Some(hinstance.into()), None)
                .unwrap_or_default();
            let cancel_label: Vec<u16> = "Cancel".encode_utf16().chain(std::iter::once(0)).collect();
            let cancel_hwnd = CreateWindowExW(Default::default(), w!("BUTTON"),
                PCWSTR::from_raw(cancel_label.as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00010000 | BS_OWNERDRAW),
                202, 76, 72, 28, Some(hwnd), Some(HMENU(ID_CANCEL as _)),
                Some(hinstance.into()), None)
                .unwrap_or_default();

            for h in [lbl_hwnd, edit_hwnd, ok_hwnd, cancel_hwnd] {
                if !h.is_invalid() {
                    let _ = SendMessageW(h, WM_SETFONT_LOCAL,
                        Some(WPARAM(hfont.0 as usize)), Some(LPARAM(1)));
                }
            }
            // Stash the HFONT in GWLP_USERDATA's high pointer so we can free it on WM_DESTROY.
            // We already use GWLP_USERDATA for data_ptr, so use a window prop instead.
            let prop_name = w!("MonsterPromptFont");
            let _ = windows::Win32::UI::WindowsAndMessaging::SetPropW(
                hwnd, prop_name, Some(windows::Win32::Foundation::HANDLE(hfont.0 as *mut _)));

            let _ = SetFocus(Some(edit_hwnd));
            let _ = SendMessageW(edit_hwnd, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1isize)));
            LRESULT(0)
        }
        x if x == 0x0138 /* WM_CTLCOLORSTATIC */ => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(0xE8E8E8));
            SetBkColor(hdc, hex_rgb(0x1E1E1E));
            LRESULT(dlg_bg_brush())
        }
        WM_CTLCOLOREDIT => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(0xE8E8E8));
            SetBkColor(hdc, hex_rgb(0x333333));
            LRESULT(*EDIT_BG_BRUSH.get_or_init(|| {
                CreateSolidBrush(hex_rgb(0x333333)).0 as isize
            }) as _)
        }
        WM_DRAWITEM => {
            let dis = lparam.0 as *const DrawItemStruct;
            if !dis.is_null() {
                let item = &*dis;
                if item.ctl_type == 4 /* ODT_BUTTON */ {
                    draw_dialog_button(item, item.ctl_id == ID_OK as u32);
                }
            }
            LRESULT(1)
        }
        WM_COMMAND => {
            let cmd = (wparam.0 & 0xFFFF) as i32;
            let data_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut (*mut Option<String>, usize, usize, usize);
            if cmd == ID_OK {
                if let Ok(edit_hwnd) = GetDlgItem(Some(hwnd), ID_EDIT) {
                    let len = GetWindowTextLengthW(edit_hwnd) as usize;
                    if len > 0 {
                        let mut buf = vec![0u16; len + 1];
                        GetWindowTextW(edit_hwnd, &mut buf);
                        let name = String::from_utf16_lossy(&buf[..len]);
                        if !data_ptr.is_null() {
                            let result_ptr = (*data_ptr).0;
                            if !result_ptr.is_null() {
                                *result_ptr = Some(name);
                            }
                        }
                    }
                }
                let _ = DestroyWindow(hwnd);
            } else if cmd == ID_CANCEL {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let data_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut (*mut Option<String>, usize, usize, usize);
            if !data_ptr.is_null() {
                drop(Box::from_raw(data_ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            // Remove + free the per-window font prop set in WM_CREATE.
            let prop_name = w!("MonsterPromptFont");
            let h = windows::Win32::UI::WindowsAndMessaging::RemovePropW(hwnd, prop_name);
            if let Ok(handle) = h {
                if !handle.0.is_null() {
                    let _ = DeleteObject(HFONT(handle.0).into());
                }
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn toggle_bookmark_bar(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };
    s.show_bookmark_bar = !s.show_bookmark_bar;
    // smoke: case "bookmark-bar-toggle" asserts on this line.
    crate::log::dbg_log(&format!("toggle_bookmark_bar: show={}", s.show_bookmark_bar));
    let mut app_settings = settings::load();
    app_settings.tab_position = s.tab_position;
    app_settings.show_bookmark_bar = s.show_bookmark_bar;
    app_settings.active_profile_id = None;
    settings::save(&app_settings);
    resize_active_webview(hwnd, s);
    unsafe { InvalidateRect(Some(hwnd), None, true); }
}

// ---------------------------------------------------------------------------
// Find-in-page bar
// ---------------------------------------------------------------------------

fn find_bar_top_y(state: &WindowState) -> i32 {
    match state.tab_position {
        TabPosition::Top  => TOOLBAR_HEIGHT + TAB_BAR_HEIGHT
            + if state.show_bookmark_bar { BOOKMARK_BAR_HEIGHT } else { 0 },
        TabPosition::Side => TOOLBAR_HEIGHT
            + if state.show_bookmark_bar { BOOKMARK_BAR_HEIGHT } else { 0 },
    }
}

unsafe fn create_find_edit(parent: HWND) -> HWND {
    let hinstance = GetModuleHandleW(None).unwrap_or_default();
    let style = WINDOW_STYLE(
        WS_CHILD.0 | WS_BORDER.0 | 0x0080 /* ES_AUTOHSCROLL */
    );
    let hwnd = CreateWindowExW(
        Default::default(),
        w!("EDIT"),
        w!(""),
        style,
        0, 0, 0, 0,
        Some(parent),
        Some(HMENU(ID_FIND_EDIT as _)),
        Some(hinstance.into()),
        None,
    ).unwrap_or_default();
    hwnd
}

fn position_find_edit(state: &WindowState, client_w: i32) {
    if state.find_bar_edit.is_invalid() { return; }
    if !state.find_bar_visible {
        unsafe { ShowWindow(state.find_bar_edit, SW_HIDE); }
        return;
    }
    let bar_y = find_bar_top_y(state);
    let edit_h = 22;
    let edit_y = bar_y + (FIND_BAR_H - edit_h) / 2;
    let edit_x = 80;
    let edit_w = (client_w - 80 - 160).max(80); // leave room for buttons on right
    unsafe {
        SetWindowPos(
            state.find_bar_edit,
            None,
            edit_x, edit_y, edit_w, edit_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        ).ok().unwrap_or_default();
        ShowWindow(state.find_bar_edit, SW_SHOWNOACTIVATE);
    }
}

fn draw_find_bar(hwnd: HWND, hdc: HDC, state: &WindowState) {
    unsafe {
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        let bar_y = find_bar_top_y(state);
        let bar_left = match state.tab_position {
            TabPosition::Top => 0,
            TabPosition::Side => side_tab_w(),
        };

        // Background strip
        let bg_brush = CreateSolidBrush(hex_rgb(C_STRIP));
        FillRect(hdc, &RECT { left: bar_left, top: bar_y, right: client.right, bottom: bar_y + FIND_BAR_H }, bg_brush);
        let _ = DeleteObject(bg_brush.into());

        // Top separator line
        let sep_brush = CreateSolidBrush(hex_rgb(C_SEPARATOR));
        FillRect(hdc, &RECT { left: bar_left, top: bar_y, right: client.right, bottom: bar_y + 1 }, sep_brush);
        let _ = DeleteObject(sep_brush.into());

        // "Find:" label
        let hfont: HFONT = CreateFontW(-13, 0, 0, 0, 400, 0, 0, 0,
            FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
            0, w!("Segoe UI Variable Text"));
        let old_font = SelectObject(hdc, hfont.into());
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, hex_rgb(C_TEXT_DIM));
        let mut lbl: Vec<u16> = "Find:".encode_utf16().chain(std::iter::once(0)).collect();
        let mut lbl_r = RECT { left: bar_left + 8, top: bar_y, right: bar_left + 75, bottom: bar_y + FIND_BAR_H };
        DrawTextW(hdc, &mut lbl, &mut lbl_r, DT_RIGHT | DT_SINGLELINE | DT_VCENTER);

        // Prev / Next / Close buttons (right side)
        let btn_y = bar_y + (FIND_BAR_H - 22) / 2;
        let close_x = client.right - 32;
        let next_x  = close_x - 52;
        let prev_x  = next_x  - 52;

        for (bx, label) in [(prev_x, "▲"), (next_x, "▼"), (close_x, "✕")] {
            let bw = if bx == close_x { 28 } else { 48 };
            let btn_r = RECT { left: bx, top: btn_y, right: bx + bw, bottom: btn_y + 22 };
            let btn_brush = CreateSolidBrush(hex_rgb(C_CTRL));
            FillRect(hdc, &btn_r, btn_brush);
            let _ = DeleteObject(btn_brush.into());

            SetTextColor(hdc, hex_rgb(C_TEXT));
            let mut lw: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
            let mut tr = btn_r.clone();
            DrawTextW(hdc, &mut lw, &mut tr, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        }

        SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont.into());
    }
}

fn toggle_find_bar(hwnd: HWND, state_ptr: *mut WindowState, force_open: bool) {
    let s = unsafe { &mut *state_ptr };
    if s.find_bar_visible && force_open {
        // Already open — just re-focus the edit
        if !s.find_bar_edit.is_invalid() {
            unsafe {
                let _ = SetFocus(Some(s.find_bar_edit));
                let _ = SendMessageW(s.find_bar_edit, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1isize)));
            }
        }
        return;
    }
    s.find_bar_visible = !s.find_bar_visible;
    // smoke: case "find-bar-open-close" asserts on this line.
    crate::log::dbg_log(&format!("toggle_find_bar: visible={}", s.find_bar_visible));
    let mut rect = RECT::default();
    unsafe { let _ = GetClientRect(hwnd, &mut rect); }
    position_find_edit(s, rect.right);
    resize_active_webview(hwnd, s);
    unsafe { InvalidateRect(Some(hwnd), None, false); }
    if s.find_bar_visible && !s.find_bar_edit.is_invalid() {
        unsafe {
            let _ = SetFocus(Some(s.find_bar_edit));
            let _ = SendMessageW(s.find_bar_edit, 0x00B1, Some(WPARAM(0)), Some(LPARAM(-1isize)));
        }
    }
}

fn close_find_bar(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };
    if !s.find_bar_visible { return; }
    s.find_bar_visible = false;
    // smoke: case "find-bar-open-close" asserts on this line.
    crate::log::dbg_log("close_find_bar: visible=false");
    // Clear the highlight by searching empty string
    if let Some(tab) = s.tabs.active_tab() {
        if let Some(wv) = &tab.webview {
            let js: Vec<u16> = "window.find('',false,false,false)".encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = wv.ExecuteScript(PCWSTR::from_raw(js.as_ptr()), None); }
        }
    }
    position_find_edit(s, 0); // hides the EDIT
    resize_active_webview(hwnd, s);
    unsafe { InvalidateRect(Some(hwnd), None, false); }
}

fn execute_find(hwnd: HWND, state_ptr: *mut WindowState, backward: bool) {
    let s = unsafe { &mut *state_ptr };
    if s.find_bar_edit.is_invalid() { return; }
    let len = unsafe { GetWindowTextLengthW(s.find_bar_edit) };
    if len == 0 {
        // Clear selection
        if let Some(tab) = s.tabs.active_tab() {
            if let Some(wv) = &tab.webview {
                let js: Vec<u16> = "window.find('',false,false,false)".encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.ExecuteScript(PCWSTR::from_raw(js.as_ptr()), None); }
            }
        }
        return;
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    unsafe { GetWindowTextW(s.find_bar_edit, &mut buf); }
    let query = String::from_utf16_lossy(&buf[..len as usize]);

    if let Some(tab) = s.tabs.active_tab() {
        if let Some(wv) = &tab.webview {
            let backward_js = if backward { "true" } else { "false" };
            let escaped = query.replace('\\', "\\\\").replace('"', "\\\"");
            let js_str = format!("window.find(\"{}\",false,{},true)", escaped, backward_js);
            let js: Vec<u16> = js_str.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = wv.ExecuteScript(PCWSTR::from_raw(js.as_ptr()), None); }
        }
    }
    let _ = hwnd;
}

fn handle_find_bar_click(hwnd: HWND, state_ptr: *mut WindowState, x: i32, _y: i32, _bar_y: i32) {
    let s = unsafe { &*state_ptr };
    let mut client = RECT::default();
    unsafe { let _ = GetClientRect(hwnd, &mut client); }

    let close_x = client.right - 32;
    let next_x  = close_x - 52;
    let prev_x  = next_x  - 52;

    if x >= close_x {
        close_find_bar(hwnd, state_ptr);
    } else if x >= next_x {
        execute_find(hwnd, state_ptr, false);
    } else if x >= prev_x {
        execute_find(hwnd, state_ptr, true);
    }
    let _ = s;
}

fn import_chrome_bookmarks(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };

    // Ensure we have an open bookmark store
    if s.bookmarks.is_none() {
        let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
        s.bookmarks = crate::bookmarks::BookmarkStore::open(&profile_dir).ok();
    }

    let store = match &mut s.bookmarks {
        Some(b) => b,
        None => return,
    };

    // Try auto-detect first
    let (found, count) = crate::bookmarks::import_chrome_with_count(store);

    if !found {
        // Auto-detect failed — offer a file picker
        if let Some(file) = pick_bookmarks_file(hwnd) {
            let c = crate::bookmarks::import_from_file(store, &file);
            show_import_result(hwnd, c);
        }
    } else {
        show_import_result(hwnd, count);
    }

    s.show_bookmark_bar = true;
    let mut app_settings = settings::load();
    app_settings.show_bookmark_bar = true;
    settings::save(&app_settings);
    resize_active_webview(hwnd, s);
    unsafe { InvalidateRect(Some(hwnd), None, true); }

    // Kick off favicon fetch for all URL bookmarks in the background
    if let Some(ref store) = s.bookmarks {
        let all_urls = store.list_all_urls();
        let domains: Vec<String> = {
            let mut seen = std::collections::HashSet::new();
            all_urls.iter()
                .filter_map(|b| b.url.as_deref().and_then(url_domain))
                .filter(|d| seen.insert(d.clone()))
                .collect()
        };
        if !domains.is_empty() {
            let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
                .parent().map(|p| p.to_path_buf())
                .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
            let favicons_dir = profile_dir.join("favicons");
            fetch_favicons_for_import(domains, favicons_dir, hwnd.0 as isize);
        }
    }
}

fn show_import_result(hwnd: HWND, count: usize) {
    let msg = if count == 0 {
        "No bookmarks were imported.\n\nThe Bookmarks file may be empty or already imported.".to_string()
    } else {
        format!("Imported {} bookmark(s).", count)
    };
    let msg_wide: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
    let title_wide: Vec<u16> = "Import Bookmarks".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
            Some(hwnd),
            windows::core::PCWSTR::from_raw(msg_wide.as_ptr()),
            windows::core::PCWSTR::from_raw(title_wide.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::MB_OK | windows::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION,
        );
    }
}

fn pick_bookmarks_file(owner: HWND) -> Option<String> {
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST,
    };
    unsafe {
        let mut file_buf = [0u16; 520];
        let filter: Vec<u16> = "Bookmarks File\0Bookmarks\0All Files\0*.*\0\0"
            .encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "Select Chrome/Edge Bookmarks File"
            .encode_utf16().chain(std::iter::once(0)).collect();
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            lpstrFilter: windows::core::PCWSTR::from_raw(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            lpstrTitle: windows::core::PCWSTR::from_raw(title.as_ptr()),
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
            ..Default::default()
        };
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            Some(String::from_utf16_lossy(&file_buf[..end]))
        } else {
            None
        }
    }
}

// Base ID for bookmark popup menu items. High enough to not clash with other menu IDs.
const BKMK_MENU_ID_BASE: usize = 0x3000;

/// Create a 16×16 folder icon bitmap for use as a Win32 menu item bitmap.
/// Uses a 32-bit ARGB DIBSection so that transparent corners alpha-blend correctly
/// in Windows 11 menus. The folder is tinted with the active profile color.
/// Caller must DeleteObject the returned handle.
// Bundled folder icon. Tinted at draw-time with the active profile color.
const FOLDER_PNG_BYTES: &[u8] = include_bytes!("../../assets/folder.png");

fn folder_png_path() -> Option<&'static str> {
    static PATH: OnceLock<Option<String>> = OnceLock::new();
    PATH.get_or_init(|| {
        let temp = std::env::var("TEMP").or_else(|_| std::env::var("TMP")).ok()?;
        let p = std::path::PathBuf::from(temp).join("monsterbrowser_folder.png");
        if !p.exists() {
            std::fs::write(&p, FOLDER_PNG_BYTES).ok()?;
        }
        Some(p.to_string_lossy().into_owned())
    }).as_deref()
}

struct FolderSrc {
    pixels: Vec<u32>, // straight ARGB, 0xAARRGGBB
    w: i32,
    h: i32,
}

thread_local! {
    static FOLDER_SRC: std::cell::OnceCell<Option<FolderSrc>> = std::cell::OnceCell::new();
    // Cached tinted DIB — rebuilt when (color, w, h) changes.
    static FOLDER_TINTED: std::cell::RefCell<Option<(HBITMAP, u32, i32, i32)>>
        = std::cell::RefCell::new(None);
}

fn folder_src() -> Option<FolderSrc> {
    unsafe {
        WINDOW_GDIPLUS_TOKEN.get_or_init(|| {
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                DebugEventCallback: 0isize,
                SuppressBackgroundThread: windows::core::BOOL(0),
                SuppressExternalCodecs: windows::core::BOOL(0),
            };
            let mut token = 0usize;
            let mut output = GdiplusStartupOutput::default();
            GdiplusStartup(&mut token, &input, &mut output);
            token
        });

        let path = folder_png_path()?;
        let path_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let mut bitmap: *mut GpBitmap = std::ptr::null_mut();
        if GdipCreateBitmapFromFile(PCWSTR::from_raw(path_wide.as_ptr()), &mut bitmap) != GdipOk {
            return None;
        }
        let mut w_u: u32 = 0;
        let mut h_u: u32 = 0;
        GdipGetImageWidth(bitmap as *mut GpImage, &mut w_u);
        GdipGetImageHeight(bitmap as *mut GpImage, &mut h_u);
        let w = w_u as i32;
        let h = h_u as i32;
        if w <= 0 || h <= 0 {
            GdipDisposeImage(bitmap as *mut GpImage);
            return None;
        }

        // Lock as 32bpp ARGB (straight alpha).
        const PIXEL_FORMAT_32BPP_ARGB: i32 = 0x0026200A;
        let rect = GpRect { X: 0, Y: 0, Width: w, Height: h };
        let mut data = BitmapData::default();
        let lock = GdipBitmapLockBits(
            bitmap,
            &rect,
            ImageLockModeRead.0 as u32,
            PIXEL_FORMAT_32BPP_ARGB,
            &mut data,
        );
        if lock != GdipOk {
            GdipDisposeImage(bitmap as *mut GpImage);
            return None;
        }
        let mut pixels = vec![0u32; (w * h) as usize];
        let stride = data.Stride;
        let scan0 = data.Scan0 as *const u8;
        for y in 0..h {
            let row_ptr = scan0.offset((y as isize) * (stride as isize)) as *const u32;
            for x in 0..w {
                pixels[(y * w + x) as usize] = *row_ptr.offset(x as isize);
            }
        }
        GdipBitmapUnlockBits(bitmap, &mut data);
        GdipDisposeImage(bitmap as *mut GpImage);
        Some(FolderSrc { pixels, w, h })
    }
}

/// Build a premultiplied ARGB DIB at (dst_w, dst_h) by tinting the source PNG with `color`.
/// For each destination pixel, samples nearest-neighbor from source, then computes:
///   tinted_RGB = (src_R/255 * color_R, src_G/255 * color_G, src_B/255 * color_B)
///   tinted_A   = src_A
///   premul_RGB = tinted_RGB * tinted_A / 255
unsafe fn make_tinted_folder_dib(src: &FolderSrc, color: u32, dst_w: i32, dst_h: i32) -> Option<HBITMAP> {
    let bi = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: dst_w,
        biHeight: -dst_h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: 0,
        ..Default::default()
    };
    let bmi = BITMAPINFO { bmiHeader: bi, bmiColors: [RGBQUAD::default()] };
    let mut bits_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
    let screen_dc = GetDC(None);
    let Ok(dib) = CreateDIBSection(Some(screen_dc), &bmi, DIB_USAGE(0), &mut bits_ptr, None, 0) else {
        ReleaseDC(None, screen_dc);
        return None;
    };
    ReleaseDC(None, screen_dc);

    let dst = std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (dst_w * dst_h) as usize);
    let cr = ((color >> 16) & 0xFF) as u32;
    let cg = ((color >> 8) & 0xFF) as u32;
    let cb = (color & 0xFF) as u32;

    for dy in 0..dst_h {
        // Box-filter: average all source pixels mapping to this destination pixel.
        let sy0 = (dy * src.h) / dst_h;
        let sy1 = (((dy + 1) * src.h) / dst_h).max(sy0 + 1).min(src.h);
        for dx in 0..dst_w {
            let sx0 = (dx * src.w) / dst_w;
            let sx1 = (((dx + 1) * src.w) / dst_w).max(sx0 + 1).min(src.w);
            let mut sum_a: u32 = 0;
            let mut sum_r: u32 = 0;
            let mut sum_g: u32 = 0;
            let mut sum_b: u32 = 0;
            let mut count: u32 = 0;
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let s = src.pixels[(sy * src.w + sx) as usize];
                    sum_a += (s >> 24) & 0xFF;
                    sum_r += (s >> 16) & 0xFF;
                    sum_g += (s >> 8) & 0xFF;
                    sum_b += s & 0xFF;
                    count += 1;
                }
            }
            if count == 0 { count = 1; }
            let sa = sum_a / count;
            let sr = sum_r / count;
            let sg = sum_g / count;
            let sb = sum_b / count;
            // Tint: scale color by source brightness.
            let tr = sr * cr / 255;
            let tg = sg * cg / 255;
            let tb = sb * cb / 255;
            // Premultiply for AlphaBlend with AC_SRC_ALPHA.
            let pr = (tr * sa / 255) & 0xFF;
            let pg = (tg * sa / 255) & 0xFF;
            let pb = (tb * sa / 255) & 0xFF;
            dst[(dy * dst_w + dx) as usize] = (sa << 24) | (pr << 16) | (pg << 8) | pb;
        }
    }

    Some(dib)
}

/// Draw the folder icon tinted with `color` into `hdc` at (x, y, w, h).
/// Returns true on success; false to indicate the caller should fall back to a rect-based icon.
unsafe fn draw_folder_icon(hdc: HDC, x: i32, y: i32, w: i32, h: i32, color: u32) -> bool {
    if w <= 0 || h <= 0 { return false; }

    // Fast path: tinted cache already matches.
    let cached = FOLDER_TINTED.with(|c| {
        c.borrow().and_then(|(hbm, col, cw, ch)| {
            if col == color && cw == w && ch == h { Some(hbm) } else { None }
        })
    });

    let hbm = if let Some(hbm) = cached {
        hbm
    } else {
        // Need to (re)build. Load the source once if not cached.
        let Some(src) = folder_src_once() else { return false; };
        let new_hbm = match make_tinted_folder_dib(&src, color, w, h) {
            Some(h) => h,
            None => return false,
        };
        FOLDER_TINTED.with(|c| {
            let mut slot = c.borrow_mut();
            if let Some((old, _, _, _)) = slot.take() {
                let _ = DeleteObject(old.into());
            }
            *slot = Some((new_hbm, color, w, h));
        });
        new_hbm
    };

    let mem = CreateCompatibleDC(Some(hdc));
    let old_bm = SelectObject(mem, hbm.into());
    let bf = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let _ = AlphaBlend(hdc, x, y, w, h, mem, 0, 0, w, h, bf);
    SelectObject(mem, old_bm);
    DeleteDC(mem);
    true
}

unsafe fn make_folder_menu_bitmap(profile_color: u32) -> Option<HBITMAP> {
    let w = 16i32;
    let h = 16i32;

    let bi = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: 0,
        ..Default::default()
    };
    let bmi = BITMAPINFO { bmiHeader: bi, bmiColors: [RGBQUAD::default()] };
    let mut bits_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
    let screen_dc = GetDC(None);
    let Ok(dib) = CreateDIBSection(Some(screen_dc), &bmi, DIB_USAGE(0), &mut bits_ptr, None, 0) else {
        ReleaseDC(None, screen_dc);
        return None;
    };
    ReleaseDC(None, screen_dc);

    // Zero-init: fully transparent.
    let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (w * h) as usize);
    for px in pixels.iter_mut() { *px = 0; }

    // Try to use the bundled PNG; fall back to legacy rect drawing if it fails.
    let used_png = match folder_src_once() {
        Some(src) => {
            let cr = ((profile_color >> 16) & 0xFF) as u32;
            let cg = ((profile_color >> 8) & 0xFF) as u32;
            let cb = (profile_color & 0xFF) as u32;
            for dy in 0..h {
                let sy = ((dy * 2 + 1) * src.h) / (h * 2);
                let sy = sy.clamp(0, src.h - 1);
                for dx in 0..w {
                    let sx = ((dx * 2 + 1) * src.w) / (w * 2);
                    let sx = sx.clamp(0, src.w - 1);
                    let s = src.pixels[(sy * src.w + sx) as usize];
                    let sa = (s >> 24) & 0xFF;
                    let sr = (s >> 16) & 0xFF;
                    let sg = (s >> 8) & 0xFF;
                    let sb = s & 0xFF;
                    let tr = sr * cr / 255;
                    let tg = sg * cg / 255;
                    let tb = sb * cb / 255;
                    // Premultiplied for menu AlphaBlend.
                    let pr = (tr * sa / 255) & 0xFF;
                    let pg = (tg * sa / 255) & 0xFF;
                    let pb = (tb * sa / 255) & 0xFF;
                    pixels[(dy * w + dx) as usize] = (sa << 24) | (pr << 16) | (pg << 8) | pb;
                }
            }
            true
        }
        None => false,
    };

    if !used_png {
        // Legacy rect folder: tab(5×3) + body(12×8), origin at (2,3).
        let screen_dc2 = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen_dc2));
        ReleaseDC(None, screen_dc2);
        let old = SelectObject(dc, dib.into());
        let tab_color = blend_color(profile_color, 0xFFFFFF, 80);
        let ox = 2i32;
        let oy = 3i32;
        let tab_brush = CreateSolidBrush(hex_rgb(tab_color));
        FillRect(dc, &RECT { left: ox, top: oy, right: ox + 5, bottom: oy + 3 }, tab_brush);
        let _ = DeleteObject(tab_brush.into());
        let body_brush = CreateSolidBrush(hex_rgb(profile_color));
        FillRect(dc, &RECT { left: ox, top: oy + 2, right: ox + 12, bottom: oy + 10 }, body_brush);
        let _ = DeleteObject(body_brush.into());
        let _ = GdiFlush();
        for y in 0..h {
            for x in 0..w {
                let in_tab  = x >= ox && x < ox + 5  && y >= oy     && y < oy + 3;
                let in_body = x >= ox && x < ox + 12 && y >= oy + 2 && y < oy + 10;
                if in_tab || in_body {
                    pixels[(y * w + x) as usize] |= 0xFF000000;
                }
            }
        }
        SelectObject(dc, old);
        DeleteDC(dc);
    }

    Some(dib)
}

/// Helper: thread-local lazy-load. Returns owned struct (clones pixel buffer).
fn folder_src_once() -> Option<FolderSrc> {
    FOLDER_SRC.with(|c| {
        c.get_or_init(folder_src);
        c.get().and_then(|opt| opt.as_ref()).map(|s| FolderSrc {
            pixels: s.pixels.clone(),
            w: s.w,
            h: s.h,
        })
    })
}

/// Create a 32-bit ARGB DIBSection copy of a favicon HBITMAP for use as a Win32 menu item bitmap.
/// Using a DIBSection lets Windows 11 alpha-blend the bitmap so transparent favicon corners
/// vanish instead of showing a solid background rectangle.
/// Caller must call DeleteObject on the returned HBITMAP.
unsafe fn make_menu_bitmap(hbm_raw: isize) -> Option<HBITMAP> {
    let src = HBITMAP(hbm_raw as *mut _);
    let mut bm = BITMAP::default();
    if GetObjectW(src.into(), std::mem::size_of::<BITMAP>() as i32,
        Some(&mut bm as *mut _ as *mut _)) == 0
    {
        return None;
    }
    let w = bm.bmWidth.max(1);
    let h = bm.bmHeight.max(1);

    let bi = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w,
        biHeight: -h,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: 0,
        ..Default::default()
    };
    let bmi = BITMAPINFO { bmiHeader: bi, bmiColors: [RGBQUAD::default()] };
    let mut bits_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
    let screen_dc = GetDC(None);
    let Ok(dib) = CreateDIBSection(Some(screen_dc), &bmi, DIB_USAGE(0), &mut bits_ptr, None, 0) else {
        ReleaseDC(None, screen_dc);
        return None;
    };
    let dst_dc = CreateCompatibleDC(Some(screen_dc));
    ReleaseDC(None, screen_dc);
    let old_dst = SelectObject(dst_dc, dib.into());

    // Zero-init: all pixels transparent
    let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (w * h) as usize);
    for px in pixels.iter_mut() { *px = 0; }

    // BitBlt copies RGB from source; GDI leaves alpha=0 in the DIBSection
    let src_dc = CreateCompatibleDC(Some(dst_dc));
    let old_src = SelectObject(src_dc, src.into());
    let _ = BitBlt(dst_dc, 0, 0, w, h, Some(src_dc), 0, 0, SRCCOPY);
    SelectObject(src_dc, old_src);
    DeleteDC(src_dc);

    let _ = GdiFlush();

    // Alpha fix-up: pixels with non-zero RGB were drawn by GDI and should be opaque.
    // Fully transparent source pixels have RGB=0 and remain transparent.
    for px in pixels.iter_mut() {
        if *px & 0x00FFFFFF != 0 {
            *px |= 0xFF000000;
        }
    }

    SelectObject(dst_dc, old_dst);
    DeleteDC(dst_dc);
    Some(dib)
}

/// Recursively build a popup HMENU for a bookmark folder.
/// URL items are assigned sequential IDs starting at BKMK_MENU_ID_BASE.
/// `url_table[id - BKMK_MENU_ID_BASE]` gives the URL for that item.
/// `wide_holder` keeps encoded UTF-16 strings alive for the duration of TrackPopupMenu.
/// `bmp_holder` collects newly created per-menu bitmaps; caller must DeleteObject each one.
/// `folder_hbm` is a shared folder icon bitmap (not owned here; caller deletes it).
fn build_bookmark_menu(
    store: &crate::bookmarks::BookmarkStore,
    parent_id: &str,
    url_table: &mut Vec<String>,
    wide_holder: &mut Vec<Vec<u16>>,
    favicon_cache: &std::collections::HashMap<String, isize>,
    bmp_holder: &mut Vec<HBITMAP>,
    folder_hbm: Option<HBITMAP>,
) -> HMENU {
    let menu = unsafe { CreatePopupMenu().unwrap_or(HMENU(std::ptr::null_mut())) };
    let children = store.list_children(parent_id);
    let mut pos: u32 = 0;
    for item in &children {
        let wide: Vec<u16> = item.title.encode_utf16().chain(std::iter::once(0)).collect();
        if item.item_type == "folder" {
            let sub = build_bookmark_menu(store, &item.id, url_table, wide_holder, favicon_cache, bmp_holder, folder_hbm);
            unsafe {
                let _ = AppendMenuW(menu, MF_POPUP | MF_STRING, sub.0 as usize, windows::core::PCWSTR(wide.as_ptr()));
                // Set folder icon by position (MF_POPUP items have no stable command ID)
                if let Some(hbm) = folder_hbm {
                    let mii = MENUITEMINFOW {
                        cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                        fMask: MIIM_BITMAP,
                        hbmpItem: hbm,
                        ..Default::default()
                    };
                    let _ = SetMenuItemInfoW(menu, pos, true, &mii);
                }
            }
        } else {
            let id = BKMK_MENU_ID_BASE + url_table.len();
            url_table.push(item.url.clone().unwrap_or_default());
            unsafe {
                let _ = AppendMenuW(menu, MF_STRING, id, windows::core::PCWSTR(wide.as_ptr()));
            }
            // Set favicon bitmap on this menu item if available.
            let url_str = item.url.clone().unwrap_or_default();
            if let Some(domain) = url_domain(&url_str) {
                if let Some(&hbm_raw) = favicon_cache.get(&domain) {
                    if let Some(menu_hbm) = unsafe { make_menu_bitmap(hbm_raw) } {
                        let mii = MENUITEMINFOW {
                            cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                            fMask: MIIM_BITMAP,
                            hbmpItem: menu_hbm,
                            ..Default::default()
                        };
                        unsafe { let _ = SetMenuItemInfoW(menu, id as u32, false, &mii); }
                        bmp_holder.push(menu_hbm);
                    }
                }
            }
        }
        wide_holder.push(wide);
        pos += 1;
    }
    menu
}

fn handle_bookmark_bar_click(hwnd: HWND, state_ptr: *mut WindowState, click_x: i32) {
    let s = unsafe { &mut *state_ptr };
    let bar_items = s.bookmarks.as_ref().map(|b| b.list_bar()).unwrap_or_default();
    let bar_y = match s.tab_position {
        crate::settings::TabPosition::Top => TOOLBAR_HEIGHT + TAB_BAR_HEIGHT,
        crate::settings::TabPosition::Side => TOOLBAR_HEIGHT,
    };
    let bar_left = match s.tab_position {
        crate::settings::TabPosition::Top => 0,
        crate::settings::TabPosition::Side => side_tab_w(),
    };

    // Measure item widths using a temporary DC with the same font as draw_bookmark_bar.
    let hdc = unsafe { GetDC(Some(hwnd)) };
    let hfont: HFONT = unsafe { CreateFontW(
        -12, 0, 0, 0, 400, 0, 0, 0,
        FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
        FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
        0, w!("Segoe UI Variable Text"),
    ) };
    let old_font = unsafe { SelectObject(hdc, hfont.into()) };

    let mut x = bar_left + BOOKMARK_ITEM_START_X;
    for item in &bar_items {
        let text_w = unsafe { bm_measure_text(hdc, &item.title).min(BOOKMARK_TEXT_MAX) };
        let item_w = bm_item_w(text_w);
        if click_x >= x && click_x < x + item_w {
            unsafe {
                SelectObject(hdc, old_font);
                let _ = DeleteObject(hfont.into());
                ReleaseDC(Some(hwnd), hdc);
            }
            if item.item_type == "url" {
                if let Some(url) = &item.url {
                    let url = url.clone();
                    if let Some(tab) = s.tabs.active_tab() {
                        if let Some(wv) = tab.webview.clone() {
                            navigate_webview(&wv, &url);
                            if let Some(t) = s.tabs.active_tab_mut() { t.url = url.clone(); }
                            s.toolbar.set_address(&url);
                            unsafe { InvalidateRect(Some(hwnd), None, false); }
                        }
                    }
                }
            } else {
                let folder_id = item.id.clone();
                let mut url_table: Vec<String> = Vec::new();
                let mut wide_holder: Vec<Vec<u16>> = Vec::new();
                let mut bmp_holder: Vec<HBITMAP> = Vec::new();
                let favicon_cache = s.favicon_cache.clone();
                let profile_color = s.profiles.iter()
                    .find(|p| p.id == s.active_profile_id)
                    .map(|p| p.color)
                    .unwrap_or(C_FOLDER_BODY);
                let folder_hbm = unsafe { make_folder_menu_bitmap(profile_color) };
                let menu = if let Some(store) = s.bookmarks.as_ref() {
                    build_bookmark_menu(store, &folder_id, &mut url_table, &mut wide_holder, &favicon_cache, &mut bmp_holder, folder_hbm)
                } else {
                    if let Some(hbm) = folder_hbm { unsafe { let _ = DeleteObject(hbm.into()); } }
                    return;
                };
                let menu_brush = unsafe { apply_menu_tint(menu, s) };
                let mut pt = POINT { x, y: bar_y + BOOKMARK_BAR_HEIGHT };
                unsafe { ClientToScreen(hwnd, &mut pt); }
                let chosen = unsafe {
                    TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD, pt.x, pt.y, Some(0), hwnd, None)
                };
                unsafe { let _ = DestroyMenu(menu); }
                unsafe { let _ = DeleteObject(menu_brush.into()); }
                // Delete per-menu favicon copies and the shared folder icon
                for hbm in bmp_holder {
                    unsafe { let _ = DeleteObject(hbm.into()); }
                }
                if let Some(hbm) = folder_hbm { unsafe { let _ = DeleteObject(hbm.into()); } }
                let chosen_id = chosen.0 as usize;
                if chosen_id >= BKMK_MENU_ID_BASE {
                    let idx = chosen_id - BKMK_MENU_ID_BASE;
                    if idx < url_table.len() {
                        let url = url_table[idx].clone();
                        if !url.is_empty() {
                            if let Some(tab) = s.tabs.active_tab() {
                                if let Some(wv) = tab.webview.clone() {
                                    navigate_webview(&wv, &url);
                                    if let Some(t) = s.tabs.active_tab_mut() { t.url = url.clone(); }
                                    s.toolbar.set_address(&url);
                                    unsafe { InvalidateRect(Some(hwnd), None, false); }
                                }
                            }
                        }
                    }
                }
            }
            return;
        }
        x += item_w + BOOKMARK_ITEM_GAP;
    }

    // No item hit — release DC
    unsafe {
        SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont.into());
        ReleaseDC(Some(hwnd), hdc);
    }
}

// ---------------------------------------------------------------------------
// Polling / navigation helpers
// ---------------------------------------------------------------------------

fn poll_webview_state(hwnd: HWND, state: &mut WindowState) {
    let active_idx = state.tabs.active;
    let tab_count = state.tabs.tabs.len();
    let mut need_redraw = false;

    for i in 0..tab_count {
        // Clone the webview so we can release the tab borrow before mutating.
        let wv = match &state.tabs.tabs[i].webview {
            Some(w) => w.clone(),
            None => continue,
        };
        let is_active = i == active_idx;

        // --- Title ---
        let mut title_p = windows::core::PWSTR::null();
        if unsafe { wv.DocumentTitle(&mut title_p) }.is_ok() {
            let title = pwstr_to_string(title_p);
            if !title.is_empty() && title != state.tabs.tabs[i].title {
                state.tabs.tabs[i].title = title.clone();
                need_redraw = true;
                if is_active {
                    let prefix = if state.is_incognito { "Incognito \u{2014} " } else { "" };
                    let caption: Vec<u16> = format!("{prefix}{title} \u{2014} MonsterBrowser")
                        .encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe { let _ = SetWindowTextW(hwnd, PCWSTR::from_raw(caption.as_ptr())); }
                }
            }
        }

        // --- URL / address bar / history (active tab only for address/history) ---
        let mut src_p = windows::core::PWSTR::null();
        if unsafe { wv.Source(&mut src_p) }.is_ok() {
            let url = pwstr_to_string(src_p);
            if !url.is_empty() && url != "about:blank" {
                if url != state.tabs.tabs[i].url {
                    state.tabs.tabs[i].url = url.clone();
                    need_redraw = true;
                }
                if is_active {
                    let title_for_hist = state.tabs.tabs[i].title.clone();
                    if !state.is_incognito && !title_for_hist.is_empty() {
                        if let Some(hist) = &mut state.history {
                            hist.record(&url, &title_for_hist);
                        }
                    }
                    let addr_focused = unsafe { GetFocus() == state.toolbar.hwnd_address };
                    if !addr_focused {
                        state.toolbar.set_address(&url);
                    }
                    state.toolbar.set_security(url.starts_with("https://"));
                }

                // Update favicon from cache if available (works for all tabs).
                if let Some(domain) = url_domain(&url) {
                    let hbm_raw = state.favicon_cache.get(&domain).copied().unwrap_or(0);
                    if hbm_raw != 0 && state.tabs.tabs[i].favicon_hbm != hbm_raw {
                        state.tabs.tabs[i].favicon_hbm = hbm_raw;
                        need_redraw = true;
                    }
                    // Domain we haven't tried to fetch yet → kick off a fetch.
                    // Idempotent on disk (file exists check), so re-asks are cheap;
                    // but the in-memory dedup avoids spawning a thread per poll tick.
                    if hbm_raw == 0 && !state.favicon_fetch_requested.contains(&domain) {
                        state.favicon_fetch_requested.insert(domain.clone());
                        let profile_dir = crate::profiles::data_dir(&state.active_profile_id)
                            .parent().map(|p| p.to_path_buf())
                            .unwrap_or_else(|| crate::profiles::data_dir(&state.active_profile_id));
                        let favicons_dir = profile_dir.join("favicons");
                        fetch_favicons_for_import(vec![domain], favicons_dir, hwnd.0 as isize);
                    }
                }
            }
        }
    }

    if need_redraw {
        unsafe { InvalidateRect(Some(hwnd), None, false); }
    }
}

fn navigate_from_address_bar(state: &mut WindowState) {
    let wv = match state.tabs.active_tab() {
        Some(tab) => match &tab.webview {
            Some(w) => w.clone(),
            None => return,
        },
        None => return,
    };
    // User typing a URL into the active tab → that tab is no longer the
    // downloads page, even if it was. Stop auto-refreshing it.
    if state.downloads_page_tab == Some(state.tabs.active) {
        state.downloads_page_tab = None;
    }
    let raw = state.toolbar.get_address();
    let url = canonicalise_input(&raw);
    // Pre-record the typed URL so typing it again finds it via history.
    // Only for URL-like inputs (not search queries) to avoid polluting history.
    // The title is the raw typed text; poll_webview_state will overwrite it with the
    // real page title once the page loads.
    let raw_trimmed = raw.trim().to_string();
    if !state.is_incognito && looks_like_url(&raw_trimmed) {
        if let Some(hist) = &mut state.history {
            hist.record(&url, &raw_trimmed);
        }
    }
    state.toolbar.set_address(&url);
    if let Some(tab) = state.tabs.active_tab_mut() {
        tab.url = url.clone();
    }
    // smoke: case "address-bar-navigate" asserts on this line.
    crate::log::dbg_log(&format!("navigate_from_address_bar: url={}", url));
    navigate_webview(&wv, &url);
}

fn navigate_webview(wv: &ICoreWebView2, url: &str) {
    if url.starts_with("monsterbrowser://") {
        // Bare monsterbrowser:// shows settings page directly.
        // Action URLs (monsterbrowser://importChrome etc.) use Navigate() so
        // NavigationStarting fires and dispatches the action.
        let path = url.trim_start_matches("monsterbrowser://");
        if path.is_empty() || path == "settings" {
            let html = settings_page_html();
            let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
        } else {
            let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = wv.Navigate(PCWSTR::from_raw(wide.as_ptr())); }
        }
        return;
    }
    // Always canonicalise — Navigate() requires a fully-qualified URL.
    // Policy values like "intranet.example.com" (no scheme) would silently fail otherwise.
    let canonical = canonicalise_input(url);
    let wide: Vec<u16> = canonical.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { let _ = wv.Navigate(PCWSTR::from_raw(wide.as_ptr())); }
}

fn canonicalise_input(input: &str) -> String {
    let s = input.trim();
    if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("file://")
        || s.starts_with("monsterbrowser://") || s.starts_with("data:") || s.starts_with("about:") {
        s.to_string()
    } else if looks_like_url(s) {
        format!("https://{s}")
    } else {
        let encoded: String = s.chars().map(|c| {
            if c.is_alphanumeric() || "-_.~".contains(c) { c.to_string() }
            else { format!("%{:02X}", c as u32) }
        }).collect();
        let engine = settings::load().search_engine;
        match engine.as_str() {
            "bing" => format!("https://www.bing.com/search?q={encoded}"),
            "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
            _ => format!("https://www.google.com/search?q={encoded}"),
        }
    }
}

fn looks_like_url(s: &str) -> bool {
    let host = s.split('/').next().unwrap_or("");
    host.contains('.') && !s.contains(' ')
}

fn extract_crx_ext_id(url: &str) -> Option<String> {
    // URL-decode %3D→= and %26→& then find id=<32 lowercase chars>
    let decoded = url.replace("%3D", "=").replace("%26", "&").replace("%3d", "=").replace("%26", "&");
    let id_start = decoded.find("id=")? + 3;
    let rest = &decoded[id_start..];
    let id_end = rest.find(|c: char| !c.is_ascii_lowercase()).unwrap_or(rest.len());
    let id = &rest[..id_end];
    if id.len() == 32 { Some(id.to_string()) } else { None }
}

fn pwstr_to_string(p: windows::core::PWSTR) -> String {
    if p.is_null() { return String::new(); }
    unsafe {
        let s = p.to_string().unwrap_or_default();
        windows::Win32::System::Com::CoTaskMemFree(Some(p.as_ptr() as *mut _));
        s
    }
}

// ---------------------------------------------------------------------------
// Avatar / profile-picture helpers
// ---------------------------------------------------------------------------

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let search = format!("\"{}\":", key);
    let pos = json.find(&search)?;
    let after = json[pos + search.len()..].trim_start();
    if after.starts_with('"') {
        let after = &after[1..];
        let end = after.find('"')?;
        Some(after[..end].to_string())
    } else {
        None
    }
}

fn avatar_path_for_profile(id: uuid::Uuid) -> std::path::PathBuf {
    crate::profiles::data_dir(&id)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| crate::profiles::data_dir(&id))
        .join("avatar.jpg")
}

fn load_profile_photo_hbm(path: &str) -> isize {
    unsafe {
        WINDOW_GDIPLUS_TOKEN.get_or_init(|| {
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                DebugEventCallback: 0isize,
                SuppressBackgroundThread: windows::core::BOOL(0),
                SuppressExternalCodecs: windows::core::BOOL(0),
            };
            let mut token = 0usize;
            let mut output = GdiplusStartupOutput::default();
            GdiplusStartup(&mut token, &input, &mut output);
            token
        });
        let path_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let mut bitmap: *mut GpBitmap = std::ptr::null_mut();
        if GdipCreateBitmapFromFile(PCWSTR::from_raw(path_wide.as_ptr()), &mut bitmap) != GdipOk {
            return 0;
        }
        let mut hbm = HBITMAP::default();
        let ok = GdipCreateHBITMAPFromBitmap(bitmap, &mut hbm, 0x00303030u32) == GdipOk;
        GdipDisposeImage(bitmap as *mut GpImage);
        if ok { hbm.0 as isize } else { 0 }
    }
}

/// Create a 28×28 32-bit ARGB DIBSection for use as a menu item bitmap.
/// The circle area is fully opaque; corners are alpha=0 so the menu blends them away.
/// Caller must DeleteObject the returned HBITMAP.
unsafe fn make_profile_menu_bitmap(p: &crate::profiles::Profile) -> HBITMAP {
    let size: i32 = 28;

    // Create a 32-bit top-down DIBSection (alpha in the 4th byte).
    // Windows Vista+ menu rendering uses AlphaBlend for such bitmaps.
    let bi = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: size,
        biHeight: -size, // top-down
        biPlanes: 1,
        biBitCount: 32,
        biCompression: 0, // BI_RGB
        ..Default::default()
    };
    let bmi = BITMAPINFO { bmiHeader: bi, bmiColors: [RGBQUAD::default()] };
    let mut bits_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
    let screen_dc = GetDC(None);
    let Ok(dib) = CreateDIBSection(Some(screen_dc), &bmi, DIB_USAGE(0), &mut bits_ptr, None, 0) else {
        ReleaseDC(None, screen_dc);
        return HBITMAP::default();
    };
    let dst_dc = CreateCompatibleDC(Some(screen_dc));
    ReleaseDC(None, screen_dc);
    let old_dst = SelectObject(dst_dc, dib.into());

    // Zero-init: all pixels transparent
    let pixels = std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (size * size) as usize);
    for px in pixels.iter_mut() { *px = 0; }

    // Draw circle + content with GDI (GDI writes RGB but leaves alpha=0)
    let avatar_path = p.avatar_path.as_deref()
        .map(|s| s.to_string())
        .unwrap_or_else(|| avatar_path_for_profile(p.id).to_string_lossy().into_owned());
    let photo_raw = if std::path::Path::new(&avatar_path).exists() {
        load_profile_photo_hbm(&avatar_path)
    } else { 0 };

    if photo_raw != 0 {
        let src = HBITMAP(photo_raw as *mut _);
        let mut bm_info = BITMAP::default();
        GetObjectW(src.into(), std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm_info as *mut _ as *mut _));
        let rgn = CreateEllipticRgn(0, 0, size, size);
        SelectClipRgn(dst_dc, Some(rgn));
        SetStretchBltMode(dst_dc, STRETCH_BLT_MODE(4));
        SetBrushOrgEx(dst_dc, 0, 0, None);
        let src_dc = CreateCompatibleDC(Some(dst_dc));
        let old_src = SelectObject(src_dc, src.into());
        StretchBlt(dst_dc, 0, 0, size, size, Some(src_dc),
            0, 0, bm_info.bmWidth, bm_info.bmHeight, SRCCOPY);
        SelectObject(src_dc, old_src);
        DeleteDC(src_dc);
        SelectClipRgn(dst_dc, None);
        let _ = DeleteObject(rgn.into());
        let _ = DeleteObject(src.into());
    } else {
        let circle_brush = CreateSolidBrush(hex_rgb(p.color));
        let old_brush = SelectObject(dst_dc, circle_brush.into());
        let null_pen = GetStockObject(NULL_PEN);
        let old_pen = SelectObject(dst_dc, null_pen);
        Ellipse(dst_dc, 0, 0, size, size);
        SelectObject(dst_dc, old_pen);
        SelectObject(dst_dc, old_brush);
        let _ = DeleteObject(circle_brush.into());

        let initials: String = p.name.split_whitespace()
            .filter_map(|w| w.chars().next()).take(2)
            .map(|c| c.to_uppercase().next().unwrap_or(c)).collect();
        let initials = if initials.is_empty() { "?".to_string() } else { initials };
        let hfont: HFONT = CreateFontW(-11, 0, 0, 0, 700, 0, 0, 0,
            FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
            0, w!("Segoe UI Variable Text"));
        let old_font = SelectObject(dst_dc, hfont.into());
        SetBkMode(dst_dc, TRANSPARENT);
        SetTextColor(dst_dc, COLORREF(0x00FFFFFF));
        let mut text: Vec<u16> = initials.encode_utf16().chain(std::iter::once(0)).collect();
        let mut text_rc = RECT { left: 0, top: 0, right: size, bottom: size };
        DrawTextW(dst_dc, &mut text, &mut text_rc, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
        SelectObject(dst_dc, old_font);
        let _ = DeleteObject(hfont.into());
    }

    // Flush GDI so all drawing is committed to the DIBSection memory
    let _ = GdiFlush();

    // Alpha fix-up pass: GDI writes RGB but leaves alpha=0.
    // Smooth anti-aliased edge: inner pixels get alpha=255, edge pixels fade linearly
    // over the outermost 1px ring. Premultiply RGB by alpha before storing.
    let cx = size as f32 / 2.0;
    let cy = size as f32 / 2.0;
    let r = cx - 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha = if dist <= r - 1.0 {
                255u32
            } else if dist <= r {
                ((r - dist) * 255.0 + 0.5) as u32
            } else {
                0u32
            };
            if alpha > 0 {
                let pix = pixels[(y * size + x) as usize];
                let b  = pix & 0xFF;
                let g  = (pix >> 8) & 0xFF;
                let rc = (pix >> 16) & 0xFF;
                pixels[(y * size + x) as usize] =
                    (b * alpha / 255)
                    | ((g * alpha / 255) << 8)
                    | ((rc * alpha / 255) << 16)
                    | (alpha << 24);
            }
        }
    }

    SelectObject(dst_dc, old_dst);
    DeleteDC(dst_dc);
    dib
}

fn download_avatar(profile_id: uuid::Uuid, url: &str, hwnd_raw: isize) {
    let path = avatar_path_for_profile(profile_id);
    // Request 64px square cropped version
    let url = if let Some(idx) = url.find("=s") {
        format!("{}=s64-c", &url[..idx])
    } else {
        format!("{}=s64-c", url)
    };
    if let Ok(resp) = reqwest::blocking::get(&url) {
        if resp.status().is_success() {
            if let Ok(bytes) = resp.bytes() {
                if std::fs::write(&path, &bytes).is_ok() {
                    // Notify UI thread so it can reload the avatar bitmap and redraw
                    let payload: Box<(uuid::Uuid, String)> =
                        Box::new((profile_id, path.to_string_lossy().into_owned()));
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_AVATAR_READY,
                            WPARAM(Box::into_raw(payload) as usize),
                            LPARAM(0),
                        );
                    }
                }
            }
        }
    }
}

fn url_domain(url: &str) -> Option<String> {
    let stripped = url.trim_start_matches("https://").trim_start_matches("http://");
    let host = stripped.split('/').next()?;
    let host = host.split('@').last().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host);
    if host.is_empty() { None } else { Some(host.to_string()) }
}

fn favicon_file_to_hbitmap(path: &str) -> Option<isize> {
    use windows::Win32::Graphics::GdiPlus::{
        GdipCreateBitmapFromFile, GdipCreateHBITMAPFromBitmap, GdipDisposeImage,
        GdiplusStartup, GdiplusStartupInput, GdiplusStartupOutput,
        GpBitmap, GpImage, Ok as GdipOk,
    };
    unsafe {
        GDIPLUS_TOKEN.get_or_init(|| {
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                DebugEventCallback: 0isize,
                SuppressBackgroundThread: windows::core::BOOL(0),
                SuppressExternalCodecs: windows::core::BOOL(0),
            };
            let mut token = 0usize;
            let mut output = GdiplusStartupOutput::default();
            GdiplusStartup(&mut token, &input, &mut output);
            token
        });
        let path_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let mut bitmap: *mut GpBitmap = std::ptr::null_mut();
        if GdipCreateBitmapFromFile(
            windows::core::PCWSTR::from_raw(path_wide.as_ptr()),
            &mut bitmap,
        ) != GdipOk {
            return None;
        }
        let mut hbm = windows::Win32::Graphics::Gdi::HBITMAP::default();
        if GdipCreateHBITMAPFromBitmap(bitmap, &mut hbm, 0x00000000u32) != GdipOk {
            GdipDisposeImage(bitmap as *mut GpImage);
            return None;
        }
        GdipDisposeImage(bitmap as *mut GpImage);
        Some(hbm.0 as isize)
    }
}

fn fetch_favicons_for_import(domains: Vec<String>, favicons_dir: std::path::PathBuf, hwnd_raw: isize) {
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&favicons_dir);
        for domain in domains {
            let safe_name = domain.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
            let file_path = favicons_dir.join(format!("{}.png", safe_name));
            if file_path.exists() {
                let payload: Box<(String, String)> = Box::new((domain, file_path.to_string_lossy().into_owned()));
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut _)),
                        WM_FAVICON_READY,
                        WPARAM(Box::into_raw(payload) as usize),
                        LPARAM(0),
                    );
                }
                continue;
            }
            let url = format!("https://www.google.com/s2/favicons?domain={}&sz=16", domain);
            if let Ok(resp) = reqwest::blocking::get(&url) {
                if resp.status().is_success() {
                    if let Ok(bytes) = resp.bytes() {
                        if !bytes.is_empty() && std::fs::write(&file_path, &bytes).is_ok() {
                            let payload: Box<(String, String)> = Box::new((domain, file_path.to_string_lossy().into_owned()));
                            unsafe {
                                let _ = PostMessageW(
                                    Some(HWND(hwnd_raw as *mut _)),
                                    WM_FAVICON_READY,
                                    WPARAM(Box::into_raw(payload) as usize),
                                    LPARAM(0),
                                );
                            }
                        }
                    }
                }
            }
        }
    });
}

/// Install an unpacked extension folder into the active tab's WebView2 profile.
fn install_extension_from_path(hwnd: HWND, state_ptr: *mut WindowState, folder: &str) {
    let s = unsafe { &mut *state_ptr };
    let wv = match s.tabs.active_tab().and_then(|t| t.webview.clone()) {
        Some(w) => w,
        None => return,
    };
    let hwnd_raw = hwnd.0 as isize;
    let folder_owned = folder.to_string();
    unsafe {
        if let Ok(wv13) = wv.cast::<ICoreWebView2_13>() {
            if let Ok(profile) = wv13.Profile() {
                if let Ok(profile7) = profile.cast::<ICoreWebView2Profile7>() {
                    let path_wide: Vec<u16> = folder.encode_utf16().chain(std::iter::once(0)).collect();
                    let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(
                        move |result: windows::core::Result<()>, _ext| {
                            let hwnd_t = HWND(hwnd_raw as *mut _);
                            if result.is_ok() {
                                // Read manifest to get name and popup path, then notify UI thread.
                                let ext_info = read_extension_manifest(&folder_owned);
                                let b: Box<LoadedExtension> = Box::new(ext_info);
                                unsafe { let _ = PostMessageW(Some(hwnd_t), WM_EXT_LOADED, WPARAM(Box::into_raw(b) as usize), LPARAM(0)); }
                            } else {
                                let e = result.unwrap_err();
                                let msg: Vec<u16> =
                                    format!("Extension install failed: {}", e)
                                    .encode_utf16().chain(std::iter::once(0)).collect();
                                let cap: Vec<u16> = "Extension Error"
                                    .encode_utf16().chain(std::iter::once(0)).collect();
                                unsafe {
                                    windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                                        Some(hwnd_t),
                                        PCWSTR::from_raw(msg.as_ptr()),
                                        PCWSTR::from_raw(cap.as_ptr()),
                                        windows::Win32::UI::WindowsAndMessaging::MB_OK
                                            | windows::Win32::UI::WindowsAndMessaging::MB_ICONWARNING,
                                    );
                                }
                            }
                            Ok(())
                        }
                    ));
                    let _ = profile7.AddBrowserExtension(
                        windows::core::PCWSTR::from_raw(path_wide.as_ptr()),
                        &handler,
                    );
                }
            }
        }
    }
}

/// Read manifest.json from the extension folder to extract id, name, and popup path.
fn read_extension_manifest(folder: &str) -> LoadedExtension {
    let manifest_path = std::path::Path::new(folder).join("manifest.json");
    let id = std::path::Path::new(folder)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    let (name, popup_path) = (|| -> Option<(String, Option<String>)> {
        let text = std::fs::read_to_string(&manifest_path).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        let name = v.get("name")
            .and_then(|n| n.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| id.clone());
        // Check both manifest v2 (browser_action) and v3 (action)
        let popup = ["action", "browser_action"].iter().find_map(|key| {
            v.get(key)
                .and_then(|a| a.get("default_popup"))
                .and_then(|p| p.as_str())
                .map(|s| s.to_string())
        });
        Some((name, popup))
    })().unwrap_or_else(|| (id.clone(), None));

    LoadedExtension { id, name, popup_path }
}

/// Show a folder-picker dialog and return the selected path, or None if cancelled.
fn pick_folder(owner: HWND) -> Option<String> {
    unsafe {
        let title: Vec<u16> = "Select extension folder".encode_utf16().chain(std::iter::once(0)).collect();
        let mut display_buf = [0u16; 260];
        let mut info = BROWSEINFOW {
            hwndOwner: owner,
            pidlRoot: std::ptr::null_mut(),
            pszDisplayName: windows::core::PWSTR(display_buf.as_mut_ptr()),
            lpszTitle: windows::core::PCWSTR::from_raw(title.as_ptr()),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE,
            lpfn: None,
            lParam: windows::Win32::Foundation::LPARAM(0),
            iImage: 0,
        };
        let pidl = SHBrowseForFolderW(&mut info);
        if pidl.is_null() {
            return None;
        }
        let mut path_buf = [0u16; 260];
        if SHGetPathFromIDListW(pidl, &mut path_buf).as_bool() {
            let end = path_buf.iter().position(|&c| c == 0).unwrap_or(260);
            Some(String::from_utf16_lossy(&path_buf[..end]))
        } else {
            None
        }
    }
}

/// Open a file-open dialog filtered to image files. Returns selected path or None.
fn pick_image_file(owner: HWND) -> Option<String> {
    use windows::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST};
    unsafe {
        let mut file_buf = [0u16; 512];
        // Filter string: "Image Files\0*.jpg;*.jpeg;*.png\0All Files\0*.*\0\0"
        let filter: Vec<u16> = "Image Files\0*.jpg;*.jpeg;*.png\0All Files\0*.*\0\0"
            .encode_utf16().collect();
        let title: Vec<u16> = "Choose avatar photo".encode_utf16().chain(std::iter::once(0)).collect();
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            lpstrFilter: windows::core::PCWSTR::from_raw(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            lpstrTitle: windows::core::PCWSTR::from_raw(title.as_ptr()),
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST,
            ..Default::default()
        };
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(512);
            Some(String::from_utf16_lossy(&file_buf[..end]))
        } else {
            None
        }
    }
}

fn draw_avatar_circle(hdc: HDC, rc: &RECT, path: &str) -> bool {
    use windows::Win32::Graphics::GdiPlus::{
        GdipCreateBitmapFromFile, GdipCreateHBITMAPFromBitmap, GdipDisposeImage,
        GdiplusStartup, GdiplusStartupInput, GdiplusStartupOutput,
        GpBitmap, GpImage, Ok as GdipOk,
    };

    unsafe {
        GDIPLUS_TOKEN.get_or_init(|| {
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                DebugEventCallback: 0isize,
                SuppressBackgroundThread: windows::core::BOOL(0),
                SuppressExternalCodecs: windows::core::BOOL(0),
            };
            let mut token = 0usize;
            let mut output = GdiplusStartupOutput::default();
            GdiplusStartup(&mut token, &input, &mut output);
            token
        });

        let path_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let mut bitmap: *mut GpBitmap = std::ptr::null_mut();
        if GdipCreateBitmapFromFile(
            windows::core::PCWSTR::from_raw(path_wide.as_ptr()),
            &mut bitmap,
        ) != GdipOk {
            return false;
        }

        let size = (rc.bottom - rc.top - 4).min(rc.right - rc.left - 4).max(16);
        let cx = rc.left + (rc.right - rc.left - size) / 2;
        let cy = rc.top + (rc.bottom - rc.top - size) / 2;

        let mut hbm = windows::Win32::Graphics::Gdi::HBITMAP::default();
        if GdipCreateHBITMAPFromBitmap(bitmap, &mut hbm, 0x00303030u32) != GdipOk {
            GdipDisposeImage(bitmap as *mut GpImage);
            return false;
        }

        let mem_dc = CreateCompatibleDC(Some(hdc));
        let old_bm = SelectObject(mem_dc, hbm.into());

        let mut bm_info = BITMAP::default();
        GetObjectW(
            hbm.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm_info as *mut _ as *mut _),
        );

        let rgn = CreateEllipticRgn(cx, cy, cx + size, cy + size);
        SelectClipRgn(hdc, Some(rgn));

        SetStretchBltMode(mem_dc, STRETCH_BLT_MODE(4));
        SetBrushOrgEx(mem_dc, 0, 0, None);
        StretchBlt(
            hdc, cx, cy, size, size,
            Some(mem_dc), 0, 0, bm_info.bmWidth, bm_info.bmHeight,
            SRCCOPY,
        );

        SelectClipRgn(hdc, None);
        DeleteObject(rgn.into());

        SelectObject(mem_dc, old_bm);
        DeleteDC(mem_dc);
        DeleteObject(hbm.into());
        GdipDisposeImage(bitmap as *mut GpImage);

        true
    }
}

fn draw_profile_button(wparam: WPARAM, lparam: LPARAM, state: &WindowState) {
    let _ = wparam;
    unsafe {
        let dis = lparam.0 as *const DrawItemStruct;
        if dis.is_null() { return; }
        let hdc = HDC((*dis).hDC as _);
        let rc = (*dis).rcItem;

        // Background
        let bg_brush = CreateSolidBrush(hex_rgb(C_CTRL));
        FillRect(hdc, &rc, bg_brush);
        let _ = DeleteObject(bg_brush.into());

        let profile = state.profiles.iter().find(|p| p.id == state.active_profile_id);
        let accent_color = profile.map(|p| p.color).unwrap_or(0x0078D4);

        // Try to draw avatar image
        let avatar_drawn = if let Some(p) = profile {
            let avatar_p = if let Some(ref ap) = p.avatar_path {
                ap.clone()
            } else {
                avatar_path_for_profile(p.id)
                    .to_str()
                    .unwrap_or("")
                    .to_string()
            };
            if !avatar_p.is_empty() && std::path::Path::new(&avatar_p).exists() {
                draw_avatar_circle(hdc, &rc, &avatar_p)
            } else {
                false
            }
        } else {
            false
        };

        if !avatar_drawn {
            // Draw colored circle with initials
            let size = (rc.bottom - rc.top - 4).min(rc.right - rc.left - 4).max(16);
            let cx = rc.left + (rc.right - rc.left - size) / 2;
            let cy = rc.top + (rc.bottom - rc.top - size) / 2;

            let circle_brush = CreateSolidBrush(hex_rgb(accent_color));
            let old_brush = SelectObject(hdc, circle_brush.into());
            // Draw a filled ellipse (circle)
            let pen = windows::Win32::Graphics::Gdi::GetStockObject(
                windows::Win32::Graphics::Gdi::NULL_PEN
            );
            let old_pen = SelectObject(hdc, pen);
            Ellipse(hdc, cx, cy, cx + size, cy + size);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            let _ = DeleteObject(circle_brush.into());

            // Draw initials
            let initials = profile.map(|p| {
                p.name.split_whitespace()
                    .filter_map(|w| w.chars().next())
                    .take(2)
                    .map(|c| c.to_uppercase().next().unwrap_or(c))
                    .collect::<String>()
            }).unwrap_or_else(|| "?".to_string());

            let font_size = (size * 4 / 10).max(10) as i32;
            let hfont = CreateFontW(
                -font_size, 0, 0, 0, 700, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
                FONT_CLIP_PRECISION(0), FONT_QUALITY(5), // CLEARTYPE_QUALITY
                0, w!("Segoe UI Variable Text"),
            );
            let old_font = SelectObject(hdc, hfont.into());
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(0x00FFFFFF));
            let mut text: Vec<u16> = initials.encode_utf16().chain(std::iter::once(0)).collect();
            let mut text_rc = RECT { left: cx, top: cy, right: cx + size, bottom: cy + size };
            DrawTextW(hdc, &mut text, &mut text_rc, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
            SelectObject(hdc, old_font);
            let _ = DeleteObject(hfont.into());
        }
    }
}

// ---------------------------------------------------------------------------
// Context menu
// ---------------------------------------------------------------------------

fn show_browser_context_menu(hwnd: HWND, state_ptr: *mut WindowState, link_uri: Option<String>) {
    let s = unsafe { &mut *state_ptr };
    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);

        let Ok(menu) = CreatePopupMenu() else { return };
        let menu_brush = apply_menu_tint(menu, s);

        let can_back = s.tabs.active_tab()
            .and_then(|t| t.webview.as_ref())
            .map(|wv| { let mut b = windows::core::BOOL(0); let _ = wv.CanGoBack(&mut b); b.as_bool() })
            .unwrap_or(false);
        let can_fwd = s.tabs.active_tab()
            .and_then(|t| t.webview.as_ref())
            .map(|wv| { let mut b = windows::core::BOOL(0); let _ = wv.CanGoForward(&mut b); b.as_bool() })
            .unwrap_or(false);

        struct Item { label: &'static str, id: usize, enabled: bool, sep: bool }
        let mut items: Vec<Item> = vec![
            Item { label: "Back\tAlt+\u{2190}",    id: ID_CM_BACK,        enabled: can_back, sep: false },
            Item { label: "Forward\tAlt+\u{2192}", id: ID_CM_FORWARD,     enabled: can_fwd,  sep: false },
            Item { label: "Reload\tCtrl+R",        id: ID_CM_RELOAD,      enabled: true,     sep: false },
            Item { label: "",                       id: 0,                 enabled: true,     sep: true  },
            Item { label: "Open in new tab",       id: ID_CM_NEW_TAB,     enabled: true,     sep: false },
        ];
        if link_uri.is_some() {
            items.push(Item { label: "Copy URL",   id: ID_CM_COPY_LINK_URL, enabled: true,   sep: false });
        }
        items.extend([
            Item { label: "",                       id: 0,                 enabled: true,     sep: true  },
            Item { label: "View page source",      id: ID_CM_VIEW_SOURCE, enabled: true,     sep: false },
            Item { label: "Inspect",               id: ID_CM_INSPECT,     enabled: true,     sep: false },
        ]);

        let mut wstrings: Vec<Vec<u16>> = Vec::new();
        for item in &items {
            if item.sep {
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            } else {
                let flags = if item.enabled { MF_STRING } else { MF_STRING | MF_GRAYED };
                let w: Vec<u16> = item.label.encode_utf16().chain(std::iter::once(0)).collect();
                let _ = AppendMenuW(menu, flags, item.id, PCWSTR::from_raw(w.as_ptr()));
                wstrings.push(w);
            }
        }

        let cmd = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
                                 pt.x, pt.y, Some(0), hwnd, None);
        let _ = DestroyMenu(menu);
        let _ = DeleteObject(menu_brush.into());

        let wv = s.tabs.active_tab().and_then(|t| t.webview.clone());
        match cmd.0 as usize {
            ID_CM_BACK        => { if let Some(w) = &wv { let _ = w.GoBack(); } }
            ID_CM_FORWARD     => { if let Some(w) = &wv { let _ = w.GoForward(); } }
            ID_CM_RELOAD      => { if let Some(w) = &wv { let _ = w.Reload(); } }
            ID_CM_INSPECT     => { if let Some(w) = &wv { let _ = w.OpenDevToolsWindow(); } }
            ID_CM_NEW_TAB     => { start_new_tab(hwnd, state_ptr, None); }
            ID_CM_COPY_LINK_URL => {
                if let Some(url) = link_uri {
                    write_clipboard(hwnd, &url);
                }
            }
            ID_CM_VIEW_SOURCE => {
                if let Some(tab) = s.tabs.active_tab() {
                    let url = tab.url.clone();
                    if !url.is_empty() && !url.starts_with("about:") {
                        start_new_tab(hwnd, state_ptr, Some(format!("view-source:{url}")));
                    }
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// History autocomplete popup
// ---------------------------------------------------------------------------

fn ensure_autocomplete_class_registered() {
    AUTOCOMPLETE_CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(autocomplete_wndproc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(GetStockObject(NULL_BRUSH).0),
            lpszClassName: AUTOCOMPLETE_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });
}

unsafe extern "system" fn autocomplete_wndproc(
    hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM,
) -> LRESULT {
    const LBS_HASSTRINGS: u32 = 0x0040;
    const LBS_NOTIFY: u32 = 0x0001;
    const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
    const LBN_DBLCLK: u16 = 2;
    const LB_RESETCONTENT: u32 = 0x0184;
    const WM_CTLCOLORLISTBOX: u32 = 0x0134;
    const C_POPUP_BG: u32 = 0x2D2D2D;
    const C_POPUP_TEXT: u32 = 0xE8E8E8;
    const C_POPUP_SEL: u32 = 0x0078D4;

    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
            let parent_hwnd = HWND(cs.lpCreateParams as *mut _);
            let hinstance = GetModuleHandleW(None).unwrap_or_default();

            let list_style = WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | LBS_HASSTRINGS | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT);
            let hwnd_list = CreateWindowExW(
                Default::default(), w!("LISTBOX"), PCWSTR::null(),
                list_style, 0, 0, 0, 0,
                Some(hwnd), Some(HMENU(ID_AC_LIST as _)),
                Some(hinstance.into()), None,
            ).unwrap_or_default();

            // Dark font on listbox
            let hfont = CreateFontW(-14, 0, 0, 0, 400, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0),
                FONT_QUALITY(5), 0, w!("Segoe UI Variable Text"));
            let _ = SendMessageW(hwnd_list, 0x0030 /*WM_SETFONT*/, Some(WPARAM(hfont.0 as usize)), Some(LPARAM(1)));

            let state = Box::new(AutoCompleteState {
                parent_hwnd,
                hwnd_list,
                items: Vec::new(),
            });
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
            LRESULT(0)
        }

        WM_SIZE => {
            let w = lparam.0 & 0xFFFF;
            let h = (lparam.0 >> 16) & 0xFFFF;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AutoCompleteState;
            if !sp.is_null() {
                let s = &*sp;
                let _ = SetWindowPos(s.hwnd_list, None, 0, 0, w as i32, h as i32,
                    SWP_NOZORDER | SWP_NOACTIVATE);
            }
            LRESULT(0)
        }

        WM_COMMAND => {
            let notif = (wparam.0 >> 16) as u16;
            let ctrl_id = wparam.0 & 0xFFFF;
            if ctrl_id == ID_AC_LIST as usize && notif == LBN_DBLCLK {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AutoCompleteState;
                if !sp.is_null() {
                    let s = &*sp;
                    // Get selected item index
                    let sel = SendMessageW(s.hwnd_list, 0x0188 /*LB_GETCURSEL*/, None, None);
                    if sel.0 >= 0 && (sel.0 as usize) < s.items.len() {
                        let url = s.items[sel.0 as usize].clone();
                        let b: Box<String> = Box::new(url);
                        let _ = PostMessageW(Some(s.parent_hwnd), WM_AC_SELECT,
                            WPARAM(Box::into_raw(b) as usize), LPARAM(0));
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                }
            }
            LRESULT(0)
        }

        WM_ACTIVATE => {
            // Hide when losing activation (user clicked elsewhere)
            if (wparam.0 & 0xFFFF) == 0 {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }

        x if x == WM_CTLCOLORLISTBOX => {
            let hdc = HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(C_POPUP_TEXT));
            SetBkColor(hdc, hex_rgb(C_POPUP_BG));
            let brush = CreateSolidBrush(hex_rgb(C_POPUP_BG));
            LRESULT(brush.0 as isize)
        }

        WM_DESTROY => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AutoCompleteState;
            if !sp.is_null() {
                drop(Box::from_raw(sp));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn fetch_search_suggestions(hwnd: HWND, query: String) {
    let hwnd_raw = hwnd.0 as usize;
    std::thread::spawn(move || {
        let encoded = bm_url_encode(&query);
        let url = format!(
            "https://suggestqueries.google.com/complete/search?client=firefox&q={}",
            encoded
        );
        if let Ok(resp) = reqwest::blocking::get(&url) {
            if let Ok(text) = resp.text() {
                if let Ok(arr) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(suggestions) = arr.get(1).and_then(|v| v.as_array()) {
                        let strs: Vec<String> = suggestions.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .take(5)
                            .collect();
                        if !strs.is_empty() {
                            let b = Box::new(strs);
                            unsafe {
                                let _ = PostMessageW(
                                    Some(HWND(hwnd_raw as *mut _)),
                                    WM_SUGGEST_READY,
                                    WPARAM(Box::into_raw(b) as usize),
                                    LPARAM(0),
                                );
                            }
                        }
                    }
                }
            }
        }
    });
}

fn show_autocomplete(hwnd: HWND, state: &mut WindowState, items: Vec<String>) {
    ensure_autocomplete_class_registered();
    unsafe {
        // Create popup on first use
        if state.autocomplete_hwnd.is_invalid() || state.autocomplete_hwnd.0.is_null() {
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let ac = CreateWindowExW(
                Default::default(),
                AUTOCOMPLETE_CLASS,
                PCWSTR::null(),
                WINDOW_STYLE(WS_POPUP.0 | WS_BORDER.0),
                0, 0, 200, 160,
                Some(hwnd), None, Some(hinstance.into()),
                Some(hwnd.0 as *const _),  // pass parent hwnd as lpCreateParams
            ).unwrap_or_default();
            state.autocomplete_hwnd = ac;
        }

        let ac = state.autocomplete_hwnd;
        if ac.is_invalid() { return; }

        // Get screen position of address bar bottom-left
        let edit = state.toolbar.hwnd_address;
        let mut r = RECT::default();
        let _ = GetClientRect(edit, &mut r);
        let mut pt = POINT { x: r.left, y: r.bottom };
        ClientToScreen(edit, &mut pt);

        let addr_width = r.right - r.left;
        let item_h = 22i32;
        let n = items.len().min(8) as i32;
        let popup_h = n * item_h + 4;

        // Resize and reposition
        let _ = SetWindowPos(ac, None, pt.x, pt.y, addr_width.max(300), popup_h,
            SWP_NOZORDER | SWP_NOACTIVATE);

        // Populate listbox
        let sp = GetWindowLongPtrW(ac, GWLP_USERDATA) as *mut AutoCompleteState;
        if !sp.is_null() {
            let s = &mut *sp;
            s.items = items.clone();
            let list = s.hwnd_list;
            let _ = SendMessageW(list, 0x0184 /*LB_RESETCONTENT*/, None, None);
            for item in &items {
                let w: Vec<u16> = item.encode_utf16().chain(std::iter::once(0)).collect();
                let _ = SendMessageW(list, 0x0180 /*LB_ADDSTRING*/, None,
                    Some(LPARAM(w.as_ptr() as isize)));
            }
            // Pre-select the first (best) match so Enter immediately navigates to it
            let _ = SendMessageW(list, 0x0186 /*LB_SETCURSEL*/, Some(WPARAM(0)), None);
        }

        ShowWindow(ac, SW_SHOWNOACTIVATE);
        // Keep toolbar state in sync so addr_proc can query the popup
        state.toolbar.set_autocomplete_hwnd(ac);
    }
}

fn hide_autocomplete(state: &mut WindowState) {
    if !state.autocomplete_hwnd.is_invalid() && !state.autocomplete_hwnd.0.is_null() {
        unsafe { let _ = ShowWindow(state.autocomplete_hwnd, SW_HIDE); }
    }
    // Clear the toolbar's cached reference so addr_proc stops treating it as visible
    state.toolbar.set_autocomplete_hwnd(HWND::default());
}

/// Append suggestion strings to an already-visible autocomplete popup.
/// Does nothing if the popup is hidden or not yet created.
fn append_to_autocomplete(state: &mut WindowState, suggestions: Vec<String>) {
    let ac = state.autocomplete_hwnd;
    if ac.is_invalid() || ac.0.is_null() {
        return;
    }
    unsafe {
        // Only append if the window is currently visible
        use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        if !IsWindowVisible(ac).as_bool() {
            return;
        }

        let sp = GetWindowLongPtrW(ac, GWLP_USERDATA) as *mut AutoCompleteState;
        if sp.is_null() {
            return;
        }
        let s = &mut *sp;
        let list = s.hwnd_list;

        // Collect strings already in the popup to avoid duplicates
        let existing_lower: std::collections::HashSet<String> =
            s.items.iter().map(|x| x.to_lowercase()).collect();

        let mut added = 0usize;
        for sug in suggestions {
            if existing_lower.contains(&sug.to_lowercase()) {
                continue;
            }
            s.items.push(sug.clone());
            let wide: Vec<u16> = sug.encode_utf16().chain(std::iter::once(0)).collect();
            let _ = SendMessageW(list, 0x0180 /*LB_ADDSTRING*/, None,
                Some(LPARAM(wide.as_ptr() as isize)));
            added += 1;
        }

        if added > 0 {
            // Resize the popup to accommodate the extra items
            let item_h = 22i32;
            let total = s.items.len().min(8) as i32;
            let new_h = total * item_h + 4;
            let mut wr = RECT::default();
            use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
            let _ = GetWindowRect(ac, &mut wr);
            let cur_w = wr.right - wr.left;
            let _ = SetWindowPos(ac, None, wr.left, wr.top, cur_w, new_h,
                SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

fn handle_addr_changed(hwnd: HWND, state_ptr: *mut WindowState) {
    let s = unsafe { &mut *state_ptr };
    let text = s.toolbar.get_address();
    let addr_focused = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetFocus() == s.toolbar.hwnd_address };
    if text.len() >= 1 && addr_focused {
        let items = s.history.as_ref()
            .map(|h| h.search(&text))
            .unwrap_or_default();
        if !items.is_empty() {
            show_autocomplete(hwnd, s, items);
        } else {
            hide_autocomplete(s);
        }
        // Fetch live search suggestions for non-URL queries
        let trimmed = text.trim().to_string();
        if !trimmed.starts_with("http://")
            && !trimmed.starts_with("https://")
            && !trimmed.starts_with("file://")
            && trimmed.len() >= 2
        {
            fetch_search_suggestions(hwnd, trimmed);
        }
    } else {
        hide_autocomplete(s);
    }
}


// ---------------------------------------------------------------------------
// HTML Bookmark Manager
// ---------------------------------------------------------------------------

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00");
            if let Ok(b) = u8::from_str_radix(hex, 16) {
                out.push(b);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query(query: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    if query.is_empty() { return map; }
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.to_string(), url_decode(v));
        }
    }
    map
}

fn bm_html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn bm_url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => { out.push('%'); out.push_str(&format!("{:02X}", b)); }
        }
    }
    out
}

fn handle_bookmark_action(hwnd: HWND, state_ptr: *mut WindowState, action: &str) {
    let s = unsafe { &mut *state_ptr };
    let (cmd, query) = action.split_once('?').unwrap_or((action, ""));
    let params = parse_query(query);

    let active_wv = s.tabs.active_tab().and_then(|t| t.webview.clone());
    let Some(wv) = active_wv else { return };

    match cmd {
        "" | "view" => {
            let folder = params.get("folder").cloned().unwrap_or_else(|| "bookmark_bar".to_string());
            let ftitle = params.get("ftitle").cloned().unwrap_or_else(|| "Bookmarks".to_string());
            let stack  = params.get("stack").cloned().unwrap_or_default();
            if let Some(store) = s.bookmarks.as_mut() {
                let html = bookmark_mgr_html(store, &folder, &ftitle, &stack);
                let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
            }
        }
        "open" => {
            if let Some(url) = params.get("url").cloned() {
                navigate_webview(&wv, &url);
            }
        }
        "delete" => {
            if let Some(id) = params.get("id").cloned() {
                let folder = params.get("folder").cloned().unwrap_or_else(|| "bookmark_bar".to_string());
                let ftitle = params.get("ftitle").cloned().unwrap_or_else(|| "Bookmarks".to_string());
                let stack  = params.get("stack").cloned().unwrap_or_default();
                if let Some(store) = s.bookmarks.as_mut() {
                    let _ = store.delete_recursive(&id);
                    let html = bookmark_mgr_html(store, &folder, &ftitle, &stack);
                    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                }
            }
        }
        "rename" => {
            let id     = params.get("id").cloned();
            let title  = params.get("title").cloned();
            let folder = params.get("folder").cloned().unwrap_or_else(|| "bookmark_bar".to_string());
            let ftitle = params.get("ftitle").cloned().unwrap_or_else(|| "Bookmarks".to_string());
            let stack  = params.get("stack").cloned().unwrap_or_default();
            if let (Some(id), Some(title)) = (id, title) {
                if let Some(store) = s.bookmarks.as_mut() {
                    let _ = store.rename(&id, &title);
                    let html = bookmark_mgr_html(store, &folder, &ftitle, &stack);
                    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                }
            }
        }
        "add_url" => {
            let parent = params.get("parent").cloned().unwrap_or_else(|| "bookmark_bar".to_string());
            let title  = params.get("title").cloned();
            let url    = params.get("url").cloned();
            let ftitle = params.get("ftitle").cloned().unwrap_or_else(|| "Bookmarks".to_string());
            let stack  = params.get("stack").cloned().unwrap_or_default();
            if let (Some(title), Some(url)) = (title, url) {
                if let Some(store) = s.bookmarks.as_mut() {
                    let _ = store.add_url(&parent, &title, &url);
                    let html = bookmark_mgr_html(store, &parent, &ftitle, &stack);
                    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                }
            }
        }
        "add_folder" => {
            let parent = params.get("parent").cloned().unwrap_or_else(|| "bookmark_bar".to_string());
            let title  = params.get("title").cloned();
            let ftitle = params.get("ftitle").cloned().unwrap_or_else(|| "Bookmarks".to_string());
            let stack  = params.get("stack").cloned().unwrap_or_default();
            if let Some(title) = title {
                if let Some(store) = s.bookmarks.as_mut() {
                    let _ = store.add_folder(&parent, &title);
                    let html = bookmark_mgr_html(store, &parent, &ftitle, &stack);
                    let wide: Vec<u16> = html.encode_utf16().chain(std::iter::once(0)).collect();
                    unsafe { let _ = wv.NavigateToString(PCWSTR::from_raw(wide.as_ptr())); }
                }
            }
        }
        _ => {}
    }
}

fn bookmark_mgr_html(
    store: &mut crate::bookmarks::BookmarkStore,
    folder: &str,
    folder_title: &str,
    stack: &str,
) -> String {
    let items = store.list_children(folder);

    // Parse stack: "id1:title1|id2:title2" — ancestor folders from root downward
    let stack_parts: Vec<(String, String)> = if stack.is_empty() {
        Vec::new()
    } else {
        stack.split('|').filter_map(|seg| {
            let pos = seg.find(':')?;
            Some((seg[..pos].to_string(), seg[pos + 1..].to_string()))
        }).collect()
    };

    // Back: navigate to direct parent (last stack entry)
    let has_back = !stack_parts.is_empty();
    let (back_folder, back_ftitle, back_stack) = if has_back {
        let last = stack_parts.last().unwrap();
        let bf = last.0.clone();
        let bft = last.1.clone();
        let bs = if stack_parts.len() > 1 {
            stack_parts[..stack_parts.len() - 1]
                .iter().map(|(a, b)| format!("{}:{}", a, b)).collect::<Vec<_>>().join("|")
        } else {
            String::new()
        };
        (bf, bft, bs)
    } else {
        (String::new(), String::new(), String::new())
    };

    // Breadcrumb: "Bookmarks > Folder > Subfolder"
    let mut breadcrumb = String::from(
        "<a href=\"monsterbrowser://bookmarks/view?folder=bookmark_bar&ftitle=Bookmarks&stack=\">Bookmarks</a>"
    );
    for (i, (id, title)) in stack_parts.iter().enumerate() {
        if id == "bookmark_bar" { continue; }
        let link_stack = if i == 0 {
            String::new()
        } else {
            stack_parts[..i].iter().map(|(a, b)| format!("{}:{}", a, b)).collect::<Vec<_>>().join("|")
        };
        breadcrumb.push_str(&format!(
            " \u{203a} <a href=\"monsterbrowser://bookmarks/view?folder={}&ftitle={}&stack={}\">{}</a>",
            bm_url_encode(id), bm_url_encode(title), bm_url_encode(&link_stack), bm_html_escape(title)
        ));
    }
    if folder != "bookmark_bar" {
        breadcrumb.push_str(&format!(" \u{203a} {}", bm_html_escape(folder_title)));
    }

    // Stack to use when navigating INTO a child folder (current path + current folder)
    let child_stack = if stack.is_empty() {
        format!("{}:{}", folder, folder_title)
    } else {
        format!("{}|{}:{}", stack, folder, folder_title)
    };

    // Build item rows
    let mut rows = String::new();
    if items.is_empty() {
        rows.push_str("<div class=\"empty\">No bookmarks here. Use + URL or + Folder to add some.</div>");
    } else {
        for item in &items {
            let id_enc    = bm_url_encode(&item.id);
            let title_esc = bm_html_escape(&item.title);
            let folder_enc = bm_url_encode(folder);
            let ftitle_enc = bm_url_encode(folder_title);
            let stack_enc  = bm_url_encode(stack);
            let title_js   = item.title.replace('\'', "\\'").replace('\\', "\\\\");

            if item.item_type == "folder" {
                let child_stack_enc = bm_url_encode(&child_stack);
                let subfolder_id_enc   = bm_url_encode(&item.id);
                let subfolder_title_enc = bm_url_encode(&item.title);
                rows.push_str(&format!(
                    "<div class=\"item\" ondblclick=\"navFolder('{subfolder_id_enc}','{subfolder_title_enc}','{child_stack_enc}')\">\
                    <span class=\"icon\">\u{1F4C1}</span>\
                    <span class=\"name\">{title_esc}</span>\
                    <span class=\"actions\">\
                      <a onclick=\"renameItem('{id_enc}','{folder_enc}','{ftitle_enc}','{stack_enc}','{title_js}')\">Rename</a>\
                      <a onclick=\"deleteItem('{id_enc}','{folder_enc}','{ftitle_enc}','{stack_enc}')\" style=\"color:#e06060\">Delete</a>\
                    </span></div>"
                ));
            } else {
                let url = item.url.as_deref().unwrap_or("");
                let url_enc = bm_url_encode(url);
                let url_esc = bm_html_escape(url);
                rows.push_str(&format!(
                    "<div class=\"item\" ondblclick=\"openUrl('{url_enc}')\">\
                    <span class=\"icon\">\u{1F310}</span>\
                    <span class=\"name\">{title_esc}</span>\
                    <span class=\"url\">{url_esc}</span>\
                    <span class=\"actions\">\
                      <a onclick=\"renameItem('{id_enc}','{folder_enc}','{ftitle_enc}','{stack_enc}','{title_js}')\">Rename</a>\
                      <a onclick=\"deleteItem('{id_enc}','{folder_enc}','{ftitle_enc}','{stack_enc}')\" style=\"color:#e06060\">Delete</a>\
                    </span></div>"
                ));
            }
        }
    }

    let folder_enc   = bm_url_encode(folder);
    let ftitle_enc   = bm_url_encode(folder_title);
    let stack_enc    = bm_url_encode(stack);

    let back_btn = if has_back {
        format!(
            "<button class=\"btn\" onclick=\"location.href='monsterbrowser://bookmarks/view?folder={}&ftitle={}&stack={}'\">\u{2190} Back</button>",
            bm_url_encode(&back_folder), bm_url_encode(&back_ftitle), bm_url_encode(&back_stack)
        )
    } else {
        String::new()
    };

    format!(r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>Bookmarks</title>
<style>
{theme}
.toolbar{{background:#2a2a2a;padding:10px 16px;display:flex;align-items:center;gap:8px;border-bottom:1px solid #333;position:sticky;top:0;z-index:10}}
.breadcrumb{{flex:1;font-size:13px;color:#a0a0a0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}
.breadcrumb a{{color:#0078d4;text-decoration:none}}
.breadcrumb a:hover{{text-decoration:underline}}
.item{{display:flex;align-items:center;padding:8px 16px;gap:10px;cursor:default;border-bottom:1px solid #262626}}
.item:hover{{background:#252525}}
.icon{{font-size:15px;width:22px;text-align:center;flex-shrink:0}}
.name{{flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:#e8e8e8}}
.url{{font-size:11px;color:#777;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;max-width:380px;flex-shrink:0}}
.actions{{display:flex;gap:4px;opacity:0;flex-shrink:0}}
.item:hover .actions{{opacity:1}}
.actions a{{color:#888;font-size:12px;cursor:pointer;padding:2px 7px;border-radius:4px;user-select:none}}
.actions a:hover{{background:#383838;color:#e8e8e8;text-decoration:none}}
.empty{{text-align:center;color:#555;padding:60px 20px;font-size:14px}}
</style>
</head>
<body>
<div class="toolbar">
{back_btn}
<span class="breadcrumb">{breadcrumb}</span>
<button class="btn" onclick="addUrl('{folder_enc}','{ftitle_enc}','{stack_enc}')">+ URL</button>
<button class="btn" onclick="addFolder('{folder_enc}','{ftitle_enc}','{stack_enc}')">+ Folder</button>
</div>
<div id="list">{rows}</div>
<script>
function navFolder(id,title,childStack){{location.href='monsterbrowser://bookmarks/view?folder='+encodeURIComponent(id)+'&ftitle='+encodeURIComponent(title)+'&stack='+encodeURIComponent(childStack);}}
function openUrl(url){{location.href='monsterbrowser://bookmarks/open?url='+encodeURIComponent(url);}}
function deleteItem(id,folder,ftitle,stack){{if(!confirm('Delete this item?'))return;location.href='monsterbrowser://bookmarks/delete?id='+encodeURIComponent(id)+'&folder='+encodeURIComponent(folder)+'&ftitle='+encodeURIComponent(ftitle)+'&stack='+encodeURIComponent(stack);}}
function renameItem(id,folder,ftitle,stack,cur){{var n=prompt('New name:',cur);if(!n||!n.trim())return;location.href='monsterbrowser://bookmarks/rename?id='+encodeURIComponent(id)+'&title='+encodeURIComponent(n.trim())+'&folder='+encodeURIComponent(folder)+'&ftitle='+encodeURIComponent(ftitle)+'&stack='+encodeURIComponent(stack);}}
function addUrl(folder,ftitle,stack){{var t=prompt('Bookmark title:');if(!t||!t.trim())return;var u=prompt('URL (include https://):', 'https://');if(!u||!u.trim())return;location.href='monsterbrowser://bookmarks/add_url?parent='+encodeURIComponent(folder)+'&title='+encodeURIComponent(t.trim())+'&url='+encodeURIComponent(u.trim())+'&ftitle='+encodeURIComponent(ftitle)+'&stack='+encodeURIComponent(stack);}}
function addFolder(folder,ftitle,stack){{var n=prompt('Folder name:');if(!n||!n.trim())return;location.href='monsterbrowser://bookmarks/add_folder?parent='+encodeURIComponent(folder)+'&title='+encodeURIComponent(n.trim())+'&ftitle='+encodeURIComponent(ftitle)+'&stack='+encodeURIComponent(stack);}}
</script>
</body>
</html>"##,
        theme       = THEME_CSS,
        back_btn    = back_btn,
        breadcrumb  = breadcrumb,
        folder_enc  = folder_enc,
        ftitle_enc  = ftitle_enc,
        stack_enc   = stack_enc,
        rows        = rows,
    )
}



// ---------------------------------------------------------------------------
// Navigation error page HTML
// ---------------------------------------------------------------------------
fn nav_error_html() -> String {
    format!(r#"<!DOCTYPE html><html><head><meta charset="utf-8"><title>Can't reach this page</title>
<style>
{theme}
body{{display:flex;align-items:center;justify-content:center;min-height:100vh;padding:24px}}
.box{{text-align:center;max-width:480px;padding:32px}}
.icon{{font-size:56px;margin-bottom:16px;opacity:.7}}
h1{{margin:0 0 10px}}
p.msg{{color:#a0a0a0;margin:0 0 24px}}
.box .btn{{margin:4px;padding:9px 22px;font-size:14px}}
</style></head>
<body><div class="box"><div class="icon">⚠</div><h1>Can't reach this page</h1>
<p class="msg">Check your internet connection and make sure the address is correct.</p>
<button class="btn" onclick="location.reload()">Retry</button>
<button class="btn" onclick="history.back()">Go back</button></div></body></html>"#, theme = THEME_CSS)
}

// ---------------------------------------------------------------------------
// Tab right-click context menu
// ---------------------------------------------------------------------------

fn handle_tab_rclick(hwnd: HWND, state_ptr: *mut WindowState, x: i32, y: i32) {
    let s = unsafe { &*state_ptr };
    let tab_idx_opt = match s.tab_position {
        TabPosition::Top => {
            if y < TOOLBAR_HEIGHT || y >= TOOLBAR_HEIGHT + TAB_BAR_HEIGHT { return; }
            let idx = x / TAB_WIDTH;
            if idx >= 0 && (idx as usize) < s.tabs.tabs.len() { Some(idx as usize) } else { return; }
        }
        TabPosition::Side => {
            if x < 0 || x >= side_tab_w() { return; }
            let idx = (y - TOOLBAR_HEIGHT) / SIDE_TAB_H;
            if idx >= 0 && (idx as usize) < s.tabs.tabs.len() { Some(idx as usize) } else { return; }
        }
    };
    let tab_idx = match tab_idx_opt { Some(i) => i, None => return };

    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let menu_brush = apply_menu_tint(menu, s);
        let mut w: Vec<Vec<u16>> = Vec::new();

        let add = |menu, flags, id, text: &str, w: &mut Vec<Vec<u16>>| {
            let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            let _ = AppendMenuW(menu, flags, id, PCWSTR(wide.as_ptr()));
            w.push(wide);
        };

        add(menu, MF_STRING, ID_TAB_CLOSE, "Close Tab", &mut w);
        add(menu, MF_STRING, ID_TAB_CLOSE_OTHERS, "Close Other Tabs", &mut w);
        add(menu, MF_SEPARATOR, 0, "", &mut w);
        add(menu, MF_STRING, ID_TAB_DUPLICATE, "Duplicate Tab", &mut w);
        add(menu, MF_SEPARATOR, 0, "", &mut w);
        add(menu, MF_STRING, ID_TAB_COPY_URL, "Copy URL", &mut w);

        let mut pt = POINT { x, y };
        ClientToScreen(hwnd, &mut pt);

        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN, pt.x, pt.y, Some(0), hwnd, None);
        DestroyMenu(menu);
        let _ = DeleteObject(menu_brush.into());

        let tab_url = s.tabs.tabs.get(tab_idx).map(|t| t.url.clone()).unwrap_or_default();

        match cmd.0 as usize {
            ID_TAB_CLOSE => {
                close_tab_at(hwnd, state_ptr, tab_idx);
            }
            ID_TAB_CLOSE_OTHERS => {
                let s2 = &*state_ptr;
                let count = s2.tabs.tabs.len();
                // Close from high to low to keep indices stable; skip tab_idx
                for i in (0..count).rev() {
                    if i != tab_idx {
                        close_tab_at(hwnd, state_ptr, i);
                    }
                }
            }
            ID_TAB_DUPLICATE => {
                if !tab_url.is_empty() {
                    start_new_tab(hwnd, state_ptr, Some(tab_url));
                }
            }
            ID_TAB_COPY_URL => {
                write_clipboard(hwnd, &tab_url);
            }
            _ => {}
        }
    }
}

fn write_clipboard(hwnd: HWND, text: &str) {
    unsafe {
        use windows::Win32::System::DataExchange::{OpenClipboard, CloseClipboard, EmptyClipboard, SetClipboardData};
        use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
        use windows::Win32::Foundation::HANDLE;

        if !OpenClipboard(Some(hwnd)).is_ok() { return; }
        let _ = EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let size = wide.len() * 2;
        if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, size) {
            let ptr = GlobalLock(hmem);
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, size);
                let _ = GlobalUnlock(hmem);
            }
            let _ = SetClipboardData(13, Some(HANDLE(hmem.0 as *mut _))); // CF_UNICODETEXT = 13
        }
        let _ = CloseClipboard();
    }
}

// ---------------------------------------------------------------------------
// Downloads panel
// ---------------------------------------------------------------------------

const DOWNLOADS_CLASS: PCWSTR = w!("MonsterDownloadsPnl");
static DOWNLOADS_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();

struct DownloadsPanelState {
    parent_hwnd: HWND,
    state_ptr: *mut WindowState,
    scroll_y: i32,
    hover_item: i32,   // -1 = none
    hover_btn: i32,    // 0 = cancel, 1 = open-folder
}

fn open_downloads_panel(parent_hwnd: HWND, state_ptr: *mut WindowState) {
    DOWNLOADS_CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        // Use a solid dark brush so the window is never transparent before WM_PAINT fires.
        let bg_brush = CreateSolidBrush(hex_rgb(C_BG));
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(downloads_wndproc),
            hInstance: hinstance.into(),
            hbrBackground: bg_brush,
            lpszClassName: DOWNLOADS_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });

    let panel_state = Box::new(DownloadsPanelState {
        parent_hwnd,
        state_ptr,
        scroll_y: 0,
        hover_item: -1,
        hover_btn: -1,
    });
    let ps_ptr = Box::into_raw(panel_state);

    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        // Position panel centered on the parent window.
        let (px, py) = {
            let mut r = windows::Win32::Foundation::RECT::default();
            let pw = 520i32;
            let ph = 480i32;
            if GetWindowRect(parent_hwnd, &mut r).is_ok() {
                let cx = r.left + (r.right - r.left - pw) / 2;
                let cy = r.top  + (r.bottom - r.top  - ph) / 2;
                (cx.max(0), cy.max(0))
            } else {
                (CW_USEDEFAULT, CW_USEDEFAULT)
            }
        };

        let title: Vec<u16> = "Downloads".encode_utf16().chain(std::iter::once(0)).collect();
        // Top-level, NOT owned: passing the browser window as owner caused
        // DefWindowProcW to silently fail WM_NCCREATE (creation aborted) and
        // when forced through, the resulting window never painted any chrome
        // and stole focus invisibly. A standalone top-level window paints
        // normally and shows up in the taskbar, which is also more useful.
        let hwnd = match CreateWindowExW(
            Default::default(),
            DOWNLOADS_CLASS,
            PCWSTR::from_raw(title.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            px, py, 520, 480,
            None, None, Some(hinstance.into()), Some(ps_ptr as *const _),
        ) {
            Ok(h) => h,
            Err(_) => { drop(Box::from_raw(ps_ptr)); return; }
        };
        let _ = parent_hwnd;
        if !state_ptr.is_null() {
            (*state_ptr).downloads_panel_hwnd = hwnd;
        }
        crate::log::dbg_log(&format!("open_downloads_panel: created hwnd={:x}", hwnd.0 as usize));
        let _ = ShowWindow(hwnd, SW_SHOW);
        // Flash-topmost trick: momentarily set TOPMOST then remove it so the window
        // reliably appears in front even when SetForegroundWindow is blocked by the
        // foreground-lock timeout. Then explicitly bring it to the foreground.
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST),   0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetWindowPos(hwnd, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetForegroundWindow(hwnd);
        let _ = UpdateWindow(hwnd);
    }
}

// Downloads panel layout constants
const DL_HDR_H: i32 = 52;    // header bar height
const DL_CARD_H: i32 = 84;   // height of each download card
const DL_CARD_GAP: i32 = 8;  // vertical gap between cards
const DL_CARD_PAD: i32 = 12; // outer horizontal padding
const DL_INNER: i32 = 14;    // inner card padding
const DL_BTN_W: i32 = 72;    // cancel button width
const DL_BTN_H: i32 = 26;    // cancel button height
const DL_ACCENT: u32 = 0x4DA3FF; // progress bar / accent blue
const DL_CARD_BG: u32 = 0x272727;
const DL_CARD_HOVER: u32 = 0x2F2F2F;
const DL_BTN_CANCEL_BG: u32 = 0x3A2020;
const DL_BTN_CANCEL_HOV: u32 = 0x5A2828;
const DL_BTN_DONE_BG: u32 = 0x1E3A1E;
const DL_BTN_DONE_HOV: u32 = 0x285028;

unsafe extern "system" fn downloads_wndproc(
    hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let ps_ptr = cs.lpCreateParams as *mut DownloadsPanelState;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ps_ptr as isize);
            SetTimer(Some(hwnd), TIMER_DL_REFRESH, 500, None);
            LRESULT(0)
        }

        WM_TIMER => {
            if wparam.0 == TIMER_DL_REFRESH {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        WM_SIZE => {
            let _ = InvalidateRect(Some(hwnd), None, false);
            LRESULT(0)
        }

        WM_MOUSEWHEEL => {
            let ps_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DownloadsPanelState;
            if !ps_ptr.is_null() {
                let delta = ((wparam.0 >> 16) as i16) as i32;
                let ps = &mut *ps_ptr;
                ps.scroll_y = (ps.scroll_y - delta / 3).max(0);
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        WM_MOUSEMOVE => {
            let ps_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DownloadsPanelState;
            if !ps_ptr.is_null() {
                let ps = &mut *ps_ptr;
                let mx = (lparam.0 & 0xFFFF) as i16 as i32;
                let my = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let (hi, hb) = dl_hit_test(hwnd, ps, mx, my);
                if hi != ps.hover_item || hb != ps.hover_btn {
                    ps.hover_item = hi;
                    ps.hover_btn = hb;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                // Track mouse-leave
                let mut tme = windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<windows::Win32::UI::Input::KeyboardAndMouse::TRACKMOUSEEVENT>() as u32,
                    dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::TrackMouseEvent(&mut tme);
            }
            LRESULT(0)
        }

        0x02A3 /* WM_MOUSELEAVE */ => {
            let ps_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DownloadsPanelState;
            if !ps_ptr.is_null() {
                let ps = &mut *ps_ptr;
                ps.hover_item = -1;
                ps.hover_btn = -1;
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        WM_LBUTTONDOWN => {
            let ps_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DownloadsPanelState;
            if !ps_ptr.is_null() {
                let ps = &*ps_ptr;
                let mx = (lparam.0 & 0xFFFF) as i16 as i32;
                let my = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let (hi, hb) = dl_hit_test(hwnd, ps, mx, my);
                if hi == -2 && hb == 1 {
                    // Header "Open folder" button
                    let downloads_dir = std::env::var("USERPROFILE")
                        .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                        .unwrap_or_else(|_| std::path::PathBuf::from("."));
                    dl_open_folder(hwnd, &downloads_dir.to_string_lossy());
                } else if hi >= 0 && hb == 0 {
                    // Cancel button (in-progress) or Open button (complete)
                    if !ps.state_ptr.is_null() {
                        let s = &*ps.state_ptr;
                        if let Some(item) = s.downloads.items().get(hi as usize) {
                            match item.state {
                                crate::downloads::DownloadState::InProgress => {
                                    let dl_id = item.id;
                                    let _ = PostMessageW(Some(ps.parent_hwnd), WM_DL_CANCEL, WPARAM(dl_id), LPARAM(0));
                                }
                                crate::downloads::DownloadState::Complete => {
                                    let downloads_dir = std::env::var("USERPROFILE")
                                        .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                                        .unwrap_or_else(|_| std::path::PathBuf::from("."));
                                    let file_path = downloads_dir.join(&item.filename);
                                    if file_path.exists() {
                                        dl_open_folder(hwnd, &file_path.to_string_lossy());
                                    } else {
                                        dl_open_folder(hwnd, &downloads_dir.to_string_lossy());
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            LRESULT(0)
        }

        WM_PAINT => {
            let ps_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DownloadsPanelState;
            if ps_ptr.is_null() {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                EndPaint(hwnd, &ps);
                return LRESULT(0);
            }
            downloads_paint(hwnd, ps_ptr);
            LRESULT(0)
        }

        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            if id == ID_DL_OPEN_FOLDER {
                let downloads_dir = std::env::var("USERPROFILE")
                    .map(|p| std::path::PathBuf::from(p).join("Downloads"))
                    .unwrap_or_else(|_| std::path::PathBuf::from("."));
                dl_open_folder(hwnd, &downloads_dir.to_string_lossy());
            } else if id == ID_DL_REFRESH {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        WM_DESTROY => {
            KillTimer(Some(hwnd), TIMER_DL_REFRESH);
            let ps_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DownloadsPanelState;
            if !ps_ptr.is_null() {
                if !(*ps_ptr).state_ptr.is_null() {
                    (*(*ps_ptr).state_ptr).downloads_panel_hwnd = HWND::default();
                }
                drop(Box::from_raw(ps_ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn dl_open_folder(hwnd: HWND, path: &str) {
    let dir_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let op_wide: Vec<u16> = "explore".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        ShellExecuteW(
            Some(hwnd),
            PCWSTR::from_raw(op_wide.as_ptr()),
            PCWSTR::from_raw(dir_wide.as_ptr()),
            PCWSTR::null(), PCWSTR::null(),
            windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD(1),
        );
    }
}

// Returns (item_index, btn: 0=cancel/open, 1=open-folder-btn, -1=body) for a mouse position.
fn dl_hit_test(hwnd: HWND, ps: &DownloadsPanelState, mx: i32, my: i32) -> (i32, i32) {
    let mut client = RECT::default();
    unsafe { let _ = GetClientRect(hwnd, &mut client); }
    let w = client.right;
    if ps.state_ptr.is_null() { return (-1, -1); }
    let count = unsafe { (*ps.state_ptr).downloads.items().len() as i32 };
    // Check "Open Downloads Folder" header button (right side of header)
    let hdr_btn_x = w - DL_BTN_W - DL_CARD_PAD;
    if my >= 10 && my <= 10 + DL_BTN_H && mx >= hdr_btn_x && mx <= hdr_btn_x + DL_BTN_W {
        return (-2, 1); // -2 = header btn
    }
    for i in 0..count {
        let card_y = DL_HDR_H + i * (DL_CARD_H + DL_CARD_GAP) - ps.scroll_y;
        if my < card_y || my > card_y + DL_CARD_H { continue; }
        // Check cancel/open button on right
        let btn_x = w - DL_CARD_PAD - DL_BTN_W - DL_INNER;
        let btn_y = card_y + (DL_CARD_H - DL_BTN_H) / 2;
        if mx >= btn_x && mx <= btn_x + DL_BTN_W && my >= btn_y && my <= btn_y + DL_BTN_H {
            return (i, 0);
        }
        return (i, -1);
    }
    (-1, -1)
}

fn downloads_paint(hwnd: HWND, ps_ptr: *mut DownloadsPanelState) {
    unsafe {
        let ps = &*ps_ptr;
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        let w = client.right;
        let h = client.bottom;

        let mut pstruct = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut pstruct);

        // Double-buffer
        let mem_dc = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, w, h);
        let old_bmp = SelectObject(mem_dc, bmp.into());

        // Full background
        let bg_br = CreateSolidBrush(hex_rgb(C_BG));
        FillRect(mem_dc, &client, bg_br);
        let _ = DeleteObject(bg_br.into());

        // Header bar
        let hdr_rc = RECT { left: 0, top: 0, right: w, bottom: DL_HDR_H };
        let hdr_br = CreateSolidBrush(hex_rgb(C_STRIP));
        FillRect(mem_dc, &hdr_rc, hdr_br);
        let _ = DeleteObject(hdr_br.into());

        // Header separator line
        let sep_br = CreateSolidBrush(hex_rgb(C_SEPARATOR));
        let sep_rc = RECT { left: 0, top: DL_HDR_H - 1, right: w, bottom: DL_HDR_H };
        FillRect(mem_dc, &sep_rc, sep_br);
        let _ = DeleteObject(sep_br.into());

        // Fonts
        let font_bold = CreateFontW(
            15, 0, 0, 0, 700, 0, 0, 0,
            FONT_CHARSET(0), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0),
            FONT_QUALITY(5), 0,
            w!("Segoe UI Variable Text"),
        );
        let font_norm = CreateFontW(
            13, 0, 0, 0, 400, 0, 0, 0,
            FONT_CHARSET(0), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0),
            FONT_QUALITY(5), 0,
            w!("Segoe UI Variable Text"),
        );
        let font_small = CreateFontW(
            11, 0, 0, 0, 400, 0, 0, 0,
            FONT_CHARSET(0), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0),
            FONT_QUALITY(5), 0,
            w!("Segoe UI Variable Text"),
        );

        SetBkMode(mem_dc, TRANSPARENT);

        // Header title
        SelectObject(mem_dc, font_bold.into());
        SetTextColor(mem_dc, hex_rgb(C_TEXT));
        let count = if ps.state_ptr.is_null() { 0 } else { (*ps.state_ptr).downloads.items().len() };
        let title_str = if count == 0 { "Downloads".to_string() } else { format!("Downloads  ({count})") };
        let mut title_wide: Vec<u16> = title_str.encode_utf16().chain(std::iter::once(0)).collect();
        let mut title_rc = RECT { left: DL_CARD_PAD + 4, top: 0, right: w / 2, bottom: DL_HDR_H };
        DrawTextW(mem_dc, &mut title_wide, &mut title_rc, DT_SINGLELINE | DT_VCENTER | DT_LEFT);

        // "Open folder" header button
        let hbtn_x = w - DL_CARD_PAD - DL_BTN_W - DL_INNER + 4;
        let hbtn_y = (DL_HDR_H - DL_BTN_H) / 2;
        let is_hdr_hover = ps.hover_item == -2;
        let hbtn_bg = if is_hdr_hover { DL_BTN_DONE_HOV } else { DL_BTN_DONE_BG };
        let hbtn_rc = RECT { left: hbtn_x, top: hbtn_y, right: hbtn_x + DL_BTN_W, bottom: hbtn_y + DL_BTN_H };
        let hbtn_br = CreateSolidBrush(hex_rgb(hbtn_bg));
        let null_pen = GetStockObject(NULL_PEN);
        let old_pen = SelectObject(mem_dc, null_pen);
        SelectObject(mem_dc, hbtn_br.into());
        RoundRect(mem_dc, hbtn_rc.left, hbtn_rc.top, hbtn_rc.right, hbtn_rc.bottom, 6, 6);
        SelectObject(mem_dc, old_pen);
        let _ = DeleteObject(hbtn_br.into());
        SelectObject(mem_dc, font_small.into());
        SetTextColor(mem_dc, hex_rgb(0xA0D090));
        let mut hbtn_lbl: Vec<u16> = "Open folder".encode_utf16().chain(std::iter::once(0)).collect();
        let mut hbtn_lrc = hbtn_rc;
        DrawTextW(mem_dc, &mut hbtn_lbl, &mut hbtn_lrc, DT_SINGLELINE | DT_VCENTER | DT_CENTER);

        // Download cards
        if !ps.state_ptr.is_null() {
            let items: Vec<_> = (*ps.state_ptr).downloads.items().to_vec();
            for (i, item) in items.iter().enumerate() {
                let card_y = DL_HDR_H + i as i32 * (DL_CARD_H + DL_CARD_GAP) - ps.scroll_y;
                if card_y + DL_CARD_H < 0 || card_y > h { continue; }

                let cx0 = DL_CARD_PAD;
                let cx1 = w - DL_CARD_PAD;
                let card_rc = RECT { left: cx0, top: card_y, right: cx1, bottom: card_y + DL_CARD_H };

                let is_hover = ps.hover_item == i as i32;
                let card_bg = if is_hover { DL_CARD_HOVER } else { DL_CARD_BG };
                let card_br = CreateSolidBrush(hex_rgb(card_bg));
                let null_pen2 = GetStockObject(NULL_PEN);
                let old_p2 = SelectObject(mem_dc, null_pen2);
                SelectObject(mem_dc, card_br.into());
                RoundRect(mem_dc, card_rc.left, card_rc.top, card_rc.right, card_rc.bottom, 10, 10);
                SelectObject(mem_dc, old_p2);
                let _ = DeleteObject(card_br.into());

                let tx0 = cx0 + DL_INNER;
                let btn_x = cx1 - DL_INNER - DL_BTN_W;
                let text_right = btn_x - 8;

                // Filename (bold, white)
                SelectObject(mem_dc, font_bold.into());
                SetTextColor(mem_dc, hex_rgb(C_TEXT));
                let mut fn_rc = RECT { left: tx0, top: card_y + 10, right: text_right, bottom: card_y + 28 };
                let mut fn_wide: Vec<u16> = item.filename.encode_utf16().chain(std::iter::once(0)).collect();
                DrawTextW(mem_dc, &mut fn_wide, &mut fn_rc, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_LEFT);

                // URL (small, dimmed)
                SelectObject(mem_dc, font_small.into());
                SetTextColor(mem_dc, hex_rgb(C_TEXT_DIM));
                let mut url_rc = RECT { left: tx0, top: card_y + 28, right: text_right, bottom: card_y + 44 };
                let url_display = if item.url.is_empty() { "—".to_string() } else { item.url.clone() };
                let mut url_wide: Vec<u16> = url_display.encode_utf16().chain(std::iter::once(0)).collect();
                DrawTextW(mem_dc, &mut url_wide, &mut url_rc, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_LEFT);

                // Progress bar + status text (for in-progress)
                let bar_y = card_y + 52;
                let bar_h = 5;
                let bar_x0 = tx0;
                let bar_x1 = text_right;
                let bar_w = bar_x1 - bar_x0;

                match item.state {
                    crate::downloads::DownloadState::InProgress
                    | crate::downloads::DownloadState::Paused => {
                        // Track
                        let track_br = CreateSolidBrush(hex_rgb(C_CTRL));
                        let track_rc = RECT { left: bar_x0, top: bar_y, right: bar_x1, bottom: bar_y + bar_h };
                        FillRect(mem_dc, &track_rc, track_br);
                        let _ = DeleteObject(track_br.into());
                        // Fill
                        let fill_w = if item.total_bytes > 0 {
                            ((item.bytes_received as f64 / item.total_bytes as f64) * bar_w as f64) as i32
                        } else {
                            // Indeterminate: animated shimmer based on bytes received
                            (bar_w / 3).min(bar_w)
                        };
                        if fill_w > 0 {
                            let fill_br = CreateSolidBrush(hex_rgb(DL_ACCENT));
                            let fill_rc = RECT { left: bar_x0, top: bar_y, right: bar_x0 + fill_w, bottom: bar_y + bar_h };
                            FillRect(mem_dc, &fill_rc, fill_br);
                            let _ = DeleteObject(fill_br.into());
                        }
                        // Status text below bar
                        SelectObject(mem_dc, font_small.into());
                        SetTextColor(mem_dc, hex_rgb(C_TEXT_DIM));
                        let status_str = if item.total_bytes > 0 {
                            let pct = item.bytes_received * 100 / item.total_bytes;
                            format!("{}%  •  {}", pct, item.size_label())
                        } else if item.bytes_received > 0 {
                            format!("{}  •  downloading…", item.size_label())
                        } else {
                            "Starting…".to_string()
                        };
                        let mut stat_wide: Vec<u16> = status_str.encode_utf16().chain(std::iter::once(0)).collect();
                        let mut stat_rc = RECT { left: bar_x0, top: bar_y + bar_h + 2, right: bar_x1, bottom: card_y + DL_CARD_H - 4 };
                        DrawTextW(mem_dc, &mut stat_wide, &mut stat_rc, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                    }
                    crate::downloads::DownloadState::Complete => {
                        // Completed progress bar (full)
                        let done_br = CreateSolidBrush(hex_rgb(0x3DA85A));
                        let done_rc = RECT { left: bar_x0, top: bar_y, right: bar_x1, bottom: bar_y + bar_h };
                        FillRect(mem_dc, &done_rc, done_br);
                        let _ = DeleteObject(done_br.into());
                        SelectObject(mem_dc, font_small.into());
                        SetTextColor(mem_dc, hex_rgb(0x5DC47A));
                        let done_str = format!("Done  •  {}", item.size_label());
                        let mut done_wide: Vec<u16> = done_str.encode_utf16().chain(std::iter::once(0)).collect();
                        let mut done_rc2 = RECT { left: bar_x0, top: bar_y + bar_h + 2, right: bar_x1, bottom: card_y + DL_CARD_H - 4 };
                        DrawTextW(mem_dc, &mut done_wide, &mut done_rc2, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                    }
                    crate::downloads::DownloadState::Cancelled => {
                        SelectObject(mem_dc, font_small.into());
                        SetTextColor(mem_dc, hex_rgb(C_TEXT_DIM));
                        let mut lbl: Vec<u16> = "Cancelled".encode_utf16().chain(std::iter::once(0)).collect();
                        let mut lrc = RECT { left: bar_x0, top: bar_y, right: bar_x1, bottom: card_y + DL_CARD_H - 4 };
                        DrawTextW(mem_dc, &mut lbl, &mut lrc, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                    }
                    crate::downloads::DownloadState::Failed => {
                        SelectObject(mem_dc, font_small.into());
                        SetTextColor(mem_dc, hex_rgb(0xE05050));
                        let mut lbl: Vec<u16> = "Failed".encode_utf16().chain(std::iter::once(0)).collect();
                        let mut lrc = RECT { left: bar_x0, top: bar_y, right: bar_x1, bottom: card_y + DL_CARD_H - 4 };
                        DrawTextW(mem_dc, &mut lbl, &mut lrc, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                    }
                }

                // Action button (Cancel for in-progress, Open for done)
                let btn_y = card_y + (DL_CARD_H - DL_BTN_H) / 2;
                let is_btn_hover = ps.hover_item == i as i32 && ps.hover_btn == 0;
                let (btn_bg, btn_label, btn_color) = match item.state {
                    crate::downloads::DownloadState::InProgress => {
                        let bg = if is_btn_hover { DL_BTN_CANCEL_HOV } else { DL_BTN_CANCEL_BG };
                        (bg, "Cancel", 0xE08080u32)
                    }
                    crate::downloads::DownloadState::Complete => {
                        let bg = if is_btn_hover { DL_BTN_DONE_HOV } else { DL_BTN_DONE_BG };
                        (bg, "Open", 0x80C880u32)
                    }
                    _ => (0x2A2A2Au32, "—", C_TEXT_DIM),
                };
                let btn_rc = RECT { left: btn_x, top: btn_y, right: btn_x + DL_BTN_W, bottom: btn_y + DL_BTN_H };
                let btn_br = CreateSolidBrush(hex_rgb(btn_bg));
                let np = GetStockObject(NULL_PEN);
                let op = SelectObject(mem_dc, np);
                SelectObject(mem_dc, btn_br.into());
                RoundRect(mem_dc, btn_rc.left, btn_rc.top, btn_rc.right, btn_rc.bottom, 6, 6);
                SelectObject(mem_dc, op);
                let _ = DeleteObject(btn_br.into());
                SelectObject(mem_dc, font_norm.into());
                SetTextColor(mem_dc, hex_rgb(btn_color));
                let mut btn_lbl: Vec<u16> = btn_label.encode_utf16().chain(std::iter::once(0)).collect();
                let mut btn_lrc = btn_rc;
                DrawTextW(mem_dc, &mut btn_lbl, &mut btn_lrc, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
            }

            if items.is_empty() {
                SelectObject(mem_dc, font_norm.into());
                SetTextColor(mem_dc, hex_rgb(C_TEXT_DIM));
                let mut empty: Vec<u16> = "No downloads".encode_utf16().chain(std::iter::once(0)).collect();
                let mut erc = RECT { left: 0, top: DL_HDR_H, right: w, bottom: h };
                DrawTextW(mem_dc, &mut empty, &mut erc, DT_SINGLELINE | DT_CENTER | DT_VCENTER);
            }
        }

        // Blit to screen
        BitBlt(hdc, 0, 0, w, h, Some(mem_dc), 0, 0, SRCCOPY);
        SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = DeleteObject(font_bold.into());
        let _ = DeleteObject(font_norm.into());
        let _ = DeleteObject(font_small.into());
        EndPaint(hwnd, &pstruct);
    }
}

// ---------------------------------------------------------------------------
// Site Permissions dialog
// ---------------------------------------------------------------------------

struct PermsDlgState {
    parent_hwnd: HWND,
    state_ptr: *mut WindowState,
    list_hwnd: HWND,
    /// Origin strings in the same order as the list rows
    origins: Vec<String>,
}

fn open_permissions_dialog(parent_hwnd: HWND, state_ptr: *mut WindowState) {
    PERMISSIONS_CLASS_REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(permissions_dlg_proc),
            hInstance: hinstance.into(),
            hbrBackground: HBRUSH(GetStockObject(NULL_BRUSH).0),
            lpszClassName: PERMISSIONS_CLASS_NAME,
            ..Default::default()
        };
        RegisterClassExW(&wc);
        true
    });

    let dlg_state = Box::new(PermsDlgState {
        parent_hwnd,
        state_ptr,
        list_hwnd: HWND::default(),
        origins: Vec::new(),
    });
    let dlg_ptr = Box::into_raw(dlg_state);

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let title: Vec<u16> = "Site Permissions \u{2014} MonsterBrowser"
            .encode_utf16().chain(std::iter::once(0)).collect();
        let hwnd = match CreateWindowExW(
            Default::default(),
            PERMISSIONS_CLASS_NAME,
            PCWSTR::from_raw(title.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 580, 420,
            Some(parent_hwnd), None, Some(hinstance.into()), Some(dlg_ptr as *const _),
        ) {
            Ok(h) => h,
            Err(_) => { drop(Box::from_raw(dlg_ptr)); return; }
        };
        let _ = hwnd;
    }
}

unsafe extern "system" fn permissions_dlg_proc(
    hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let dlg_ptr = cs.lpCreateParams as *mut PermsDlgState;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, dlg_ptr as isize);

            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let btn_style = WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | 0x00000001); // BS_PUSHBUTTON

            // ListView with 5 columns: Site, Camera, Microphone, Location, Notifications
            let list = CreateWindowExW(
                Default::default(),
                WC_LISTVIEWW,
                PCWSTR::null(),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_BORDER.0
                    | LVS_REPORT as u32 | LVS_SINGLESEL as u32 | LVS_SHOWSELALWAYS as u32),
                0, 0, 580, 360,
                Some(hwnd), Some(HMENU(ID_PERMS_LIST as *mut _)), Some(hinstance.into()), None,
            ).unwrap_or_default();

            // Dark color scheme
            let _ = SendMessageW(list, LVM_SETBKCOLOR, Some(WPARAM(0)), Some(LPARAM(0x1E1E1E)));
            let _ = SendMessageW(list, LVM_SETTEXTCOLOR, Some(WPARAM(0)), Some(LPARAM(0xE8E8E8)));
            let _ = SendMessageW(list, LVM_SETTEXTBKCOLOR, Some(WPARAM(0)), Some(LPARAM(0x1E1E1E)));
            let _ = SendMessageW(list, LVM_SETEXTENDEDLISTVIEWSTYLE,
                Some(WPARAM((LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as usize)),
                Some(LPARAM((LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as isize)));

            // Define columns
            let col_defs: &[(&str, i32)] = &[
                ("Site", 180),
                ("Camera", 80),
                ("Microphone", 90),
                ("Location", 80),
                ("Notifications", 110),
            ];
            for (i, &(name, width)) in col_defs.iter().enumerate() {
                let mut col_wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
                let col = LVCOLUMNW {
                    mask: LVCF_TEXT | LVCF_WIDTH | LVCF_FMT,
                    fmt: LVCFMT_LEFT,
                    cx: width,
                    pszText: windows::core::PWSTR(col_wide.as_mut_ptr()),
                    ..Default::default()
                };
                let _ = SendMessageW(list, LVM_INSERTCOLUMN,
                    Some(WPARAM(i)), Some(LPARAM(&col as *const LVCOLUMNW as isize)));
            }

            // Buttons
            let _ = CreateWindowExW(Default::default(), windows::core::w!("BUTTON"),
                windows::core::w!("Revoke Selected"),
                btn_style, 10, 368, 130, 26,
                Some(hwnd), Some(HMENU(ID_PERMS_REVOKE as *mut _)), Some(hinstance.into()), None);
            let _ = CreateWindowExW(Default::default(), windows::core::w!("BUTTON"),
                windows::core::w!("Close"),
                btn_style, 490, 368, 70, 26,
                Some(hwnd), Some(HMENU(ID_PERMS_CLOSE as *mut _)), Some(hinstance.into()), None);

            if !dlg_ptr.is_null() {
                (*dlg_ptr).list_hwnd = list;
                permissions_populate(dlg_ptr);
            }
            LRESULT(0)
        }

        WM_SIZE => {
            let w = (lparam.0 & 0xFFFF) as i32;
            let h = ((lparam.0 >> 16) & 0xFFFF) as i32;
            let dlg_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PermsDlgState;
            if !dlg_ptr.is_null() {
                let list = (*dlg_ptr).list_hwnd;
                if !list.is_invalid() {
                    let list_h = (h - 46).max(10);
                    let _ = SetWindowPos(list, None, 0, 0, w, list_h, SWP_NOZORDER | SWP_NOACTIVATE);
                    // Reposition buttons
                    let btn_y = list_h + 8;
                    if let Ok(revoke) = GetDlgItem(Some(hwnd), ID_PERMS_REVOKE) {
                        let _ = SetWindowPos(revoke, None, 10, btn_y, 130, 26, SWP_NOZORDER | SWP_NOACTIVATE);
                    }
                    if let Ok(close) = GetDlgItem(Some(hwnd), ID_PERMS_CLOSE) {
                        let _ = SetWindowPos(close, None, w - 80, btn_y, 70, 26, SWP_NOZORDER | SWP_NOACTIVATE);
                    }
                }
            }
            LRESULT(0)
        }

        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let bg = CreateSolidBrush(hex_rgb(C_BG));
            FillRect(hdc, &rc, bg);
            let _ = DeleteObject(bg.into());
            EndPaint(hwnd, &ps);
            LRESULT(0)
        }

        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as i32;
            let dlg_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PermsDlgState;
            if dlg_ptr.is_null() { return LRESULT(0); }

            if ctrl_id == ID_PERMS_CLOSE {
                let _ = DestroyWindow(hwnd);
            } else if ctrl_id == ID_PERMS_REVOKE {
                let dlg = &mut *dlg_ptr;
                // Find selected item index
                let sel = SendMessageW(dlg.list_hwnd, LVM_GETNEXTITEM,
                    Some(WPARAM(usize::MAX)), Some(LPARAM(LVNI_SELECTED as isize)));
                let sel_idx = sel.0 as usize;
                if sel_idx < dlg.origins.len() {
                    let origin = dlg.origins[sel_idx].clone();
                    let sp = dlg.state_ptr;
                    if !sp.is_null() {
                        let s = &mut *sp;
                        if let Some(store) = s.permissions.as_mut() {
                            store.revoke_all(&origin);
                            let profile_dir = crate::profiles::data_dir(&s.active_profile_id)
                                .parent()
                                .map(|p| p.to_path_buf())
                                .unwrap_or_else(|| crate::profiles::data_dir(&s.active_profile_id));
                            store.save(&profile_dir);
                        }
                    }
                    // Refresh list
                    permissions_populate(dlg_ptr);
                }
            }
            LRESULT(0)
        }

        WM_DESTROY => {
            let dlg_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PermsDlgState;
            if !dlg_ptr.is_null() {
                drop(Box::from_raw(dlg_ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn permissions_populate(dlg_ptr: *mut PermsDlgState) {
    unsafe {
        let dlg = &mut *dlg_ptr;
        let list = dlg.list_hwnd;
        if list.is_invalid() { return; }

        let _ = SendMessageW(list, LVM_DELETEALLITEMS, Some(WPARAM(0)), Some(LPARAM(0)));
        dlg.origins.clear();

        let sp = dlg.state_ptr;
        if sp.is_null() { return; }
        let s = &*sp;
        let store = match s.permissions.as_ref() {
            Some(st) => st,
            None => return,
        };

        if store.sites.is_empty() {
            let mut none_wide: Vec<u16> = "(No stored permissions)".encode_utf16().chain(std::iter::once(0)).collect();
            let item = LVITEMW {
                mask: LVIF_TEXT,
                iItem: 0,
                iSubItem: 0,
                pszText: windows::core::PWSTR(none_wide.as_mut_ptr()),
                ..Default::default()
            };
            let _ = SendMessageW(list, LVM_INSERTITEM, Some(WPARAM(0)), Some(LPARAM(&item as *const LVITEMW as isize)));
            return;
        }

        // Sort origins for consistent display
        let mut origins: Vec<String> = store.sites.keys().cloned().collect();
        origins.sort();

        for (i, origin) in origins.iter().enumerate() {
            let perm = &store.sites[origin];

            // Column 0: origin
            let mut origin_wide: Vec<u16> = origin.encode_utf16().chain(std::iter::once(0)).collect();
            let item = LVITEMW {
                mask: LVIF_TEXT,
                iItem: i as i32,
                iSubItem: 0,
                pszText: windows::core::PWSTR(origin_wide.as_mut_ptr()),
                ..Default::default()
            };
            let _ = SendMessageW(list, LVM_INSERTITEM, Some(WPARAM(0)), Some(LPARAM(&item as *const LVITEMW as isize)));

            // Columns 1-4: permission indicators
            let perms = [perm.camera, perm.microphone, perm.geolocation, perm.notifications];
            for (sub, &allowed) in perms.iter().enumerate() {
                let label = if allowed { "\u{2713}" } else { "\u{2717}" }; // checkmark / cross
                let mut label_wide: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                let sub_item = LVITEMW {
                    mask: LVIF_TEXT,
                    iItem: i as i32,
                    iSubItem: (sub + 1) as i32,
                    pszText: windows::core::PWSTR(label_wide.as_mut_ptr()),
                    ..Default::default()
                };
                let _ = SendMessageW(list, LVM_SETITEM, Some(WPARAM(0)), Some(LPARAM(&sub_item as *const LVITEMW as isize)));
            }
        }

        dlg.origins = origins;
    }
}

// ---------------------------------------------------------------------------
// Unit tests — pure-logic helpers; no GUI required
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    // ------ url_decode ------

    #[test]
    fn url_decode_plain_string() {
        assert_eq!(url_decode("hello"), "hello");
    }

    #[test]
    fn url_decode_percent_encoded_space() {
        assert_eq!(url_decode("hello%20world"), "hello world");
    }

    #[test]
    fn url_decode_plus_as_space() {
        assert_eq!(url_decode("hello+world"), "hello world");
    }

    #[test]
    fn url_decode_mixed() {
        assert_eq!(url_decode("foo%3Dbar+baz"), "foo=bar baz");
    }

    #[test]
    fn url_decode_invalid_percent_passes_through() {
        // %ZZ is not valid hex; each byte should be copied as-is.
        let result = url_decode("%ZZ");
        assert_eq!(result, "%ZZ");
    }

    #[test]
    fn url_decode_empty_string() {
        assert_eq!(url_decode(""), "");
    }

    #[test]
    fn url_decode_all_printable_ascii() {
        // Roundtrip: encode then decode common characters.
        let original = "Hello, World!";
        let encoded = bm_url_encode(original);
        let decoded = url_decode(&encoded);
        assert_eq!(decoded, original);
    }

    // ------ parse_query ------

    #[test]
    fn parse_query_single_pair() {
        let map = parse_query("key=value");
        assert_eq!(map.get("key").map(|s| s.as_str()), Some("value"));
    }

    #[test]
    fn parse_query_multiple_pairs() {
        let map = parse_query("a=1&b=2&c=3");
        assert_eq!(map.get("a").map(|s| s.as_str()), Some("1"));
        assert_eq!(map.get("b").map(|s| s.as_str()), Some("2"));
        assert_eq!(map.get("c").map(|s| s.as_str()), Some("3"));
    }

    #[test]
    fn parse_query_url_decoded_value() {
        let map = parse_query("url=https%3A%2F%2Fexample.com%2F");
        assert_eq!(
            map.get("url").map(|s| s.as_str()),
            Some("https://example.com/")
        );
    }

    #[test]
    fn parse_query_empty_string() {
        let map = parse_query("");
        assert!(map.is_empty());
    }

    #[test]
    fn parse_query_missing_value_skipped() {
        // "noequals" has no '=' so it should be ignored.
        let map = parse_query("noequals");
        assert!(map.is_empty());
    }

    #[test]
    fn parse_query_plus_in_value() {
        let map = parse_query("name=hello+world");
        assert_eq!(map.get("name").map(|s| s.as_str()), Some("hello world"));
    }

    // ------ bm_html_escape ------

    #[test]
    fn bm_html_escape_plain() {
        assert_eq!(bm_html_escape("plain text"), "plain text");
    }

    #[test]
    fn bm_html_escape_ampersand() {
        assert_eq!(bm_html_escape("a & b"), "a &amp; b");
    }

    #[test]
    fn bm_html_escape_angle_brackets() {
        assert_eq!(bm_html_escape("<tag>"), "&lt;tag&gt;");
    }

    #[test]
    fn bm_html_escape_double_quote() {
        assert_eq!(bm_html_escape("say \"hi\""), "say &quot;hi&quot;");
    }

    #[test]
    fn bm_html_escape_all_specials() {
        assert_eq!(bm_html_escape("<a href=\"x\">A & B</a>"),
                   "&lt;a href=&quot;x&quot;&gt;A &amp; B&lt;/a&gt;");
    }

    #[test]
    fn bm_html_escape_empty() {
        assert_eq!(bm_html_escape(""), "");
    }

    // ------ bm_url_encode ------

    #[test]
    fn bm_url_encode_alphanumeric_unchanged() {
        assert_eq!(bm_url_encode("abc123"), "abc123");
    }

    #[test]
    fn bm_url_encode_safe_chars_unchanged() {
        assert_eq!(bm_url_encode("-_.~"), "-_.~");
    }

    #[test]
    fn bm_url_encode_space_becomes_percent20() {
        assert_eq!(bm_url_encode(" "), "%20");
    }

    #[test]
    fn bm_url_encode_slash_encoded() {
        assert_eq!(bm_url_encode("/"), "%2F");
    }

    #[test]
    fn bm_url_encode_equals_encoded() {
        assert_eq!(bm_url_encode("="), "%3D");
    }

    #[test]
    fn bm_url_encode_ampersand_encoded() {
        assert_eq!(bm_url_encode("&"), "%26");
    }

    #[test]
    fn bm_url_encode_url_string() {
        let result = bm_url_encode("https://example.com/path?q=1&x=2");
        assert!(result.contains("%3A")); // ':'
        assert!(result.contains("%2F")); // '/'
        assert!(result.contains("%3F")); // '?'
        assert!(result.contains("%3D")); // '='
        assert!(result.contains("%26")); // '&'
    }

    #[test]
    fn bm_url_encode_empty() {
        assert_eq!(bm_url_encode(""), "");
    }

    // ------ bm_item_w ------

    #[test]
    fn bm_item_w_normal() {
        // Layout: 3 + 14(icon) + 3 + text_w + 3
        // BOOKMARK_ICON_W = 14, BOOKMARK_TEXT_MAX = 150
        let text_w = 100;
        assert_eq!(bm_item_w(text_w), 3 + 14 + 3 + 100 + 3);
    }

    #[test]
    fn bm_item_w_capped_at_max() {
        // text_w = 200 exceeds BOOKMARK_TEXT_MAX (150), so width is capped.
        let capped = bm_item_w(200);
        let expected_max = 3 + 14 + 3 + 150 + 3;
        assert_eq!(capped, expected_max);
    }

    #[test]
    fn bm_item_w_zero_text() {
        // Even with zero text width, icon + padding still contributes.
        assert_eq!(bm_item_w(0), 3 + 14 + 3 + 0 + 3);
    }

    #[test]
    fn bm_item_w_exactly_at_max() {
        // text_w == BOOKMARK_TEXT_MAX (150) should not be capped.
        assert_eq!(bm_item_w(150), 3 + 14 + 3 + 150 + 3);
    }

    // ------ bookmark_mgr_html ------

    #[test]
    fn bookmark_mgr_html_is_valid_html_structure() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("<html"));
        assert!(html.contains("</html>"));
        assert!(html.contains("<body>"));
        assert!(html.contains("</body>"));
    }

    #[test]
    fn bookmark_mgr_html_empty_folder_shows_placeholder() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        assert!(html.contains("No bookmarks here"));
    }

    #[test]
    fn bookmark_mgr_html_url_item_appears() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        store.add_url("bookmark_bar", "Rust Lang", "https://www.rust-lang.org/").unwrap();
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        assert!(html.contains("Rust Lang"));
        assert!(html.contains("https://www.rust-lang.org/"));
    }

    #[test]
    fn bookmark_mgr_html_folder_item_appears() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        store.add_folder("bookmark_bar", "Dev Tools").unwrap();
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        assert!(html.contains("Dev Tools"));
    }

    #[test]
    fn bookmark_mgr_html_escapes_title() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        store.add_url("bookmark_bar", "A & B <test>", "https://example.com/").unwrap();
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        // The visible item name span must be HTML-escaped.
        assert!(html.contains("A &amp; B &lt;test&gt;"));
        // The raw title must NOT appear inside the <span class="name"> element.
        // (It may appear in JavaScript context via title_js, which is acceptable.)
        assert!(html.contains("<span class=\"name\">A &amp; B &lt;test&gt;</span>"));
    }

    #[test]
    fn bookmark_mgr_html_contains_breadcrumb() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        assert!(html.contains("breadcrumb"));
        assert!(html.contains("Bookmarks"));
    }

    #[test]
    fn bookmark_mgr_html_back_button_present_with_stack() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        store.add_folder("bookmark_bar", "Sub").unwrap();
        let bar = store.list_bar();
        let folder_id = bar[0].id.clone();
        let stack = format!("bookmark_bar:Bookmarks");
        let html = bookmark_mgr_html(&mut store, &folder_id, "Sub", &stack);
        assert!(html.contains("Back"));
    }

    #[test]
    fn bookmark_mgr_html_no_back_button_at_root() {
        let mut store = crate::bookmarks::BookmarkStore::open_in_memory()
            .expect("in-memory store");
        let html = bookmark_mgr_html(&mut store, "bookmark_bar", "Bookmarks", "");
        // No stack means no back button.
        assert!(!html.contains("\u{2190} Back"));
    }
}