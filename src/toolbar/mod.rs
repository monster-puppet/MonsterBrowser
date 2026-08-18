use std::sync::OnceLock;

use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::{
            Gdi::{
                BeginPaint, BITMAP, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
                CreateEllipticRgn, CreateFontW,
                CreatePen, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, Pie,
                EndPaint, FillRect, GetObjectW, GetStockObject, HBITMAP, InvalidateRect,
                NULL_BRUSH, NULL_PEN, PS_SOLID, PAINTSTRUCT, RoundRect, SelectClipRgn,
                SelectObject, SetBkColor, SetBkMode, SetBrushOrgEx, SetStretchBltMode,
                SetTextColor, SRCCOPY, STRETCH_BLT_MODE, StretchBlt,
                TextOutW, FONT_CHARSET, FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION,
                FONT_QUALITY, HBRUSH, HDC, HFONT, TRANSPARENT, DT_CENTER, DT_SINGLELINE,
                DT_VCENTER,
            },
            GdiPlus::{
                GdipCreateBitmapFromFile, GdipCreateHBITMAPFromBitmap, GdipDisposeImage,
                GdipCreateFromHDC, GdipDeleteGraphics, GdipSetSmoothingMode,
                GdipSetInterpolationMode, GdipFillEllipseI, GdipCreateSolidFill, GdipDeleteBrush,
                GdiplusStartup, GdiplusStartupInput, GdiplusStartupOutput,
                GpBitmap, GpBrush, GpGraphics, GpImage, GpSolidFill,
                InterpolationModeHighQualityBicubic, Ok as GdipOk,
                SmoothingModeAntiAlias,
            },
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{TrackMouseEvent, TRACKMOUSEEVENT, TME_LEAVE},
            WindowsAndMessaging::{
                CallWindowProcW, CreateWindowExW, DefWindowProcW, GetParent,
                GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, PostMessageW,
                RegisterClassExW, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
                CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, GWLP_WNDPROC, HMENU,
                SWP_NOACTIVATE, SWP_NOZORDER,
                WINDOW_STYLE, WNDCLASSEXW, WM_APP, WM_KEYDOWN, WM_LBUTTONDOWN,
                WM_MOUSEMOVE, WS_CHILD, WS_TABSTOP, WS_VISIBLE,
            },
        },
    },
};

static TOOLBAR_GDIPLUS_TOKEN: OnceLock<usize> = OnceLock::new();

// WM_MOUSELEAVE is not exported by name in this crate version
const WM_MOUSELEAVE: u32 = 0x02A3;

pub const ID_BTN_BACK: usize = 1001;
pub const ID_BTN_FORWARD: usize = 1002;
pub const ID_BTN_REFRESH: usize = 1003;
pub const ID_EDIT_ADDRESS: usize = 1004;
pub const ID_BTN_PROFILE: usize = 1005;
pub const ID_BTN_EXTENSIONS: usize = 1006;
pub const ID_BTN_DOWNLOADS: usize = 1007;
pub const ID_BTN_PERMISSION: usize = 1008;

pub const WM_NAVIGATE: u32 = WM_APP + 1;
pub const WM_ADDR_CHANGED: u32 = WM_APP + 10;

// Toolbar button layout constants
const BTN_BACK_X: i32 = 8;
const BTN_FWD_X: i32 = 46;
const BTN_REF_X: i32 = 84;
const BTN_SIZE: i32 = 32;
const ADDR_X: i32 = 124;
const PROFILE_W: i32 = 52;
pub const TOOLBAR_H: i32 = 44;

// Address bar inner padding
const ADDR_PAD_LEFT: i32 = 8;   // right-side padding and fallback
const ADDR_ICON_W:   i32 = 22;  // left icon area width (security icon lives here)
const ADDR_RADIUS: i32 = 10; // larger pill radius

// Dark theme palette (0xRRGGBB -> COLORREF is 0x00BBGGRR)
const C_ADDR_BG: u32    = 0x282828;
const C_ADDR_FOCUS: u32 = 0x333333;
const C_TEXT: u32       = 0xEEEEEE;
const C_TEXT_DIM: u32   = 0x909090;
const C_HOVER: u32      = 0x363636;
const C_SEPARATOR: u32  = 0x2B2B2B;

#[inline]
fn hex_rgb(v: u32) -> COLORREF {
    let r = ((v >> 16) & 0xFF) as u8;
    let g = ((v >> 8)  & 0xFF) as u8;
    let b = (v         & 0xFF) as u8;
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

#[derive(PartialEq, Clone, Copy)]
enum ToolbarBtn {
    Back,
    Forward,
    Refresh,
    Permission,
    Downloads,
    Extensions,
    Profile,
}

/// State stored in GWLP_USERDATA of the toolbar child window
struct ToolbarState {
    hwnd_edit: HWND,
    hover_btn: Option<ToolbarBtn>,
    parent: HWND,
    tracking_mouse: bool,
    profile_name: String,
    profile_color: u32,
    addr_focused: bool,
    addr_font: isize, // raw HFONT, 0 = not yet created
    is_secure: bool,
    download_count: u32,
    /// True while a website permission request is awaiting the user. Drives
    /// a small ⚠-style indicator that sits left of the address bar's icon.
    permission_pending: bool,
    /// Aggregate progress across active downloads (0.0..1.0).
    /// `None` means no active downloads → button hidden. `Some(p)` shows the ring.
    /// If `total_bytes` is unknown for any active download, `None` (indeterminate);
    /// the renderer falls back to a spinning indicator in that case.
    download_progress: Option<f32>,
    /// Spinner phase for indeterminate downloads (0..359 deg). Advanced by
    /// the parent's poll timer via set_download_progress(None) re-paints.
    download_spinner: u32,
    extensions_count: u32,
    avatar_hbm: isize, // cached HBITMAP for avatar, 0 = none
    /// HWND of the autocomplete popup window (kept in sync by window/mod.rs)
    autocomplete_hwnd: HWND,
    /// Counter; while > 0 the EN_CHANGE handler skips forwarding to the parent.
    /// Used by `set_address` so programmatic text changes (e.g. on Enter-navigate)
    /// don't re-trigger the autocomplete popup we just hid.
    suppress_en_change: u32,
}

pub struct Toolbar {
    pub hwnd: HWND,
    pub hwnd_address: HWND,
    pub hwnd_profile: HWND,
    pub hwnd_back: HWND,
    pub hwnd_forward: HWND,
    pub hwnd_refresh: HWND,
}

static TOOLBAR_CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();

impl Toolbar {
    pub fn empty() -> Self {
        Toolbar {
            hwnd: HWND::default(),
            hwnd_address: HWND::default(),
            hwnd_profile: HWND::default(),
            hwnd_back: HWND::default(),
            hwnd_forward: HWND::default(),
            hwnd_refresh: HWND::default(),
        }
    }

    pub fn create(parent: HWND, width: i32) -> Self {
        unsafe {
            let hinstance = GetModuleHandleW(None).unwrap();

            // Register the toolbar window class once
            TOOLBAR_CLASS_REGISTERED.get_or_init(|| {
                let wc = WNDCLASSEXW {
                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(toolbar_wndproc),
                    hInstance: hinstance.into(),
                    hbrBackground: HBRUSH(GetStockObject(windows::Win32::Graphics::Gdi::NULL_BRUSH).0),
                    lpszClassName: w!("MonsterToolbar"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
                true
            });

            // Allocate state — will be set in WM_CREATE via lpCreateParams
            let state = Box::new(ToolbarState {
                hwnd_edit: HWND::default(),
                hover_btn: None,
                parent,
                tracking_mouse: false,
                profile_name: String::new(),
                profile_color: 0x0078D4,
                addr_focused: false,
                addr_font: 0,
                is_secure: false,
                download_count: 0,
                permission_pending: false,
                download_progress: None,
                download_spinner: 0,
                extensions_count: 0,
                avatar_hbm: 0,
                autocomplete_hwnd: HWND::default(),
                suppress_en_change: 0,
            });
            let state_ptr = Box::into_raw(state);

            let hwnd = CreateWindowExW(
                Default::default(),
                w!("MonsterToolbar"),
                PCWSTR::null(),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
                0, 0, width, TOOLBAR_H,
                Some(parent), None, Some(hinstance.into()),
                Some(state_ptr as *const _),
            ).unwrap_or_default();

            // Retrieve hwnd_edit from the state (set during WM_CREATE)
            let hwnd_edit = if !hwnd.is_invalid() {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
                if !sp.is_null() { (*sp).hwnd_edit } else { HWND::default() }
            } else {
                HWND::default()
            };

            Toolbar {
                hwnd,
                hwnd_address: hwnd_edit,
                hwnd_profile: HWND::default(),
                hwnd_back: HWND::default(),
                hwnd_forward: HWND::default(),
                hwnd_refresh: HWND::default(),
            }
        }
    }

    pub fn resize(&self, window_width: i32) {
        unsafe {
            let _ = SetWindowPos(
                self.hwnd, None, 0, 0, window_width, TOOLBAR_H,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            // Reposition the edit control inside the toolbar
            reposition_edit(self.hwnd, window_width);
        }
    }

    pub fn get_address(&self) -> String {
        unsafe {
            let len = GetWindowTextLengthW(self.hwnd_address) as usize;
            if len == 0 { return String::new(); }
            let mut buf = vec![0u16; len + 1];
            GetWindowTextW(self.hwnd_address, &mut buf);
            String::from_utf16_lossy(&buf[..len])
        }
    }

    pub fn set_address(&self, url: &str) {
        // Strip scheme for display — the lock icon conveys security.
        let display = url
            .strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .unwrap_or(url);
        let wide: Vec<u16> = display.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            // Suppress EN_CHANGE forwarding so we don't re-trigger autocomplete
            // when the URL is set programmatically (e.g. after pressing Enter).
            let sp = GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState;
            if !sp.is_null() { (*sp).suppress_en_change = (*sp).suppress_en_change.saturating_add(1); }
            let _ = SetWindowTextW(self.hwnd_address, PCWSTR::from_raw(wide.as_ptr()));
            if !sp.is_null() { (*sp).suppress_en_change = (*sp).suppress_en_change.saturating_sub(1); }
        }
    }

    pub fn set_security(&self, is_secure: bool) {
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        unsafe {
            let state = &mut *sp;
            if state.is_secure == is_secure { return; }
            state.is_secure = is_secure;
            // EM_SETMARGINS (0x00D3): add left margin so text doesn't overlap lock icon
            const EM_SETMARGINS: u32 = 0x00D3;
            const EC_LEFTMARGIN: usize = 0x0001;
            let margin = if is_secure { 18i64 } else { 2i64 };
            let _ = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                state.hwnd_edit, EM_SETMARGINS,
                Some(WPARAM(EC_LEFTMARGIN)), Some(LPARAM(margin as isize)),
            );
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    pub fn set_download_count(&self, count: u32) {
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        let visibility_changed;
        unsafe {
            // Scope the &mut borrow so refresh_edit_position can re-borrow.
            let state = &mut *sp;
            if state.download_count == count { return; }
            let was_visible = state.download_count > 0;
            state.download_count = count;
            visibility_changed = was_visible != (count > 0);
        }
        if visibility_changed {
            unsafe { refresh_edit_position(self.hwnd); }
        }
        unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); }
    }

    /// Set the aggregate download progress (0.0..=1.0) — drives the circular
    /// indicator next to the address bar. Pass `None` to indicate "active
    /// download with unknown total" (renders as a spinner). The button hides
    /// when set_download_count(0) is called regardless of this value.
    pub fn set_download_progress(&self, progress: Option<f32>) {
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        unsafe {
            let state = &mut *sp;
            // Always advance the spinner phase, even if value didn't change —
            // gives indeterminate downloads visible motion when this is called
            // periodically.
            state.download_spinner = state.download_spinner.wrapping_add(15) % 360;
            if state.download_progress != progress {
                state.download_progress = progress;
            }
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    pub fn set_permission_pending(&self, pending: bool) {
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        unsafe {
            let state = &mut *sp;
            if state.permission_pending == pending { return; }
            state.permission_pending = pending;
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    pub fn set_extensions_count(&self, count: u32) {
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        let visibility_changed;
        unsafe {
            let state = &mut *sp;
            if state.extensions_count == count { return; }
            let was_visible = state.extensions_count > 0;
            state.extensions_count = count;
            visibility_changed = was_visible != (count > 0);
        }
        if visibility_changed {
            unsafe { refresh_edit_position(self.hwnd); }
        }
        unsafe { let _ = InvalidateRect(Some(self.hwnd), None, false); }
    }

    pub fn set_profile_name(&self, name: &str) {
        if self.hwnd.is_invalid() { return; }
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        let state = unsafe { &mut *sp };
        state.profile_name = name.to_string();
        unsafe { InvalidateRect(Some(self.hwnd), None, false); }
    }

    pub fn set_profile_color(&self, color: u32) {
        if self.hwnd.is_invalid() { return; }
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        let state = unsafe { &mut *sp };
        state.profile_color = color;
        unsafe { InvalidateRect(Some(self.hwnd), None, false); }
    }

    /// Set (or clear) the avatar photo for the profile button.
    /// Pass `Some(path)` to load from file; `None` to revert to colored initials.
    pub fn set_avatar(&self, path: Option<&str>) {
        if self.hwnd.is_invalid() { return; }
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return; }
        let state = unsafe { &mut *sp };
        // Free previous cached bitmap
        if state.avatar_hbm != 0 {
            unsafe { let _ = DeleteObject(HBITMAP(state.avatar_hbm as *mut _).into()); }
            state.avatar_hbm = 0;
        }
        if let Some(p) = path {
            state.avatar_hbm = load_avatar_hbm(p);
        }
        unsafe { InvalidateRect(Some(self.hwnd), None, false); }
    }

    /// Update the autocomplete popup HWND stored in toolbar state so that
    /// addr_proc can query/forward keys to it without crossing into WindowState.
    pub fn set_autocomplete_hwnd(&self, ac_hwnd: HWND) {
        if self.hwnd.is_invalid() { return; }
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if !sp.is_null() {
            unsafe { (*sp).autocomplete_hwnd = ac_hwnd; }
        }
    }

    /// Returns true if the address bar edit control currently has keyboard focus.
    pub fn is_addr_focused(&self) -> bool {
        if self.hwnd.is_invalid() { return false; }
        let sp = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) as *mut ToolbarState };
        if sp.is_null() { return false; }
        unsafe { (*sp).addr_focused }
    }
}

/// Load a JPEG/PNG file into an HBITMAP using GDI+. Returns raw HBITMAP value or 0 on failure.
fn load_avatar_hbm(path: &str) -> isize {
    unsafe {
        TOOLBAR_GDIPLUS_TOKEN.get_or_init(|| {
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
            PCWSTR::from_raw(path_wide.as_ptr()), &mut bitmap,
        ) != GdipOk {
            return 0;
        }
        let mut hbm = HBITMAP::default();
        let ok = GdipCreateHBITMAPFromBitmap(bitmap, &mut hbm, 0x00303030u32) == GdipOk;
        GdipDisposeImage(bitmap as *mut GpImage);
        if ok { hbm.0 as isize } else { 0 }
    }
}

/// Compute address bar rect (inside the toolbar window coords).
/// Shrinks the right edge to leave room for any visible aux buttons
/// (Downloads ring, Extensions). Without this the rounded rect background
/// would extend over the aux button area and the EDIT child would also
/// be painted on top, hiding the buttons.
fn addr_rect(toolbar_width: i32) -> RECT {
    addr_rect_with(toolbar_width, false, false)
}

fn addr_rect_with(toolbar_width: i32, dl_visible: bool, ext_visible: bool) -> RECT {
    // Aux buttons share two slots:
    // - Extensions takes the inner slot when visible.
    // - Downloads takes the outer slot when both are visible, OR the inner
    //   slot when alone. So the address bar reserves 36px when either is
    //   visible, plus another 36px only when BOTH are.
    let mut right = toolbar_width - PROFILE_W - 4;
    if ext_visible || dl_visible { right -= 36; }
    if ext_visible && dl_visible { right -= 36; }
    RECT {
        left: ADDR_X,
        top: 6,
        right: right.max(ADDR_X + 80),
        bottom: TOOLBAR_H - 6,
    }
}

/// Position the EDIT control inside the address bar area.
/// Shrinks the EDIT's right edge when aux buttons (Downloads ring,
/// Extensions) are visible so they don't get hidden behind it.
unsafe fn reposition_edit(toolbar_hwnd: HWND, toolbar_width: i32) {
    let sp = GetWindowLongPtrW(toolbar_hwnd, GWLP_USERDATA) as *mut ToolbarState;
    if sp.is_null() { return; }
    let state = &*sp;
    if state.hwnd_edit.is_invalid() { return; }

    let ar = addr_rect_with(
        toolbar_width,
        state.download_count > 0,
        state.extensions_count > 0,
    );
    let edit_left = ar.left + ADDR_ICON_W;   // leave room for the security icon
    let edit_top = ar.top + 2;
    let edit_w = (ar.right - edit_left - ADDR_PAD_LEFT).max(20);
    let edit_h = ar.bottom - ar.top - 4;

    let _ = SetWindowPos(
        state.hwnd_edit, None,
        edit_left, edit_top, edit_w, edit_h,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
}

/// Trigger a repositioning of the EDIT control after the visible aux
/// button set changes. Public so set_download_count / set_extensions_count
/// can invoke it.
unsafe fn refresh_edit_position(hwnd: HWND) {
    let mut client = windows::Win32::Foundation::RECT::default();
    let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client);
    reposition_edit(hwnd, client.right);
}

/// Hit-test a point against toolbar buttons. Returns Some(btn) if within a button.
fn hit_test_btn(x: i32, y: i32, toolbar_width: i32, dl_visible: bool, ext_visible: bool, perm_pending: bool) -> Option<ToolbarBtn> {
    let btn_top = (TOOLBAR_H - BTN_SIZE) / 2;
    let btn_bottom = btn_top + BTN_SIZE;
    if y < btn_top || y > btn_bottom { return None; }

    // Permission indicator — overlays the address bar's security-icon area
    // ([ADDR_X, ADDR_X + ADDR_ICON_W]) only while a request is pending.
    if perm_pending && x >= ADDR_X && x < ADDR_X + ADDR_ICON_W {
        return Some(ToolbarBtn::Permission);
    }

    // Back
    if x >= BTN_BACK_X && x < BTN_BACK_X + BTN_SIZE { return Some(ToolbarBtn::Back); }
    // Forward
    if x >= BTN_FWD_X && x < BTN_FWD_X + BTN_SIZE { return Some(ToolbarBtn::Forward); }
    // Refresh
    if x >= BTN_REF_X && x < BTN_REF_X + BTN_SIZE { return Some(ToolbarBtn::Refresh); }

    // Profile (right-aligned)
    let profile_x = toolbar_width - PROFILE_W;
    if x >= profile_x && x < toolbar_width {
        return Some(ToolbarBtn::Profile);
    }

    // Aux button slots — Extensions takes the inner slot, Downloads takes
    // the outer slot left of Extensions. When Extensions is hidden,
    // Downloads moves into the inner slot. Slot layout must match the paint.
    let ext_btn_x = profile_x - 36;
    if dl_visible && !ext_visible {
        // Downloads alone → inner slot.
        if x >= ext_btn_x && x < ext_btn_x + 32 {
            return Some(ToolbarBtn::Downloads);
        }
    } else {
        // Extensions in inner slot (always — same overlap pattern as before
        // even when count==0; click is harmless because show_extensions_menu
        // on empty list is a no-op popup).
        if x >= ext_btn_x && x < ext_btn_x + 32 {
            return Some(ToolbarBtn::Extensions);
        }
        if dl_visible {
            let dl_btn_x = ext_btn_x - 36;
            if x >= dl_btn_x && x < dl_btn_x + 32 {
                return Some(ToolbarBtn::Downloads);
            }
        }
    }

    None
}

/// Draw a single nav button (back / fwd / refresh)
unsafe fn draw_nav_btn(hdc: HDC, x: i32, hovered: bool, icon: &str) {
    let btn_top = (TOOLBAR_H - BTN_SIZE) / 2;

    if hovered {
        // Rounded square hover background (6px radius)
        let hover_brush = CreateSolidBrush(hex_rgb(C_HOVER));
        let old_brush = SelectObject(hdc, hover_brush.into());
        let null_pen = GetStockObject(NULL_PEN);
        let old_pen = SelectObject(hdc, null_pen);
        RoundRect(hdc, x + 2, btn_top + 2, x + BTN_SIZE - 2, btn_top + BTN_SIZE - 2, 10, 10);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(hover_brush.into());
    }

    let color = if hovered { C_TEXT } else { C_TEXT_DIM };
    SetTextColor(hdc, hex_rgb(color));
    SetBkMode(hdc, TRANSPARENT);

    let hfont: HFONT = CreateFontW(
        -15, 0, 0, 0, 400, 0, 0, 0,
        FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
        FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
        0, w!("Segoe UI Variable Text"),
    );
    let old_font = SelectObject(hdc, hfont.into());

    let mut text: Vec<u16> = icon.encode_utf16().chain(std::iter::once(0)).collect();
    let mut rc = RECT {
        left: x,
        top: btn_top,
        right: x + BTN_SIZE,
        bottom: btn_top + BTN_SIZE,
    };
    DrawTextW(hdc, &mut text, &mut rc, DT_CENTER | DT_SINGLELINE | DT_VCENTER);

    SelectObject(hdc, old_font);
    let _ = DeleteObject(hfont.into());
}

/// Draw a circular progress indicator centred at (cx, cy).
/// `progress` = Some(0..1) for determinate; None for indeterminate (uses
/// `spinner_phase` to animate a rotating arc). Always renders a down-arrow
/// glyph in the centre.
///
/// GDI lifecycle rule: never DeleteObject a GDI handle while it's selected
/// into a DC. Each helper here selects, draws, restores, then deletes.
unsafe fn draw_download_ring(hdc: HDC, cx: i32, cy: i32, progress: Option<f32>, spinner_phase: u32, bg_color: u32) {
    let outer_r: i32 = 12;
    let inner_r: i32 = 8;
    let null_pen = GetStockObject(NULL_PEN);
    let old_pen = SelectObject(hdc, null_pen);

    // Helper: fill a shape with a one-shot brush.
    let mut fill_with = |color: u32, draw: &mut dyn FnMut(HDC)| {
        let br = CreateSolidBrush(hex_rgb(color));
        let old = SelectObject(hdc, br.into());
        draw(hdc);
        SelectObject(hdc, old);
        let _ = DeleteObject(br.into());
    };

    // 1) Track ring (full filled circle, dark gray)
    fill_with(0x3A3A3A, &mut |dc| {
        Ellipse(dc, cx - outer_r, cy - outer_r, cx + outer_r, cy + outer_r);
    });

    // 2) Progress pie (accent blue). Pie sweeps COUNTER-clockwise from
    //    radial1 → radial2 in default arc direction. To grow CLOCKWISE
    //    from 12 o'clock for a `p` fraction we sweep CCW from
    //    (90° - p*360°) to 90°.
    let (start_deg, end_deg): (f32, f32) = match progress {
        Some(p) => {
            let p = p.clamp(0.0, 1.0);
            (90.0 - p * 360.0, 90.0)
        }
        None => {
            // 60° arc that rotates as spinner_phase advances.
            let center = 90.0 - (spinner_phase as f32);
            (center - 30.0, center + 30.0)
        }
    };
    if (end_deg - start_deg).abs() > 0.5 {
        let r = outer_r as f32 + 1.0; // push past the track edge so endpoints land outside
        let to_xy = |deg: f32| -> (i32, i32) {
            let rad = deg.to_radians();
            let x = cx as f32 + r * rad.cos();
            // Convert math (y up) to GDI (y down).
            let y = cy as f32 - r * rad.sin();
            (x as i32, y as i32)
        };
        let (sx, sy) = to_xy(start_deg);
        let (ex, ey) = to_xy(end_deg);
        fill_with(0x0078D4, &mut |dc| {
            let _ = Pie(
                dc,
                cx - outer_r, cy - outer_r,
                cx + outer_r, cy + outer_r,
                sx, sy,
                ex, ey,
            );
        });
    }

    // 3) Donut hole — paint inner circle with toolbar background.
    fill_with(bg_color, &mut |dc| {
        Ellipse(dc, cx - inner_r, cy - inner_r, cx + inner_r, cy + inner_r);
    });

    SelectObject(hdc, old_pen);

    // 4) Down-arrow glyph in centre (Segoe MDL2 Assets U+E896 = "Download").
    let glyph_font: HFONT = CreateFontW(
        -11, 0, 0, 0, 400, 0, 0, 0,
        FONT_CHARSET(0), FONT_OUTPUT_PRECISION(0),
        FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
        0, w!("Segoe MDL2 Assets"),
    );
    let old_gf = SelectObject(hdc, glyph_font.into());
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, hex_rgb(C_TEXT));
    let mut glyph: Vec<u16> = "\u{E896}".encode_utf16().chain(std::iter::once(0)).collect();
    let mut grc = RECT {
        left: cx - inner_r, top: cy - inner_r,
        right: cx + inner_r, bottom: cy + inner_r,
    };
    DrawTextW(hdc, &mut glyph, &mut grc, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
    SelectObject(hdc, old_gf);
    let _ = DeleteObject(glyph_font.into());
}

/// Draw the address bar rounded rectangle background
unsafe fn draw_addr_rect(hdc: HDC, ar: &RECT, focused: bool) {
    let bg_color = if focused { C_ADDR_FOCUS } else { C_ADDR_BG };
    let brush = CreateSolidBrush(hex_rgb(bg_color));
    let old_brush = SelectObject(hdc, brush.into());
    let null_pen = GetStockObject(NULL_PEN);
    let old_pen = SelectObject(hdc, null_pen);
    windows::Win32::Graphics::Gdi::RoundRect(hdc, ar.left, ar.top, ar.right, ar.bottom, ADDR_RADIUS * 2, ADDR_RADIUS * 2);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    let _ = DeleteObject(brush.into());

    // Focus ring: 1px accent-colored border when address bar is focused
    if focused {
        let ring_pen = windows::Win32::Graphics::Gdi::CreatePen(
            windows::Win32::Graphics::Gdi::PS_SOLID, 1, hex_rgb(0x4C9EFF));
        let ring_brush = GetStockObject(NULL_BRUSH);
        let old_rp = SelectObject(hdc, ring_pen.into());
        let old_rb = SelectObject(hdc, ring_brush);
        windows::Win32::Graphics::Gdi::RoundRect(hdc, ar.left, ar.top, ar.right, ar.bottom, ADDR_RADIUS * 2, ADDR_RADIUS * 2);
        SelectObject(hdc, old_rp);
        SelectObject(hdc, old_rb);
        let _ = windows::Win32::Graphics::Gdi::DeleteObject(ring_pen.into());
    }
}

/// Draw the profile button — avatar photo if available, otherwise colored initials circle.
/// Uses GDI+ for the circle fill so edges are anti-aliased.
unsafe fn draw_profile_btn(hdc: HDC, toolbar_width: i32, name: &str, color: u32, avatar_hbm: isize, hovered: bool) {
    let profile_x = toolbar_width - PROFILE_W;
    let size: i32 = 40;
    let cx = profile_x + (PROFILE_W - size) / 2;
    let cy = (TOOLBAR_H - size) / 2;

    if hovered {
        let hover_brush = CreateSolidBrush(hex_rgb(C_HOVER));
        let rc = RECT {
            left: profile_x + 2,
            top: 2,
            right: toolbar_width - 2,
            bottom: TOOLBAR_H - 2,
        };
        FillRect(hdc, &rc, hover_brush);
        let _ = DeleteObject(hover_brush.into());
    }

    // Create GDI+ Graphics context with anti-aliasing enabled.
    let mut graphics: *mut GpGraphics = std::ptr::null_mut();
    let gdip_ok = GdipCreateFromHDC(hdc, &mut graphics).0 == 0 && !graphics.is_null();
    if gdip_ok {
        let _ = GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
        let _ = GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
    }

    if avatar_hbm != 0 {
        // Draw avatar photo clipped to ellipse region via GDI (StretchBlt).
        // GDI clip region gives a hard edge — good enough since avatar is a photo.
        let hbm = HBITMAP(avatar_hbm as *mut _);
        let mem_dc = CreateCompatibleDC(Some(hdc));
        let old_bm = SelectObject(mem_dc, hbm.into());

        let mut bm_info = BITMAP::default();
        GetObjectW(hbm.into(), std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm_info as *mut _ as *mut _));

        let rgn = CreateEllipticRgn(cx, cy, cx + size, cy + size);
        SelectClipRgn(hdc, Some(rgn));
        SetStretchBltMode(hdc, STRETCH_BLT_MODE(4));
        SetBrushOrgEx(hdc, 0, 0, None);
        StretchBlt(hdc, cx, cy, size, size, Some(mem_dc),
            0, 0, bm_info.bmWidth, bm_info.bmHeight, SRCCOPY);
        SelectClipRgn(hdc, None);
        let _ = DeleteObject(rgn.into());

        SelectObject(mem_dc, old_bm);
        DeleteDC(mem_dc);
    } else {
        // Colored circle with initials — use GDI+ for a smooth anti-aliased edge.
        if gdip_ok {
            // GDI+ ARGB is 0xAARRGGBB; our color is 0xRRGGBB.
            let r = (color >> 16) & 0xFF;
            let g = (color >> 8) & 0xFF;
            let b = color & 0xFF;
            let argb: u32 = 0xFF000000 | (r << 16) | (g << 8) | b;
            let mut brush: *mut GpSolidFill = std::ptr::null_mut();
            if GdipCreateSolidFill(argb, &mut brush).0 == 0 && !brush.is_null() {
                let _ = GdipFillEllipseI(graphics, brush as *mut GpBrush, cx, cy, size, size);
                let _ = GdipDeleteBrush(brush as *mut GpBrush);
            }
        } else {
            // GDI+ unavailable — fall back to aliased GDI ellipse.
            let circle_brush = CreateSolidBrush(hex_rgb(color));
            let old_brush = SelectObject(hdc, circle_brush.into());
            let null_pen = GetStockObject(NULL_PEN);
            let old_pen = SelectObject(hdc, null_pen);
            Ellipse(hdc, cx, cy, cx + size, cy + size);
            SelectObject(hdc, old_pen);
            SelectObject(hdc, old_brush);
            let _ = DeleteObject(circle_brush.into());
        }

        // Draw initials with GDI (GDI+ text rendering is more complex; GDI is fine here).
        let initials: String = name.split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .map(|c| c.to_uppercase().next().unwrap_or(c))
            .collect();
        let initials = if initials.is_empty() { "?".to_string() } else { initials };

        let hfont: HFONT = CreateFontW(
            -14, 0, 0, 0, 700, 0, 0, 0,
            FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
            FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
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

    if gdip_ok {
        let _ = GdipDeleteGraphics(graphics);
    }
}

const WM_CTLCOLOREDIT: u32 = 0x0133;

unsafe extern "system" fn toolbar_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    const WM_ERASEBKGND: u32 = 0x0014;
    use windows::Win32::UI::WindowsAndMessaging::{
        WM_CREATE, WM_COMMAND, WM_DESTROY, WM_PAINT, WM_SIZE, CREATESTRUCTW,
    };

    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            let state_ptr = cs.lpCreateParams as *mut ToolbarState;
            if state_ptr.is_null() { return LRESULT(-1); }

            let hinstance = GetModuleHandleW(None).unwrap();

            // Create EDIT control (no WS_EX_CLIENTEDGE, borderless)
            let edit_style = WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | 0x0080 /* ES_AUTOHSCROLL */);
            let hwnd_edit = CreateWindowExW(
                Default::default(), // no WS_EX_CLIENTEDGE
                w!("EDIT"),
                PCWSTR::null(),
                edit_style,
                ADDR_X + ADDR_PAD_LEFT, 8,
                200, TOOLBAR_H - 16,
                Some(hwnd),
                Some(HMENU(ID_EDIT_ADDRESS as _)),
                Some(hinstance.into()),
                None,
            ).unwrap_or_default();

            // Set a clean ClearType font on the address bar
            const WM_SETFONT: u32 = 0x0030;
            let hfont = CreateFontW(
                -14, 0, 0, 0, 400, 0, 0, 0,
                FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
                FONT_CLIP_PRECISION(0), FONT_QUALITY(5), // CLEARTYPE_QUALITY
                0, w!("Segoe UI Variable Text"),
            );
            let _ = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                hwnd_edit,
                WM_SETFONT,
                Some(WPARAM(hfont.0 as usize)),
                Some(LPARAM(1)),
            );

            // Subclass the edit control to catch Enter key
            let orig = SetWindowLongPtrW(hwnd_edit, GWLP_WNDPROC, addr_proc as isize);
            SetWindowLongPtrW(hwnd_edit, GWLP_USERDATA, orig);

            let state = &mut *state_ptr;
            state.hwnd_edit = hwnd_edit;
            state.addr_font = hfont.0 as isize;

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            LRESULT(0)
        }

        WM_DESTROY => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
            if !sp.is_null() {
                let state = &*sp;
                if state.addr_font != 0 {
                    let _ = DeleteObject(windows::Win32::Graphics::Gdi::HFONT(state.addr_font as *mut _).into());
                }
                if state.avatar_hbm != 0 {
                    let _ = DeleteObject(HBITMAP(state.avatar_hbm as *mut _).into());
                }
                drop(Box::from_raw(sp));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
            LRESULT(0)
        }

        WM_PAINT => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            if !sp.is_null() {
                let state = &*sp;
                let mut client = windows::Win32::Foundation::RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client);
                let w = client.right;

                // Double-buffer: draw into offscreen DC, then blit once to avoid flicker
                let back_dc = CreateCompatibleDC(Some(hdc));
                let back_bm = CreateCompatibleBitmap(hdc, w, TOOLBAR_H);
                let old_bm = SelectObject(back_dc, back_bm.into());

                // Background — tinted with the active profile's color (matches
                // tab strip and bookmark bar via the shared chrome_tint_color helper).
                let toolbar_bg = crate::window::chrome_tint_color(state.profile_color);
                let bg_brush = CreateSolidBrush(hex_rgb(toolbar_bg));
                FillRect(back_dc, &client, bg_brush);
                let _ = DeleteObject(bg_brush.into());

                // Bottom separator line
                let sep_brush = CreateSolidBrush(hex_rgb(C_SEPARATOR));
                let sep_rc = windows::Win32::Foundation::RECT {
                    left: 0, top: TOOLBAR_H - 1, right: w, bottom: TOOLBAR_H,
                };
                FillRect(back_dc, &sep_rc, sep_brush);
                let _ = DeleteObject(sep_brush.into());

                // Nav buttons
                draw_nav_btn(back_dc, BTN_BACK_X, state.hover_btn == Some(ToolbarBtn::Back), "\u{2190}");
                draw_nav_btn(back_dc, BTN_FWD_X, state.hover_btn == Some(ToolbarBtn::Forward), "\u{2192}");
                draw_nav_btn(back_dc, BTN_REF_X, state.hover_btn == Some(ToolbarBtn::Refresh), "\u{21BA}");

                // Address bar rounded rect background — shrink to leave room
                // for aux buttons that would otherwise be hidden under it.
                let ar = addr_rect_with(
                    w,
                    state.download_count > 0,
                    state.extensions_count > 0,
                );
                draw_addr_rect(back_dc, &ar, state.addr_focused);

                // Security icon: replaced by an amber permission-request glyph
                // (E7BA = warning/info) while pending; otherwise green lock for
                // HTTPS (E72E) or dim open-lock for HTTP (E785).
                {
                    let (glyph, color) = if state.permission_pending {
                        ("\u{E7BA}", 0xF39C12u32) // amber warning
                    } else if state.is_secure {
                        ("\u{E72E}", 0x4CAF50u32) // locked — green
                    } else {
                        ("\u{E785}", 0x888888u32) // unlocked — dim gray
                    };
                    let lk_font: HFONT = CreateFontW(
                        -14, 0, 0, 0, 400, 0, 0, 0,
                        FONT_CHARSET(0), FONT_OUTPUT_PRECISION(0),
                        FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
                        0, w!("Segoe MDL2 Assets"),
                    );
                    let old_lf = SelectObject(back_dc, lk_font.into());
                    SetBkMode(back_dc, TRANSPARENT);
                    SetTextColor(back_dc, hex_rgb(color));
                    let mut lk: Vec<u16> = glyph.encode_utf16().chain(std::iter::once(0)).collect();
                    // Center the icon in the icon area (ar.left .. ar.left+ADDR_ICON_W)
                    let mut icon_rc = windows::Win32::Foundation::RECT {
                        left: ar.left, top: ar.top,
                        right: ar.left + ADDR_ICON_W, bottom: ar.bottom,
                    };
                    DrawTextW(back_dc, &mut lk, &mut icon_rc, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
                    SelectObject(back_dc, old_lf);
                    let _ = DeleteObject(lk_font.into());
                }

                // Downloads button — circular progress ring + down-arrow glyph,
                // visible while at least one download is active. Sits to the
                // LEFT of the Extensions button when both are visible, or in
                // Extensions' slot when only Downloads is showing.
                if state.download_count > 0 {
                    let profile_x = w - PROFILE_W;
                    let ext_btn_x = profile_x - 36;
                    let dl_btn_x = if state.extensions_count > 0 {
                        ext_btn_x - 36
                    } else {
                        ext_btn_x
                    };
                    let btn_top = (TOOLBAR_H - BTN_SIZE) / 2;
                    let dl_hovered = state.hover_btn == Some(ToolbarBtn::Downloads);
                    let dl_rc = windows::Win32::Foundation::RECT {
                        left: dl_btn_x, top: btn_top,
                        right: dl_btn_x + BTN_SIZE, bottom: btn_top + BTN_SIZE,
                    };
                    if dl_hovered {
                        let bg_br = CreateSolidBrush(hex_rgb(C_HOVER));
                        let _ = FillRect(back_dc, &dl_rc, bg_br);
                        let _ = DeleteObject(bg_br.into());
                    }
                    draw_download_ring(
                        back_dc,
                        dl_btn_x + BTN_SIZE / 2,
                        btn_top + BTN_SIZE / 2,
                        state.download_progress,
                        state.download_spinner,
                        toolbar_bg,
                    );
                }

                // Extensions button (puzzle piece "⊞", visible when extensions are installed)
                if state.extensions_count > 0 {
                    let profile_x = w - PROFILE_W;
                    let ext_btn_x = profile_x - 36;
                    let btn_top = (TOOLBAR_H - BTN_SIZE) / 2;
                    let ext_hovered = state.hover_btn == Some(ToolbarBtn::Extensions);
                    let ext_bg = if ext_hovered { hex_rgb(C_HOVER) } else { hex_rgb(toolbar_bg) };
                    let ext_br = CreateSolidBrush(ext_bg);
                    let ext_rc = windows::Win32::Foundation::RECT {
                        left: ext_btn_x, top: btn_top,
                        right: ext_btn_x + BTN_SIZE, bottom: btn_top + BTN_SIZE,
                    };
                    let _ = FillRect(back_dc, &ext_rc, ext_br);
                    let _ = DeleteObject(ext_br.into());
                    let ef: HFONT = CreateFontW(
                        -14, 0, 0, 0, 400, 0, 0, 0,
                        FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0),
                        FONT_CLIP_PRECISION(0), FONT_QUALITY(5),
                        0, w!("Segoe UI Variable Text"),
                    );
                    let old_ef = SelectObject(back_dc, ef.into());
                    SetBkMode(back_dc, TRANSPARENT);
                    SetTextColor(back_dc, hex_rgb(0xC0C0C0));
                    let mut ext_lbl: Vec<u16> = "\u{229E}".encode_utf16().chain(std::iter::once(0)).collect();
                    let mut ext_rc2 = ext_rc;
                    DrawTextW(back_dc, &mut ext_lbl, &mut ext_rc2, DT_CENTER | DT_SINGLELINE | DT_VCENTER);
                    SelectObject(back_dc, old_ef);
                    let _ = DeleteObject(ef.into());
                }

                // Profile button
                let prof_hovered = state.hover_btn == Some(ToolbarBtn::Profile);
                draw_profile_btn(back_dc, w, &state.profile_name, state.profile_color, state.avatar_hbm, prof_hovered);

                // Blit offscreen buffer to screen in one shot
                let _ = BitBlt(hdc, 0, 0, w, TOOLBAR_H, Some(back_dc), 0, 0, SRCCOPY);

                SelectObject(back_dc, old_bm);
                let _ = DeleteObject(back_bm.into());
                DeleteDC(back_dc);
            }

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }

        WM_SIZE => {
            let new_w = (lparam.0 & 0xFFFF) as i32;
            reposition_edit(hwnd, new_w);
            LRESULT(0)
        }

        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;

            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
            if !sp.is_null() {
                let state = &*sp;

                // Get toolbar width
                let mut client = windows::Win32::Foundation::RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client);
                let toolbar_w = client.right;

                let dl_visible = state.download_count > 0;
                let ext_visible = state.extensions_count > 0;
                if let Some(btn) = hit_test_btn(x, y, toolbar_w, dl_visible, ext_visible, state.permission_pending) {
                    let parent = state.parent;
                    let cmd_id = match btn {
                        ToolbarBtn::Back => ID_BTN_BACK,
                        ToolbarBtn::Forward => ID_BTN_FORWARD,
                        ToolbarBtn::Refresh => ID_BTN_REFRESH,
                        ToolbarBtn::Permission => ID_BTN_PERMISSION,
                        ToolbarBtn::Downloads => ID_BTN_DOWNLOADS,
                        ToolbarBtn::Extensions => ID_BTN_EXTENSIONS,
                        ToolbarBtn::Profile => ID_BTN_PROFILE,
                    };
                    let _ = PostMessageW(
                        Some(parent),
                        windows::Win32::UI::WindowsAndMessaging::WM_COMMAND,
                        WPARAM(cmd_id),
                        LPARAM(0),
                    );
                }
            }
            LRESULT(0)
        }

        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
            if !sp.is_null() {
                let state = &mut *sp;

                let mut client = windows::Win32::Foundation::RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client);
                let toolbar_w = client.right;

                let dl_visible = state.download_count > 0;
                let ext_visible = state.extensions_count > 0;
                let new_hover = hit_test_btn(x, y, toolbar_w, dl_visible, ext_visible, state.permission_pending);
                if new_hover != state.hover_btn {
                    state.hover_btn = new_hover;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }

                // Register for WM_MOUSELEAVE
                if !state.tracking_mouse {
                    state.tracking_mouse = true;
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
            }
            LRESULT(0)
        }

        WM_MOUSELEAVE => {
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
            if !sp.is_null() {
                let state = &mut *sp;
                state.hover_btn = None;
                state.tracking_mouse = false;
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }

        WM_COMMAND => {
            // Forward EN_CHANGE from the address edit to the browser window
            let notif = (wparam.0 >> 16) as u16;
            let ctrl_id = wparam.0 & 0xFFFF;
            const EN_CHANGE: u16 = 0x0300;
            if ctrl_id == ID_EDIT_ADDRESS && notif == EN_CHANGE {
                let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
                if !sp.is_null() && (*sp).suppress_en_change == 0 {
                    let parent = (*sp).parent;
                    if !parent.is_invalid() {
                        let _ = PostMessageW(Some(parent), WM_ADDR_CHANGED, WPARAM(0), LPARAM(0));
                    }
                }
            }
            LRESULT(0)
        }

        x if x == WM_CTLCOLOREDIT => {
            // The EDIT control (child of toolbar) asks for its colors
            let sp = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ToolbarState;
            let focused = if sp.is_null() { false } else { (*sp).addr_focused };
            let bg_color = if focused { C_ADDR_FOCUS } else { C_ADDR_BG };

            let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as _);
            SetTextColor(hdc, hex_rgb(0xE8E8E8));
            SetBkColor(hdc, hex_rgb(bg_color));

            // Create/cache the brush
            // We use a simple static approach: create a new brush each time
            // (this is called rarely enough that it's fine)
            let brush = CreateSolidBrush(hex_rgb(bg_color));
            LRESULT(brush.0 as isize)
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn addr_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{WM_SETFOCUS, WM_KILLFOCUS};

    const VK_RETURN: u32 = 0x0D;
    const VK_DOWN:   u32 = 0x28;
    const VK_UP:     u32 = 0x26;
    const WM_AC_SELECT: u32 = 0x8000 + 11;
    const LB_GETCURSEL: u32 = 0x0188;
    const LB_SETCURSEL: u32 = 0x0186;
    const LB_GETCOUNT:  u32 = 0x018B;
    const LB_GETTEXTLEN: u32 = 0x018A;
    const LB_GETTEXT:    u32 = 0x0189;

    /// Helper: return (ac_hwnd, listbox_hwnd) if autocomplete popup is visible.
    fn visible_ac(toolbar_hwnd: HWND) -> Option<(HWND, HWND)> {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{IsWindowVisible, GetDlgItem};
            let sp = GetWindowLongPtrW(toolbar_hwnd, GWLP_USERDATA) as *mut ToolbarState;
            if sp.is_null() { return None; }
            let ac = (*sp).autocomplete_hwnd;
            if ac.is_invalid() || ac.0.is_null() { return None; }
            if !IsWindowVisible(ac).as_bool() { return None; }
            let list = GetDlgItem(Some(ac), 7001).unwrap_or_default();
            if list.is_invalid() { return None; }
            Some((ac, list))
        }
    }

    match msg {
        WM_KEYDOWN if wparam.0 as u32 == 0x41 => {
            // Ctrl+A: select all text in the address bar
            extern "system" { fn GetKeyState(nVirtKey: i32) -> i16; }
            if (GetKeyState(0x11) as u16 & 0x8000) != 0 { // 0x11 = VK_CONTROL
                let _ = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                    hwnd, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1isize)));
                return LRESULT(0);
            }
            // Not Ctrl+A — fall through to original proc
        }

        WM_KEYDOWN if wparam.0 as u32 == VK_RETURN => {
            // Get toolbar HWND (parent of edit), then get toolbar's parent (browser window)
            if let Ok(toolbar_hwnd) = GetParent(hwnd) {
                let sp = GetWindowLongPtrW(toolbar_hwnd, GWLP_USERDATA) as *mut ToolbarState;
                let parent = if sp.is_null() { HWND::default() } else { (*sp).parent };
                if !parent.is_invalid() {
                    // If autocomplete is visible and has a selection, navigate to that item
                    if let Some((_ac, list)) = visible_ac(toolbar_hwnd) {
                        let sel = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                            list, LB_GETCURSEL, None, None);
                        if sel.0 >= 0 {
                            let len = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                                list, LB_GETTEXTLEN, Some(WPARAM(sel.0 as usize)), None);
                            if len.0 > 0 {
                                let mut buf: Vec<u16> = vec![0u16; (len.0 as usize) + 1];
                                windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                                    list, LB_GETTEXT,
                                    Some(WPARAM(sel.0 as usize)),
                                    Some(LPARAM(buf.as_mut_ptr() as isize)));
                                let url = String::from_utf16_lossy(
                                    &buf[..buf.iter().position(|&c| c == 0).unwrap_or(buf.len())]);
                                let b: Box<String> = Box::new(url);
                                let _ = PostMessageW(Some(parent), WM_AC_SELECT,
                                    WPARAM(Box::into_raw(b) as usize), LPARAM(0));
                                return LRESULT(0);
                            }
                        }
                    }
                    // No autocomplete selection — navigate to the raw address bar text
                    let _ = PostMessageW(Some(parent), WM_NAVIGATE, WPARAM(0), LPARAM(0));
                }
            }
            return LRESULT(0);
        }

        WM_KEYDOWN if wparam.0 as u32 == VK_DOWN => {
            if let Ok(toolbar_hwnd) = GetParent(hwnd) {
                if let Some((_ac, list)) = visible_ac(toolbar_hwnd) {
                    let cur = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                        list, LB_GETCURSEL, None, None);
                    let count = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                        list, LB_GETCOUNT, None, None);
                    let next = if cur.0 < 0 {
                        0isize
                    } else {
                        (cur.0 + 1).min(count.0 - 1)
                    };
                    windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                        list, LB_SETCURSEL, Some(WPARAM(next as usize)), None);
                    return LRESULT(0);
                }
            }
            // Fall through to default if no popup
        }

        WM_KEYDOWN if wparam.0 as u32 == VK_UP => {
            if let Ok(toolbar_hwnd) = GetParent(hwnd) {
                if let Some((_ac, list)) = visible_ac(toolbar_hwnd) {
                    let cur = windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                        list, LB_GETCURSEL, None, None);
                    if cur.0 > 0 {
                        windows::Win32::UI::WindowsAndMessaging::SendMessageW(
                            list, LB_SETCURSEL, Some(WPARAM((cur.0 - 1) as usize)), None);
                        return LRESULT(0);
                    }
                }
            }
            // Fall through to default if no popup or already at top
        }

        WM_SETFOCUS => {
            if let Ok(toolbar_hwnd) = GetParent(hwnd) {
                let sp = GetWindowLongPtrW(toolbar_hwnd, GWLP_USERDATA) as *mut ToolbarState;
                if !sp.is_null() {
                    (*sp).addr_focused = true;
                    let _ = InvalidateRect(Some(toolbar_hwnd), None, false);
                }
            }
        }

        WM_KILLFOCUS => {
            if let Ok(toolbar_hwnd) = GetParent(hwnd) {
                let sp = GetWindowLongPtrW(toolbar_hwnd, GWLP_USERDATA) as *mut ToolbarState;
                if !sp.is_null() {
                    (*sp).addr_focused = false;
                    let _ = InvalidateRect(Some(toolbar_hwnd), None, false);
                }
            }
        }

        _ => {}
    }

    let orig = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    if orig != 0 {
        CallWindowProcW(std::mem::transmute(orig), hwnd, msg, wparam, lparam)
    } else {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}
