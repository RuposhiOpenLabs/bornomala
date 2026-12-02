use std::ffi::c_void;
use std::panic::catch_unwind;

pub type HRESULT = i32;
pub const S_OK: HRESULT = 0;
pub const S_FALSE: HRESULT = 1;
pub const E_FAIL: HRESULT = -2147467259; // 0x80004005
pub const E_NOINTERFACE: HRESULT = -2147467262; // 0x80004002

/// Minimal GUID struct matching Windows' `GUID` / `CLSID` / `IID`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

/// Unique CLSID for Bornomala Text Service:
/// `{7B8961D0-2A41-4E6A-91D0-006A4E202611}`
pub const CLSID_BORNOMALA: GUID = GUID {
    data1: 0x7B8961D0,
    data2: 0x2A41,
    data3: 0x4E6A,
    data4: [0x91, 0xD0, 0x00, 0x6A, 0x4E, 0x20, 0x26, 0x11],
};

pub const CLSID_BORNOMALA_STR: &str = "{7B8961D0-2A41-4E6A-91D0-006A4E202611}";

/// Language Profile GUID for Bangla (Bangladesh) & Bangla (India):
/// `{7B8961D1-2A41-4E6A-91D0-006A4E202611}`
pub const GUID_PROFILE: GUID = GUID {
    data1: 0x7B8961D1,
    data2: 0x2A41,
    data3: 0x4E6A,
    data4: [0x91, 0xD0, 0x00, 0x6A, 0x4E, 0x20, 0x26, 0x11],
};

// ============================================================================
// Windows Native TSF COM Implementation
// ============================================================================

#[cfg(target_os = "windows")]
mod win_impl {
    use super::*;
    use crate::service::BornomalaTextService;
    use bornomala_engine::{config::AppConfig, EngineAction, InputScheme, KeyEvent, TextEdit};
    use std::cell::UnsafeCell;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
    use std::time::{Instant, SystemTime};
    use crate::tsf_ffi::*;

    pub static DLL_INSTANCE: AtomicUsize = AtomicUsize::new(0);
    pub static ACTIVE_OBJECTS: AtomicU32 = AtomicU32::new(0);
    pub static SERVER_LOCKS: AtomicU32 = AtomicU32::new(0);

    #[no_mangle]
    pub unsafe extern "system" fn DllMain(
        hinst_dll: *mut c_void,
        fdw_reason: u32,
        _lpv_reserved: *mut c_void,
    ) -> i32 {
        const DLL_PROCESS_ATTACH: u32 = 1;
        if fdw_reason == DLL_PROCESS_ATTACH {
            DLL_INSTANCE.store(hinst_dll as usize, Ordering::Release);
        }
        1
    }

    // ------------------------------------------------------------------------
    // Helpers
    // ------------------------------------------------------------------------

    #[inline]
    unsafe fn com_add_ref<T>(ptr: *mut T) {
        if !ptr.is_null() {
            let unk = &*(ptr as *mut IUnknown);
            ((*unk.lpVtbl).AddRef)(ptr as *mut c_void);
        }
    }

    #[inline]
    unsafe fn com_release<T>(ptr: *mut T) {
        if !ptr.is_null() {
            let unk = &*(ptr as *mut IUnknown);
            ((*unk.lpVtbl).Release)(ptr as *mut c_void);
        }
    }

    #[inline]
    unsafe fn com_qi<T>(ptr: *mut T, riid: &GUID) -> *mut c_void {
        if ptr.is_null() {
            return null_mut();
        }
        let mut out: *mut c_void = null_mut();
        let unk = &*(ptr as *mut IUnknown);
        let hr = ((*unk.lpVtbl).QueryInterface)(ptr as *mut c_void, riid, &mut out);
        if hr == S_OK {
            out
        } else {
            null_mut()
        }
    }

    #[inline]
    unsafe fn is_vk_down(vk: i32) -> bool {
        (GetKeyState(vk) as u16 & 0x8000) != 0
    }

    unsafe fn vk_to_key_event(vk: u32, scheme: InputScheme) -> KeyEvent {
        let ctrl = is_vk_down(0x11) || is_vk_down(0xA2) || is_vk_down(0xA3);
        let alt = is_vk_down(0x12) || is_vk_down(0xA4) || is_vk_down(0xA5);
        let shift = is_vk_down(0x10) || is_vk_down(0xA0) || is_vk_down(0xA1);
        let win_down = is_vk_down(0x5B) || is_vk_down(0x5C);

        let ch = match vk {
            0x41..=0x5A => {
                let caps_on = scheme == InputScheme::Phonetic && (GetKeyState(0x14) & 1) != 0;
                let upper = shift ^ caps_on;
                let base = if upper { b'A' } else { b'a' };
                Some((base + (vk - 0x41) as u8) as char)
            }
            0x30..=0x39 => {
                let c = if shift {
                    match vk {
                        0x31 => '!',
                        0x32 => '@',
                        0x33 => '#',
                        0x34 => '$',
                        0x35 => '%',
                        0x36 => '^',
                        0x37 => '&',
                        0x38 => '*',
                        0x39 => '(',
                        _ => ')',
                    }
                } else {
                    (b'0' + (vk - 0x30) as u8) as char
                };
                Some(c)
            }
            0x60..=0x69 if !shift && (GetKeyState(0x90) & 1) != 0 => {
                Some((b'0' + (vk - 0x60) as u8) as char)
            }
            0x6A => Some('*'),
            0x6B => Some('+'),
            0x6D => Some('-'),
            0x6E => Some('.'),
            0x6F => Some('/'),
            0x20 => Some(' '),
            0x08 => Some('\x08'),
            0x0D => Some('\n'),
            0xBA => Some(if shift { ':' } else { ';' }),
            0xBB => Some(if shift { '+' } else { '=' }),
            0xBC => Some(if shift { '<' } else { ',' }),
            0xBD => Some(if shift { '_' } else { '-' }),
            0xBE => Some(if shift { '>' } else { '.' }),
            0xBF => Some(if shift { '?' } else { '/' }),
            0xC0 => Some(if shift { '~' } else { '`' }),
            0xDB => Some(if shift { '{' } else { '[' }),
            0xDC => Some(if shift { '|' } else { '\\' }),
            0xDD => Some(if shift { '}' } else { ']' }),
            0xDE => Some(if shift { '"' } else { '\'' }),
            _ => None,
        };

        KeyEvent::new_down(vk, ch, shift, ctrl || win_down, alt)
    }

    // ------------------------------------------------------------------------
    // COM ClassFactory
    // ------------------------------------------------------------------------

    #[repr(C)]
    pub struct BornomalaClassFactory {
        vtbl: *const IClassFactoryVtbl,
        ref_count: AtomicU32,
    }

    static CLASS_FACTORY_VTBL: IClassFactoryVtbl = IClassFactoryVtbl {
        QueryInterface: cf_query_interface,
        AddRef: cf_add_ref,
        Release: cf_release,
        CreateInstance: cf_create_instance,
        LockServer: cf_lock_server,
    };

    impl BornomalaClassFactory {
        fn new_raw() -> *mut Self {
            ACTIVE_OBJECTS.fetch_add(1, Ordering::AcqRel);
            Box::into_raw(Box::new(Self {
                vtbl: &CLASS_FACTORY_VTBL,
                ref_count: AtomicU32::new(1),
            }))
        }
    }

    unsafe extern "system" fn cf_query_interface(
        this: *mut IClassFactory,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if ppv.is_null() {
                return E_POINTER;
            }
            *ppv = null_mut();
            if this.is_null() || riid.is_null() {
                return E_INVALIDARG;
            }
            let r = &*riid;
            if guid_eq(r, &IID_IUnknown) || guid_eq(r, &IID_IClassFactory) {
                cf_add_ref(this);
                *ppv = this as *mut c_void;
                S_OK
            } else {
                E_NOINTERFACE
            }
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn cf_add_ref(this: *mut IClassFactory) -> ULONG {
        if this.is_null() {
            return 0;
        }
        let cf = &*(this as *mut BornomalaClassFactory);
        cf.ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn cf_release(this: *mut IClassFactory) -> ULONG {
        if this.is_null() {
            return 0;
        }
        let cf = &*(this as *mut BornomalaClassFactory);
        let prev = cf.ref_count.fetch_sub(1, Ordering::Release);
        if prev == 1 {
            std::sync::atomic::fence(Ordering::Acquire);
            drop(Box::from_raw(this as *mut BornomalaClassFactory));
            ACTIVE_OBJECTS.fetch_sub(1, Ordering::AcqRel);
            0
        } else {
            prev.saturating_sub(1)
        }
    }

    unsafe extern "system" fn cf_create_instance(
        _this: *mut IClassFactory,
        punk_outer: *mut IUnknown,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if ppv.is_null() {
                return E_POINTER;
            }
            *ppv = null_mut();
            if !punk_outer.is_null() {
                return CLASS_E_NOAGGREGATION;
            }
            if riid.is_null() {
                return E_INVALIDARG;
            }
            let tip = BornomalaTip::new_raw();
            let hr = tip_qi_raw(tip, &*riid, ppv);
            tip_release_raw(tip);
            hr
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn cf_lock_server(_this: *mut IClassFactory, flock: WINBOOL) -> HRESULT {
        if flock != 0 {
            SERVER_LOCKS.fetch_add(1, Ordering::AcqRel);
        } else {
            let _ = SERVER_LOCKS.fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
                Some(v.saturating_sub(1))
            });
        }
        S_OK
    }

    // ------------------------------------------------------------------------
    // BornomalaTextService COM TIP (Multi-interface #[repr(C)])
    // ------------------------------------------------------------------------

    struct TipRuntimeState {
        service: BornomalaTextService,
        host_basename: Option<String>,
        thread_mgr: *mut ITfThreadMgr,
        client_id: TfClientId,
        thread_mgr_sink_cookie: DWORD,
        active_composition: *mut ITfComposition,
        comp_char_len: usize,
        has_focus: bool,
        tsf_yield_mutex: HANDLE,
        last_cfg_check: Option<Instant>,
        last_cfg_mtime: Option<SystemTime>,
    }

    impl TipRuntimeState {
        fn new() -> Self {
            let host_basename = std::env::current_exe()
                .ok()
                .and_then(|p| p.file_name().and_then(|n| n.to_str()).map(|s| s.to_ascii_lowercase()));
            let mut service = BornomalaTextService::new();
            let cfg = AppConfig::load();
            service.sync_from_config_for_process(&cfg, host_basename.as_deref());
            let mtime = AppConfig::default_path()
                .metadata()
                .and_then(|m| m.modified())
                .ok();
            Self {
                service,
                host_basename,
                thread_mgr: null_mut(),
                client_id: TF_INVALID_COOKIE,
                thread_mgr_sink_cookie: TF_INVALID_COOKIE,
                active_composition: null_mut(),
                comp_char_len: 0,
                has_focus: false,
                tsf_yield_mutex: null_mut(),
                last_cfg_check: Some(Instant::now()),
                last_cfg_mtime: mtime,
            }
        }

        unsafe fn sync_config_if_needed(&mut self, force: bool) {
            let now = Instant::now();
            if !force {
                if let Some(prev) = self.last_cfg_check {
                    if now.duration_since(prev).as_millis() < 250 {
                        return;
                    }
                }
            }
            self.last_cfg_check = Some(now);
            let path = AppConfig::default_path();
            if let Ok(meta) = path.metadata() {
                if let Ok(mt) = meta.modified() {
                    if self.last_cfg_mtime != Some(mt) {
                        self.last_cfg_mtime = Some(mt);
                        let cfg = AppConfig::load();
                        self.service
                            .sync_from_config_for_process(&cfg, self.host_basename.as_deref());
                        self.sync_yield_mutex();
                    }
                }
            } else if force && self.last_cfg_mtime.is_some() {
                self.last_cfg_mtime = None;
                let cfg = AppConfig::load();
                self.service
                    .sync_from_config_for_process(&cfg, self.host_basename.as_deref());
                self.sync_yield_mutex();
            }
        }

        unsafe fn sync_yield_mutex(&mut self) {
            let should_hold = self.has_focus
                && self.service.active_scheme() != InputScheme::PassThrough
                && !self.service.is_watchdog_tripped();

            if should_hold {
                if self.tsf_yield_mutex.is_null() {
                    let name = to_wide_null("Local\\Bornomala_TSF_ActiveComposition");
                    self.tsf_yield_mutex = CreateMutexW(null(), 0, name.as_ptr());
                }
            } else if !self.tsf_yield_mutex.is_null() {
                CloseHandle(self.tsf_yield_mutex);
                self.tsf_yield_mutex = null_mut();
            }
        }

        unsafe fn release_composition_handle(&mut self) {
            if !self.active_composition.is_null() {
                com_release(self.active_composition);
                self.active_composition = null_mut();
            }
            self.comp_char_len = 0;
        }
    }

    impl Drop for TipRuntimeState {
        fn drop(&mut self) {
            unsafe {
                self.release_composition_handle();
                if !self.tsf_yield_mutex.is_null() {
                    CloseHandle(self.tsf_yield_mutex);
                    self.tsf_yield_mutex = null_mut();
                }
                if !self.thread_mgr.is_null() {
                    com_release(self.thread_mgr);
                    self.thread_mgr = null_mut();
                }
            }
        }
    }

    #[repr(C)]
    pub struct BornomalaTip {
        vtbl_tip: *const ITfTextInputProcessorVtbl,
        vtbl_thread_sink: *const ITfThreadMgrEventSinkVtbl,
        vtbl_key_sink: *const ITfKeyEventSinkVtbl,
        vtbl_comp_sink: *const ITfCompositionSinkVtbl,
        ref_count: AtomicU32,
        state: UnsafeCell<TipRuntimeState>,
    }

    static TIP_VTBL: ITfTextInputProcessorVtbl = ITfTextInputProcessorVtbl {
        QueryInterface: tip_iface_qi,
        AddRef: tip_iface_add_ref,
        Release: tip_iface_release,
        Activate: tip_activate,
        Deactivate: tip_deactivate,
    };

    static THREAD_SINK_VTBL: ITfThreadMgrEventSinkVtbl = ITfThreadMgrEventSinkVtbl {
        QueryInterface: thread_sink_qi,
        AddRef: thread_sink_add_ref,
        Release: thread_sink_release,
        OnInitDocumentMgr: thread_on_init_doc_mgr,
        OnUninitDocumentMgr: thread_on_uninit_doc_mgr,
        OnSetFocus: thread_on_set_focus,
        OnPushContext: thread_on_push_context,
        OnPopContext: thread_on_pop_context,
    };

    static KEY_SINK_VTBL: ITfKeyEventSinkVtbl = ITfKeyEventSinkVtbl {
        QueryInterface: key_sink_qi,
        AddRef: key_sink_add_ref,
        Release: key_sink_release,
        OnSetFocus: key_on_set_focus,
        OnTestKeyDown: key_on_test_key_down,
        OnTestKeyUp: key_on_test_key_up,
        OnKeyDown: key_on_key_down,
        OnKeyUp: key_on_key_up,
        OnPreservedKey: key_on_preserved_key,
    };

    static COMP_SINK_VTBL: ITfCompositionSinkVtbl = ITfCompositionSinkVtbl {
        QueryInterface: comp_sink_qi,
        AddRef: comp_sink_add_ref,
        Release: comp_sink_release,
        OnCompositionTerminated: comp_on_terminated,
    };

    impl BornomalaTip {
        fn new_raw() -> *mut Self {
            ACTIVE_OBJECTS.fetch_add(1, Ordering::AcqRel);
            Box::into_raw(Box::new(Self {
                vtbl_tip: &TIP_VTBL,
                vtbl_thread_sink: &THREAD_SINK_VTBL,
                vtbl_key_sink: &KEY_SINK_VTBL,
                vtbl_comp_sink: &COMP_SINK_VTBL,
                ref_count: AtomicU32::new(1),
                state: UnsafeCell::new(TipRuntimeState::new()),
            }))
        }

        #[inline]
        unsafe fn comp_sink_ptr(tip: *mut BornomalaTip) -> *mut ITfCompositionSink {
            &mut (*tip).vtbl_comp_sink as *mut *const ITfCompositionSinkVtbl as *mut ITfCompositionSink
        }

        #[inline]
        unsafe fn key_sink_ptr(tip: *mut BornomalaTip) -> *mut ITfKeyEventSink {
            &mut (*tip).vtbl_key_sink as *mut *const ITfKeyEventSinkVtbl as *mut ITfKeyEventSink
        }

        #[inline]
        unsafe fn thread_sink_ptr(tip: *mut BornomalaTip) -> *mut ITfThreadMgrEventSink {
            &mut (*tip).vtbl_thread_sink as *mut *const ITfThreadMgrEventSinkVtbl
                as *mut ITfThreadMgrEventSink
        }
    }

    unsafe fn tip_add_ref_raw(tip: *mut BornomalaTip) -> ULONG {
        if tip.is_null() {
            return 0;
        }
        (*tip).ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe fn tip_release_raw(tip: *mut BornomalaTip) -> ULONG {
        if tip.is_null() {
            return 0;
        }
        let prev = (*tip).ref_count.fetch_sub(1, Ordering::Release);
        if prev == 1 {
            std::sync::atomic::fence(Ordering::Acquire);
            drop(Box::from_raw(tip));
            ACTIVE_OBJECTS.fetch_sub(1, Ordering::AcqRel);
            0
        } else {
            prev.saturating_sub(1)
        }
    }

    unsafe fn tip_qi_raw(tip: *mut BornomalaTip, riid: &GUID, ppv: *mut *mut c_void) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = null_mut();
        if tip.is_null() {
            return E_INVALIDARG;
        }
        let out: *mut c_void = if guid_eq(riid, &IID_IUnknown)
            || guid_eq(riid, &IID_ITfTextInputProcessor)
        {
            &mut (*tip).vtbl_tip as *mut *const ITfTextInputProcessorVtbl as *mut c_void
        } else if guid_eq(riid, &IID_ITfThreadMgrEventSink) {
            BornomalaTip::thread_sink_ptr(tip) as *mut c_void
        } else if guid_eq(riid, &IID_ITfKeyEventSink) {
            BornomalaTip::key_sink_ptr(tip) as *mut c_void
        } else if guid_eq(riid, &IID_ITfCompositionSink) {
            BornomalaTip::comp_sink_ptr(tip) as *mut c_void
        } else {
            return E_NOINTERFACE;
        };
        tip_add_ref_raw(tip);
        *ppv = out;
        S_OK
    }

    #[inline]
    unsafe fn tip_from_tip_iface(this: *mut ITfTextInputProcessor) -> *mut BornomalaTip {
        this as *mut BornomalaTip
    }

    #[inline]
    unsafe fn tip_from_thread_sink(this: *mut ITfThreadMgrEventSink) -> *mut BornomalaTip {
        (this as *mut u8).sub(std::mem::offset_of!(BornomalaTip, vtbl_thread_sink))
            as *mut BornomalaTip
    }

    #[inline]
    unsafe fn tip_from_key_sink(this: *mut ITfKeyEventSink) -> *mut BornomalaTip {
        (this as *mut u8).sub(std::mem::offset_of!(BornomalaTip, vtbl_key_sink))
            as *mut BornomalaTip
    }

    #[inline]
    unsafe fn tip_from_comp_sink(this: *mut ITfCompositionSink) -> *mut BornomalaTip {
        (this as *mut u8).sub(std::mem::offset_of!(BornomalaTip, vtbl_comp_sink))
            as *mut BornomalaTip
    }

    // Sub-interface IUnknown shims
    unsafe extern "system" fn tip_iface_qi(
        this: *mut ITfTextInputProcessor,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if riid.is_null() {
                return E_INVALIDARG;
            }
            tip_qi_raw(tip_from_tip_iface(this), &*riid, ppv)
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn tip_iface_add_ref(this: *mut ITfTextInputProcessor) -> ULONG {
        tip_add_ref_raw(tip_from_tip_iface(this))
    }

    unsafe extern "system" fn tip_iface_release(this: *mut ITfTextInputProcessor) -> ULONG {
        tip_release_raw(tip_from_tip_iface(this))
    }

    unsafe extern "system" fn thread_sink_qi(
        this: *mut ITfThreadMgrEventSink,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if riid.is_null() {
                return E_INVALIDARG;
            }
            tip_qi_raw(tip_from_thread_sink(this), &*riid, ppv)
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn thread_sink_add_ref(this: *mut ITfThreadMgrEventSink) -> ULONG {
        tip_add_ref_raw(tip_from_thread_sink(this))
    }

    unsafe extern "system" fn thread_sink_release(this: *mut ITfThreadMgrEventSink) -> ULONG {
        tip_release_raw(tip_from_thread_sink(this))
    }

    unsafe extern "system" fn key_sink_qi(
        this: *mut ITfKeyEventSink,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if riid.is_null() {
                return E_INVALIDARG;
            }
            tip_qi_raw(tip_from_key_sink(this), &*riid, ppv)
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn key_sink_add_ref(this: *mut ITfKeyEventSink) -> ULONG {
        tip_add_ref_raw(tip_from_key_sink(this))
    }

    unsafe extern "system" fn key_sink_release(this: *mut ITfKeyEventSink) -> ULONG {
        tip_release_raw(tip_from_key_sink(this))
    }

    unsafe extern "system" fn comp_sink_qi(
        this: *mut ITfCompositionSink,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if riid.is_null() {
                return E_INVALIDARG;
            }
            tip_qi_raw(tip_from_comp_sink(this), &*riid, ppv)
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn comp_sink_add_ref(this: *mut ITfCompositionSink) -> ULONG {
        tip_add_ref_raw(tip_from_comp_sink(this))
    }

    unsafe extern "system" fn comp_sink_release(this: *mut ITfCompositionSink) -> ULONG {
        tip_release_raw(tip_from_comp_sink(this))
    }

    // ------------------------------------------------------------------------
    // ITfTextInputProcessor::Activate / Deactivate
    // ------------------------------------------------------------------------

    unsafe extern "system" fn tip_activate(
        this: *mut ITfTextInputProcessor,
        ptim: *mut ITfThreadMgr,
        tid: TfClientId,
    ) -> HRESULT {
        catch_unwind(|| {
            if this.is_null() || ptim.is_null() {
                return E_INVALIDARG;
            }
            let tip = tip_from_tip_iface(this);
            let state = &mut *(*tip).state.get();

            if !state.thread_mgr.is_null() {
                com_release(state.thread_mgr);
                state.thread_mgr = null_mut();
            }
            com_add_ref(ptim);
            state.thread_mgr = ptim;
            state.client_id = tid;
            state.has_focus = true;
            state.sync_config_if_needed(true);

            // Advise ITfThreadMgrEventSink via ITfSource
            let src_ptr = com_qi(ptim, &IID_ITfSource) as *mut ITfSource;
            if !src_ptr.is_null() {
                let hr = ((*(*src_ptr).lpVtbl).AdviseSink)(
                    src_ptr,
                    &IID_ITfThreadMgrEventSink,
                    BornomalaTip::thread_sink_ptr(tip) as *mut IUnknown,
                    &mut state.thread_mgr_sink_cookie,
                );
                com_release(src_ptr);
                if hr != S_OK {
                    tip_deactivate_internal(tip);
                    return E_FAIL;
                }
            }

            // Advise ITfKeyEventSink via ITfKeystrokeMgr
            let ks_ptr = com_qi(ptim, &IID_ITfKeystrokeMgr) as *mut ITfKeystrokeMgr;
            if !ks_ptr.is_null() {
                let hr = ((*(*ks_ptr).lpVtbl).AdviseKeyEventSink)(
                    ks_ptr,
                    tid,
                    BornomalaTip::key_sink_ptr(tip),
                    TRUE,
                );
                com_release(ks_ptr);
                if hr != S_OK {
                    tip_deactivate_internal(tip);
                    return E_FAIL;
                }
            }

            state.sync_yield_mutex();
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    unsafe fn tip_deactivate_internal(tip: *mut BornomalaTip) {
        if tip.is_null() {
            return;
        }
        let state = &mut *(*tip).state.get();
        state.has_focus = false;
        state.sync_yield_mutex();
        state.service.interrupt_composition();
        state.release_composition_handle();

        if !state.thread_mgr.is_null() {
            if state.client_id != TF_INVALID_COOKIE {
                let ks_ptr = com_qi(state.thread_mgr, &IID_ITfKeystrokeMgr) as *mut ITfKeystrokeMgr;
                if !ks_ptr.is_null() {
                    let _ = ((*(*ks_ptr).lpVtbl).UnadviseKeyEventSink)(ks_ptr, state.client_id);
                    com_release(ks_ptr);
                }
            }
            if state.thread_mgr_sink_cookie != TF_INVALID_COOKIE {
                let src_ptr = com_qi(state.thread_mgr, &IID_ITfSource) as *mut ITfSource;
                if !src_ptr.is_null() {
                    let _ = ((*(*src_ptr).lpVtbl).UnadviseSink)(
                        src_ptr,
                        state.thread_mgr_sink_cookie,
                    );
                    com_release(src_ptr);
                }
                state.thread_mgr_sink_cookie = TF_INVALID_COOKIE;
            }
            com_release(state.thread_mgr);
            state.thread_mgr = null_mut();
        }
        state.client_id = TF_INVALID_COOKIE;
    }

    unsafe extern "system" fn tip_deactivate(this: *mut ITfTextInputProcessor) -> HRESULT {
        catch_unwind(|| {
            if !this.is_null() {
                tip_deactivate_internal(tip_from_tip_iface(this));
            }
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    // ------------------------------------------------------------------------
    // ITfThreadMgrEventSink
    // ------------------------------------------------------------------------

    unsafe extern "system" fn thread_on_init_doc_mgr(
        _this: *mut ITfThreadMgrEventSink,
        _pdim: *mut ITfDocumentMgr,
    ) -> HRESULT {
        S_OK
    }

    unsafe extern "system" fn thread_on_uninit_doc_mgr(
        _this: *mut ITfThreadMgrEventSink,
        _pdim: *mut ITfDocumentMgr,
    ) -> HRESULT {
        S_OK
    }

    unsafe extern "system" fn thread_on_set_focus(
        this: *mut ITfThreadMgrEventSink,
        pdim_focus: *mut ITfDocumentMgr,
        _pdim_prev: *mut ITfDocumentMgr,
    ) -> HRESULT {
        catch_unwind(|| {
            if this.is_null() {
                return E_INVALIDARG;
            }
            let tip = tip_from_thread_sink(this);
            let state = &mut *(*tip).state.get();
            state.service.interrupt_composition();
            state.release_composition_handle();
            state.has_focus = !pdim_focus.is_null();
            state.sync_config_if_needed(true);
            state.sync_yield_mutex();
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn thread_on_push_context(
        _this: *mut ITfThreadMgrEventSink,
        _pic: *mut ITfContext,
    ) -> HRESULT {
        S_OK
    }

    unsafe extern "system" fn thread_on_pop_context(
        _this: *mut ITfThreadMgrEventSink,
        _pic: *mut ITfContext,
    ) -> HRESULT {
        S_OK
    }

    // ------------------------------------------------------------------------
    // ITfKeyEventSink
    // ------------------------------------------------------------------------

    unsafe extern "system" fn key_on_set_focus(
        this: *mut ITfKeyEventSink,
        f_foreground: WINBOOL,
    ) -> HRESULT {
        catch_unwind(|| {
            if this.is_null() {
                return E_INVALIDARG;
            }
            let tip = tip_from_key_sink(this);
            let state = &mut *(*tip).state.get();
            state.has_focus = f_foreground != 0;
            if !state.has_focus {
                state.service.interrupt_composition();
                state.release_composition_handle();
            }
            state.sync_config_if_needed(true);
            state.sync_yield_mutex();
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn key_on_test_key_down(
        this: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        w_param: WPARAM,
        _l_param: LPARAM,
        pf_eaten: *mut WINBOOL,
    ) -> HRESULT {
        catch_unwind(|| {
            if pf_eaten.is_null() {
                return E_POINTER;
            }
            *pf_eaten = FALSE;
            if this.is_null() || pic.is_null() {
                return E_INVALIDARG;
            }
            let tip = tip_from_key_sink(this);
            let state = &mut *(*tip).state.get();
            state.sync_config_if_needed(false);

            let vk = w_param as u32;
            let event = vk_to_key_event(vk, state.service.active_scheme());
            let eaten = state.service.should_eat_key(&event);

            if !eaten {
                // Keep layout chaining & inline triggers accurate when host receives keys in PassThrough
                if matches!(vk, 0x09 | 0x0D | 0x1B | 0x21..=0x28 | 0x2E) {
                    state.service.notify_host_navigation();
                } else if state.service.active_scheme() == InputScheme::PassThrough
                    && !event.ctrl
                    && !event.alt
                {
                    if let Some(ch) = event.ch {
                        state.service.record_passthrough_char(ch);
                    }
                }
            }
            *pf_eaten = if eaten { TRUE } else { FALSE };
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn key_on_test_key_up(
        _this: *mut ITfKeyEventSink,
        _pic: *mut ITfContext,
        _w_param: WPARAM,
        _l_param: LPARAM,
        pf_eaten: *mut WINBOOL,
    ) -> HRESULT {
        if pf_eaten.is_null() {
            return E_POINTER;
        }
        *pf_eaten = FALSE;
        S_OK
    }

    unsafe extern "system" fn key_on_key_down(
        this: *mut ITfKeyEventSink,
        pic: *mut ITfContext,
        w_param: WPARAM,
        _l_param: LPARAM,
        pf_eaten: *mut WINBOOL,
    ) -> HRESULT {
        catch_unwind(|| {
            if pf_eaten.is_null() {
                return E_POINTER;
            }
            *pf_eaten = FALSE;
            if this.is_null() || pic.is_null() {
                return E_INVALIDARG;
            }
            let tip = tip_from_key_sink(this);
            let state = &mut *(*tip).state.get();
            state.sync_config_if_needed(false);

            let vk = w_param as u32;
            let event = vk_to_key_event(vk, state.service.active_scheme());

            let consumed_flag = AtomicBool::new(false);
            let session = BornomalaEditSession::new_raw(pic, tip, event, &consumed_flag);
            let mut hr_session: HRESULT = S_OK;
            let hr = ((*(*pic).lpVtbl).RequestEditSession)(
                pic,
                state.client_id,
                session as *mut ITfEditSession,
                TF_ES_SYNC | TF_ES_READWRITE,
                &mut hr_session,
            );
            com_release(session as *mut ITfEditSession);

            if hr != S_OK || hr_session != S_OK {
                state.service.record_failure(hr as u32);
                state.sync_yield_mutex();
                return S_OK;
            }

            *pf_eaten = if consumed_flag.load(Ordering::Acquire) {
                TRUE
            } else {
                FALSE
            };
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn key_on_key_up(
        _this: *mut ITfKeyEventSink,
        _pic: *mut ITfContext,
        _w_param: WPARAM,
        _l_param: LPARAM,
        pf_eaten: *mut WINBOOL,
    ) -> HRESULT {
        if pf_eaten.is_null() {
            return E_POINTER;
        }
        *pf_eaten = FALSE;
        S_OK
    }

    unsafe extern "system" fn key_on_preserved_key(
        _this: *mut ITfKeyEventSink,
        _pic: *mut ITfContext,
        _rguid: *const GUID,
        pf_eaten: *mut WINBOOL,
    ) -> HRESULT {
        if pf_eaten.is_null() {
            return E_POINTER;
        }
        *pf_eaten = FALSE;
        S_OK
    }

    // ------------------------------------------------------------------------
    // ITfCompositionSink
    // ------------------------------------------------------------------------

    unsafe extern "system" fn comp_on_terminated(
        this: *mut ITfCompositionSink,
        _ec_write: TfEditCookie,
        _p_comp: *mut ITfComposition,
    ) -> HRESULT {
        catch_unwind(|| {
            if !this.is_null() {
                let tip = tip_from_comp_sink(this);
                let state = &mut *(*tip).state.get();
                state.release_composition_handle();
                state.service.interrupt_composition();
            }
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    // ------------------------------------------------------------------------
    // ITfEditSession & Direct Range/Composition Application
    // ------------------------------------------------------------------------

    #[repr(C)]
    struct BornomalaEditSession {
        vtbl: *const ITfEditSessionVtbl,
        ref_count: AtomicU32,
        context: *mut ITfContext,
        tip: *mut BornomalaTip,
        event: KeyEvent,
        consumed_flag: *const AtomicBool,
    }

    static EDIT_SESSION_VTBL: ITfEditSessionVtbl = ITfEditSessionVtbl {
        QueryInterface: es_query_interface,
        AddRef: es_add_ref,
        Release: es_release,
        DoEditSession: es_do_edit_session,
    };

    impl BornomalaEditSession {
        unsafe fn new_raw(
            context: *mut ITfContext,
            tip: *mut BornomalaTip,
            event: KeyEvent,
            consumed_flag: *const AtomicBool,
        ) -> *mut Self {
            com_add_ref(context);
            tip_add_ref_raw(tip);
            Box::into_raw(Box::new(Self {
                vtbl: &EDIT_SESSION_VTBL,
                ref_count: AtomicU32::new(1),
                context,
                tip,
                event,
                consumed_flag,
            }))
        }
    }

    impl Drop for BornomalaEditSession {
        fn drop(&mut self) {
            unsafe {
                if !self.context.is_null() {
                    com_release(self.context);
                }
                if !self.tip.is_null() {
                    tip_release_raw(self.tip);
                }
            }
        }
    }

    unsafe extern "system" fn es_query_interface(
        this: *mut ITfEditSession,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        catch_unwind(|| {
            if ppv.is_null() {
                return E_POINTER;
            }
            *ppv = null_mut();
            if this.is_null() || riid.is_null() {
                return E_INVALIDARG;
            }
            let r = &*riid;
            if guid_eq(r, &IID_IUnknown) || guid_eq(r, &IID_ITfEditSession) {
                es_add_ref(this);
                *ppv = this as *mut c_void;
                S_OK
            } else {
                E_NOINTERFACE
            }
        })
        .unwrap_or(E_FAIL)
    }

    unsafe extern "system" fn es_add_ref(this: *mut ITfEditSession) -> ULONG {
        if this.is_null() {
            return 0;
        }
        let es = &*(this as *mut BornomalaEditSession);
        es.ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn es_release(this: *mut ITfEditSession) -> ULONG {
        if this.is_null() {
            return 0;
        }
        let es = &*(this as *mut BornomalaEditSession);
        let prev = es.ref_count.fetch_sub(1, Ordering::Release);
        if prev == 1 {
            std::sync::atomic::fence(Ordering::Acquire);
            drop(Box::from_raw(this as *mut BornomalaEditSession));
            0
        } else {
            prev.saturating_sub(1)
        }
    }

    unsafe extern "system" fn es_do_edit_session(
        this: *mut ITfEditSession,
        ec: TfEditCookie,
    ) -> HRESULT {
        catch_unwind(|| {
            if this.is_null() {
                return E_INVALIDARG;
            }
            let es = &*(this as *mut BornomalaEditSession);
            let state = &mut *(*es.tip).state.get();

            let Some(action) = state.service.process_key_raw(es.event.clone()) else {
                return S_OK;
            };

            let consumed = apply_action_in_edit_session(ec, es.context, es.tip, state, &action);
            if !es.consumed_flag.is_null() {
                (*es.consumed_flag).store(consumed, Ordering::Release);
            }
            S_OK
        })
        .unwrap_or(E_FAIL)
    }

    unsafe fn collapse_and_select_end(
        ec: TfEditCookie,
        ctx: *mut ITfContext,
        range: *mut ITfRange,
    ) {
        if range.is_null() {
            return;
        }
        let _ = ((*(*range).lpVtbl).Collapse)(range, ec, TF_ANCHOR_END);
        let sel = TF_SELECTION {
            range,
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: FALSE,
            },
        };
        let _ = ((*(*ctx).lpVtbl).SetSelection)(ctx, ec, 1, &sel);
    }

    unsafe fn insert_at_selection(
        ec: TfEditCookie,
        ctx: *mut ITfContext,
        text: &str,
        out_range: Option<&mut *mut ITfRange>,
    ) -> bool {
        let ins_ptr = com_qi(ctx, &IID_ITfInsertAtSelection) as *mut ITfInsertAtSelection;
        if ins_ptr.is_null() {
            return false;
        }
        let utf16: Vec<WCHAR> = text.encode_utf16().collect();
        let mut range: *mut ITfRange = null_mut();
        let hr = ((*(*ins_ptr).lpVtbl).InsertTextAtSelection)(
            ins_ptr,
            ec,
            0,
            utf16.as_ptr(),
            utf16.len() as LONG,
            &mut range,
        );
        com_release(ins_ptr);
        if hr == S_OK && !range.is_null() {
            collapse_and_select_end(ec, ctx, range);
            if let Some(slot) = out_range {
                *slot = range;
            } else {
                com_release(range);
            }
            true
        } else {
            false
        }
    }

    unsafe fn replace_or_delete_before_caret(
        ec: TfEditCookie,
        ctx: *mut ITfContext,
        delete_chars: usize,
        text: &str,
    ) -> bool {
        let mut sel = TF_SELECTION {
            range: null_mut(),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: FALSE,
            },
        };
        let mut fetched: ULONG = 0;
        let hr = ((*(*ctx).lpVtbl).GetSelection)(
            ctx,
            ec,
            TF_DEFAULT_SELECTION,
            1,
            &mut sel,
            &mut fetched,
        );
        if hr != S_OK || fetched == 0 || sel.range.is_null() {
            return false;
        }

        let range = sel.range;
        let _ = ((*(*range).lpVtbl).Collapse)(range, ec, TF_ANCHOR_START);
        if delete_chars > 0 {
            let mut shifted: LONG = 0;
            let _ = ((*(*range).lpVtbl).ShiftStart)(
                range,
                ec,
                -(delete_chars as LONG),
                &mut shifted,
                null(),
            );
        }
        let utf16: Vec<WCHAR> = text.encode_utf16().collect();
        let set_hr = ((*(*range).lpVtbl).SetText)(
            range,
            ec,
            0,
            if utf16.is_empty() {
                null()
            } else {
                utf16.as_ptr()
            },
            utf16.len() as LONG,
        );
        collapse_and_select_end(ec, ctx, range);
        com_release(range);
        set_hr == S_OK
    }

    unsafe fn apply_action_in_edit_session(
        ec: TfEditCookie,
        ctx: *mut ITfContext,
        tip: *mut BornomalaTip,
        state: &mut TipRuntimeState,
        action: &EngineAction,
    ) -> bool {
        let mut consumed = action.consumed;

        // 1. Active or newly starting Phonetic inline composition
        if let Some(ref comp_text) = action.composition {
            let utf16: Vec<WCHAR> = comp_text.encode_utf16().collect();
            if !state.active_composition.is_null() {
                let comp = state.active_composition;
                let mut range: *mut ITfRange = null_mut();
                if ((*(*comp).lpVtbl).GetRange)(comp, &mut range) == S_OK && !range.is_null() {
                    let _ = ((*(*range).lpVtbl).SetText)(
                        range,
                        ec,
                        0,
                        if utf16.is_empty() {
                            null()
                        } else {
                            utf16.as_ptr()
                        },
                        utf16.len() as LONG,
                    );
                    collapse_and_select_end(ec, ctx, range);
                    com_release(range);
                    state.comp_char_len = comp_text.chars().count();
                    return true;
                }
            }

            // Start fresh native TSF composition span
            let ins_ptr = com_qi(ctx, &IID_ITfInsertAtSelection) as *mut ITfInsertAtSelection;
            let ctx_comp_ptr =
                com_qi(ctx, &IID_ITfContextComposition) as *mut ITfContextComposition;
            if !ins_ptr.is_null() && !ctx_comp_ptr.is_null() {
                let mut range: *mut ITfRange = null_mut();
                let hr_ins = ((*(*ins_ptr).lpVtbl).InsertTextAtSelection)(
                    ins_ptr,
                    ec,
                    0,
                    utf16.as_ptr(),
                    utf16.len() as LONG,
                    &mut range,
                );
                if hr_ins == S_OK && !range.is_null() {
                    let mut new_comp: *mut ITfComposition = null_mut();
                    let hr_sc = ((*(*ctx_comp_ptr).lpVtbl).StartComposition)(
                        ctx_comp_ptr,
                        ec,
                        range,
                        BornomalaTip::comp_sink_ptr(tip),
                        &mut new_comp,
                    );
                    collapse_and_select_end(ec, ctx, range);
                    com_release(range);
                    if hr_sc == S_OK && !new_comp.is_null() {
                        state.active_composition = new_comp;
                        state.comp_char_len = comp_text.chars().count();
                    }
                    consumed = true;
                }
            }
            if !ins_ptr.is_null() {
                com_release(ins_ptr);
            }
            if !ctx_comp_ptr.is_null() {
                com_release(ctx_comp_ptr);
            }
            return consumed;
        }

        // 2. Finalizing/ending an existing composition (commit, space, enter, cancel, or macro)
        if !state.active_composition.is_null() {
            let comp = state.active_composition;
            let mut range: *mut ITfRange = null_mut();
            if ((*(*comp).lpVtbl).GetRange)(comp, &mut range) == S_OK && !range.is_null() {
                for edit in &action.edits {
                    match edit {
                        TextEdit::Insert(text) => {
                            let utf16: Vec<WCHAR> = text.encode_utf16().collect();
                            let _ = ((*(*range).lpVtbl).SetText)(
                                range,
                                ec,
                                0,
                                if utf16.is_empty() { null() } else { utf16.as_ptr() },
                                utf16.len() as LONG,
                            );
                            collapse_and_select_end(ec, ctx, range);
                            consumed = true;
                        }
                        TextEdit::ReplaceLast { count, text } => {
                            let outside = count.saturating_sub(state.comp_char_len);
                            if outside > 0 {
                                let mut shifted: LONG = 0;
                                let _ = ((*(*range).lpVtbl).ShiftStart)(
                                    range,
                                    ec,
                                    -(outside as LONG),
                                    &mut shifted,
                                    null(),
                                );
                            }
                            let utf16: Vec<WCHAR> = text.encode_utf16().collect();
                            let _ = ((*(*range).lpVtbl).SetText)(
                                range,
                                ec,
                                0,
                                if utf16.is_empty() { null() } else { utf16.as_ptr() },
                                utf16.len() as LONG,
                            );
                            collapse_and_select_end(ec, ctx, range);
                            consumed = true;
                        }
                        TextEdit::DeleteBack(count) => {
                            let outside = count.saturating_sub(state.comp_char_len);
                            if outside > 0 {
                                let mut shifted: LONG = 0;
                                let _ = ((*(*range).lpVtbl).ShiftStart)(
                                    range,
                                    ec,
                                    -(outside as LONG),
                                    &mut shifted,
                                    null(),
                                );
                            }
                            let _ = ((*(*range).lpVtbl).SetText)(range, ec, 0, null(), 0);
                            collapse_and_select_end(ec, ctx, range);
                            consumed = true;
                        }
                        TextEdit::PassThrough => {}
                    }
                }
                com_release(range);
            }
            let _ = ((*(*comp).lpVtbl).EndComposition)(comp, ec);
            state.release_composition_handle();
            return consumed;
        }

        // 3. Direct non-composition edits (ClassicUnicode, UniJoy, National, Probhat, Ansi, Kothay)
        for edit in &action.edits {
            match edit {
                TextEdit::Insert(text) => {
                    if insert_at_selection(ec, ctx, text, None) {
                        consumed = true;
                    }
                }
                TextEdit::ReplaceLast { count, text } => {
                    if replace_or_delete_before_caret(ec, ctx, *count, text) {
                        consumed = true;
                    }
                }
                TextEdit::DeleteBack(count) => {
                    if replace_or_delete_before_caret(ec, ctx, *count, "") {
                        consumed = true;
                    }
                }
                TextEdit::PassThrough => {}
            }
        }
        consumed
    }

    // ------------------------------------------------------------------------
    // DLL Exports: DllGetClassObject, DllCanUnloadNow, DllRegister/Unregister
    // ------------------------------------------------------------------------

    pub unsafe fn dll_get_class_object(
        rclsid: *const GUID,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() {
            return E_POINTER;
        }
        *ppv = null_mut();
        if rclsid.is_null() && riid.is_null() {
            return S_OK;
        }
        if rclsid.is_null() || riid.is_null() {
            return E_INVALIDARG;
        }
        if !guid_eq(&*rclsid, &CLSID_BORNOMALA) {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let cf = BornomalaClassFactory::new_raw();
        let hr = cf_query_interface(cf as *mut IClassFactory, riid, ppv);
        cf_release(cf as *mut IClassFactory);
        hr
    }

    pub fn dll_can_unload_now() -> HRESULT {
        if ACTIVE_OBJECTS.load(Ordering::Acquire) == 0 && SERVER_LOCKS.load(Ordering::Acquire) == 0 {
            S_OK
        } else {
            S_FALSE
        }
    }

    unsafe fn reg_write_sz(subkey: &str, value_name: Option<&str>, data: &str) -> bool {
        let subkey_w = to_wide_null(subkey);
        let mut hkey: HKEY = null_mut();
        let res = RegCreateKeyExW(
            HKEY_CLASSES_ROOT,
            subkey_w.as_ptr(),
            0,
            null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            null(),
            &mut hkey,
            null_mut(),
        );
        if res != ERROR_SUCCESS || hkey.is_null() {
            return false;
        }
        let val_w = value_name.map(to_wide_null);
        let val_ptr = val_w.as_ref().map_or(null(), |v| v.as_ptr());
        let data_w = to_wide_null(data);
        let cb_data = (data_w.len() * std::mem::size_of::<WCHAR>()) as DWORD;
        let set_res = RegSetValueExW(
            hkey,
            val_ptr,
            0,
            REG_SZ,
            data_w.as_ptr() as *const u8,
            cb_data,
        );
        RegCloseKey(hkey);
        set_res == ERROR_SUCCESS
    }

    unsafe fn module_path_wide() -> Vec<WCHAR> {
        let mut hinst = DLL_INSTANCE.load(Ordering::Acquire) as HINSTANCE;
        if hinst.is_null() {
            const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: DWORD = 0x0000_0004;
            const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: DWORD = 0x0000_0002;
            let _ = GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                    | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                module_path_wide as *const WCHAR,
                &mut hinst,
            );
        }
        let mut buf = vec![0u16; 1024];
        let len = GetModuleFileNameW(hinst, buf.as_mut_ptr(), buf.len() as DWORD) as usize;
        buf.truncate(len);
        buf
    }

    pub unsafe fn dll_register_server() -> HRESULT {
        let mod_w = module_path_wide();
        if mod_w.is_empty() {
            return E_FAIL;
        }
        let mod_path = String::from_utf16_lossy(&mod_w);
        let clsid_key = format!("CLSID\\{}", CLSID_BORNOMALA_STR);
        let inproc_key = format!("CLSID\\{}\\InprocServer32", CLSID_BORNOMALA_STR);

        if !reg_write_sz(&clsid_key, None, "Bornomala Bangla Text Service")
            || !reg_write_sz(&inproc_key, None, &mod_path)
            || !reg_write_sz(&inproc_key, Some("ThreadingModel"), "Apartment")
        {
            return E_FAIL;
        }

        let co_hr = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        let need_uninit = co_hr == S_OK || co_hr == S_FALSE;
        if co_hr != S_OK && co_hr != S_FALSE && co_hr != RPC_E_CHANGED_MODE {
            return E_FAIL;
        }

        let mut ok = false;
        let mut profiles: *mut ITfInputProcessorProfiles = null_mut();
        let hr_p = CoCreateInstance(
            &CLSID_TF_InputProcessorProfiles,
            null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ITfInputProcessorProfiles,
            &mut profiles as *mut *mut ITfInputProcessorProfiles as *mut *mut c_void,
        );
        if hr_p == S_OK && !profiles.is_null() {
            let hr_reg = ((*(*profiles).lpVtbl).Register)(profiles, &CLSID_BORNOMALA);
            if hr_reg == S_OK {
                let desc_w: Vec<WCHAR> = "Bornomala (বর্ণমালা)".encode_utf16().collect();
                for &langid in &[LANGID_BN_BD, LANGID_BN_IN] {
                    let _ = ((*(*profiles).lpVtbl).AddLanguageProfile)(
                        profiles,
                        &CLSID_BORNOMALA,
                        langid,
                        &GUID_PROFILE,
                        desc_w.as_ptr(),
                        desc_w.len() as ULONG,
                        mod_w.as_ptr(),
                        mod_w.len() as ULONG,
                        0,
                    );
                    let _ = ((*(*profiles).lpVtbl).EnableLanguageProfile)(
                        profiles,
                        &CLSID_BORNOMALA,
                        langid,
                        &GUID_PROFILE,
                        TRUE,
                    );
                    let _ = ((*(*profiles).lpVtbl).EnableLanguageProfileByDefault)(
                        profiles,
                        &CLSID_BORNOMALA,
                        langid,
                        &GUID_PROFILE,
                        TRUE,
                    );
                }
                ok = true;
            }
            com_release(profiles);
        }

        let mut cat_mgr: *mut ITfCategoryMgr = null_mut();
        let hr_c = CoCreateInstance(
            &CLSID_TF_CategoryMgr,
            null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ITfCategoryMgr,
            &mut cat_mgr as *mut *mut ITfCategoryMgr as *mut *mut c_void,
        );
        if hr_c == S_OK && !cat_mgr.is_null() {
            let _ = ((*(*cat_mgr).lpVtbl).RegisterCategory)(
                cat_mgr,
                &CLSID_BORNOMALA,
                &GUID_TFCAT_TIP_KEYBOARD,
                &CLSID_BORNOMALA,
            );
            com_release(cat_mgr);
        }

        if need_uninit {
            CoUninitialize();
        }

        if ok { S_OK } else { E_FAIL }
    }

    pub unsafe fn dll_unregister_server() -> HRESULT {
        let co_hr = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        let need_uninit = co_hr == S_OK || co_hr == S_FALSE;

        if co_hr == S_OK || co_hr == S_FALSE || co_hr == RPC_E_CHANGED_MODE {
            let mut cat_mgr: *mut ITfCategoryMgr = null_mut();
            if CoCreateInstance(
                &CLSID_TF_CategoryMgr,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ITfCategoryMgr,
                &mut cat_mgr as *mut *mut ITfCategoryMgr as *mut *mut c_void,
            ) == S_OK
                && !cat_mgr.is_null()
            {
                let _ = ((*(*cat_mgr).lpVtbl).UnregisterCategory)(
                    cat_mgr,
                    &CLSID_BORNOMALA,
                    &GUID_TFCAT_TIP_KEYBOARD,
                    &CLSID_BORNOMALA,
                );
                com_release(cat_mgr);
            }

            let mut profiles: *mut ITfInputProcessorProfiles = null_mut();
            if CoCreateInstance(
                &CLSID_TF_InputProcessorProfiles,
                null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ITfInputProcessorProfiles,
                &mut profiles as *mut *mut ITfInputProcessorProfiles as *mut *mut c_void,
            ) == S_OK
                && !profiles.is_null()
            {
                for &langid in &[LANGID_BN_BD, LANGID_BN_IN] {
                    let _ = ((*(*profiles).lpVtbl).RemoveLanguageProfile)(
                        profiles,
                        &CLSID_BORNOMALA,
                        langid,
                        &GUID_PROFILE,
                    );
                }
                let _ = ((*(*profiles).lpVtbl).Unregister)(profiles, &CLSID_BORNOMALA);
                com_release(profiles);
            }
        }

        if need_uninit {
            CoUninitialize();
        }

        let inproc_w = to_wide_null(&format!("CLSID\\{}\\InprocServer32", CLSID_BORNOMALA_STR));
        let clsid_w = to_wide_null(&format!("CLSID\\{}", CLSID_BORNOMALA_STR));
        RegDeleteKeyW(HKEY_CLASSES_ROOT, inproc_w.as_ptr());
        RegDeleteKeyW(HKEY_CLASSES_ROOT, clsid_w.as_ptr());
        S_OK
    }
}

// ============================================================================
// Standard Windows COM DLL Entry Points (Panic-Safe FFI Boundary)
// ============================================================================

#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    catch_unwind(|| {
        #[cfg(target_os = "windows")]
        {
            win_impl::dll_get_class_object(rclsid, riid, ppv)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (rclsid, riid);
            if !ppv.is_null() {
                *ppv = std::ptr::null_mut();
            }
            S_OK
        }
    })
    .unwrap_or(E_FAIL)
}

#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    catch_unwind(|| {
        #[cfg(target_os = "windows")]
        {
            win_impl::dll_can_unload_now()
        }
        #[cfg(not(target_os = "windows"))]
        {
            S_OK
        }
    })
    .unwrap_or(S_FALSE)
}

#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    catch_unwind(|| {
        #[cfg(target_os = "windows")]
        {
            win_impl::dll_register_server()
        }
        #[cfg(not(target_os = "windows"))]
        {
            S_OK
        }
    })
    .unwrap_or(E_FAIL)
}

#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    catch_unwind(|| {
        #[cfg(target_os = "windows")]
        {
            win_impl::dll_unregister_server()
        }
        #[cfg(not(target_os = "windows"))]
        {
            S_OK
        }
    })
    .unwrap_or(E_FAIL)
}
