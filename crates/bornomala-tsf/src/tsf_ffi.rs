#![cfg(target_os = "windows")]
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    clippy::upper_case_acronyms
)]

use crate::com::{GUID, HRESULT};
use std::ffi::c_void;

pub type WINBOOL = i32;
pub type BOOL = i32;
pub type DWORD = u32;
pub type ULONG = u32;
pub type LONG = i32;
pub type UINT = u32;
pub type LANGID = u16;
pub type WCHAR = u16;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HKEY = *mut c_void;
pub type HKL = *mut c_void;
pub type BSTR = *mut WCHAR;

pub type TfEditCookie = DWORD;
pub type TfClientId = DWORD;
pub type TfAnchor = u32;
pub type TfActiveSelEnd = u32;

pub const TRUE: WINBOOL = 1;
pub const FALSE: WINBOOL = 0;

pub const CLASS_E_NOAGGREGATION: HRESULT = -2147221232_i32; // 0x80040110
pub const CLASS_E_CLASSNOTAVAILABLE: HRESULT = -2147221231_i32; // 0x80040111
pub const E_POINTER: HRESULT = -2147467261_i32; // 0x80004003
pub const E_INVALIDARG: HRESULT = -2147024809_i32; // 0x80070057
pub const RPC_E_CHANGED_MODE: HRESULT = -2147417850_i32; // 0x80010106

pub const CLSCTX_INPROC_SERVER: DWORD = 1;
pub const COINIT_APARTMENTTHREADED: DWORD = 2;

pub const TF_INVALID_COOKIE: DWORD = 0xFFFF_FFFF;
pub const TF_ES_SYNC: DWORD = 0x1;
pub const TF_ES_READ: DWORD = 0x2;
pub const TF_ES_READWRITE: DWORD = 0x6;
pub const TF_ES_ASYNC: DWORD = 0x8;
pub const TF_DEFAULT_SELECTION: ULONG = u32::MAX;
pub const TF_ANCHOR_START: TfAnchor = 0;
pub const TF_ANCHOR_END: TfAnchor = 1;
pub const TF_AE_NONE: TfActiveSelEnd = 0;
pub const TF_POPF_ALL: DWORD = 0x1;

pub const LANGID_BN_BD: LANGID = 0x0845;
pub const LANGID_BN_IN: LANGID = 0x0445;

// Registry constants (winreg.h)
pub const HKEY_CLASSES_ROOT: HKEY = 0x8000_0000_usize as HKEY;
pub const KEY_WRITE: DWORD = 0x0002_0006;
pub const REG_OPTION_NON_VOLATILE: DWORD = 0;
pub const REG_SZ: DWORD = 1;
pub const ERROR_SUCCESS: LONG = 0;

// GUIDs verified directly against mingw-w64 msctf.h & libuuid (msctf-uuid.o)
pub const IID_IUnknown: GUID = GUID {
    data1: 0x0000_0000,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

pub const IID_IClassFactory: GUID = GUID {
    data1: 0x0000_0001,
    data2: 0x0000,
    data3: 0x0000,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

pub const CLSID_TF_InputProcessorProfiles: GUID = GUID {
    data1: 0x33c5_3a50,
    data2: 0xf456,
    data3: 0x4884,
    data4: [0xb0, 0x49, 0x85, 0xfd, 0x64, 0x3e, 0xcf, 0xed],
};

pub const CLSID_TF_CategoryMgr: GUID = GUID {
    data1: 0xa4b5_44a1,
    data2: 0x438d,
    data3: 0x4b41,
    data4: [0x93, 0x25, 0x86, 0x95, 0x23, 0xe2, 0xd6, 0xc7],
};

pub const GUID_TFCAT_TIP_KEYBOARD: GUID = GUID {
    data1: 0x3474_5c63,
    data2: 0xb2f0,
    data3: 0x4784,
    data4: [0x8b, 0x67, 0x5e, 0x12, 0xc8, 0x70, 0x1a, 0x31],
};

pub const IID_ITfTextInputProcessor: GUID = GUID {
    data1: 0xaa80_e7f7,
    data2: 0x2021,
    data3: 0x11d2,
    data4: [0x93, 0xe0, 0x00, 0x60, 0xb0, 0x67, 0xb8, 0x6e],
};

pub const IID_ITfThreadMgrEventSink: GUID = GUID {
    data1: 0xaa80_e80e,
    data2: 0x2021,
    data3: 0x11d2,
    data4: [0x93, 0xe0, 0x00, 0x60, 0xb0, 0x67, 0xb8, 0x6e],
};

pub const IID_ITfSource: GUID = GUID {
    data1: 0x4ea4_8a35,
    data2: 0x60ae,
    data3: 0x446f,
    data4: [0x8f, 0xd6, 0xe6, 0xa8, 0xd8, 0x24, 0x59, 0xf7],
};

pub const IID_ITfKeystrokeMgr: GUID = GUID {
    data1: 0xaa80_e7f0,
    data2: 0x2021,
    data3: 0x11d2,
    data4: [0x93, 0xe0, 0x00, 0x60, 0xb0, 0x67, 0xb8, 0x6e],
};

pub const IID_ITfKeyEventSink: GUID = GUID {
    data1: 0xaa80_e7f5,
    data2: 0x2021,
    data3: 0x11d2,
    data4: [0x93, 0xe0, 0x00, 0x60, 0xb0, 0x67, 0xb8, 0x6e],
};

pub const IID_ITfEditSession: GUID = GUID {
    data1: 0xaa80_e803,
    data2: 0x2021,
    data3: 0x11d2,
    data4: [0x93, 0xe0, 0x00, 0x60, 0xb0, 0x67, 0xb8, 0x6e],
};

pub const IID_ITfContextComposition: GUID = GUID {
    data1: 0xd40c_8aae,
    data2: 0xac92,
    data3: 0x4fc7,
    data4: [0x9a, 0x11, 0x0e, 0xe0, 0xe2, 0x3a, 0xa3, 0x9b],
};

pub const IID_ITfCompositionSink: GUID = GUID {
    data1: 0xa781_718c,
    data2: 0x579a,
    data3: 0x4b15,
    data4: [0xa2, 0x80, 0x32, 0xb8, 0x57, 0x7a, 0xcc, 0x5e],
};

pub const IID_ITfComposition: GUID = GUID {
    data1: 0x2016_8d64,
    data2: 0x5a8f,
    data3: 0x4a5a,
    data4: [0xb7, 0xbd, 0xcf, 0xa2, 0x9f, 0x4d, 0x0f, 0xd9],
};

pub const IID_ITfInsertAtSelection: GUID = GUID {
    data1: 0x55ce_16ba,
    data2: 0x3014,
    data3: 0x41c1,
    data4: [0x9c, 0xeb, 0xfa, 0xde, 0x14, 0x46, 0xac, 0x6c],
};

pub const IID_ITfInputProcessorProfiles: GUID = GUID {
    data1: 0x1f02_b6c5,
    data2: 0x7842,
    data3: 0x4ee6,
    data4: [0x8a, 0x0b, 0x9a, 0x24, 0x18, 0x3a, 0x95, 0xca],
};

pub const IID_ITfCategoryMgr: GUID = GUID {
    data1: 0xc3ac_efb5,
    data2: 0xf69d,
    data3: 0x4905,
    data4: [0x93, 0x8f, 0xfc, 0xad, 0xcf, 0x4b, 0xe8, 0x30],
};

#[inline]
pub fn guid_eq(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

pub fn to_wide_null(s: &str) -> Vec<WCHAR> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TF_SELECTIONSTYLE {
    pub ase: TfActiveSelEnd,
    pub fInterimChar: WINBOOL,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TF_SELECTION {
    pub range: *mut ITfRange,
    pub style: TF_SELECTIONSTYLE,
}

#[repr(C)]
pub struct IUnknown {
    pub lpVtbl: *const IUnknownVtbl,
}

#[repr(C)]
pub struct IUnknownVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut c_void, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut c_void) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut c_void) -> ULONG,
}

#[repr(C)]
pub struct IClassFactory {
    pub lpVtbl: *const IClassFactoryVtbl,
}

#[repr(C)]
pub struct IClassFactoryVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut IClassFactory, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IClassFactory) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IClassFactory) -> ULONG,
    pub CreateInstance: unsafe extern "system" fn(
        This: *mut IClassFactory,
        pUnkOuter: *mut IUnknown,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub LockServer: unsafe extern "system" fn(This: *mut IClassFactory, fLock: WINBOOL) -> HRESULT,
}

#[repr(C)]
pub struct ITfTextInputProcessor {
    pub lpVtbl: *const ITfTextInputProcessorVtbl,
}

#[repr(C)]
pub struct ITfTextInputProcessorVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfTextInputProcessor,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfTextInputProcessor) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfTextInputProcessor) -> ULONG,
    pub Activate: unsafe extern "system" fn(
        This: *mut ITfTextInputProcessor,
        ptim: *mut ITfThreadMgr,
        tid: TfClientId,
    ) -> HRESULT,
    pub Deactivate: unsafe extern "system" fn(This: *mut ITfTextInputProcessor) -> HRESULT,
}

#[repr(C)]
pub struct ITfThreadMgr {
    pub lpVtbl: *const ITfThreadMgrVtbl,
}

#[repr(C)]
pub struct ITfThreadMgrVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut ITfThreadMgr, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfThreadMgr) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfThreadMgr) -> ULONG,
    pub Activate: unsafe extern "system" fn(This: *mut ITfThreadMgr, ptid: *mut TfClientId) -> HRESULT,
    pub Deactivate: unsafe extern "system" fn(This: *mut ITfThreadMgr) -> HRESULT,
    pub CreateDocumentMgr: *const c_void,
    pub EnumDocumentMgrs: *const c_void,
    pub GetFocus: unsafe extern "system" fn(This: *mut ITfThreadMgr, ppdimFocus: *mut *mut ITfDocumentMgr) -> HRESULT,
    pub SetFocus: *const c_void,
    pub AssociateFocus: *const c_void,
    pub IsThreadFocus: *const c_void,
    pub GetFunctionProvider: *const c_void,
    pub EnumFunctionProviders: *const c_void,
    pub GetGlobalCompartment: *const c_void,
}

#[repr(C)]
pub struct ITfThreadMgrEventSink {
    pub lpVtbl: *const ITfThreadMgrEventSinkVtbl,
}

#[repr(C)]
pub struct ITfThreadMgrEventSinkVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfThreadMgrEventSink,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfThreadMgrEventSink) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfThreadMgrEventSink) -> ULONG,
    pub OnInitDocumentMgr:
        unsafe extern "system" fn(This: *mut ITfThreadMgrEventSink, pdim: *mut ITfDocumentMgr) -> HRESULT,
    pub OnUninitDocumentMgr:
        unsafe extern "system" fn(This: *mut ITfThreadMgrEventSink, pdim: *mut ITfDocumentMgr) -> HRESULT,
    pub OnSetFocus: unsafe extern "system" fn(
        This: *mut ITfThreadMgrEventSink,
        pdimFocus: *mut ITfDocumentMgr,
        pdimPrevFocus: *mut ITfDocumentMgr,
    ) -> HRESULT,
    pub OnPushContext: unsafe extern "system" fn(This: *mut ITfThreadMgrEventSink, pic: *mut ITfContext) -> HRESULT,
    pub OnPopContext: unsafe extern "system" fn(This: *mut ITfThreadMgrEventSink, pic: *mut ITfContext) -> HRESULT,
}

#[repr(C)]
pub struct ITfSource {
    pub lpVtbl: *const ITfSourceVtbl,
}

#[repr(C)]
pub struct ITfSourceVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut ITfSource, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfSource) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfSource) -> ULONG,
    pub AdviseSink: unsafe extern "system" fn(
        This: *mut ITfSource,
        riid: *const GUID,
        punk: *mut IUnknown,
        pdwCookie: *mut DWORD,
    ) -> HRESULT,
    pub UnadviseSink: unsafe extern "system" fn(This: *mut ITfSource, dwCookie: DWORD) -> HRESULT,
}

#[repr(C)]
pub struct ITfKeystrokeMgr {
    pub lpVtbl: *const ITfKeystrokeMgrVtbl,
}

#[repr(C)]
pub struct ITfKeystrokeMgrVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfKeystrokeMgr,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfKeystrokeMgr) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfKeystrokeMgr) -> ULONG,
    pub AdviseKeyEventSink: unsafe extern "system" fn(
        This: *mut ITfKeystrokeMgr,
        tid: TfClientId,
        pSink: *mut ITfKeyEventSink,
        fForeground: WINBOOL,
    ) -> HRESULT,
    pub UnadviseKeyEventSink:
        unsafe extern "system" fn(This: *mut ITfKeystrokeMgr, tid: TfClientId) -> HRESULT,
}

#[repr(C)]
pub struct ITfKeyEventSink {
    pub lpVtbl: *const ITfKeyEventSinkVtbl,
}

#[repr(C)]
pub struct ITfKeyEventSinkVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfKeyEventSink,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfKeyEventSink) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfKeyEventSink) -> ULONG,
    pub OnSetFocus: unsafe extern "system" fn(This: *mut ITfKeyEventSink, fForeground: WINBOOL) -> HRESULT,
    pub OnTestKeyDown: unsafe extern "system" fn(
        This: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        wParam: WPARAM,
        lParam: LPARAM,
        pfEaten: *mut WINBOOL,
    ) -> HRESULT,
    pub OnTestKeyUp: unsafe extern "system" fn(
        This: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        wParam: WPARAM,
        lParam: LPARAM,
        pfEaten: *mut WINBOOL,
    ) -> HRESULT,
    pub OnKeyDown: unsafe extern "system" fn(
        This: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        wParam: WPARAM,
        lParam: LPARAM,
        pfEaten: *mut WINBOOL,
    ) -> HRESULT,
    pub OnKeyUp: unsafe extern "system" fn(
        This: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        wParam: WPARAM,
        lParam: LPARAM,
        pfEaten: *mut WINBOOL,
    ) -> HRESULT,
    pub OnPreservedKey: unsafe extern "system" fn(
        This: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        rguid: *const GUID,
        pfEaten: *mut WINBOOL,
    ) -> HRESULT,
}

#[repr(C)]
pub struct ITfDocumentMgr {
    pub lpVtbl: *const ITfDocumentMgrVtbl,
}

#[repr(C)]
pub struct ITfDocumentMgrVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfDocumentMgr,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfDocumentMgr) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfDocumentMgr) -> ULONG,
    pub CreateContext: *const c_void,
    pub Push: *const c_void,
    pub Pop: *const c_void,
    pub GetTop: unsafe extern "system" fn(This: *mut ITfDocumentMgr, ppic: *mut *mut ITfContext) -> HRESULT,
    pub GetBase: *const c_void,
    pub EnumContexts: *const c_void,
}

#[repr(C)]
pub struct ITfContext {
    pub lpVtbl: *const ITfContextVtbl,
}

#[repr(C)]
pub struct ITfContextVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut ITfContext, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfContext) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfContext) -> ULONG,
    pub RequestEditSession: unsafe extern "system" fn(
        This: *mut ITfContext,
        tid: TfClientId,
        pes: *mut ITfEditSession,
        dwFlags: DWORD,
        phrSession: *mut HRESULT,
    ) -> HRESULT,
    pub InWriteSession: *const c_void,
    pub GetSelection: unsafe extern "system" fn(
        This: *mut ITfContext,
        ec: TfEditCookie,
        ulIndex: ULONG,
        ulCount: ULONG,
        pSelection: *mut TF_SELECTION,
        pcFetched: *mut ULONG,
    ) -> HRESULT,
    pub SetSelection: unsafe extern "system" fn(
        This: *mut ITfContext,
        ec: TfEditCookie,
        ulCount: ULONG,
        pSelection: *const TF_SELECTION,
    ) -> HRESULT,
}

#[repr(C)]
pub struct ITfEditSession {
    pub lpVtbl: *const ITfEditSessionVtbl,
}

#[repr(C)]
pub struct ITfEditSessionVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfEditSession,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfEditSession) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfEditSession) -> ULONG,
    pub DoEditSession: unsafe extern "system" fn(This: *mut ITfEditSession, ec: TfEditCookie) -> HRESULT,
}

#[repr(C)]
pub struct ITfRange {
    pub lpVtbl: *const ITfRangeVtbl,
}

#[repr(C)]
pub struct ITfRangeVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut ITfRange, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfRange) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfRange) -> ULONG,
    pub GetText: unsafe extern "system" fn(
        This: *mut ITfRange,
        ec: TfEditCookie,
        dwFlags: DWORD,
        pchText: *mut WCHAR,
        cchMax: ULONG,
        pcch: *mut ULONG,
    ) -> HRESULT,
    pub SetText: unsafe extern "system" fn(
        This: *mut ITfRange,
        ec: TfEditCookie,
        dwFlags: DWORD,
        pchText: *const WCHAR,
        cch: LONG,
    ) -> HRESULT,
    pub GetFormattedText: *const c_void,
    pub GetEmbedded: *const c_void,
    pub InsertEmbedded: *const c_void,
    pub ShiftStart: unsafe extern "system" fn(
        This: *mut ITfRange,
        ec: TfEditCookie,
        cchReq: LONG,
        pcch: *mut LONG,
        pHalt: *const c_void,
    ) -> HRESULT,
    pub ShiftEnd: unsafe extern "system" fn(
        This: *mut ITfRange,
        ec: TfEditCookie,
        cchReq: LONG,
        pcch: *mut LONG,
        pHalt: *const c_void,
    ) -> HRESULT,
    pub ShiftStartToRange: *const c_void,
    pub ShiftEndToRange: *const c_void,
    pub ShiftStartRegion: *const c_void,
    pub ShiftEndRegion: *const c_void,
    pub IsEmpty: *const c_void,
    pub Collapse: unsafe extern "system" fn(This: *mut ITfRange, ec: TfEditCookie, aPos: TfAnchor) -> HRESULT,
}

#[repr(C)]
pub struct ITfInsertAtSelection {
    pub lpVtbl: *const ITfInsertAtSelectionVtbl,
}

#[repr(C)]
pub struct ITfInsertAtSelectionVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfInsertAtSelection,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfInsertAtSelection) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfInsertAtSelection) -> ULONG,
    pub InsertTextAtSelection: unsafe extern "system" fn(
        This: *mut ITfInsertAtSelection,
        ec: TfEditCookie,
        dwFlags: DWORD,
        pchText: *const WCHAR,
        cch: LONG,
        ppRange: *mut *mut ITfRange,
    ) -> HRESULT,
    pub InsertEmbeddedAtSelection: *const c_void,
}

#[repr(C)]
pub struct ITfComposition {
    pub lpVtbl: *const ITfCompositionVtbl,
}

#[repr(C)]
pub struct ITfCompositionVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfComposition,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfComposition) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfComposition) -> ULONG,
    pub GetRange: unsafe extern "system" fn(This: *mut ITfComposition, ppRange: *mut *mut ITfRange) -> HRESULT,
    pub ShiftStart: unsafe extern "system" fn(
        This: *mut ITfComposition,
        ecWrite: TfEditCookie,
        pNewStart: *mut ITfRange,
    ) -> HRESULT,
    pub ShiftEnd: unsafe extern "system" fn(
        This: *mut ITfComposition,
        ecWrite: TfEditCookie,
        pNewEnd: *mut ITfRange,
    ) -> HRESULT,
    pub EndComposition:
        unsafe extern "system" fn(This: *mut ITfComposition, ecWrite: TfEditCookie) -> HRESULT,
}

#[repr(C)]
pub struct ITfCompositionSink {
    pub lpVtbl: *const ITfCompositionSinkVtbl,
}

#[repr(C)]
pub struct ITfCompositionSinkVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfCompositionSink,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfCompositionSink) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfCompositionSink) -> ULONG,
    pub OnCompositionTerminated: unsafe extern "system" fn(
        This: *mut ITfCompositionSink,
        ecWrite: TfEditCookie,
        pComposition: *mut ITfComposition,
    ) -> HRESULT,
}

#[repr(C)]
pub struct ITfContextComposition {
    pub lpVtbl: *const ITfContextCompositionVtbl,
}

#[repr(C)]
pub struct ITfContextCompositionVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfContextComposition,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfContextComposition) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfContextComposition) -> ULONG,
    pub StartComposition: unsafe extern "system" fn(
        This: *mut ITfContextComposition,
        ecWrite: TfEditCookie,
        pCompositionRange: *mut ITfRange,
        pSink: *mut ITfCompositionSink,
        ppComposition: *mut *mut ITfComposition,
    ) -> HRESULT,
    pub EnumCompositions: *const c_void,
    pub FindComposition: *const c_void,
    pub TakeOwnership: *const c_void,
}

#[repr(C)]
pub struct ITfInputProcessorProfiles {
    pub lpVtbl: *const ITfInputProcessorProfilesVtbl,
}

#[repr(C)]
pub struct ITfInputProcessorProfilesVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        riid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfInputProcessorProfiles) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfInputProcessorProfiles) -> ULONG,
    pub Register: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        rclsid: *const GUID,
    ) -> HRESULT,
    pub Unregister: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        rclsid: *const GUID,
    ) -> HRESULT,
    pub AddLanguageProfile: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        rclsid: *const GUID,
        langid: LANGID,
        guidProfile: *const GUID,
        pchDesc: *const WCHAR,
        cchDesc: ULONG,
        pchIconFile: *const WCHAR,
        cchFile: ULONG,
        uIconIndex: ULONG,
    ) -> HRESULT,
    pub RemoveLanguageProfile: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        rclsid: *const GUID,
        langid: LANGID,
        guidProfile: *const GUID,
    ) -> HRESULT,
    pub EnumInputProcessorInfo: *const c_void,
    pub GetDefaultLanguageProfile: *const c_void,
    pub SetDefaultLanguageProfile: *const c_void,
    pub ActivateLanguageProfile: *const c_void,
    pub GetActiveLanguageProfile: *const c_void,
    pub GetLanguageProfileDescription: *const c_void,
    pub GetCurrentLanguage: *const c_void,
    pub ChangeCurrentLanguage: *const c_void,
    pub GetLanguageList: *const c_void,
    pub EnumLanguageProfiles: *const c_void,
    pub EnableLanguageProfile: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        rclsid: *const GUID,
        langid: LANGID,
        guidProfile: *const GUID,
        fEnable: WINBOOL,
    ) -> HRESULT,
    pub IsEnabledLanguageProfile: *const c_void,
    pub EnableLanguageProfileByDefault: unsafe extern "system" fn(
        This: *mut ITfInputProcessorProfiles,
        rclsid: *const GUID,
        langid: LANGID,
        guidProfile: *const GUID,
        fEnable: WINBOOL,
    ) -> HRESULT,
    pub SubstituteKeyboardLayout: *const c_void,
}

#[repr(C)]
pub struct ITfCategoryMgr {
    pub lpVtbl: *const ITfCategoryMgrVtbl,
}

#[repr(C)]
pub struct ITfCategoryMgrVtbl {
    pub QueryInterface:
        unsafe extern "system" fn(This: *mut ITfCategoryMgr, riid: *const GUID, ppvObject: *mut *mut c_void) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut ITfCategoryMgr) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut ITfCategoryMgr) -> ULONG,
    pub RegisterCategory: unsafe extern "system" fn(
        This: *mut ITfCategoryMgr,
        rclsid: *const GUID,
        rcatid: *const GUID,
        rguid: *const GUID,
    ) -> HRESULT,
    pub UnregisterCategory: unsafe extern "system" fn(
        This: *mut ITfCategoryMgr,
        rclsid: *const GUID,
        rcatid: *const GUID,
        rguid: *const GUID,
    ) -> HRESULT,
    pub EnumCategoriesInItem: *const c_void,
    pub EnumItemsInCategory: *const c_void,
    pub FindClosestCategory: *const c_void,
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: DWORD) -> HRESULT;
    pub fn CoUninitialize();
    pub fn CoCreateInstance(
        rclsid: *const GUID,
        pUnkOuter: *mut IUnknown,
        dwClsContext: DWORD,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegCreateKeyExW(
        hKey: HKEY,
        lpSubKey: *const WCHAR,
        Reserved: DWORD,
        lpClass: *mut WCHAR,
        dwOptions: DWORD,
        samDesired: DWORD,
        lpSecurityAttributes: *const c_void,
        phkResult: *mut HKEY,
        lpdwDisposition: *mut DWORD,
    ) -> LONG;
    pub fn RegSetValueExW(
        hKey: HKEY,
        lpValueName: *const WCHAR,
        Reserved: DWORD,
        dwType: DWORD,
        lpData: *const u8,
        cbData: DWORD,
    ) -> LONG;
    pub fn RegCloseKey(hKey: HKEY) -> LONG;
    pub fn RegDeleteKeyW(hKey: HKEY, lpSubKey: *const WCHAR) -> LONG;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: *mut WCHAR, nSize: DWORD) -> DWORD;
    pub fn GetModuleHandleExW(
        dwFlags: DWORD,
        lpModuleName: *const WCHAR,
        phModule: *mut HINSTANCE,
    ) -> WINBOOL;
    pub fn CreateMutexW(
        lpMutexAttributes: *const c_void,
        bInitialOwner: WINBOOL,
        lpName: *const WCHAR,
    ) -> HANDLE;
    pub fn CloseHandle(hObject: HANDLE) -> WINBOOL;
}

#[link(name = "user32")]
extern "system" {
    pub fn GetKeyState(nVirtKey: i32) -> i16;
}
