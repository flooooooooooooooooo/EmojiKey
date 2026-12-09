//! Minimal hand-written Win32 bindings - only what EmojiKey uses. Keeping these local means the
//! project has zero dependencies and compiles in seconds.
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms, dead_code)]

use std::ffi::c_void;

pub type HANDLE = isize;
pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HICON = isize;
pub type HMENU = isize;
pub type HKEY = isize;
pub type HBITMAP = isize;
pub type HMONITOR = isize;
pub type BOOL = i32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
pub type WINEVENTPROC = unsafe extern "system" fn(HANDLE, u32, HWND, i32, i32, u32, u32);

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
#[derive(Default)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
    pub lPrivate: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: u32,
    pub dwFlags: u32,
    pub hwndTrack: HWND,
    pub dwHoverTime: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct GUITHREADINFO {
    pub cbSize: u32,
    pub flags: u32,
    pub hwndActive: HWND,
    pub hwndFocus: HWND,
    pub hwndCapture: HWND,
    pub hwndMenuOwner: HWND,
    pub hwndMoveSize: HWND,
    pub hwndCaret: HWND,
    pub rcCaret: RECT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

/// INPUT restricted to the keyboard variant; padded to the size of the full union (40 bytes on x64).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct INPUT {
    pub r#type: u32,
    pub ki: KEYBDINPUT,
    pub _pad: [u8; 8],
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: BOOL,
    pub xHotspot: u32,
    pub yHotspot: u32,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
#[derive(Default)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [u32; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

#[repr(C)]
pub struct MARGINS {
    pub cxLeftWidth: i32,
    pub cxRightWidth: i32,
    pub cyTopHeight: i32,
    pub cyBottomHeight: i32,
}

#[repr(C)]
pub struct OSVERSIONINFOW {
    pub dwOSVersionInfoSize: u32,
    pub dwMajorVersion: u32,
    pub dwMinorVersion: u32,
    pub dwBuildNumber: u32,
    pub dwPlatformId: u32,
    pub szCSDVersion: [u16; 128],
}

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

// ---- constants -------------------------------------------------------------------------------
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_MOUSEACTIVATE: u32 = 0x0021;
pub const WM_NULL: u32 = 0x0000;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSCHAR: u32 = 0x0106;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_QUIT: u32 = 0x0012;
pub const PM_REMOVE: u32 = 0x0001;
pub const QS_ALLINPUT: u32 = 0x04FF;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_CAPTURECHANGED: u32 = 0x0215;
pub const WM_APP: u32 = 0x8000;

pub const WA_INACTIVE: u32 = 0;
pub const MA_ACTIVATE: isize = 1;
pub const MA_NOACTIVATE: isize = 3;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const CS_DROPSHADOW: u32 = 0x0002_0000;

pub const SW_HIDE: i32 = 0;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const HWND_TOPMOST: HWND = -1;

pub const IDC_ARROW: usize = 32512;
pub const IDC_IBEAM: usize = 32513;
pub const IDC_SIZEALL: usize = 32646;
pub const IDC_HAND: usize = 32649;

pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const MOD_NOREPEAT: u32 = 0x4000;

pub const INPUT_KEYBOARD: u32 = 1;
pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const KEYEVENTF_UNICODE: u32 = 0x0004;

pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: i32 = 0x10;
pub const VK_CONTROL: i32 = 0x11;
pub const VK_MENU: i32 = 0x12;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_PRIOR: u32 = 0x21;
pub const VK_NEXT: u32 = 0x22;
pub const VK_END: u32 = 0x23;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_LWIN: i32 = 0x5B;
pub const VK_RWIN: i32 = 0x5C;
pub const VK_V: u16 = 0x56;

pub const MF_STRING: u32 = 0x0000;
pub const MF_GRAYED: u32 = 0x0001;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_POPUP: u32 = 0x0010;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;

pub const TME_LEAVE: u32 = 0x0002;
pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;
pub const GA_ROOT: u32 = 2;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 0x1;
pub const NIF_ICON: u32 = 0x2;
pub const NIF_TIP: u32 = 0x4;
pub const NIF_INFO: u32 = 0x10;
pub const NIIF_INFO: u32 = 0x1;
pub const NIIF_WARNING: u32 = 0x2;
pub const NIIF_NOSOUND: u32 = 0x10;

pub const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
pub const WINEVENT_OUTOFCONTEXT: u32 = 0;

pub const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as i32 as isize;
pub const HKEY_LOCAL_MACHINE: HKEY = 0x8000_0002u32 as i32 as isize;
pub const KEY_READ: u32 = 0x20019;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;

pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
pub const DWMWA_BORDER_COLOR: u32 = 34;
pub const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;

pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const SM_CXSMICON: i32 = 49;
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
pub const MB_ICONWARNING: u32 = 0x30;
pub const SW_SHOWNORMAL: i32 = 1;

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
        parent: HWND, menu: HMENU, inst: HINSTANCE, param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn GetMessageW(msg: *mut MSG, h: HWND, min: u32, max: u32) -> BOOL;
    pub fn PeekMessageW(msg: *mut MSG, h: HWND, min: u32, max: u32, remove: u32) -> BOOL;
    pub fn WaitMessage() -> BOOL;
    pub fn RegisterClipboardFormatW(name: *const u16) -> u32;
    pub fn SendMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    pub fn MsgWaitForMultipleObjects(n: u32, handles: *const isize, wait_all: BOOL, ms: u32, mask: u32) -> u32;
    pub fn TranslateMessage(msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(code: i32);
    pub fn PostMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> BOOL;
    pub fn ShowWindow(h: HWND, cmd: i32) -> BOOL;
    pub fn SetWindowPos(h: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> BOOL;
    pub fn SetForegroundWindow(h: HWND) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetAncestor(h: HWND, flags: u32) -> HWND;
    pub fn InvalidateRect(h: HWND, r: *const RECT, erase: BOOL) -> BOOL;
    pub fn ValidateRect(h: HWND, r: *const RECT) -> BOOL;
    pub fn GetCursorPos(p: *mut POINT) -> BOOL;
    pub fn ScreenToClient(h: HWND, p: *mut POINT) -> BOOL;
    pub fn ClientToScreen(h: HWND, p: *mut POINT) -> BOOL;
    pub fn GetClientRect(h: HWND, r: *mut RECT) -> BOOL;
    pub fn GetWindowRect(h: HWND, r: *mut RECT) -> BOOL;
    pub fn LoadCursorW(inst: HINSTANCE, name: usize) -> HANDLE;
    pub fn SetCursor(c: HANDLE) -> HANDLE;
    pub fn RegisterHotKey(h: HWND, id: i32, mods: u32, vk: u32) -> BOOL;
    pub fn UnregisterHotKey(h: HWND, id: i32) -> BOOL;
    pub fn SendInput(n: u32, inputs: *const INPUT, size: i32) -> u32;
    pub fn GetKeyState(vk: i32) -> i16;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(m: HMENU, flags: u32, id: usize, text: *const u16) -> BOOL;
    pub fn SetMenuDefaultItem(m: HMENU, item: u32, by_pos: u32) -> BOOL;
    pub fn TrackPopupMenu(m: HMENU, flags: u32, x: i32, y: i32, r: i32, h: HWND, rc: *const RECT) -> BOOL;
    pub fn DestroyMenu(m: HMENU) -> BOOL;
    pub fn SetTimer(h: HWND, id: usize, ms: u32, f: *const c_void) -> usize;
    pub fn KillTimer(h: HWND, id: usize) -> BOOL;
    pub fn SetCapture(h: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn TrackMouseEvent(t: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn GetWindowThreadProcessId(h: HWND, pid: *mut u32) -> u32;
    pub fn GetGUIThreadInfo(tid: u32, gti: *mut GUITHREADINFO) -> BOOL;
    pub fn MonitorFromPoint(p: POINT, flags: u32) -> HMONITOR;
    pub fn GetMonitorInfoW(m: HMONITOR, mi: *mut MONITORINFO) -> BOOL;
    pub fn SetProcessDpiAwarenessContext(ctx: isize) -> BOOL;
    pub fn OpenClipboard(h: HWND) -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(fmt: u32, h: HANDLE) -> HANDLE;
    pub fn CloseClipboard() -> BOOL;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
    pub fn FindWindowW(class: *const u16, title: *const u16) -> HWND;
    pub fn GetClassNameW(h: HWND, buf: *mut u16, n: i32) -> i32;
    pub fn CreateIconIndirect(ii: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(i: HICON) -> BOOL;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn SetWinEventHook(
        min: u32, max: u32, hmod: HINSTANCE, f: WINEVENTPROC, pid: u32, tid: u32, flags: u32,
    ) -> HANDLE;
    pub fn UnhookWinEvent(h: HANDLE) -> BOOL;
    pub fn MessageBoxW(h: HWND, text: *const u16, cap: *const u16, t: u32) -> i32;
    pub fn GetCaretBlinkTime() -> u32;
    pub fn IsWindow(h: HWND) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    pub fn GetProcAddress(h: HINSTANCE, name: *const u8) -> *const c_void;
    pub fn CreateMutexW(attr: *const c_void, owner: BOOL, name: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn GlobalAlloc(flags: u32, bytes: usize) -> HANDLE;
    pub fn GlobalLock(h: HANDLE) -> *mut c_void;
    pub fn GlobalUnlock(h: HANDLE) -> BOOL;
    pub fn GlobalFree(h: HANDLE) -> HANDLE;
    pub fn Sleep(ms: u32);
    pub fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> BOOL;
    pub fn GetTickCount64() -> u64;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn SetProcessWorkingSetSize(p: HANDLE, min: usize, max: usize) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(msg: u32, data: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        h: HWND, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32,
    ) -> HINSTANCE;
}

#[link(name = "shcore")]
extern "system" {
    pub fn GetDpiForMonitor(m: HMONITOR, kind: u32, x: *mut u32, y: *mut u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateDIBSection(
        hdc: HANDLE, bmi: *const BITMAPINFO, usage: u32, bits: *mut *mut c_void, sec: HANDLE, off: u32,
    ) -> HBITMAP;
    pub fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> HBITMAP;
    pub fn DeleteObject(o: HANDLE) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(k: HKEY, sub: *const u16, opt: u32, sam: u32, out: *mut HKEY) -> i32;
    pub fn RegQueryValueExW(
        k: HKEY, name: *const u16, res: *mut u32, ty: *mut u32, data: *mut u8, len: *mut u32,
    ) -> i32;
    pub fn RegSetValueExW(k: HKEY, name: *const u16, res: u32, ty: u32, data: *const u8, len: u32) -> i32;
    pub fn RegDeleteValueW(k: HKEY, name: *const u16) -> i32;
    pub fn RegCloseKey(k: HKEY) -> i32;
}

#[link(name = "winmm")]
extern "system" {
    pub fn timeBeginPeriod(ms: u32) -> u32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmFlush() -> i32;
    pub fn DwmSetWindowAttribute(h: HWND, attr: u32, val: *const c_void, size: u32) -> i32;
    pub fn DwmExtendFrameIntoClientArea(h: HWND, m: *const MARGINS) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    pub fn RtlGetVersion(v: *mut OSVERSIONINFOW) -> i32;
}

// ---- helpers ---------------------------------------------------------------------------------

/// Enables or disables Windows 10 acrylic blur via SetWindowCompositionAttribute.
pub unsafe fn set_win10_acrylic(hwnd: HWND, enable: bool, dark: bool) -> bool {
    let user32 = GetModuleHandleW(wide("user32.dll").as_ptr());
    if user32 == 0 {
        return false;
    }
    let proc = GetProcAddress(user32, b"SetWindowCompositionAttribute\0".as_ptr());
    if proc.is_null() {
        return false;
    }
    let func: unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL =
        std::mem::transmute(proc);
    let mut policy = if enable {
        AccentPolicy {
            accent_state: 3, // ACCENT_ENABLE_BLURBEHIND
            accent_flags: 2,
            gradient_color: if dark { 0x6618_1412 } else { 0x88FC_F8F4 }, // AABBGGRR
            animation_id: 0,
        }
    } else {
        AccentPolicy { accent_state: 0, accent_flags: 0, gradient_color: 0, animation_id: 0 }
    };
    let mut data = WindowCompositionAttribData {
        attrib: 19, // WCA_ACCENT_POLICY
        pv_data: &mut policy as *mut _ as *mut c_void,
        cb_data: std::mem::size_of::<AccentPolicy>(),
    };
    func(hwnd, &mut data) != 0
}

/// NUL-terminated UTF-16 for Win32 string parameters.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn copy_wide(dst: &mut [u16], s: &str) {
    let n = dst.len() - 1;
    for (i, c) in s.encode_utf16().take(n).enumerate() {
        dst[i] = c;
        dst[i + 1] = 0;
    }
}

pub fn loword(v: usize) -> u32 {
    (v & 0xFFFF) as u32
}

pub fn hiword(v: usize) -> u32 {
    ((v >> 16) & 0xFFFF) as u32
}

/// Signed client coordinates from an LPARAM.
pub fn point_from_lparam(l: LPARAM) -> (i32, i32) {
    ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32)
}

pub fn windows_build() -> u32 {
    unsafe {
        let mut v: OSVERSIONINFOW = std::mem::zeroed();
        v.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOW>() as u32;
        if RtlGetVersion(&mut v) == 0 {
            v.dwBuildNumber
        } else {
            0
        }
    }
}

pub fn reg_read_dword(root: HKEY, path: &str, name: &str) -> Option<u32> {
    unsafe {
        let mut k: HKEY = 0;
        if RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_READ, &mut k) != 0 {
            return None;
        }
        let mut val: u32 = 0;
        let mut len = 4u32;
        let mut ty = 0u32;
        let r = RegQueryValueExW(k, wide(name).as_ptr(), std::ptr::null_mut(), &mut ty,
            &mut val as *mut u32 as *mut u8, &mut len);
        RegCloseKey(k);
        (r == 0 && ty == REG_DWORD).then_some(val)
    }
}

pub fn reg_read_string(root: HKEY, path: &str, name: &str) -> Option<String> {
    unsafe {
        let mut k: HKEY = 0;
        if RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_READ, &mut k) != 0 {
            return None;
        }
        let n = wide(name);
        let (mut len, mut ty) = (0u32, 0u32);
        let mut r = RegQueryValueExW(k, n.as_ptr(), std::ptr::null_mut(), &mut ty, std::ptr::null_mut(), &mut len);
        let mut out = None;
        if r == 0 && ty == REG_SZ && len >= 2 {
            let mut buf = vec![0u16; len as usize / 2 + 2];
            let mut l2 = len;
            r = RegQueryValueExW(k, n.as_ptr(), std::ptr::null_mut(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut l2);
            if r == 0 {
                let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                out = Some(String::from_utf16_lossy(&buf[..end]));
            }
        }
        RegCloseKey(k);
        out
    }
}

pub fn reg_value_exists(root: HKEY, path: &str, name: &str) -> bool {
    unsafe {
        let mut k: HKEY = 0;
        if RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_READ, &mut k) != 0 {
            return false;
        }
        let r = RegQueryValueExW(k, wide(name).as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(),
            std::ptr::null_mut(), std::ptr::null_mut());
        RegCloseKey(k);
        r == 0
    }
}

pub fn reg_set_string(root: HKEY, path: &str, name: &str, value: Option<&str>) -> bool {
    unsafe {
        let mut k: HKEY = 0;
        if RegOpenKeyExW(root, wide(path).as_ptr(), 0, KEY_SET_VALUE, &mut k) != 0 {
            return false;
        }
        let r = match value {
            Some(v) => {
                let w = wide(v);
                RegSetValueExW(k, wide(name).as_ptr(), 0, REG_SZ, w.as_ptr() as *const u8, (w.len() * 2) as u32)
            }
            None => RegDeleteValueW(k, wide(name).as_ptr()),
        };
        RegCloseKey(k);
        r == 0
    }
}

pub fn set_clipboard_text(hwnd: HWND, text: &[u16]) -> bool {
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return false;
        }
        EmptyClipboard();
        let bytes = (text.len() + 1) * 2;
        let h = GlobalAlloc(GMEM_MOVEABLE, bytes);
        let mut ok = false;
        if h != 0 {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
                *p.add(text.len()) = 0;
                GlobalUnlock(h);
                ok = SetClipboardData(CF_UNICODETEXT, h) != 0;
            }
            if !ok {
                GlobalFree(h);
            }
        }
        CloseClipboard();
        ok
    }
}

/// Puts a PNG image on the clipboard (registered \"PNG\" format, understood by browsers, chat apps, Office).
pub fn set_clipboard_png(hwnd: HWND, png: &[u8]) -> bool {
    unsafe {
        let fmt = RegisterClipboardFormatW(wide("PNG").as_ptr());
        if fmt == 0 || OpenClipboard(hwnd) == 0 {
            return false;
        }
        EmptyClipboard();
        let h = GlobalAlloc(GMEM_MOVEABLE, png.len());
        let mut ok = false;
        if h != 0 {
            let p = GlobalLock(h) as *mut u8;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(png.as_ptr(), p, png.len());
                GlobalUnlock(h);
                ok = SetClipboardData(fmt, h) != 0;
            }
            if !ok {
                GlobalFree(h);
            }
        }
        CloseClipboard();
        ok
    }
}

fn key_input(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        _pad: [0; 8],
    }
}

/// Types UTF-16 text into whatever has keyboard focus.
pub fn send_unicode(text: &[u16]) {
    let mut v = Vec::with_capacity(text.len() * 2);
    for &u in text {
        v.push(key_input(0, u, KEYEVENTF_UNICODE));
        v.push(key_input(0, u, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    unsafe { SendInput(v.len() as u32, v.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}

pub fn send_ctrl_v() {
    let v = [
        key_input(VK_CONTROL as u16, 0, 0),
        key_input(VK_V, 0, 0),
        key_input(VK_V, 0, KEYEVENTF_KEYUP),
        key_input(VK_CONTROL as u16, 0, KEYEVENTF_KEYUP),
    ];
    unsafe { SendInput(4, v.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}

pub fn key_down(vk: i32) -> bool {
    unsafe { GetKeyState(vk) < 0 }
}

pub fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

/// Builds an HICON from straight-alpha BGRA pixels (top-down).
pub fn icon_from_bgra(size: u32, px: &[u8]) -> HICON {
    unsafe {
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size as i32;
        bmi.bmiHeader.biHeight = -(size as i32);
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        let mut bits: *mut c_void = std::ptr::null_mut();
        let color = CreateDIBSection(0, &bmi, 0, &mut bits, 0, 0);
        if color == 0 || bits.is_null() {
            return 0;
        }
        std::ptr::copy_nonoverlapping(px.as_ptr(), bits as *mut u8, px.len());
        let mask_bytes = vec![0u8; (size.div_ceil(16) * 2 * size) as usize];
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, mask_bytes.as_ptr() as *const c_void);
        let ii = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&ii);
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layouts() {
        assert_eq!(std::mem::size_of::<INPUT>(), 40);
        assert_eq!(std::mem::size_of::<MSG>(), 48);
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 976);
        assert_eq!(std::mem::size_of::<GUITHREADINFO>(), 72);
        assert_eq!(std::mem::size_of::<BITMAPINFOHEADER>(), 40);
        assert_eq!(std::mem::size_of::<WNDCLASSEXW>(), 80);
    }
}
