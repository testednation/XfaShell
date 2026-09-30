use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

impl GUID {
    pub const fn from_values(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> Self {
        GUID {
            data1: d1,
            data2: d2,
            data3: d3,
            data4: d4,
        }
    }

    pub fn to_string_braced(&self) -> String {
        format!(
            "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
            self.data1,
            self.data2,
            self.data3,
            self.data4[0],
            self.data4[1],
            self.data4[2],
            self.data4[3],
            self.data4[4],
            self.data4[5],
            self.data4[6],
            self.data4[7],
        )
    }
}

// Common COM IIDs
pub const IID_IUNKNOWN: GUID = GUID::from_values(
    0x00000000, 0x0000, 0x0000, [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]
);

pub const IID_ICLASSFACTORY: GUID = GUID::from_values(
    0x00000001, 0x0000, 0x0000, [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]
);

pub const IID_IINITIALIZEWITHFILE: GUID = GUID::from_values(
    0xB7A87232, 0x4A07, 0x4D6E, [0xAB, 0x0C, 0x56, 0xAC, 0x7D, 0xE9, 0xB3, 0x0F]
);

pub const IID_IINITIALIZEWITHSTREAM: GUID = GUID::from_values(
    0xB824B49D, 0x22AC, 0x4161, [0xAC, 0x8A, 0x99, 0x16, 0xE8, 0xFA, 0x3F, 0x7F]
);

pub const IID_ITHUMBNAILPROVIDER: GUID = GUID::from_values(
    0xE357FCCD, 0xA995, 0x4576, [0xB0, 0x1F, 0x23, 0x46, 0x30, 0x15, 0x4E, 0x96]
);

pub const IID_IPREVIEWHANDLER: GUID = GUID::from_values(
    0x8895B1C6, 0xB41F, 0x4C1C, [0xA5, 0x62, 0x0D, 0x56, 0x42, 0x50, 0x83, 0x6F]
);

pub const IID_IOLEWINDOW: GUID = GUID::from_values(
    0x00000114, 0x0000, 0x0000, [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]
);

pub const IID_IPREVIEWHANDLERVISUALS: GUID = GUID::from_values(
    0x196BF9A5, 0xB346, 0x4EF0, [0xAA, 0x1E, 0x5D, 0xCD, 0x4A, 0x57, 0xD8, 0x67]
);

// Windows XP / Legacy Thumbnail Interfaces
pub const IID_IPERSISTFILE: GUID = GUID::from_values(
    0x0000010B, 0x0000, 0x0000, [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]
);

pub const IID_IEXTRACTIMAGE: GUID = GUID::from_values(
    0xBB2E617C, 0x0920, 0x11D1, [0x9A, 0x0B, 0x00, 0xC0, 0x4F, 0xC2, 0xD6, 0xC1]
);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

// Our Extension CLSIDs
pub const CLSID_XFA_THUMBNAIL_PROVIDER: GUID = GUID::from_values(
    0xE595240A, 0x5C73, 0x4E39, [0x87, 0x2F, 0x53, 0x5E, 0x71, 0xBD, 0x58, 0x9F]
);

pub const CLSID_XFA_PREVIEW_HANDLER: GUID = GUID::from_values(
    0x0C8E9C0A, 0x0D03, 0x4722, [0x80, 0x4A, 0x63, 0x89, 0x92, 0x0C, 0x24, 0xBF]
);

pub type HRESULT = i32;
pub const S_OK: HRESULT = 0;
pub const S_FALSE: HRESULT = 1;
pub const E_NOINTERFACE: HRESULT = 0x80004002u32 as i32;
pub const E_POINTER: HRESULT = 0x80004003u32 as i32;
pub const E_FAIL: HRESULT = 0x80004005u32 as i32;
pub const E_NOTIMPL: HRESULT = 0x80004001u32 as i32;
pub const E_INVALIDARG: HRESULT = 0x80070057u32 as i32;
pub const CLASS_E_NOAGGREGATION: HRESULT = 0x80040110u32 as i32;

pub type BOOL = i32;
pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type COLORREF = u32;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
}

#[repr(C)]
pub struct LOGFONTW {
    pub lfHeight: i32,
    pub lfWidth: i32,
    pub lfEscapement: i32,
    pub lfOrientation: i32,
    pub lfWeight: i32,
    pub lfItalic: u8,
    pub lfUnderline: u8,
    pub lfStrikeOut: u8,
    pub lfCharSet: u8,
    pub lfOutPrecision: u8,
    pub lfClipPrecision: u8,
    pub lfQuality: u8,
    pub lfPitchAndFamily: u8,
    pub lfFaceName: [u16; 32],
}

// IStream definition (minimal subset for reading)
#[repr(C)]
pub struct IStreamVtbl {
    pub QueryInterface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub Read: unsafe extern "system" fn(*mut c_void, *mut u8, u32, *mut u32) -> HRESULT,
    pub Write: unsafe extern "system" fn(*mut c_void, *const u8, u32, *mut u32) -> HRESULT,
    pub Seek: unsafe extern "system" fn(*mut c_void, i64, u32, *mut u64) -> HRESULT,
    // other methods not needed for reading
}

#[repr(C)]
pub struct IStream {
    pub vtbl: *const IStreamVtbl,
}
