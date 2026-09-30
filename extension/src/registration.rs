use std::ffi::c_void;
use std::path::Path;
use crate::types::*;


type HKEY = *mut c_void;

const HKEY_CLASSES_ROOT: HKEY = 0x80000000u32 as usize as HKEY;
const HKEY_LOCAL_MACHINE: HKEY = 0x80000002u32 as usize as HKEY;

const KEY_ALL_ACCESS: u32 = 0xF003F;
const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;

extern "system" {
    fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const u16,
        Reserved: u32,
        lpClass: *mut u16,
        dwOptions: u32,
        samDesired: u32,
        lpSecurityAttributes: *mut c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut u32,
    ) -> i32;

    fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const u16,
        Reserved: u32,
        dwType: u32,
        lpData: *const u8,
        cbData: u32,
    ) -> i32;

    fn RegDeleteTreeW(hKey: HKEY, lpSubKey: *const u16) -> i32;
    fn RegDeleteValueW(hKey: HKEY, lpValueName: *const u16) -> i32;
    fn RegCloseKey(hKey: HKEY) -> i32;
    fn SHChangeNotify(wEventId: i32, uFlags: u32, dwItem1: *const c_void, dwItem2: *const c_void);
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn set_reg_str(root: HKEY, subkey: &str, value_name: Option<&str>, data: &str) -> bool {
    unsafe {
        let subkey_w = to_wide(subkey);
        let mut hk: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(root, subkey_w.as_ptr(), 0, std::ptr::null_mut(), 0, KEY_ALL_ACCESS, std::ptr::null_mut(), &mut hk, std::ptr::null_mut()) != 0 {
            return false;
        }

        let val_w = value_name.map(to_wide);
        let val_ptr = val_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());

        let data_w = to_wide(data);
        let bytes_len = (data_w.len() * 2) as u32;

        let ret = RegSetValueExW(hk, val_ptr, 0, REG_SZ, data_w.as_ptr() as *const u8, bytes_len);
        RegCloseKey(hk);
        ret == 0
    }
}

fn set_reg_dword(root: HKEY, subkey: &str, value_name: &str, data: u32) -> bool {
    unsafe {
        let subkey_w = to_wide(subkey);
        let mut hk: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(root, subkey_w.as_ptr(), 0, std::ptr::null_mut(), 0, KEY_ALL_ACCESS, std::ptr::null_mut(), &mut hk, std::ptr::null_mut()) != 0 {
            return false;
        }

        let val_w = to_wide(value_name);
        let ret = RegSetValueExW(hk, val_w.as_ptr(), 0, REG_DWORD, &data as *const u32 as *const u8, 4);
        RegCloseKey(hk);
        ret == 0
    }
}

fn delete_reg_tree(root: HKEY, subkey: &str) {
    unsafe {
        let subkey_w = to_wide(subkey);
        RegDeleteTreeW(root, subkey_w.as_ptr());
    }
}

fn delete_reg_value(root: HKEY, subkey: &str, value_name: &str) {
    unsafe {
        let subkey_w = to_wide(subkey);
        let mut hk: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(root, subkey_w.as_ptr(), 0, std::ptr::null_mut(), 0, KEY_ALL_ACCESS, std::ptr::null_mut(), &mut hk, std::ptr::null_mut()) == 0 {
            let val_w = to_wide(value_name);
            RegDeleteValueW(hk, val_w.as_ptr());
            RegCloseKey(hk);
        }
    }
}

pub fn register_server(dll_path: &Path) -> HRESULT {
    let dll_str = dll_path.to_string_lossy();
    let parent = dll_path.parent().unwrap_or(Path::new(""));
    let viewer_exe = parent.join("dist").join("XfaViewer").join("XfaViewer.exe");
    let viewer_str = if viewer_exe.exists() {
        viewer_exe.to_string_lossy().to_string()
    } else {
        parent.join("XfaViewer.exe").to_string_lossy().to_string()
    };

    let thumb_clsid = CLSID_XFA_THUMBNAIL_PROVIDER.to_string_braced();
    let prev_clsid = CLSID_XFA_PREVIEW_HANDLER.to_string_braced();

    // 1. Register Thumbnail Provider
    let thumb_key = format!(r"CLSID\{}", thumb_clsid);
    set_reg_str(HKEY_CLASSES_ROOT, &thumb_key, None, "XFA PDF Thumbnail Provider");
    set_reg_dword(HKEY_CLASSES_ROOT, &thumb_key, "DisableProcessIsolation", 1);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"{}\InprocServer32", thumb_key), None, &dll_str);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"{}\InprocServer32", thumb_key), Some("ThreadingModel"), "Apartment");

    // 2. Register Preview Handler
    let prev_key = format!(r"CLSID\{}", prev_clsid);
    set_reg_str(HKEY_CLASSES_ROOT, &prev_key, None, "XFA PDF Preview Handler");
    set_reg_str(HKEY_CLASSES_ROOT, &prev_key, Some("DisplayName"), "XFA PDF Preview Handler");
    set_reg_str(HKEY_CLASSES_ROOT, &prev_key, Some("AppID"), "{6d2b5079-2f0b-48dd-ab7f-97051e90b373}");
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"{}\InprocServer32", prev_key), None, &dll_str);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"{}\InprocServer32", prev_key), Some("ThreadingModel"), "Apartment");

    // 3. Register in HKLM PreviewHandlers list
    set_reg_str(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\PreviewHandlers",
        Some(&prev_clsid),
        "XFA PDF Preview Handler",
    );

    // 4. File Associations (.pdf shellex)
    // Thumbnail (Vista+): {e357fccd-a995-4576-b01f-234630154e96}
    let thumb_iid = "{e357fccd-a995-4576-b01f-234630154e96}";
    // Preview (Vista+): {8895b1c6-b41f-4c1c-a562-0d564250836f}
    let prev_iid = "{8895b1c6-b41f-4c1c-a562-0d564250836f}";
    // Thumbnail (Windows XP IExtractImage): {BB2E617C-0920-11d1-9A0B-00C04FC2D6C1}
    let xp_extract_iid = "{BB2E617C-0920-11d1-9A0B-00C04FC2D6C1}";

    set_reg_str(HKEY_CLASSES_ROOT, &format!(r".pdf\shellex\{}", thumb_iid), None, &thumb_clsid);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r".pdf\shellex\{}", prev_iid), None, &prev_clsid);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r".pdf\shellex\{}", xp_extract_iid), None, &thumb_clsid);

    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"SystemFileAssociations\.pdf\shellex\{}", thumb_iid), None, &thumb_clsid);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"SystemFileAssociations\.pdf\shellex\{}", prev_iid), None, &prev_clsid);
    set_reg_str(HKEY_CLASSES_ROOT, &format!(r"SystemFileAssociations\.pdf\shellex\{}", xp_extract_iid), None, &thumb_clsid);

    // 5. Context Menu: "View XFA PDF"
    let cmd_str = format!("\"{}\" \"%1\"", viewer_str);

    // Under SystemFileAssociations\.pdf\shell\XfaView
    set_reg_str(HKEY_CLASSES_ROOT, r"SystemFileAssociations\.pdf\shell\XfaView", None, "View XFA PDF");
    set_reg_str(HKEY_CLASSES_ROOT, r"SystemFileAssociations\.pdf\shell\XfaView", Some("Icon"), &format!("\"{}\",0", viewer_str));
    set_reg_str(HKEY_CLASSES_ROOT, r"SystemFileAssociations\.pdf\shell\XfaView\command", None, &cmd_str);

    // Under PDF-dokument\shell\XfaView (current registered ProgID)
    set_reg_str(HKEY_CLASSES_ROOT, r"PDF-dokument\shell\XfaView", None, "View XFA PDF");
    set_reg_str(HKEY_CLASSES_ROOT, r"PDF-dokument\shell\XfaView", Some("Icon"), &format!("\"{}\",0", viewer_str));
    set_reg_str(HKEY_CLASSES_ROOT, r"PDF-dokument\shell\XfaView\command", None, &cmd_str);

    // Notify Explorer
    unsafe {
        SHChangeNotify(0x08000000, 0, std::ptr::null(), std::ptr::null());
    }

    S_OK
}

pub fn unregister_server() -> HRESULT {
    let thumb_clsid = CLSID_XFA_THUMBNAIL_PROVIDER.to_string_braced();
    let prev_clsid = CLSID_XFA_PREVIEW_HANDLER.to_string_braced();

    delete_reg_tree(HKEY_CLASSES_ROOT, &format!(r"CLSID\{}", thumb_clsid));
    delete_reg_tree(HKEY_CLASSES_ROOT, &format!(r"CLSID\{}", prev_clsid));

    delete_reg_value(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\PreviewHandlers",
        &prev_clsid,
    );

    let thumb_iid = "{e357fccd-a995-4576-b01f-234630154e96}";
    let prev_iid = "{8895b1c6-b41f-4c1c-a562-0d564250836f}";

    delete_reg_tree(HKEY_CLASSES_ROOT, &format!(r".pdf\shellex\{}", thumb_iid));
    delete_reg_tree(HKEY_CLASSES_ROOT, &format!(r".pdf\shellex\{}", prev_iid));
    delete_reg_tree(HKEY_CLASSES_ROOT, &format!(r"SystemFileAssociations\.pdf\shellex\{}", thumb_iid));
    delete_reg_tree(HKEY_CLASSES_ROOT, &format!(r"SystemFileAssociations\.pdf\shellex\{}", prev_iid));

    delete_reg_tree(HKEY_CLASSES_ROOT, r"SystemFileAssociations\.pdf\shell\XfaView");
    delete_reg_tree(HKEY_CLASSES_ROOT, r"PDF-dokument\shell\XfaView");

    unsafe {
        SHChangeNotify(0x08000000, 0, std::ptr::null(), std::ptr::null());
    }

    S_OK
}
