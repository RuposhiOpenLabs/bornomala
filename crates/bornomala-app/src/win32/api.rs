//! Win32 API bindings and definitions for Bornomala Windows GUI applications.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;

pub type HWND = usize;
pub type HDC = usize;
pub type HINSTANCE = usize;
pub type HHOOK = usize;
pub type HBRUSH = usize;
pub type HFONT = usize;
pub type HBITMAP = usize;
pub type HMENU = usize;
pub type HICON = usize;
pub type HCURSOR = usize;
pub type HWINEVENTHOOK = usize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type BOOL = i32;
pub type COLORREF = u32;
pub type LPCWSTR = *const u16;
pub type LPWSTR = *mut u16;
pub type WINEVENTPROC = unsafe extern "system" fn(
    hWinEventHook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    idObject: i32,
    idChild: i32,
    idEventThread: u32,
    dwmsEventTime: u32,
);
pub type WNDENUMPROC = unsafe extern "system" fn(hwnd: HWND, lParam: LPARAM) -> BOOL;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

pub const CS_VREDRAW: u32 = 0x0001;
pub const CS_HREDRAW: u32 = 0x0002;
pub const SRCCOPY: u32 = 0x00CC0020;

// Window Styles
pub const WS_OVERLAPPED: u32 = 0x00000000;
pub const WS_POPUP: u32 = 0x80000000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_MINIMIZE: u32 = 0x20000000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_DISABLED: u32 = 0x08000000;
pub const WS_CLIPSIBLINGS: u32 = 0x04000000;
pub const WS_CLIPCHILDREN: u32 = 0x02000000;
pub const WS_CAPTION: u32 = 0x00C00000;
pub const WS_BORDER: u32 = 0x00800000;
pub const WS_DLGFRAME: u32 = 0x00400000;
pub const WS_VSCROLL: u32 = 0x00200000;
pub const WS_HSCROLL: u32 = 0x00100000;
pub const WS_SYSMENU: u32 = 0x00080000;
pub const WS_THICKFRAME: u32 = 0x00040000;
pub const WS_MINIMIZEBOX: u32 = 0x00020000;
pub const WS_MAXIMIZEBOX: u32 = 0x00010000;
pub const WS_OVERLAPPEDWINDOW: u32 =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

// Extended Window Styles
pub const WS_EX_TOOLWINDOW: u32 = 0x00000080;
pub const WS_EX_TOPMOST: u32 = 0x00000008;
pub const WS_EX_TRANSPARENT: u32 = 0x00000020;
pub const WS_EX_NOACTIVATE: u32 = 0x08000000;
pub const WS_EX_CLIENTEDGE: u32 = 0x00000200;
pub const WS_EX_LAYERED: u32 = 0x00080000;
pub const LWA_ALPHA: u32 = 0x00000002;

// Edit, Button, ComboBox & ListBox Control Styles
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const ES_READONLY: u32 = 0x0800;
pub const ES_WANTRETURN: u32 = 0x1000;
pub const WS_TABSTOP: u32 = 0x00010000;
pub const BS_PUSHBUTTON: u32 = 0x0000;
pub const BS_DEFPUSHBUTTON: u32 = 0x0001;
pub const BS_AUTOCHECKBOX: u32 = 0x0003;
pub const BS_AUTORADIOBUTTON: u32 = 0x0009;
pub const CBS_DROPDOWNLIST: u32 = 0x0003;
pub const LBS_NOTIFY: u32 = 0x0001;
pub const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;
pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const CB_ADDSTRING: u32 = 0x0143;
pub const CB_RESETCONTENT: u32 = 0x014B;
pub const CB_GETCURSEL: u32 = 0x0147;
pub const CB_SETCURSEL: u32 = 0x014E;
pub const CBN_SELCHANGE: usize = 1;
pub const LB_ADDSTRING: u32 = 0x0180;
pub const LB_RESETCONTENT: u32 = 0x0184;
pub const LB_GETCURSEL: u32 = 0x0188;
pub const LB_SETCURSEL: u32 = 0x0186;
pub const LBN_SELCHANGE: usize = 1;
pub const LBN_DBLCLK: usize = 2;
pub const EN_CHANGE: usize = 0x0300;
pub const BST_UNCHECKED: isize = 0;
pub const BST_CHECKED: isize = 1;

pub const WM_CTLCOLORLISTBOX: u32 = 0x0134;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORBTN: u32 = 0x0135;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_FONTCHANGE: u32 = 0x001D;
pub const HWND_BROADCAST: HWND = 0xffff;
pub const FR_PRIVATE: u32 = 0x10;

// Window Messages
pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_MOVE: u32 = 0x0003;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_KILLFOCUS: u32 = 0x0008;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_QUIT: u32 = 0x0012;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_GETFONT: u32 = 0x0031;
pub const WM_SETTEXT: u32 = 0x000C;
pub const WM_GETTEXT: u32 = 0x000D;
pub const WM_GETTEXTLENGTH: u32 = 0x000E;
pub const WM_NCHITTEST: u32 = 0x0084;
pub const WM_MOUSEACTIVATE: u32 = 0x0021;
pub const MA_NOACTIVATE: isize = 3;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const TME_LEAVE: u32 = 0x00000002;
pub const WM_NCLBUTTONDOWN: u32 = 0x00A1;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_USER: u32 = 0x0400;

// Custom Bornomala Window Messages
pub const WM_BORNOMALA_TRAY: u32 = WM_USER + 100;
pub const WM_BORNOMALA_UPDATE_MODE: u32 = WM_USER + 101;
pub const WM_BORNOMALA_SHOW_CONVERTER: u32 = WM_USER + 102;
pub const WM_BORNOMALA_RESTORE_TOOLBAR: u32 = WM_USER + 201;
pub const WM_BORNOMALA_OPEN_CONVERTER: u32 = WM_USER + 202;
pub const WM_BORNOMALA_OPEN_SETTINGS: u32 = WM_USER + 203;
pub const WM_BORNOMALA_OPEN_ABOUT: u32 = WM_USER + 204;
pub const WM_BORNOMALA_OPEN_LAYOUT_VIEWER: u32 = WM_USER + 205;
pub const WM_BORNOMALA_OPEN_CHANGELOG: u32 = WM_USER + 206;
pub const WM_BORNOMALA_OPEN_SNIPPET_PICKER: u32 = WM_USER + 207;
pub const WM_BORNOMALA_THEME_CHANGED: u32 = WM_USER + 208;
pub const WM_BORNOMALA_CONFIG_RELOADED: u32 = WM_USER + 209;
pub const WM_BORNOMALA_UPDATE_AVAILABLE: u32 = WM_USER + 301;
pub const WM_BORNOMALA_TRIGGER_UPDATE_CHECK: u32 = WM_USER + 302;
pub const WM_BORNOMALA_CANCEL_COMPOSITION: u32 = WM_USER + 303;
pub const WM_BORNOMALA_SHOW_BALLOON: u32 = WM_USER + 304;
pub const WM_BORNOMALA_SYNC_PER_APP: u32 = WM_USER + 305;

pub const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
pub const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
pub const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

pub const PS_SOLID: i32 = 0;
pub const PS_NULL: i32 = 5;

// Hit Test
pub const HTCLIENT: isize = 1;
pub const HTCAPTION: isize = 2;

// ShowWindow commands
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOW: i32 = 5;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_RESTORE: i32 = 9;

pub const IMAGE_ICON: u32 = 1;
pub const LR_SHARED: u32 = 0x00008000;
pub const DI_NORMAL: u32 = 0x0003;

// System Metrics & SPI
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SPI_GETWORKAREA: u32 = 0x0030;

// Drawing & GDI
pub const TRANSPARENT: i32 = 1;
pub const OPAQUE: i32 = 2;
pub const DT_TOP: u32 = 0x00000000;
pub const DT_LEFT: u32 = 0x00000000;
pub const DT_CENTER: u32 = 0x00000001;
pub const DT_RIGHT: u32 = 0x00000002;
pub const DT_VCENTER: u32 = 0x00000004;
pub const DT_WORDBREAK: u32 = 0x00000010;
pub const DT_SINGLELINE: u32 = 0x00000020;
pub const DT_CALCRECT: u32 = 0x00000400;
pub const DT_NOPREFIX: u32 = 0x00000800;
pub const DT_END_ELLIPSIS: u32 = 0x00008000;

pub const FW_NORMAL: i32 = 400;
pub const FW_BOLD: i32 = 700;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;

// Hook & Hotkey
pub const WH_KEYBOARD_LL: i32 = 13;
pub const WH_MOUSE_LL: i32 = 14;
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

pub const LLKHF_INJECTED: u32 = 0x00000010;
pub const LLKHF_UP: u32 = 0x00000080;

pub const VK_BACK: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_RETURN: u32 = 0x0D;
pub const VK_SHIFT: u32 = 0x10;
pub const VK_CONTROL: u32 = 0x11;
pub const VK_MENU: u32 = 0x12; // Alt
pub const VK_CAPITAL: u32 = 0x14;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_PRIOR: u32 = 0x21;
pub const VK_NEXT: u32 = 0x22;
pub const VK_END: u32 = 0x23;
pub const VK_HOME: u32 = 0x24;
pub const VK_LEFT: u32 = 0x25;
pub const VK_UP: u32 = 0x26;
pub const VK_RIGHT: u32 = 0x27;
pub const VK_DOWN: u32 = 0x28;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_LWIN: u32 = 0x5B;
pub const VK_RWIN: u32 = 0x5C;
pub const VK_APPS: u32 = 0x5D;
pub const VK_F12: u32 = 0x7B;
pub const VK_NUMLOCK: u32 = 0x90;
pub const VK_SCROLL: u32 = 0x91;
pub const VK_LSHIFT: u32 = 0xA0;
pub const VK_RSHIFT: u32 = 0xA1;
pub const VK_LCONTROL: u32 = 0xA2;
pub const VK_RCONTROL: u32 = 0xA3;
pub const VK_LMENU: u32 = 0xA4;
pub const VK_RMENU: u32 = 0xA5;

// SendInput structures
pub const INPUT_KEYBOARD: u32 = 1;
pub const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const KEYEVENTF_UNICODE: u32 = 0x0004;
pub const KEYEVENTF_SCANCODE: u32 = 0x0008;

// Shell Tray
pub const NIM_ADD: u32 = 0x00000000;
pub const NIM_MODIFY: u32 = 0x00000001;
pub const NIM_DELETE: u32 = 0x00000002;
pub const NIF_MESSAGE: u32 = 0x00000001;
pub const NIF_ICON: u32 = 0x00000002;
pub const NIF_TIP: u32 = 0x00000004;
pub const NIF_INFO: u32 = 0x00000010;
pub const NIIF_INFO: u32 = 0x00000001;

// Menus
pub const MF_STRING: u32 = 0x00000000;
pub const MF_GRAYED: u32 = 0x00000001;
pub const MF_CHECKED: u32 = 0x00000008;
pub const MF_UNCHECKED: u32 = 0x00000000;
pub const MF_POPUP: u32 = 0x00000010;
pub const MF_SEPARATOR: u32 = 0x00000800;
pub const TPM_LEFTALIGN: u32 = 0x0000;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_BOTTOMALIGN: u32 = 0x0020;
pub const MIIM_BITMAP: u32 = 0x00000080;
pub const MIM_STYLE: u32 = 0x00000010;
pub const MNS_CHECKORBMP: u32 = 0x04000000;
pub const SM_CXSMICON: i32 = 49;

// Clipboard
pub const CF_TEXT: u32 = 1;
pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;

// SetWindowPos flags
pub const HWND_TOPMOST: HWND = !0; // (HWND)-1
pub const HWND_NOTOPMOST: HWND = !1; // (HWND)-2
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vkCode: u32,
    pub scanCode: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct MSLLHOOKSTRUCT {
    pub pt: POINT,
    pub mouseData: u32,
    pub flags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

pub type HOOKPROC = unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct HARDWAREINPUT {
    pub uMsg: u32,
    pub wParamL: u16,
    pub wParamH: u16,
}

#[repr(C)]
pub struct MOUSEINPUT {
    pub dx: i32,
    pub dy: i32,
    pub mouseData: u32,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct INPUT {
    pub input_type: u32,
    pub ki: KEYBDINPUT,
    pub _padding: [u8; 8], // Union padding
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
    pub uTimeoutOrVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
}

pub const DIB_RGB_COLORS: u32 = 0;
pub const BI_RGB: u32 = 0;

pub const AC_SRC_OVER: u8 = 0x00;
pub const AC_SRC_ALPHA: u8 = 0x01;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BLENDFUNCTION {
    pub BlendOp: u8,
    pub BlendFlags: u8,
    pub SourceConstantAlpha: u8,
    pub AlphaFormat: u8,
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
#[derive(Debug, Clone, Copy)]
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
#[derive(Debug, Clone, Copy)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

pub const MONITOR_DEFAULTTONEAREST: u32 = 2;

#[repr(C)]
pub struct TRACKMOUSEEVENT {
    pub cbSize: u32,
    pub dwFlags: u32,
    pub hwndTrack: HWND,
    pub dwHoverTime: u32,
}

#[repr(C)]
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
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [u32; 1],
}

#[repr(C)]
pub struct MENUINFO {
    pub cbSize: u32,
    pub fMask: u32,
    pub dwStyle: u32,
    pub cyMax: u32,
    pub hbrBack: HBRUSH,
    pub dwContextHelpID: u32,
    pub dwMenuData: usize,
}

#[repr(C)]
pub struct MENUITEMINFOW {
    pub cbSize: u32,
    pub fMask: u32,
    pub fType: u32,
    pub fState: u32,
    pub wID: u32,
    pub hSubMenu: HMENU,
    pub hbmpChecked: HBITMAP,
    pub hbmpUnchecked: HBITMAP,
    pub dwItemData: usize,
    pub dwTypeData: LPWSTR,
    pub cch: u32,
    pub hbmpItem: HBITMAP,
}

#[link(name = "user32")]
#[link(name = "gdi32")]
#[link(name = "shell32")]
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
    pub fn UnregisterClassW(lpClassName: *const u16, hInstance: HINSTANCE) -> BOOL;
    pub fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> HWND;
    pub fn FindWindowExW(
        hWndParent: HWND,
        hWndChildAfter: HWND,
        lpszClass: *const u16,
        lpszWindow: *const u16,
    ) -> HWND;
    pub fn SystemParametersInfoW(
        uiAction: u32,
        uiParam: u32,
        pvParam: *mut c_void,
        fWinIni: u32,
    ) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn SetLayeredWindowAttributes(
        hwnd: HWND,
        crKey: COLORREF,
        bAlpha: u8,
        dwFlags: u32,
    ) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> BOOL;
    pub fn MoveWindow(
        hWnd: HWND,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        bRepaint: BOOL,
    ) -> BOOL;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    pub fn DefWindowProcW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn SendMessageW(hWnd: HWND, Msg: u32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32)
        -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn SetTimer(
        hWnd: HWND,
        nIDEvent: usize,
        uElapse: u32,
        lpTimerFunc: Option<unsafe extern "system" fn(HWND, u32, usize, u32)>,
    ) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    pub fn GetDC(hWnd: HWND) -> HDC;
    pub fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
    pub fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn BringWindowToTop(hWnd: HWND) -> BOOL;
    pub fn SetCapture(hWnd: HWND) -> HWND;
    pub fn ReleaseCapture() -> BOOL;
    pub fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    pub fn CreateIconIndirect(piconinfo: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(hIcon: HICON) -> BOOL;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn LoadImageW(
        hInst: HINSTANCE,
        name: *const u16,
        type_: u32,
        cx: i32,
        cy: i32,
        fuLoad: u32,
    ) -> usize;
    pub fn DrawIconEx(
        hdc: HDC,
        xLeft: i32,
        yTop: i32,
        hIcon: HICON,
        cxWidth: i32,
        cyWidth: i32,
        istepIfAniCur: u32,
        hbrFlickerFreeDraw: HBRUSH,
        diFlags: u32,
    ) -> BOOL;
    pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: i32) -> i32;
    pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
    pub fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> BOOL;
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: u32, vk: u32) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
    pub fn SetWindowsHookExW(
        idHook: i32,
        lpfn: HOOKPROC,
        hmod: HINSTANCE,
        dwThreadId: u32,
    ) -> HHOOK;
    pub fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    pub fn CallNextHookEx(hhk: HHOOK, nCode: i32, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn SendInput(cInputs: u32, pInputs: *const INPUT, cbSize: i32) -> u32;
    pub fn GetAsyncKeyState(vKey: i32) -> i16;
    pub fn GetKeyState(nVirtKey: i32) -> i16;
    pub fn WindowFromPoint(Point: POINT) -> HWND;
    pub fn PtInRect(lprc: *const RECT, pt: POINT) -> BOOL;
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HINSTANCE;
    pub fn GetProcAddress(hModule: HINSTANCE, lpProcName: *const u8) -> *mut c_void;

    // GDI
    pub fn GetStockObject(i: i32) -> usize;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn CreatePen(iStyle: i32, cWidth: i32, color: COLORREF) -> usize;
    pub fn FillRect(hDC: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn RoundRect(
        hdc: HDC,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> BOOL;
    pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
    pub fn Polygon(hdc: HDC, apt: *const POINT, cpt: i32) -> BOOL;
    pub fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> BOOL;
    pub fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
    pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> usize;
    pub fn SetWindowRgn(hWnd: HWND, hRgn: usize, bRedraw: BOOL) -> i32;
    pub fn ClientToScreen(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    pub fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;
    pub fn EnableWindow(hWnd: HWND, bEnable: BOOL) -> BOOL;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn CreateFontW(
        cHeight: i32,
        cWidth: i32,
        cEscapement: i32,
        cOrientation: i32,
        cWeight: i32,
        bItalic: u32,
        bUnderline: u32,
        bStrikeOut: u32,
        iCharSet: u32,
        iOutPrecision: u32,
        iClipPrecision: u32,
        iQuality: u32,
        iPitchAndFamily: u32,
        pszFaceName: *const u16,
    ) -> HFONT;
    pub fn SelectObject(hdc: HDC, h: usize) -> usize;
    pub fn DeleteObject(ho: usize) -> BOOL;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
    pub fn BitBlt(
        hdcDest: HDC,
        xDest: i32,
        yDest: i32,
        wDest: i32,
        hDest: i32,
        hdcSrc: HDC,
        xSrc: i32,
        ySrc: i32,
        rop: u32,
    ) -> BOOL;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppvBits: *mut *mut c_void,
        hSection: usize,
        offset: u32,
    ) -> HBITMAP;
    pub fn CreateBitmap(
        nWidth: i32,
        nHeight: i32,
        nPlanes: u32,
        nBitCount: u32,
        lpBits: *const c_void,
    ) -> HBITMAP;
    pub fn DrawTextW(
        hdc: HDC,
        lpchText: *const u16,
        cchText: i32,
        lprc: *mut RECT,
        format: u32,
    ) -> i32;
    pub fn SetDIBitsToDevice(
        hdc: HDC,
        xDest: i32,
        yDest: i32,
        w: u32,
        h: u32,
        xSrc: i32,
        ySrc: i32,
        StartScan: u32,
        cLines: u32,
        lpvBits: *const c_void,
        lpbmi: *const BITMAPINFO,
        ColorUse: u32,
    ) -> i32;

    // Shell & Menus
    pub fn Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> HINSTANCE;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16)
        -> BOOL;
    pub fn GetMenuItemCount(hMenu: HMENU) -> i32;
    pub fn SetMenuInfo(hMenu: HMENU, lpcmi: *const MENUINFO) -> BOOL;
    pub fn SetMenuItemInfoW(
        hMenu: HMENU,
        item: u32,
        fByPosition: BOOL,
        lpmii: *const MENUITEMINFOW,
    ) -> BOOL;
    pub fn TrackPopupMenu(
        hMenu: HMENU,
        uFlags: u32,
        x: i32,
        y: i32,
        nReserved: i32,
        hWnd: HWND,
        prcRect: *const RECT,
    ) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;

    // Clipboard
    pub fn OpenClipboard(hWndNewOwner: HWND) -> BOOL;
    pub fn CloseClipboard() -> BOOL;
    pub fn EmptyClipboard() -> BOOL;
    pub fn SetClipboardData(uFormat: u32, hMem: usize) -> usize;
    pub fn GetClipboardData(uFormat: u32) -> usize;

    // Memory
    pub fn GlobalAlloc(uFlags: u32, dwBytes: usize) -> usize;
    pub fn GlobalLock(hMem: usize) -> *mut c_void;
    pub fn GlobalUnlock(hMem: usize) -> BOOL;
    pub fn GlobalFree(hMem: usize) -> usize;

    // Single Instance Mutex
    pub fn CreateMutexW(
        lpMutexAttributes: *mut c_void,
        bInitialOwner: BOOL,
        lpName: *const u16,
    ) -> usize;
    pub fn OpenMutexW(dwDesiredAccess: u32, bInheritHandle: BOOL, lpName: *const u16) -> usize;
    pub fn ReleaseMutex(hMutex: usize) -> BOOL;
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(hObject: usize) -> BOOL;

    // Caret & Focus Tracking
    pub fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: BOOL) -> BOOL;
    pub fn GetGUIThreadInfo(idThread: u32, pgui: *mut GUITHREADINFO) -> BOOL;
    pub fn GetCaretPos(lpPoint: *mut POINT) -> BOOL;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetCurrentThreadId() -> u32;
    pub fn MonitorFromPoint(pt: POINT, dwFlags: u32) -> usize;
    pub fn GetMonitorInfoW(hMonitor: usize, lpmi: *mut MONITORINFO) -> BOOL;
    pub fn FrameRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;

    // Process & Thread Management
    pub fn GetWindowThreadProcessId(hWnd: HWND, lpdwProcessId: *mut u32) -> u32;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetClassNameW(hWnd: HWND, lpClassName: LPWSTR, nMaxCount: i32) -> i32;
    pub fn EnumChildWindows(
        hWndParent: HWND,
        lpEnumFunc: WNDENUMPROC,
        lParam: LPARAM,
    ) -> BOOL;
    pub fn SetWinEventHook(
        eventMin: u32,
        eventMax: u32,
        hmodWinEventProc: HINSTANCE,
        pfnWinEventProc: WINEVENTPROC,
        idProcess: u32,
        idThread: u32,
        dwFlags: u32,
    ) -> HWINEVENTHOOK;
    pub fn UnhookWinEvent(hWinEventHook: HWINEVENTHOOK) -> BOOL;
    pub fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: BOOL, dwProcessId: u32) -> usize;
    pub fn TerminateProcess(hProcess: usize, uExitCode: u32) -> BOOL;
    pub fn WaitForSingleObject(hHandle: usize, dwMilliseconds: u32) -> u32;
    pub fn IsWindow(hWnd: HWND) -> BOOL;
    pub fn SHBrowseForFolderW(lpbi: *mut BROWSEINFOW) -> *mut c_void;
    pub fn SHGetPathFromIDListW(pidl: *const c_void, pszPath: LPWSTR) -> BOOL;
    pub fn AddFontResourceW(lpFileName: *const u16) -> i32;
    pub fn AddFontResourceExW(name: *const u16, fl: u32, res: *mut c_void) -> i32;
    pub fn RemoveFontResourceExW(name: *const u16, fl: u32, res: *mut c_void) -> BOOL;
}

pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const PROCESS_TERMINATE: u32 = 0x0001;
pub const SYNCHRONIZE: u32 = 0x00100000;
pub const WAIT_OBJECT_0: u32 = 0x00000000;
pub const WAIT_TIMEOUT: u32 = 0x00000102;
pub const BIF_RETURNONLYFSDIRS: u32 = 0x00000001;
pub const BIF_NEWDIALOGSTYLE: u32 = 0x00000040;

#[repr(C)]
pub struct BROWSEINFOW {
    pub hwndOwner: HWND,
    pub pidlRoot: *const c_void,
    pub pszDisplayName: LPWSTR,
    pub lpszTitle: LPCWSTR,
    pub ulFlags: u32,
    pub lpfn: *mut c_void,
    pub lParam: LPARAM,
    pub iImage: i32,
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoTaskMemFree(pv: *mut c_void);
}

// WinINet Constants
pub const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
pub const INTERNET_FLAG_RELOAD: u32 = 0x80000000;
pub const INTERNET_FLAG_NO_CACHE_WRITE: u32 = 0x04000000;
pub const INTERNET_FLAG_SECURE: u32 = 0x00800000;
pub const HTTP_QUERY_CONTENT_LENGTH: u32 = 5;
pub const HTTP_QUERY_FLAG_NUMBER: u32 = 0x20000000;

#[link(name = "wininet")]
extern "system" {
    pub fn InternetOpenW(
        lpszAgent: *const u16,
        dwAccessType: u32,
        lpszProxy: *const u16,
        lpszProxyBypass: *const u16,
        dwFlags: u32,
    ) -> usize;
    pub fn InternetOpenUrlW(
        hInternet: usize,
        lpszUrl: *const u16,
        lpszHeaders: *const u16,
        dwHeadersLength: u32,
        dwFlags: u32,
        dwContext: usize,
    ) -> usize;
    pub fn InternetReadFile(
        hFile: usize,
        lpBuffer: *mut c_void,
        dwNumberOfBytesToRead: u32,
        lpdwNumberOfBytesRead: *mut u32,
    ) -> BOOL;
    pub fn HttpQueryInfoW(
        hRequest: usize,
        dwInfoLevel: u32,
        lpvBuffer: *mut c_void,
        lpdwBufferLength: *mut u32,
        lpdwIndex: *mut u32,
    ) -> BOOL;
    pub fn InternetCloseHandle(hInternet: usize) -> BOOL;
}

#[link(name = "msimg32")]
extern "system" {
    pub fn AlphaBlend(
        hdcDest: HDC,
        xoriginDest: i32,
        yoriginDest: i32,
        wDest: i32,
        hDest: i32,
        hdcSrc: HDC,
        xoriginSrc: i32,
        yoriginSrc: i32,
        wSrc: i32,
        hSrc: i32,
        ftn: BLENDFUNCTION,
    ) -> BOOL;
}

// Common Dialogs (comdlg32)
pub const OFN_ALLOWMULTISELECT: u32 = 0x00000200;
pub const OFN_EXPLORER: u32 = 0x00080000;
pub const OFN_OVERWRITEPROMPT: u32 = 0x00000002;
pub const OFN_NOCHANGEDIR: u32 = 0x00000008;
pub const OFN_PATHMUSTEXIST: u32 = 0x00000800;
pub const OFN_FILEMUSTEXIST: u32 = 0x00001000;

#[repr(C)]
pub struct OPENFILENAMEW {
    pub lStructSize: u32,
    pub hwndOwner: HWND,
    pub hInstance: HINSTANCE,
    pub lpstrFilter: LPCWSTR,
    pub lpstrCustomFilter: LPWSTR,
    pub nMaxCustFilter: u32,
    pub nFilterIndex: u32,
    pub lpstrFile: LPWSTR,
    pub nMaxFile: u32,
    pub lpstrFileTitle: LPWSTR,
    pub nMaxFileTitle: u32,
    pub lpstrInitialDir: LPCWSTR,
    pub lpstrTitle: LPCWSTR,
    pub Flags: u32,
    pub nFileOffset: u16,
    pub nFileExtension: u16,
    pub lpstrDefExt: LPCWSTR,
    pub lCustData: LPARAM,
    pub lpfnHook: *mut c_void,
    pub lpTemplateName: LPCWSTR,
    pub pvReserved: *mut c_void,
    pub dwReserved: u32,
    pub FlagsEx: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    pub fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
    pub fn GetSaveFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub unsafe fn read_clipboard_text(owner: HWND) -> Option<String> {
    if OpenClipboard(owner) == 0 {
        return None;
    }
    let handle = GetClipboardData(CF_UNICODETEXT);
    let result = if handle != 0 {
        let ptr = GlobalLock(handle) as *const u16;
        if !ptr.is_null() {
            let mut len = 0usize;
            while *ptr.add(len) != 0 && len < 1_048_576 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let s = String::from_utf16_lossy(slice);
            GlobalUnlock(handle);
            Some(s)
        } else {
            None
        }
    } else {
        None
    };
    CloseClipboard();
    result
}

pub unsafe fn write_clipboard_text(owner: HWND, text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let bytes = wide.len() * 2;
    let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
    if hmem == 0 {
        return false;
    }
    let ptr = GlobalLock(hmem);
    if ptr.is_null() {
        GlobalFree(hmem);
        return false;
    }
    std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, bytes);
    GlobalUnlock(hmem);

    if OpenClipboard(owner) != 0 {
        EmptyClipboard();
        SetClipboardData(CF_UNICODETEXT, hmem);
        CloseClipboard();
        true
    } else {
        GlobalFree(hmem);
        false
    }
}

type QueryFullProcessImageNameFn = unsafe extern "system" fn(usize, u32, LPWSTR, *mut u32) -> BOOL;

static QUERY_FULL_PROCESS_IMAGE_NAME: std::sync::OnceLock<Option<QueryFullProcessImageNameFn>> =
    std::sync::OnceLock::new();

unsafe fn cached_query_full_process_image_name() -> Option<QueryFullProcessImageNameFn> {
    *QUERY_FULL_PROCESS_IMAGE_NAME.get_or_init(|| {
        let k32 = to_wide("kernel32.dll");
        let h_k32 = GetModuleHandleW(k32.as_ptr());
        if h_k32 == 0 {
            return None;
        }
        let proc = GetProcAddress(h_k32, b"QueryFullProcessImageNameW\0".as_ptr());
        if proc.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut c_void, QueryFullProcessImageNameFn>(proc))
        }
    })
}

unsafe fn query_pid_basename(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    let query_fn = cached_query_full_process_image_name()?;
    let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if hproc == 0 {
        return None;
    }
    let mut buf = [0u16; 512];
    let mut sz = buf.len() as u32;
    let mut name = None;
    if query_fn(hproc, 0, buf.as_mut_ptr(), &mut sz) != 0 && sz > 0 {
        let full = String::from_utf16_lossy(&buf[..sz as usize]);
        if let Some(base) = std::path::Path::new(&full)
            .file_name()
            .and_then(|s| s.to_str())
        {
            name = Some(base.to_ascii_lowercase());
        }
    }
    CloseHandle(hproc);
    name
}

static IS_MSIX_PACKAGED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Returns true when running inside a Windows MSIX/AppX identity (Microsoft Store builds),
/// resolved dynamically from `kernel32!GetCurrentPackageFullName`.
pub fn is_msix_packaged() -> bool {
    *IS_MSIX_PACKAGED.get_or_init(|| unsafe {
        let k32 = to_wide("kernel32.dll");
        let h_k32 = GetModuleHandleW(k32.as_ptr());
        if h_k32 == 0 {
            return false;
        }
        let proc = GetProcAddress(h_k32, b"GetCurrentPackageFullName\0".as_ptr());
        if proc.is_null() {
            return false;
        }
        type GetCurrentPackageFullNameFn = unsafe extern "system" fn(*mut u32, LPWSTR) -> i32;
        let get_pkg: GetCurrentPackageFullNameFn = std::mem::transmute(proc);
        let mut len: u32 = 0;
        let rc = get_pkg(&mut len, std::ptr::null_mut());
        // 0 = ERROR_SUCCESS, 122 = ERROR_INSUFFICIENT_BUFFER, 15700 = APPMODEL_ERROR_NO_PACKAGE
        rc == 0 || rc == 122
    })
}

pub const MSIX_STARTUP_TASK_ID: &str = "BornomalaStartupTask";

/// Mirrors `Windows.ApplicationModel.StartupTaskState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsixStartupState {
    Disabled,
    DisabledByUser,
    Enabled,
    DisabledByPolicy,
    EnabledByPolicy,
    Unavailable,
}

impl MsixStartupState {
    pub fn is_enabled(self) -> bool {
        matches!(self, Self::Enabled | Self::EnabledByPolicy)
    }

    fn from_abi(v: i32) -> Self {
        match v {
            0 => Self::Disabled,
            1 => Self::DisabledByUser,
            2 => Self::Enabled,
            3 => Self::DisabledByPolicy,
            4 => Self::EnabledByPolicy,
            _ => Self::Unavailable,
        }
    }
}

#[repr(C)]
struct WinrtGuid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_ISTARTUP_TASK_STATICS: WinrtGuid = WinrtGuid {
    data1: 0xee5b_60bd,
    data2: 0xa148,
    data3: 0x41a7,
    data4: [0xb2, 0x6e, 0xe8, 0xb8, 0x8a, 0x1e, 0x62, 0xf8],
};

const IID_IASYNC_INFO: WinrtGuid = WinrtGuid {
    data1: 0x0000_0036,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

type ComPtr = *mut *const usize;

unsafe fn com_release(ptr: *mut c_void) {
    if !ptr.is_null() {
        let vtbl = *(ptr as ComPtr);
        let release: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*vtbl.add(2));
        release(ptr);
    }
}

unsafe fn com_query_interface(
    ptr: *mut c_void,
    iid: &WinrtGuid,
    out: *mut *mut c_void,
) -> i32 {
    let vtbl = *(ptr as ComPtr);
    let qi: unsafe extern "system" fn(*mut c_void, *const WinrtGuid, *mut *mut c_void) -> i32 =
        std::mem::transmute(*vtbl.add(0));
    qi(ptr, iid as *const WinrtGuid, out)
}

unsafe fn wait_winrt_async_op(async_op: *mut c_void) -> bool {
    if async_op.is_null() {
        return false;
    }
    let mut async_info: *mut c_void = std::ptr::null_mut();
    let hr_qi = com_query_interface(async_op, &IID_IASYNC_INFO, &mut async_info);
    if hr_qi < 0 || async_info.is_null() {
        return false;
    }

    let info_vtbl = *(async_info as ComPtr);
    let get_status: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
        std::mem::transmute(*info_vtbl.add(7));

    let mut completed = false;
    for _ in 0..300 {
        let mut status: i32 = 0;
        let hr = get_status(async_info, &mut status);
        if hr < 0 {
            break;
        }
        // AsyncStatus: 0 = Started, 1 = Completed, 2 = Canceled, 3 = Error
        if status != 0 {
            completed = status == 1;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    com_release(async_info);
    completed
}

unsafe fn with_startup_task_mta<F, R>(task_id: &str, f: F) -> R
where
    F: FnOnce(*mut c_void) -> R,
{
    let k_combase = to_wide("combase.dll");
    let h_combase = LoadLibraryW(k_combase.as_ptr());
    if h_combase == 0 {
        return f(std::ptr::null_mut());
    }

    let p_ro_init = GetProcAddress(h_combase, b"RoInitialize\0".as_ptr());
    let p_ro_uninit = GetProcAddress(h_combase, b"RoUninitialize\0".as_ptr());
    let p_ro_factory = GetProcAddress(h_combase, b"RoGetActivationFactory\0".as_ptr());
    let p_create_hstr = GetProcAddress(h_combase, b"WindowsCreateString\0".as_ptr());
    let p_del_hstr = GetProcAddress(h_combase, b"WindowsDeleteString\0".as_ptr());

    if p_ro_init.is_null()
        || p_ro_uninit.is_null()
        || p_ro_factory.is_null()
        || p_create_hstr.is_null()
        || p_del_hstr.is_null()
    {
        return f(std::ptr::null_mut());
    }

    type RoInitializeFn = unsafe extern "system" fn(i32) -> i32;
    type RoUninitializeFn = unsafe extern "system" fn();
    type RoGetActivationFactoryFn =
        unsafe extern "system" fn(*mut c_void, *const WinrtGuid, *mut *mut c_void) -> i32;
    type WindowsCreateStringFn =
        unsafe extern "system" fn(*const u16, u32, *mut *mut c_void) -> i32;
    type WindowsDeleteStringFn = unsafe extern "system" fn(*mut c_void) -> i32;

    let ro_init: RoInitializeFn = std::mem::transmute(p_ro_init);
    let ro_uninit: RoUninitializeFn = std::mem::transmute(p_ro_uninit);
    let ro_factory: RoGetActivationFactoryFn = std::mem::transmute(p_ro_factory);
    let create_hstr: WindowsCreateStringFn = std::mem::transmute(p_create_hstr);
    let del_hstr: WindowsDeleteStringFn = std::mem::transmute(p_del_hstr);

    // 1 = RO_INIT_MULTITHREADED
    let hr_init = ro_init(1);
    let should_uninit = hr_init >= 0;

    let class_u16 = to_wide("Windows.ApplicationModel.StartupTask");
    let task_u16 = to_wide(task_id);
    let mut hstr_class: *mut c_void = std::ptr::null_mut();
    let mut hstr_task: *mut c_void = std::ptr::null_mut();

    let mut result = None;
    let mut cb = Some(f);
    if create_hstr(
        class_u16.as_ptr(),
        (class_u16.len().saturating_sub(1)) as u32,
        &mut hstr_class,
    ) >= 0
        && create_hstr(
            task_u16.as_ptr(),
            (task_u16.len().saturating_sub(1)) as u32,
            &mut hstr_task,
        ) >= 0
    {
        let mut statics: *mut c_void = std::ptr::null_mut();
        if ro_factory(hstr_class, &IID_ISTARTUP_TASK_STATICS, &mut statics) >= 0
            && !statics.is_null()
        {
            let statics_vtbl = *(statics as ComPtr);
            // IStartupTaskStatics slot 7: GetAsync(this, HSTRING taskId, IAsyncOperation<StartupTask>**)
            let get_async: unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> i32 = std::mem::transmute(*statics_vtbl.add(7));

            let mut async_op: *mut c_void = std::ptr::null_mut();
            if get_async(statics, hstr_task, &mut async_op) >= 0 && !async_op.is_null() {
                if wait_winrt_async_op(async_op) {
                    let op_vtbl = *(async_op as ComPtr);
                    // IAsyncOperation<StartupTask> slot 8: GetResults(this, IStartupTask**)
                    let get_results: unsafe extern "system" fn(
                        *mut c_void,
                        *mut *mut c_void,
                    ) -> i32 = std::mem::transmute(*op_vtbl.add(8));
                    let mut startup_task: *mut c_void = std::ptr::null_mut();
                    if get_results(async_op, &mut startup_task) >= 0 && !startup_task.is_null() {
                        if let Some(func) = cb.take() {
                            result = Some(func(startup_task));
                        }
                        com_release(startup_task);
                    }
                }
                com_release(async_op);
            }
            com_release(statics);
        }
    }

    if !hstr_task.is_null() {
        del_hstr(hstr_task);
    }
    if !hstr_class.is_null() {
        del_hstr(hstr_class);
    }
    if should_uninit {
        ro_uninit();
    }
    match result {
        Some(val) => val,
        None => {
            if let Some(func) = cb.take() {
                func(std::ptr::null_mut())
            } else {
                unreachable!()
            }
        }
    }
}

/// Queries the current Microsoft Store MSIX StartupTask state via `Windows.ApplicationModel.StartupTask`.
pub fn msix_startup_get_state(task_id: &str) -> MsixStartupState {
    if !is_msix_packaged() {
        return MsixStartupState::Unavailable;
    }
    let tid = task_id.to_string();
    std::thread::spawn(move || unsafe {
        with_startup_task_mta(&tid, |task| {
            if task.is_null() {
                return MsixStartupState::Unavailable;
            }
            let vtbl = *(task as ComPtr);
            // IStartupTask slot 8: get_State(this, StartupTaskState*)
            let get_state: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                std::mem::transmute(*vtbl.add(8));
            let mut raw_state: i32 = -1;
            if get_state(task, &mut raw_state) >= 0 {
                MsixStartupState::from_abi(raw_state)
            } else {
                MsixStartupState::Unavailable
            }
        })
    })
    .join()
    .unwrap_or(MsixStartupState::Unavailable)
}

/// Enables or disables the MSIX StartupTask (`BornomalaStartupTask`) via WinRT.
/// Respects `DisabledByUser` / `DisabledByPolicy` returned by Windows.
pub fn msix_startup_set_enabled(task_id: &str, enable: bool) -> MsixStartupState {
    if !is_msix_packaged() {
        return MsixStartupState::Unavailable;
    }
    let tid = task_id.to_string();
    std::thread::spawn(move || unsafe {
        with_startup_task_mta(&tid, |task| {
            if task.is_null() {
                return MsixStartupState::Unavailable;
            }
            let vtbl = *(task as ComPtr);
            let get_state: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                std::mem::transmute(*vtbl.add(8));
            let mut raw_state: i32 = -1;
            if get_state(task, &mut raw_state) < 0 {
                return MsixStartupState::Unavailable;
            }
            let cur = MsixStartupState::from_abi(raw_state);
            if enable {
                match cur {
                    MsixStartupState::Enabled
                    | MsixStartupState::EnabledByPolicy
                    | MsixStartupState::DisabledByUser
                    | MsixStartupState::DisabledByPolicy => return cur,
                    MsixStartupState::Disabled => {
                        // IStartupTask slot 6: RequestEnableAsync(this, IAsyncOperation<StartupTaskState>**)
                        let req_enable: unsafe extern "system" fn(
                            *mut c_void,
                            *mut *mut c_void,
                        ) -> i32 = std::mem::transmute(*vtbl.add(6));
                        let mut async_op: *mut c_void = std::ptr::null_mut();
                        if req_enable(task, &mut async_op) >= 0 && !async_op.is_null() {
                            let mut next_state = MsixStartupState::Unavailable;
                            if wait_winrt_async_op(async_op) {
                                let op_vtbl = *(async_op as ComPtr);
                                let get_results: unsafe extern "system" fn(
                                    *mut c_void,
                                    *mut i32,
                                ) -> i32 = std::mem::transmute(*op_vtbl.add(8));
                                let mut res_val: i32 = -1;
                                if get_results(async_op, &mut res_val) >= 0 {
                                    next_state = MsixStartupState::from_abi(res_val);
                                }
                            }
                            com_release(async_op);
                            if next_state != MsixStartupState::Unavailable {
                                return next_state;
                            }
                        }
                    }
                    MsixStartupState::Unavailable => {}
                }
            } else {
                // IStartupTask slot 7: Disable(this)
                let disable_fn: unsafe extern "system" fn(*mut c_void) -> i32 =
                    std::mem::transmute(*vtbl.add(7));
                let _ = disable_fn(task);
            }

            let mut after: i32 = -1;
            if get_state(task, &mut after) >= 0 {
                MsixStartupState::from_abi(after)
            } else {
                cur
            }
        })
    })
    .join()
    .unwrap_or(MsixStartupState::Unavailable)
}

/// Opens Windows Settings -> Apps -> Startup so the user can re-enable a user-disabled Store startup task.
pub fn open_windows_startup_settings() {
    unsafe {
        let open_op = to_wide("open");
        let uri = to_wide("ms-settings:startupapps");
        ShellExecuteW(
            0,
            open_op.as_ptr(),
            uri.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

struct ChildPidSearch {
    host_pid: u32,
    found_pid: u32,
}

unsafe extern "system" fn find_distinct_child_pid(child: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam as *mut ChildPidSearch);
    let mut cpid: u32 = 0;
    GetWindowThreadProcessId(child, &mut cpid);
    if cpid != 0 && cpid != state.host_pid {
        state.found_pid = cpid;
        return FALSE; // Stop enumeration immediately
    }
    TRUE
}

pub unsafe fn get_window_class_name(hwnd: HWND) -> String {
    if hwnd == 0 {
        return String::new();
    }
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len > 0 {
        String::from_utf16_lossy(&buf[..len as usize])
    } else {
        String::new()
    }
}

/// Resolves executable filename (e.g. `winword.exe`) for `hwnd` using a cached `QueryFullProcessImageNameW`
/// pointer (zero `LoadLibraryW` per call), and unwraps `applicationframehost.exe` for UWP/Store windows.
pub unsafe fn get_hwnd_process_basename(hwnd: HWND) -> Option<String> {
    if hwnd == 0 {
        return None;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 {
        return None;
    }
    let base = query_pid_basename(pid)?;
    if base == "applicationframehost.exe" {
        let mut search = ChildPidSearch {
            host_pid: pid,
            found_pid: 0,
        };
        EnumChildWindows(
            hwnd,
            find_distinct_child_pid,
            &mut search as *mut ChildPidSearch as LPARAM,
        );
        if search.found_pid != 0 {
            if let Some(child_base) = query_pid_basename(search.found_pid) {
                return Some(child_base);
            }
        }
    }
    Some(base)
}

/// Computes primary caret / focus screen rectangle for popup positioning.
pub unsafe fn get_caret_anchor_point() -> POINT {
    let mut pt = POINT { x: 0, y: 0 };
    let fg = GetForegroundWindow();
    if fg != 0 {
        let tid = GetWindowThreadProcessId(fg, std::ptr::null_mut());
        let mut gui: GUITHREADINFO = std::mem::zeroed();
        gui.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(tid, &mut gui) != 0
            && gui.hwndCaret != 0
            && (gui.rcCaret.right > gui.rcCaret.left || gui.rcCaret.bottom > gui.rcCaret.top)
        {
            pt.x = gui.rcCaret.left;
            pt.y = gui.rcCaret.bottom + 4;
            ClientToScreen(gui.hwndCaret, &mut pt);
            return pt;
        }
    }
    GetCursorPos(&mut pt);
    pt.y += 18;
    pt
}
