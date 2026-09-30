use std::ffi::c_void;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use crate::types::*;
use crate::pdfium;

#[repr(C)]
pub struct IThumbnailProviderVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub GetThumbnail: unsafe extern "system" fn(*mut c_void, u32, *mut HBITMAP, *mut u32) -> HRESULT,
}

#[repr(C)]
pub struct IInitializeWithFileVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Initialize: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> HRESULT,
}

#[repr(C)]
pub struct IInitializeWithStreamVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Initialize: unsafe extern "system" fn(*mut c_void, *mut IStream, u32) -> HRESULT,
}

#[repr(C)]
pub struct IPersistFileVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub GetClassID: unsafe extern "system" fn(*mut c_void, *mut GUID) -> HRESULT,
    pub IsDirty: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    pub Load: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> HRESULT,
    pub Save: unsafe extern "system" fn(*mut c_void, *const u16, BOOL) -> HRESULT,
    pub SaveCompleted: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    pub GetCurFile: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> HRESULT,
}

#[repr(C)]
pub struct IExtractImageVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub GetLocation: unsafe extern "system" fn(
        *mut c_void,
        *mut u16,
        u32,
        *mut u32,
        *const SIZE,
        u32,
        *mut u32,
    ) -> HRESULT,
    pub Extract: unsafe extern "system" fn(*mut c_void, *mut HBITMAP) -> HRESULT,
}

#[repr(C)]
pub struct XfaThumbnailProvider {
    pub lpVtbl: *const IThumbnailProviderVtbl,
    pub lpVtblInitFile: *const IInitializeWithFileVtbl,
    pub lpVtblInitStream: *const IInitializeWithStreamVtbl,
    pub lpVtblPersistFile: *const IPersistFileVtbl,
    pub lpVtblExtractImage: *const IExtractImageVtbl,
    ref_count: AtomicU32,
    pub file_bytes: Vec<u8>,
    pub extract_size: SIZE,
}

static THUMBNAIL_VTBL: IThumbnailProviderVtbl = IThumbnailProviderVtbl {
    QueryInterface: thumb_query_interface,
    AddRef: thumb_add_ref,
    Release: thumb_release,
    GetThumbnail: thumb_get_thumbnail,
};

static INIT_FILE_VTBL: IInitializeWithFileVtbl = IInitializeWithFileVtbl {
    QueryInterface: init_file_query_interface,
    AddRef: init_file_add_ref,
    Release: init_file_release,
    Initialize: init_file_initialize,
};

static INIT_STREAM_VTBL: IInitializeWithStreamVtbl = IInitializeWithStreamVtbl {
    QueryInterface: init_stream_query_interface,
    AddRef: init_stream_add_ref,
    Release: init_stream_release,
    Initialize: init_stream_initialize,
};

static PERSIST_FILE_VTBL: IPersistFileVtbl = IPersistFileVtbl {
    QueryInterface: persist_query_interface,
    AddRef: persist_add_ref,
    Release: persist_release,
    GetClassID: persist_get_class_id,
    IsDirty: persist_is_dirty,
    Load: persist_load,
    Save: persist_save,
    SaveCompleted: persist_save_completed,
    GetCurFile: persist_get_cur_file,
};

static EXTRACT_IMAGE_VTBL: IExtractImageVtbl = IExtractImageVtbl {
    QueryInterface: extract_query_interface,
    AddRef: extract_add_ref,
    Release: extract_release,
    GetLocation: extract_get_location,
    Extract: extract_extract,
};

impl XfaThumbnailProvider {
    pub fn new() -> *mut XfaThumbnailProvider {
        let obj = Box::new(XfaThumbnailProvider {
            lpVtbl: &THUMBNAIL_VTBL,
            lpVtblInitFile: &INIT_FILE_VTBL,
            lpVtblInitStream: &INIT_STREAM_VTBL,
            lpVtblPersistFile: &PERSIST_FILE_VTBL,
            lpVtblExtractImage: &EXTRACT_IMAGE_VTBL,
            ref_count: AtomicU32::new(1),
            file_bytes: Vec::new(),
            extract_size: SIZE { cx: 120, cy: 120 },
        });
        Box::into_raw(obj)
    }
}

unsafe extern "system" fn thumb_query_interface(
    this: *mut c_void,
    riid: *const GUID,
    ppv_object: *mut *mut c_void,
) -> HRESULT {
    if ppv_object.is_null() {
        return E_POINTER;
    }
    *ppv_object = std::ptr::null_mut();

    let iid = &*riid;
    let obj = this as *mut XfaThumbnailProvider;

    if *iid == IID_IUNKNOWN || *iid == IID_ITHUMBNAILPROVIDER {
        *ppv_object = this;
    } else if *iid == IID_IINITIALIZEWITHFILE {
        *ppv_object = (this as *mut u8).add(std::mem::size_of::<usize>()) as *mut c_void;
    } else if *iid == IID_IINITIALIZEWITHSTREAM {
        *ppv_object = (this as *mut u8).add(std::mem::size_of::<usize>() * 2) as *mut c_void;
    } else if *iid == IID_IPERSISTFILE {
        *ppv_object = (this as *mut u8).add(std::mem::size_of::<usize>() * 3) as *mut c_void;
    } else if *iid == IID_IEXTRACTIMAGE {
        *ppv_object = (this as *mut u8).add(std::mem::size_of::<usize>() * 4) as *mut c_void;
    } else {
        return E_NOINTERFACE;
    }

    (*obj).ref_count.fetch_add(1, Ordering::SeqCst);
    S_OK
}

unsafe extern "system" fn thumb_add_ref(this: *mut c_void) -> u32 {
    let obj = this as *mut XfaThumbnailProvider;
    (*obj).ref_count.fetch_add(1, Ordering::SeqCst) + 1
}

unsafe extern "system" fn thumb_release(this: *mut c_void) -> u32 {
    let obj = this as *mut XfaThumbnailProvider;
    let prev = (*obj).ref_count.fetch_sub(1, Ordering::SeqCst);
    if prev == 1 {
        let _ = Box::from_raw(obj);
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn thumb_get_thumbnail(
    this: *mut c_void,
    cx: u32,
    phbmp: *mut HBITMAP,
    pdw_alpha: *mut u32,
) -> HRESULT {
    if phbmp.is_null() || pdw_alpha.is_null() {
        return E_POINTER;
    }
    *phbmp = std::ptr::null_mut();
    *pdw_alpha = 0;

    let obj = &*(this as *mut XfaThumbnailProvider);
    if obj.file_bytes.is_empty() {
        return E_FAIL;
    }

    let target_size = if cx == 0 { 256 } else { cx };
    match pdfium::render_page_to_dib(None, &obj.file_bytes, 0, target_size, target_size) {
        Ok(res) => {
            *phbmp = res.hbitmap;
            *pdw_alpha = 1; // WTSAT_RGB
            S_OK
        }
        Err(_) => E_FAIL,
    }
}

// IInitializeWithFile implementation
unsafe extern "system" fn init_file_query_interface(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut c_void;
    thumb_query_interface(base, riid, ppv)
}

unsafe extern "system" fn init_file_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut c_void;
    thumb_add_ref(base)
}

unsafe extern "system" fn init_file_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut c_void;
    thumb_release(base)
}

unsafe extern "system" fn init_file_initialize(
    this: *mut c_void,
    psz_file_path: *const u16,
    _grf_mode: u32,
) -> HRESULT {
    if psz_file_path.is_null() {
        return E_INVALIDARG;
    }
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>()) as *mut XfaThumbnailProvider);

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
            S_OK
        }
        Err(_) => E_FAIL,
    }
}

// IInitializeWithStream implementation
unsafe extern "system" fn init_stream_query_interface(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut c_void;
    thumb_query_interface(base, riid, ppv)
}

unsafe extern "system" fn init_stream_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut c_void;
    thumb_add_ref(base)
}

unsafe extern "system" fn init_stream_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut c_void;
    thumb_release(base)
}

unsafe extern "system" fn init_stream_initialize(
    this: *mut c_void,
    p_stream: *mut IStream,
    _grf_mode: u32,
) -> HRESULT {
    if p_stream.is_null() {
        return E_INVALIDARG;
    }
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>() * 2) as *mut XfaThumbnailProvider);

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

// IPersistFile implementation (Windows XP)
unsafe extern "system" fn persist_query_interface(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut c_void;
    thumb_query_interface(base, riid, ppv)
}

unsafe extern "system" fn persist_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut c_void;
    thumb_add_ref(base)
}

unsafe extern "system" fn persist_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut c_void;
    thumb_release(base)
}

unsafe extern "system" fn persist_get_class_id(this: *mut c_void, p_class_id: *mut GUID) -> HRESULT {
    if p_class_id.is_null() {
        return E_POINTER;
    }
    *p_class_id = CLSID_XFA_THUMBNAIL_PROVIDER;
    S_OK
}

unsafe extern "system" fn persist_is_dirty(_this: *mut c_void) -> HRESULT {
    S_FALSE
}

unsafe extern "system" fn persist_load(this: *mut c_void, psz_file_name: *const u16, _dw_mode: u32) -> HRESULT {
    if psz_file_name.is_null() {
        return E_INVALIDARG;
    }
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>() * 3) as *mut XfaThumbnailProvider);

    let mut len = 0;
    while *psz_file_name.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(psz_file_name, len);
    let os_str = std::ffi::OsString::from_wide(slice);
    let path = PathBuf::from(os_str);

    match std::fs::read(&path) {
        Ok(data) => {
            obj.file_bytes = data;
            S_OK
        }
        Err(_) => E_FAIL,
    }
}

unsafe extern "system" fn persist_save(_this: *mut c_void, _psz_file_name: *const u16, _f_remember: BOOL) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn persist_save_completed(_this: *mut c_void, _psz_file_name: *const u16) -> HRESULT {
    E_NOTIMPL
}

unsafe extern "system" fn persist_get_cur_file(_this: *mut c_void, _ppsz_file_name: *mut *mut u16) -> HRESULT {
    E_NOTIMPL
}

// IExtractImage implementation (Windows XP)
unsafe extern "system" fn extract_query_interface(this: *mut c_void, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut c_void;
    thumb_query_interface(base, riid, ppv)
}

unsafe extern "system" fn extract_add_ref(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut c_void;
    thumb_add_ref(base)
}

unsafe extern "system" fn extract_release(this: *mut c_void) -> u32 {
    let base = (this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut c_void;
    thumb_release(base)
}

unsafe extern "system" fn extract_get_location(
    this: *mut c_void,
    _psz_path_buffer: *mut u16,
    _cch_max: u32,
    _pdw_priority: *mut u32,
    prg_size: *const SIZE,
    _dw_rec_clr_depth: u32,
    pdw_flags: *mut u32,
) -> HRESULT {
    let obj = &mut *((this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut XfaThumbnailProvider);
    if !prg_size.is_null() {
        obj.extract_size = *prg_size;
    }
    if !pdw_flags.is_null() {
        *pdw_flags |= 0x0002; // IEIFLAG_CACHE
    }
    S_OK
}

unsafe extern "system" fn extract_extract(
    this: *mut c_void,
    phbmp_image: *mut HBITMAP,
) -> HRESULT {
    if phbmp_image.is_null() {
        return E_POINTER;
    }
    let obj = &*((this as *mut u8).sub(std::mem::size_of::<usize>() * 4) as *mut XfaThumbnailProvider);
    if obj.file_bytes.is_empty() {
        return E_FAIL;
    }

    let cx = if obj.extract_size.cx > 0 { obj.extract_size.cx as u32 } else { 120 };
    let cy = if obj.extract_size.cy > 0 { obj.extract_size.cy as u32 } else { 120 };

    match pdfium::render_page_to_dib(None, &obj.file_bytes, 0, cx, cy) {
        Ok(res) => {
            *phbmp_image = res.hbitmap;
            S_OK
        }
        Err(_) => E_FAIL,
    }
}
