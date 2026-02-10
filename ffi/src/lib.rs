#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub mod pjsip;

pub use pjsip::*;

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pj_str_t {
    pub ptr: *mut c_char,
    pub slen: i32,
}

impl pj_str_t {
    pub fn from_str(s: &str) -> Result<Self, std::ffi::NulError> {
        let cstring = CString::new(s)?;
        let len = cstring.as_bytes().len() as i32;
        let ptr = cstring.into_raw();
        Ok(pj_str_t { ptr, slen: len })
    }

    pub unsafe fn to_string(&self) -> Option<String> {
        if self.ptr.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts(self.ptr as *const u8, self.slen as usize);
        String::from_utf8(slice.to_vec()).ok()
    }
}

pub type pj_status_t = c_int;

pub const PJ_SUCCESS: pj_status_t = 0;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pj_pool_t {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pj_pool_factory {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_endpoint {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_module {
    pub name: pj_str_t,
    pub id: c_int,
    pub priority: c_int,
    pub load: Option<unsafe extern "C" fn(*mut pjsip_module) -> pj_status_t>,
    pub start: Option<unsafe extern "C" fn(*mut pjsip_module) -> pj_status_t>,
    pub stop: Option<unsafe extern "C" fn(*mut pjsip_module) -> pj_status_t>,
    pub unload: Option<unsafe extern "C" fn(*mut pjsip_module) -> pj_status_t>,
    pub on_rx_request: Option<unsafe extern "C" fn(*mut pjsip_rx_data) -> pj_bool_t>,
    pub on_rx_response: Option<unsafe extern "C" fn(*mut pjsip_rx_data) -> pj_bool_t>,
    pub on_tx_request: Option<unsafe extern "C" fn(*mut pjsip_tx_data) -> pj_bool_t>,
    pub on_tx_response: Option<unsafe extern "C" fn(*mut pjsip_tx_data) -> pj_bool_t>,
    pub on_tsx_state: Option<unsafe extern "C" fn(*mut pjsip_transaction, *mut pjsip_event)>,
}

pub type pj_bool_t = c_int;
pub const PJ_FALSE: pj_bool_t = 0;
pub const PJ_TRUE: pj_bool_t = 1;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_rx_data {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_tx_data {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_transaction {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_event {
    _unused: [u8; 0],
}

extern "C" {
    pub fn pj_init() -> pj_status_t;
    pub fn pj_shutdown() -> pj_status_t;
    pub fn pj_create_memory_pool(
        pf: *mut pj_pool_factory,
        name: *const c_char,
        initial_size: u32,
        increment: u32,
        callback: *mut c_void,
    ) -> *mut pj_pool_t;
    pub fn pj_pool_release(pool: *mut pj_pool_t);

    pub fn pjsip_endpt_create(
        pf: *mut pj_pool_factory,
        name: *const c_char,
        endpt: *mut *mut pjsip_endpoint,
    ) -> pj_status_t;

    pub fn pjsip_endpt_destroy(endpt: *mut pjsip_endpoint);
    pub fn pjsip_endpt_handle_events(
        endpt: *mut pjsip_endpoint,
        max_timeout: *mut pj_time_val,
    ) -> pj_status_t;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pj_time_val {
    pub sec: i32,
    pub msec: i32,
}

pub fn pj_get_version_str() -> &'static str {
    unsafe {
        let version = pj_get_version_ffi();
        std::ffi::CStr::from_ptr(version)
            .to_str()
            .unwrap_or("unknown")
    }
}

extern "C" {
    fn pj_get_version_ffi() -> *const c_char;
}

pub fn check_status(status: pj_status_t) -> Result<(), i32> {
    if status == PJ_SUCCESS {
        Ok(())
    } else {
        Err(status)
    }
}
