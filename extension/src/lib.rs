#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_variables, dead_code, static_mut_refs)]

pub mod types;

pub mod pdfium;
pub mod thumbnail;
pub mod preview;
pub mod factory;
pub mod registration;

use std::ffi::c_void;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, Ordering};
use crate::types::*;
use crate::factory::ClassFactory;

static HINST_DLL: AtomicIsize = AtomicIsize::new(0);

extern "system" {
    fn GetModuleFileNameW(hModule: *mut c_void, lpFilename: *mut u16, nSize: u32) -> u32;
}

pub fn get_dll_path() -> PathBuf {
    let mut buf = vec![0u16; 1024];
    let hinst = HINST_DLL.load(Ordering::SeqCst) as *mut c_void;
    let len = unsafe { GetModuleFileNameW(hinst, buf.as_mut_ptr(), buf.len() as u32) };
    if len > 0 {
        let os_str = std::ffi::OsString::from_wide(&buf[..len as usize]);
        PathBuf::from(os_str)
    } else {
        PathBuf::from("XfaShellExtension.dll")
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinst: *mut c_void,
    reason: u32,
    _reserved: *mut c_void,
) -> BOOL {
    if reason == 1 { // DLL_PROCESS_ATTACH
        HINST_DLL.store(hinst as isize, Ordering::SeqCst);
    }
    TRUE
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    *ppv = std::ptr::null_mut();

    let clsid = &*rclsid;
    if *clsid == CLSID_XFA_THUMBNAIL_PROVIDER || *clsid == CLSID_XFA_PREVIEW_HANDLER {
        let factory = ClassFactory::new(*clsid);
        let hr = ((*(*factory).lpVtbl).QueryInterface)(factory as *mut c_void, riid, ppv);
        ((*(*factory).lpVtbl).Release)(factory as *mut c_void);
        hr
    } else {
        CLASS_E_NOAGGREGATION
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let dll_path = get_dll_path();
    registration::register_server(&dll_path)
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    registration::unregister_server()
}
