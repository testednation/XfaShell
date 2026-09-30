use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, Once};
use crate::types::*;

#[repr(C)]
pub struct FPDF_LIBRARY_CONFIG {
    version: i32,
    m_pUserFontPaths: *mut c_void,
    m_pIsolate: *mut c_void,
    m_v8EmbedderSlot: u32,
    m_pPlatform: *mut c_void,
}

#[repr(C)]
pub struct IPDF_JSPLATFORM {
    version: i32,
    pad: [*mut c_void; 12],
}

#[repr(C)]
pub struct FPDF_FORMFILLINFO {
    version: i32,
    release: *mut c_void,
    ffi_invalidate: *mut c_void,
    ffi_output_selected_rect: *mut c_void,
    ffi_set_cursor: *mut c_void,
    ffi_set_timer: *mut c_void,
    ffi_kill_timer: *mut c_void,
    ffi_get_local_time: *mut c_void,
    ffi_on_change: *mut c_void,
    ffi_get_page: *mut c_void,
    ffi_get_current_page: *mut c_void,
    ffi_get_rotation: *mut c_void,
    ffi_execute_named_action: *mut c_void,
    ffi_set_text_field_focus: *mut c_void,
    ffi_do_uri_action: *mut c_void,
    ffi_do_goto_action: *mut c_void,
    m_pJsPlatform: *mut IPDF_JSPLATFORM,
    xfa_disabled: i32,
    extra: [*mut c_void; 17],
}

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32,
    biWidth: i32,
    biHeight: i32,
    biPlanes: u16,
    biBitCount: u16,
    biCompression: u32,
    biSizeImage: u32,
    biXPelsPerMeter: i32,
    biYPelsPerMeter: i32,
    biClrUsed: u32,
    biClrImportant: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [u32; 1],
}

extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
    fn CreateDIBSection(
        hdc: HDC,
        pbmi: *const BITMAPINFO,
        usage: u32,
        ppvBits: *mut *mut c_void,
        hSection: *mut c_void,
        offset: u32,
    ) -> HBITMAP;
}

pub struct PdfiumApi {
    pub FPDF_InitLibraryWithConfig: unsafe extern "C" fn(*const FPDF_LIBRARY_CONFIG),
    pub FPDF_LoadMemDocument: unsafe extern "C" fn(*const c_void, i32, *const u8) -> *mut c_void,
    pub FPDF_CloseDocument: unsafe extern "C" fn(*mut c_void),
    pub FPDF_GetFormType: unsafe extern "C" fn(*mut c_void) -> i32,
    pub FPDF_LoadXFA: unsafe extern "C" fn(*mut c_void) -> i32,
    pub FPDFDOC_InitFormFillEnvironment: unsafe extern "C" fn(*mut c_void, *mut FPDF_FORMFILLINFO) -> *mut c_void,
    pub FPDFDOC_ExitFormFillEnvironment: unsafe extern "C" fn(*mut c_void),
    pub FPDF_GetPageCount: unsafe extern "C" fn(*mut c_void) -> i32,
    pub FPDF_LoadPage: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void,
    pub FPDF_ClosePage: unsafe extern "C" fn(*mut c_void),
    pub FPDF_GetPageWidth: unsafe extern "C" fn(*mut c_void) -> f64,
    pub FPDF_GetPageHeight: unsafe extern "C" fn(*mut c_void) -> f64,
    pub FPDFBitmap_Create: unsafe extern "C" fn(i32, i32, i32) -> *mut c_void,
    pub FPDFBitmap_FillRect: unsafe extern "C" fn(*mut c_void, i32, i32, i32, i32, u32),
    pub FPDF_RenderPageBitmap: unsafe extern "C" fn(*mut c_void, *mut c_void, i32, i32, i32, i32, i32, i32),
    pub FPDF_FFLDraw: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, i32, i32, i32, i32, i32, i32),
    pub FPDFBitmap_GetBuffer: unsafe extern "C" fn(*mut c_void) -> *const u8,
    pub FPDFBitmap_GetStride: unsafe extern "C" fn(*mut c_void) -> i32,
    pub FPDFBitmap_Destroy: unsafe extern "C" fn(*mut c_void),
    pub FORM_OnAfterLoadPage: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub FORM_DoDocumentJSAction: unsafe extern "C" fn(*mut c_void),
    pub FORM_DoDocumentOpenAction: unsafe extern "C" fn(*mut c_void),
}

static mut API: Option<PdfiumApi> = None;
static INIT_ONCE: Once = Once::new();
static RENDER_LOCK: Mutex<()> = Mutex::new(());

pub fn get_api(module_path: Option<&Path>) -> Result<&'static PdfiumApi, String> {
    INIT_ONCE.call_once(|| {
        let mut dll_path = None;
        if let Some(mp) = module_path {
            if let Some(parent) = mp.parent() {
                let candidate = parent.join("pdfium.dll");
                if candidate.exists() {
                    dll_path = Some(candidate);
                }
            }
        }
        if dll_path.is_none() {
            // fallback to documents / XfaShell
            let candidate = PathBuf::from(r"c:\Users\Administrator\Downloads\Documents\XfaShell\pdfium.dll");
            if candidate.exists() {
                dll_path = Some(candidate);
            }
        }

        let target_path = dll_path.unwrap_or_else(|| PathBuf::from("pdfium.dll"));
        let wide: Vec<u16> = target_path.as_os_str().encode_wide().chain(Some(0)).collect();
        let hmodule = unsafe { LoadLibraryW(wide.as_ptr()) };
        if hmodule.is_null() {
            return;
        }

        unsafe {
            macro_rules! load_sym {
                ($name:ident) => {{
                    let cname = concat!(stringify!($name), "\0");
                    let proc = GetProcAddress(hmodule, cname.as_ptr());
                    if proc.is_null() {
                        return;
                    }
                    std::mem::transmute(proc)
                }};
            }

            let api = PdfiumApi {
                FPDF_InitLibraryWithConfig: load_sym!(FPDF_InitLibraryWithConfig),
                FPDF_LoadMemDocument: load_sym!(FPDF_LoadMemDocument),
                FPDF_CloseDocument: load_sym!(FPDF_CloseDocument),
                FPDF_GetFormType: load_sym!(FPDF_GetFormType),
                FPDF_LoadXFA: load_sym!(FPDF_LoadXFA),
                FPDFDOC_InitFormFillEnvironment: load_sym!(FPDFDOC_InitFormFillEnvironment),
                FPDFDOC_ExitFormFillEnvironment: load_sym!(FPDFDOC_ExitFormFillEnvironment),
                FPDF_GetPageCount: load_sym!(FPDF_GetPageCount),
                FPDF_LoadPage: load_sym!(FPDF_LoadPage),
                FPDF_ClosePage: load_sym!(FPDF_ClosePage),
                FPDF_GetPageWidth: load_sym!(FPDF_GetPageWidth),
                FPDF_GetPageHeight: load_sym!(FPDF_GetPageHeight),
                FPDFBitmap_Create: load_sym!(FPDFBitmap_Create),
                FPDFBitmap_FillRect: load_sym!(FPDFBitmap_FillRect),
                FPDF_RenderPageBitmap: load_sym!(FPDF_RenderPageBitmap),
                FPDF_FFLDraw: load_sym!(FPDF_FFLDraw),
                FPDFBitmap_GetBuffer: load_sym!(FPDFBitmap_GetBuffer),
                FPDFBitmap_GetStride: load_sym!(FPDFBitmap_GetStride),
                FPDFBitmap_Destroy: load_sym!(FPDFBitmap_Destroy),
                FORM_OnAfterLoadPage: load_sym!(FORM_OnAfterLoadPage),
                FORM_DoDocumentJSAction: load_sym!(FORM_DoDocumentJSAction),
                FORM_DoDocumentOpenAction: load_sym!(FORM_DoDocumentOpenAction),
            };

            let cfg = FPDF_LIBRARY_CONFIG {
                version: 2,
                m_pUserFontPaths: std::ptr::null_mut(),
                m_pIsolate: std::ptr::null_mut(),
                m_v8EmbedderSlot: 0,
                m_pPlatform: std::ptr::null_mut(),
            };
            (api.FPDF_InitLibraryWithConfig)(&cfg);
            API = Some(api);
        }
    });

    unsafe {
        match &API {
            Some(api) => Ok(api),
            None => Err("Failed to load or initialize pdfium.dll".to_string()),
        }
    }
}

pub struct RenderResult {
    pub hbitmap: HBITMAP,
    pub width: u32,
    pub height: u32,
    pub page_count: i32,
    pub is_xfa: bool,
}

pub fn render_page_to_dib(
    module_path: Option<&Path>,
    pdf_bytes: &[u8],
    page_index: i32,
    max_w: u32,
    max_h: u32,
) -> Result<RenderResult, String> {
    let _lock = RENDER_LOCK.lock().map_err(|e| e.to_string())?;
    let api = get_api(module_path)?;

    unsafe {
        let doc = (api.FPDF_LoadMemDocument)(
            pdf_bytes.as_ptr() as *const c_void,
            pdf_bytes.len() as i32,
            std::ptr::null(),
        );
        if doc.is_null() {
            return Err("FPDF_LoadMemDocument failed".to_string());
        }

        let form_type = (api.FPDF_GetFormType)(doc);
        let has_xfa_sig = pdf_bytes.windows(4).any(|w| w == b"/XFA") || pdf_bytes.windows(9).any(|w| w == b"<template");
        let is_xfa = form_type == 2 || form_type == 3 || has_xfa_sig;

        let mut js_plat = IPDF_JSPLATFORM {
            version: 1,
            pad: [std::ptr::null_mut(); 12],
        };
        let mut form_fill_info = FPDF_FORMFILLINFO {
            version: 2,
            release: std::ptr::null_mut(),
            ffi_invalidate: std::ptr::null_mut(),
            ffi_output_selected_rect: std::ptr::null_mut(),
            ffi_set_cursor: std::ptr::null_mut(),
            ffi_set_timer: std::ptr::null_mut(),
            ffi_kill_timer: std::ptr::null_mut(),
            ffi_get_local_time: std::ptr::null_mut(),
            ffi_on_change: std::ptr::null_mut(),
            ffi_get_page: std::ptr::null_mut(),
            ffi_get_current_page: std::ptr::null_mut(),
            ffi_get_rotation: std::ptr::null_mut(),
            ffi_execute_named_action: std::ptr::null_mut(),
            ffi_set_text_field_focus: std::ptr::null_mut(),
            ffi_do_uri_action: std::ptr::null_mut(),
            ffi_do_goto_action: std::ptr::null_mut(),
            m_pJsPlatform: &mut js_plat,
            xfa_disabled: 0,
            extra: [std::ptr::null_mut(); 17],
        };

        let form = (api.FPDFDOC_InitFormFillEnvironment)(doc, &mut form_fill_info);

        if is_xfa {
            (api.FPDF_LoadXFA)(doc);
        }

        if !form.is_null() {
            (api.FORM_DoDocumentJSAction)(form);
            (api.FORM_DoDocumentOpenAction)(form);
        }

        let total_pages = (api.FPDF_GetPageCount)(doc).max(1);
        let actual_page_idx = page_index.clamp(0, total_pages - 1);

        let page = (api.FPDF_LoadPage)(doc, actual_page_idx);
        if page.is_null() {
            if !form.is_null() {
                (api.FPDFDOC_ExitFormFillEnvironment)(form);
            }
            (api.FPDF_CloseDocument)(doc);
            return Err("Failed to load page".to_string());
        }

        let pw = (api.FPDF_GetPageWidth)(page);
        let ph = (api.FPDF_GetPageHeight)(page);

        let scale = if max_w > 0 && max_h > 0 {
            (max_w as f64 / pw).min(max_h as f64 / ph)
        } else if max_w > 0 {
            max_w as f64 / pw
        } else if max_h > 0 {
            max_h as f64 / ph
        } else {
            1.0
        };

        let render_w = (pw * scale).round().max(1.0) as i32;
        let render_h = (ph * scale).round().max(1.0) as i32;

        if !form.is_null() {
            (api.FORM_OnAfterLoadPage)(page, form);
        }

        let fpdf_bmp = (api.FPDFBitmap_Create)(render_w, render_h, 0);
        (api.FPDFBitmap_FillRect)(fpdf_bmp, 0, 0, render_w, render_h, 0xFFFFFFFF);

        // Render page base
        (api.FPDF_RenderPageBitmap)(fpdf_bmp, page, 0, 0, render_w, render_h, 0, 0);

        // Render XFA / form fields
        if !form.is_null() {
            (api.FPDF_FFLDraw)(form, fpdf_bmp, page, 0, 0, render_w, render_h, 0, 0);
        }

        let fpdf_stride = (api.FPDFBitmap_GetStride)(fpdf_bmp);
        let fpdf_buf = (api.FPDFBitmap_GetBuffer)(fpdf_bmp);

        // Create Windows 32-bit DIBSection
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = render_w;
        bmi.bmiHeader.biHeight = -render_h; // Negative for top-down image
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = 0; // BI_RGB

        let mut dib_bits: *mut c_void = std::ptr::null_mut();
        let hbitmap = CreateDIBSection(
            std::ptr::null_mut(),
            &bmi,
            0,
            &mut dib_bits,
            std::ptr::null_mut(),
            0,
        );

        if !hbitmap.is_null() && !dib_bits.is_null() {
            let row_bytes = (render_w * 4) as usize;
            let src_stride = fpdf_stride as usize;
            let dst_stride = row_bytes;

            for y in 0..(render_h as usize) {
                let src_row = fpdf_buf.add(y * src_stride);
                let dst_row = (dib_bits as *mut u8).add(y * dst_stride);
                std::ptr::copy_nonoverlapping(src_row, dst_row, row_bytes);
            }
        }

        (api.FPDFBitmap_Destroy)(fpdf_bmp);
        (api.FPDF_ClosePage)(page);

        if !form.is_null() {
            (api.FPDFDOC_ExitFormFillEnvironment)(form);
        }
        (api.FPDF_CloseDocument)(doc);

        if hbitmap.is_null() {
            Err("CreateDIBSection failed".to_string())
        } else {
            Ok(RenderResult {
                hbitmap,
                width: render_w as u32,
                height: render_h as u32,
                page_count: total_pages,
                is_xfa,
            })
        }
    }
}
