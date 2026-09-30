use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use crate::types::*;
use crate::thumbnail::XfaThumbnailProvider;
use crate::preview::XfaPreviewHandler;

#[repr(C)]
pub struct IClassFactoryVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub CreateInstance: unsafe extern "system" fn(*mut c_void, *mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub LockServer: unsafe extern "system" fn(*mut c_void, BOOL) -> HRESULT,
}

#[repr(C)]
pub struct ClassFactory {
    pub lpVtbl: *const IClassFactoryVtbl,
    ref_count: AtomicU32,
    clsid: GUID,
}

static FACTORY_VTBL: IClassFactoryVtbl = IClassFactoryVtbl {
    QueryInterface: factory_query_interface,
    AddRef: factory_add_ref,
    Release: factory_release,
    CreateInstance: factory_create_instance,
    LockServer: factory_lock_server,
};

impl ClassFactory {
    pub fn new(clsid: GUID) -> *mut ClassFactory {
        let obj = Box::new(ClassFactory {
            lpVtbl: &FACTORY_VTBL,
            ref_count: AtomicU32::new(1),
            clsid,
        });
        Box::into_raw(obj)
    }
}

unsafe extern "system" fn factory_query_interface(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = std::ptr::null_mut();

    let iid = &*riid;
    if *iid == IID_IUNKNOWN || *iid == IID_ICLASSFACTORY {
        *ppv = this;
        let obj = this as *mut ClassFactory;
        (*obj).ref_count.fetch_add(1, Ordering::SeqCst);
        S_OK
    } else {
        E_NOINTERFACE
    }
}

unsafe extern "system" fn factory_add_ref(this: *mut c_void) -> u32 {
    let obj = this as *mut ClassFactory;
    (*obj).ref_count.fetch_add(1, Ordering::SeqCst) + 1
}

unsafe extern "system" fn factory_release(this: *mut c_void) -> u32 {
    let obj = this as *mut ClassFactory;
    let prev = (*obj).ref_count.fetch_sub(1, Ordering::SeqCst);
    if prev == 1 {
        let _ = Box::from_raw(obj);
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn factory_create_instance(
    this: *mut c_void,
    punk_outer: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if !punk_outer.is_null() {
        return CLASS_E_NOAGGREGATION;
    }
    if ppv.is_null() {
        return E_POINTER;
    }
    *ppv = std::ptr::null_mut();

    let obj = &*(this as *mut ClassFactory);
    if obj.clsid == CLSID_XFA_THUMBNAIL_PROVIDER {
        let provider = XfaThumbnailProvider::new();
        let hr = ((*(*provider).lpVtbl).QueryInterface)(provider as *mut c_void, riid, ppv);
        ((*(*provider).lpVtbl).Release)(provider as *mut c_void);
        hr
    } else if obj.clsid == CLSID_XFA_PREVIEW_HANDLER {
        let handler = XfaPreviewHandler::new();
        let hr = ((*(*handler).lpVtbl).QueryInterface)(handler as *mut c_void, riid, ppv);
        ((*(*handler).lpVtbl).Release)(handler as *mut c_void);
        hr
    } else {
        E_FAIL
    }
}

unsafe extern "system" fn factory_lock_server(_this: *mut c_void, _f_lock: BOOL) -> HRESULT {
    S_OK
}
