use std::ffi::c_void;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use crate::types::*;
use crate::pdfium;

#[repr(C)]
pub struct IPreviewHandlerVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub SetWindow: unsafe extern "system" fn(*mut c_void, HWND, *const RECT) -> HRESULT,
    pub SetRect: unsafe extern "system" fn(*mut c_void, *const RECT) -> HRESULT,
    pub DoPreview: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    pub Unload: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    pub SetFocus: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    pub QueryFocus: unsafe extern "system" fn(*mut c_void, *mut HWND) -> HRESULT,
    pub TranslateAccelerator: unsafe extern "system" fn(*mut c_void, *const MSG) -> HRESULT,
}

#[repr(C)]
pub struct IOleWindowVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub GetWindow: unsafe extern "system" fn(*mut c_void, *mut HWND) -> HRESULT,
    pub ContextSensitiveHelp: unsafe extern "system" fn(*mut c_void, BOOL) -> HRESULT,
}

#[repr(C)]
pub struct IPreviewHandlerVisualsVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub SetBackgroundColor: unsafe extern "system" fn(*mut c_void, COLORREF) -> HRESULT,
    pub SetFont: unsafe extern "system" fn(*mut c_void, *const LOGFONTW) -> HRESULT,
    pub SetTextColor: unsafe extern "system" fn(*mut c_void, COLORREF) -> HRESULT,
}

use crate::thumbnail::{IInitializeWithFileVtbl, IInitializeWithStreamVtbl};

#[repr(C)]
pub struct XfaPreviewHandler {
    pub lpVtbl: *const IPreviewHandlerVtbl,
    pub lpVtblInitFile: *const IInitializeWithFileVtbl,
    pub lpVtblInitStream: *const IInitializeWithStreamVtbl,
    pub lpVtblOleWindow: *const IOleWindowVtbl,
    pub lpVtblVisuals: *const IPreviewHandlerVisualsVtbl,
    ref_count: AtomicU32,
    pub file_bytes: Vec<u8>,
    pub file_path: Option<PathBuf>,
    pub parent_hwnd: HWND,
    pub child_hwnd: HWND,
    pub rect: RECT,
    pub current_page: i32,
    pub total_pages: i32,
    pub cached_bmp: HBITMAP,
    pub bmp_w: u32,
    pub bmp_h: u32,
    pub is_xfa: bool,
    pub bg_color: COLORREF,
}

// Win32 external functions
extern "system" {
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dwExStyle: u32,
        lpClassName: *const u16,
        lpWindowName: *const u16,
        dwStyle: u32,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: *mut c_void,
        hInstance: *mut c_void,
        lpParam: *mut c_void,
    ) -> HWND;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn SetWindowPos(
        hwnd: HWND,
        hWndInsertAfter: HWND,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> BOOL;
    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> BOOL;
    fn SetFocus(hwnd: HWND) -> HWND;
    fn GetFocus() -> HWND;
    fn InvalidateRect(hwnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    fn GetClientRect(hwnd: HWND, lpRect: *mut RECT) -> BOOL;
    fn BeginPaint(hwnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
}

#[cfg(target_pointer_width = "64")]
extern "system" {
    fn SetWindowLongPtrW(hwnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: HWND, nIndex: i32) -> isize;
}

#[cfg(target_pointer_width = "32")]
extern "system" {
    #[link_name = "SetWindowLongW"]
    fn SetWindowLongPtrW(hwnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    #[link_name = "GetWindowLongW"]
    fn GetWindowLongPtrW(hwnd: HWND, nIndex: i32) -> isize;
}

extern "system" {
    fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
    fn StretchBlt(
        hdcDest: HDC,
        xDest: i32,
        yDest: i32,
        wDest: i32,
        hDest: i32,
        hdcSrc: HDC,
        xSrc: i32,
        ySrc: i32,
        wSrc: i32,
        hSrc: i32,
        rop: u32,
    ) -> BOOL;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: i32, lprc: *mut RECT, format: u32) -> i32;
    fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: i32,
    ) -> isize;
}

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32,
    style: u32,
    lpfnWndProc: unsafe extern "system" fn(HWND, u32, usize, isize) -> isize,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: *mut c_void,
    hIcon: *mut c_void,
    hCursor: *mut c_void,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: *mut c_void,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: BOOL,
    rcPaint: RECT,
    fRestore: BOOL,
    fIncUpdate: BOOL,
    rgbReserved: [u8; 32],
}

const GWLP_USERDATA: i32 = -21;
const WS_CHILD: u32 = 0x40000000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CLIPSIBLINGS: u32 = 0x04000000;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SW_SHOW: i32 = 5;
const SRCCOPY: u32 = 0x00CC0020;
const HALFTONE: i32 = 4;
const TRANSPARENT: i32 = 1;
const DT_CENTER: u32 = 0x00000001;
const DT_BOTTOM: u32 = 0x00000008;
const DT_SINGLELINE: u32 = 0x00000020;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_LBUTTONDBLCLK: u32 = 0x0203;

const VK_PRIOR: usize = 0x21; // Page Up
const VK_NEXT: usize = 0x22;  // Page Down
const VK_HOME: usize = 0x24;
const VK_END: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_DOWN: usize = 0x28;

const CLASS_NAME: [u16; 19] = [
    'X' as u16, 'f' as u16, 'a' as u16, 'P' as u16, 'r' as u16, 'e' as u16, 'v' as u16, 'i' as u16, 'e' as u16,
    'w' as u16, 'W' as u16, 'n' as u16, 'd' as u16, 'C' as u16, 'l' as u16, 'a' as u16, 's' as u16, 's' as u16, 0
];

static PREVIEW_VTBL: IPreviewHandlerVtbl = IPreviewHandlerVtbl {
    QueryInterface: prev_query_interface,
    AddRef: prev_add_ref,
    Release: prev_release,
    SetWindow: prev_set_window,
    SetRect: prev_set_rect,
    DoPreview: prev_do_preview,
    Unload: prev_unload,
    SetFocus: prev_set_focus,
    QueryFocus: prev_query_focus,
    TranslateAccelerator: prev_translate_accelerator,
};

static PREV_INIT_FILE_VTBL: IInitializeWithFileVtbl = IInitializeWithFileVtbl {
    QueryInterface: prev_init_file_query_interface,
    AddRef: prev_init_file_add_ref,
    Release: prev_init_file_release,
    Initialize: prev_init_file_initialize,
};

static PREV_INIT_STREAM_VTBL: IInitializeWithStreamVtbl = IInitializeWithStreamVtbl {
    QueryInterface: prev_init_stream_query_interface,
    AddRef: prev_init_stream_add_ref,
    Release: prev_init_stream_release,
    Initialize: prev_init_stream_initialize,
};

static OLE_WINDOW_VTBL: IOleWindowVtbl = IOleWindowVtbl {
    QueryInterface: ole_query_interface,
    AddRef: ole_add_ref,
    Release: ole_release,
    GetWindow: ole_get_window,
    ContextSensitiveHelp: ole_context_sensitive_help,
};

static VISUALS_VTBL: IPreviewHandlerVisualsVtbl = IPreviewHandlerVisualsVtbl {
    QueryInterface: visuals_query_interface,
    AddRef: visuals_add_ref,
    Release: visuals_release,
    SetBackgroundColor: visuals_set_bg_color,
    SetFont: visuals_set_font,
    SetTextColor: visuals_set_text_color,
};

impl XfaPreviewHandler {
    pub fn new() -> *mut XfaPreviewHandler {
        let obj = Box::new(XfaPreviewHandler {
            lpVtbl: &PREVIEW_VTBL,
            lpVtblInitFile: &PREV_INIT_FILE_VTBL,
            lpVtblInitStream: &PREV_INIT_STREAM_VTBL,
            lpVtblOleWindow: &OLE_WINDOW_VTBL,
            lpVtblVisuals: &VISUALS_VTBL,
            ref_count: AtomicU32::new(1),
            file_bytes: Vec::new(),
            file_path: None,
            parent_hwnd: std::ptr::null_mut(),
            child_hwnd: std::ptr::null_mut(),
            rect: RECT::default(),
            current_page: 0,
            total_pages: 1,
            cached_bmp: std::ptr::null_mut(),
            bmp_w: 0,
            bmp_h: 0,
            is_xfa: false,
            bg_color: 0x00302D2D, // RGB(45, 45, 48) BGR format
        });
        Box::into_raw(obj)
    }

    pub fn render_current(&mut self, max_w: u32, max_h: u32) {
        if self.file_bytes.is_empty() {
            return;
        }
        if !self.cached_bmp.is_null() {
            unsafe { DeleteObject(self.cached_bmp); }
            self.cached_bmp = std::ptr::null_mut();
        }

        // Render at high fidelity (up to 2x bounding box for crisp DPI)
        let render_w = max_w.max(600) * 2;
        let render_h = max_h.max(800) * 2;
        if let Ok(res) = pdfium::render_page_to_dib(None, &self.file_bytes, self.current_page, render_w, render_h) {
            self.cached_bmp = res.hbitmap;
            self.bmp_w = res.width;
            self.bmp_h = res.height;
            self.total_pages = res.page_count;
            self.is_xfa = res.is_xfa;
        }
    }
}

unsafe extern "system" fn prev_query_interface(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = std::ptr::null_mut();

    let iid = &*riid;
    let obj = this as *mut XfaPreviewHandler;

    if *iid == IID_IUNKNOWN || *iid == IID_IPREVIEWHANDLER {
        *ppv = this;
    } else if *iid == IID_IINITIALIZEWITHFILE {
        *ppv = (this as *mut u8).add(std::mem::size_of::<usize>()) as *mut c_void;
    } else if *iid == IID_IINITIALIZEWITHSTREAM {
        *ppv = (this as *mut u8).add(std::mem::size_of::<usize>() * 2) as *mut c_void;
    } else if *iid == IID_IOLEWINDOW {
        *ppv = (this as *mut u8).add(std::mem::size_of::<usize>() * 3) as *mut c_void;
    } else if *iid == IID_IPREVIEWHANDLERVISUALS {
        *ppv = (this as *mut u8).add(std::mem::size_of::<usize>() * 4) as *mut c_void;
    } else {
        return E_NOINTERFACE;
    }

    (*obj).ref_count.fetch_add(1, Ordering::SeqCst);
    S_OK
}

unsafe extern "system" fn prev_add_ref(this: *mut c_void) -> u32 {
    let obj = this as *mut XfaPreviewHandler;
    (*obj).ref_count.fetch_add(1, Ordering::SeqCst) + 1
}

unsafe extern "system" fn prev_release(this: *mut c_void) -> u32 {
    let obj = this as *mut XfaPreviewHandler;
    let prev = (*obj).ref_count.fetch_sub(1, Ordering::SeqCst);
    if prev == 1 {
        let mut b = Box::from_raw(obj);
        if !b.cached_bmp.is_null() {
            DeleteObject(b.cached_bmp);
            b.cached_bmp = std::ptr::null_mut();
        }
        if !b.child_hwnd.is_null() {
            DestroyWindow(b.child_hwnd);
            b.child_hwnd = std::ptr::null_mut();
        }
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn prev_set_window(
    this: *mut c_void,
    hwnd: HWND,
    prc: *const RECT,
) -> HRESULT {
    let obj = &mut *(this as *mut XfaPreviewHandler);
    obj.parent_hwnd = hwnd;
    if !prc.is_null() {
        obj.rect = *prc;
    }
    S_OK
}

unsafe extern "system" fn prev_set_rect(this: *mut c_void, prc: *const RECT) -> HRESULT {
    if prc.is_null() {
        return E_INVALIDARG;
    }
    let obj = &mut *(this as *mut XfaPreviewHandler);
    obj.rect = *prc;
    if !obj.child_hwnd.is_null() {
        let w = obj.rect.right - obj.rect.left;
        let h = obj.rect.bottom - obj.rect.top;
        SetWindowPos(obj.child_hwnd, std::ptr::null_mut(), obj.rect.left, obj.rect.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
        InvalidateRect(obj.child_hwnd, std::ptr::null(), TRUE);
    }
    S_OK
}

unsafe extern "system" fn prev_do_preview(this: *mut c_void) -> HRESULT {
    let obj = &mut *(this as *mut XfaPreviewHandler);
    if obj.parent_hwnd.is_null() {
        return E_FAIL;
    }

    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 3, // CS_HREDRAW | CS_VREDRAW
        lpfnWndProc: preview_wnd_proc,
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: std::ptr::null_mut(),
        hIcon: std::ptr::null_mut(),
        hCursor: std::ptr::null_mut(),
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: CLASS_NAME.as_ptr(),
        hIconSm: std::ptr::null_mut(),
    };
    RegisterClassExW(&wc);

    let w = (obj.rect.right - obj.rect.left).max(50);
    let h = (obj.rect.bottom - obj.rect.top).max(50);

    obj.render_current(w as u32, h as u32);

    let hwnd = CreateWindowExW(
        0,
        CLASS_NAME.as_ptr(),
        std::ptr::null(),
        WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
        obj.rect.left,
        obj.rect.top,
        w,
        h,
        obj.parent_hwnd,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        this,
    );

    if hwnd.is_null() {
        return E_FAIL;
    }

    obj.child_hwnd = hwnd;
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, this as isize);
    ShowWindow(hwnd, SW_SHOW);
    InvalidateRect(hwnd, std::ptr::null(), TRUE);
    S_OK
}

unsafe extern "system" fn prev_unload(this: *mut c_void) -> HRESULT {
    let obj = &mut *(this as *mut XfaPreviewHandler);
    if !obj.child_hwnd.is_null() {
        DestroyWindow(obj.child_hwnd);
        obj.child_hwnd = std::ptr::null_mut();
    }
    if !obj.cached_bmp.is_null() {
        DeleteObject(obj.cached_bmp);
        obj.cached_bmp = std::ptr::null_mut();
    }
    S_OK
}

unsafe extern "system" fn prev_set_focus(this: *mut c_void) -> HRESULT {
    let obj = &*(this as *mut XfaPreviewHandler);
    if !obj.child_hwnd.is_null() {
        SetFocus(obj.child_hwnd);
        S_OK
    } else {
        S_FALSE
    }
}

unsafe extern "system" fn prev_query_focus(this: *mut c_void, phwnd: *mut HWND) -> HRESULT {
    if phwnd.is_null() {
        return E_POINTER;
    }
    *phwnd = GetFocus();
    S_OK
}

unsafe extern "system" fn prev_translate_accelerator(_this: *mut c_void, _pmsg: *const MSG) -> HRESULT {
    S_FALSE
}

// Window Procedure for Preview Window
unsafe extern "system" fn preview_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut XfaPreviewHandler;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let obj = &mut *ptr;

    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut client_rc = RECT::default();
            GetClientRect(hwnd, &mut client_rc);

            let bg_brush = CreateSolidBrush(obj.bg_color);
            FillRect(hdc, &client_rc, bg_brush);
            DeleteObject(bg_brush as HGDIOBJ);

            if !obj.cached_bmp.is_null() && obj.bmp_w > 0 && obj.bmp_h > 0 {
                let mem_dc = CreateCompatibleDC(hdc);
                let old_bmp = SelectObject(mem_dc, obj.cached_bmp as HGDIOBJ);

                let cw = (client_rc.right - client_rc.left - 24).max(10);
                let ch = (client_rc.bottom - client_rc.top - 40).max(10);

                let aspect = obj.bmp_w as f64 / obj.bmp_h as f64;
                let (dst_w, dst_h) = if (cw as f64 / ch as f64) > aspect {
                    let h = ch;
                    let w = (h as f64 * aspect).round() as i32;
                    (w, h)
                } else {
                    let w = cw;
                    let h = (w as f64 / aspect).round() as i32;
                    (w, h)
                };

                let dst_x = (client_rc.right - client_rc.left - dst_w) / 2;
                let dst_y = ((client_rc.bottom - client_rc.top - dst_h - 20) / 2).max(10);

                // Draw drop shadow
                let shadow_rc = RECT {
                    left: dst_x + 4,
                    top: dst_y + 4,
                    right: dst_x + dst_w + 4,
                    bottom: dst_y + dst_h + 4,
                };
                let shadow_brush = CreateSolidBrush(0x00151515);
                FillRect(hdc, &shadow_rc, shadow_brush);
                DeleteObject(shadow_brush as HGDIOBJ);

                // Draw page frame
                let frame_rc = RECT {
                    left: dst_x - 1,
                    top: dst_y - 1,
                    right: dst_x + dst_w + 1,
                    bottom: dst_y + dst_h + 1,
                };
                let frame_brush = CreateSolidBrush(0x00606060);
                FillRect(hdc, &frame_rc, frame_brush);
                DeleteObject(frame_brush as HGDIOBJ);

                SetStretchBltMode(hdc, HALFTONE);
                StretchBlt(
                    hdc,
                    dst_x,
                    dst_y,
                    dst_w,
                    dst_h,
                    mem_dc,
                    0,
                    0,
                    obj.bmp_w as i32,
                    obj.bmp_h as i32,
                    SRCCOPY,
                );

                SelectObject(mem_dc, old_bmp);
                DeleteDC(mem_dc);

                // Bottom status text: page count & format
                let mut text_rc = RECT {
                    left: 0,
                    top: client_rc.bottom - 22,
                    right: client_rc.right,
                    bottom: client_rc.bottom - 2,
                };
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, 0x00D0D0D0);

                let badge = if obj.is_xfa { "[XFA Form]" } else { "[PDF]" };
                let msg_str = format!("{} Page {} / {}  (Double-click to open full viewer)", badge, obj.current_page + 1, obj.total_pages);
                let wide_msg: Vec<u16> = msg_str.encode_utf16().chain(Some(0)).collect();
                DrawTextW(hdc, wide_msg.as_ptr(), -1, &mut text_rc, DT_CENTER | DT_SINGLELINE | DT_BOTTOM);
            }

            EndPaint(hwnd, &ps);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as i16) as i32;
            if delta < 0 && obj.current_page < obj.total_pages - 1 {
                obj.current_page += 1;
                obj.render_current(0, 0);
                InvalidateRect(hwnd, std::ptr::null(), TRUE);
            } else if delta > 0 && obj.current_page > 0 {
                obj.current_page -= 1;
                obj.render_current(0, 0);
                InvalidateRect(hwnd, std::ptr::null(), TRUE);
            }
            0
        }
        WM_KEYDOWN => {
            match wparam {
                VK_NEXT | VK_DOWN => {
                    if obj.current_page < obj.total_pages - 1 {
                        obj.current_page += 1;
                        obj.render_current(0, 0);
                        InvalidateRect(hwnd, std::ptr::null(), TRUE);
                    }
                }
                VK_PRIOR | VK_UP => {
                    if obj.current_page > 0 {
                        obj.current_page -= 1;
                        obj.render_current(0, 0);
                        InvalidateRect(hwnd, std::ptr::null(), TRUE);
                    }
                }
                VK_HOME => {
                    if obj.current_page != 0 {
                        obj.current_page = 0;
                        obj.render_current(0, 0);
                        InvalidateRect(hwnd, std::ptr::null(), TRUE);
                    }
                }
                VK_END => {
                    if obj.current_page != obj.total_pages - 1 {
                        obj.current_page = obj.total_pages - 1;
                        obj.render_current(0, 0);
                        InvalidateRect(hwnd, std::ptr::null(), TRUE);
                    }
                }
                _ => {}
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            // Open full viewer on double click!
            if let Some(path) = &obj.file_path {
                let viewer_path = r"c:\Users\Administrator\Downloads\Documents\XfaShell\dist\XfaViewer\XfaViewer.exe";
                let viewer_w: Vec<u16> = viewer_path.encode_utf16().chain(Some(0)).collect();
                let param_w: Vec<u16> = format!("\"{}\"", path.to_string_lossy()).encode_utf16().chain(Some(0)).collect();
                let op_w: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
                ShellExecuteW(
                    std::ptr::null_mut(),
                    op_w.as_ptr(),
                    viewer_w.as_ptr(),
                    param_w.as_ptr(),
                    std::ptr::null(),
                    SW_SHOW,
                );
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// IOleWindow implementation
unsafe extern "system" fn ole_query_interface(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut c_void;
    prev_query_interface(base, riid, ppv)
}

unsafe extern "system" fn ole_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut c_void;
    prev_add_ref(base)
}

unsafe extern "system" fn ole_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut c_void;
    prev_release(base)
}

unsafe extern "system" fn ole_get_window(this: *mut c_void, phwnd: *mut HWND) -> HRESULT {
    if phwnd.is_null() {
        return E_POINTER;
    }
    let obj = &*((this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut XfaPreviewHandler);
    *phwnd = obj.child_hwnd;
    S_OK
}

unsafe extern "system" fn ole_context_sensitive_help(_this: *mut c_void, _f_enter_mode: BOOL) -> HRESULT {
    E_NOTIMPL
}

// IPreviewHandlerVisuals implementation
unsafe extern "system" fn visuals_query_interface(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut c_void;
    prev_query_interface(base, riid, ppv)
}

unsafe extern "system" fn visuals_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut c_void;
    prev_add_ref(base)
}

unsafe extern "system" fn visuals_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut c_void;
    prev_release(base)
}

unsafe extern "system" fn visuals_set_bg_color(this: *mut c_void, color: COLORREF) -> HRESULT {
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut XfaPreviewHandler);
    obj.bg_color = color;
    if !obj.child_hwnd.is_null() {
        InvalidateRect(obj.child_hwnd, std::ptr::null(), TRUE);
    }
    S_OK
}

unsafe extern "system" fn visuals_set_font(_this: *mut c_void, _plf: *const LOGFONTW) -> HRESULT {
    S_OK
}

unsafe extern "system" fn visuals_set_text_color(_this: *mut c_void, _color: COLORREF) -> HRESULT {
    S_OK
}

// IInitializeWithFile implementation
unsafe extern "system" fn prev_init_file_query_interface(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut c_void;
    prev_query_interface(base, riid, ppv)
}

unsafe extern "system" fn prev_init_file_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut c_void;
    prev_add_ref(base)
}

unsafe extern "system" fn prev_init_file_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut c_void;
    prev_release(base)
}

unsafe extern "system" fn prev_init_file_initialize(
    this: *mut c_void,
    psz_file_path: *const u16,
    _grf_mode: u32,
) -> HRESULT {
    if psz_file_path.is_null() {
        return E_INVALIDARG;
    }
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut XfaPreviewHandler);

    let mut len = 0;
    while *psz_file_path.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(psz_file_path, len);
    let os_str = std::ffi::OsString::from_wide(slice);
    let path = PathBuf::from(os_str);

    match std::fs::read(&path) {
        Ok(data) => {
            obj.file_bytes = data;
            obj.file_path = Some(path);
            S_OK
        }
        Err(_) => E_FAIL,
    }
}

// IInitializeWithStream implementation
unsafe extern "system" fn prev_init_stream_query_interface(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut c_void;
    prev_query_interface(base, riid, ppv)
}

unsafe extern "system" fn prev_init_stream_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut c_void;
    prev_add_ref(base)
}

unsafe extern "system" fn prev_init_stream_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut c_void;
    prev_release(base)
}

unsafe extern "system" fn prev_init_stream_initialize(
    this: *mut c_void,
    p_stream: *mut IStream,
    _grf_mode: u32,
) -> HRESULT {
    if p_stream.is_null() {
        return E_INVALIDARG;
    }
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut XfaPreviewHandler);

    let mut buf = vec![0u8; 65536];
    let mut total = Vec::new();
    let stream_vtbl = &*(*p_stream).vtbl;

    loop {
        let mut read_bytes = 0u32;
        let hr = (stream_vtbl.Read)(p_stream as *mut c_void, buf.as_mut_ptr(), buf.len() as u32, &mut read_bytes);
        if hr < 0 {
            return E_FAIL;
        }
        if read_bytes == 0 {
            break;
        }
        total.extend_from_slice(&buf[..read_bytes as usize]);
    }

    obj.file_bytes = total;
    S_OK
}
