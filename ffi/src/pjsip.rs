#![allow(dead_code)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use crate::*;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

pub const PJSIP_TRANSPORT_TLS: c_int = 3;
pub const PJSIP_TRANSPORT_UDP: c_int = 1;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_transport {
    pub type_: c_int,
    pub local_name: pj_str_t,
    pub remote_name: pj_str_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_tpfactory {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_tls_setting {
    pub ca_list_file: pj_str_t,
    pub cert_file: pj_str_t,
    pub privkey_file: pj_str_t,
    pub password: pj_str_t,
    pub method: c_int,
    pub proto: c_int,
    pub ciphers_num: c_int,
    pub ciphers: *mut c_int,
    pub verify_server: pj_bool_t,
    pub verify_client: pj_bool_t,
    pub require_client_cert: pj_bool_t,
    pub qos_ignore_error: pj_bool_t,
}

impl Default for pjsip_tls_setting {
    fn default() -> Self {
        Self {
            ca_list_file: pj_str_t {
                ptr: ptr::null_mut(),
                slen: 0,
            },
            cert_file: pj_str_t {
                ptr: ptr::null_mut(),
                slen: 0,
            },
            privkey_file: pj_str_t {
                ptr: ptr::null_mut(),
                slen: 0,
            },
            password: pj_str_t {
                ptr: ptr::null_mut(),
                slen: 0,
            },
            method: 0,
            proto: 0,
            ciphers_num: 0,
            ciphers: ptr::null_mut(),
            verify_server: PJ_TRUE,
            verify_client: PJ_FALSE,
            require_client_cert: PJ_FALSE,
            qos_ignore_error: PJ_TRUE,
        }
    }
}

unsafe extern "C" {
    pub unsafe fn pjsip_tls_transport_start(
        endpt: *mut pjsip_endpoint,
        opt: *mut pjsip_tls_setting,
        local: *const pjsip_host_port,
        a_name: *const pjsip_host_port,
        async_cnt: c_int,
        p_factory: *mut *mut pjsip_tpfactory,
    ) -> pj_status_t;

    pub unsafe fn pjsip_udp_transport_start(
        endpt: *mut pjsip_endpoint,
        local: *const pjsip_host_port,
        a_name: *const pjsip_host_port,
        async_cnt: c_int,
        p_transport: *mut *mut pjsip_transport,
    ) -> pj_status_t;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_host_port {
    pub host: pj_str_t,
    pub port: u16,
}

pub const PJSIP_TLSV1_2_METHOD: c_int = 4;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_uri {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_sip_uri {
    pub vptr: *const c_void,
    pub user: pj_str_t,
    pub passwd: pj_str_t,
    pub host: pj_str_t,
    pub port: u16,
    pub user_param: pj_str_t,
    pub method_param: pj_str_t,
    pub transport_param: pj_str_t,
    pub ttl_param: i32,
    pub lr_param: pj_bool_t,
    pub maddr_param: pj_str_t,
    pub other_param: pj_str_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_dialog {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_inv_session {
    _unused: [u8; 0],
}

pub const PJSIP_INV_STATE_NULL: c_int = 0;
pub const PJSIP_INV_STATE_CALLING: c_int = 1;
pub const PJSIP_INV_STATE_INCOMING: c_int = 2;
pub const PJSIP_INV_STATE_EARLY: c_int = 3;
pub const PJSIP_INV_STATE_CONNECTING: c_int = 4;
pub const PJSIP_INV_STATE_CONFIRMED: c_int = 5;
pub const PJSIP_INV_STATE_DISCONNECTED: c_int = 6;

unsafe extern "C" {
    pub unsafe fn pjsip_inv_create_uac(
        dlg: *mut pjsip_dialog,
        local_sdp: *mut pjmedia_sdp_session,
        options: c_int,
        p_inv: *mut *mut pjsip_inv_session,
    ) -> pj_status_t;

    pub unsafe fn pjsip_inv_send_msg(
        inv: *mut pjsip_inv_session,
        tdata: *mut pjsip_tx_data,
    ) -> pj_status_t;

    pub unsafe fn pjsip_inv_terminate(inv: *mut pjsip_inv_session, st_code: c_int) -> pj_status_t;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_session {
    pub origin: pjmedia_sdp_origin,
    pub name: pj_str_t,
    pub conn: *mut pjmedia_sdp_conn,
    pub bandwidth_count: c_int,
    pub bandwidth: *mut pjmedia_sdp_bandw,
    pub time_count: c_int,
    pub time: *mut pjmedia_sdp_time,
    pub attr_count: c_int,
    pub attr: *mut *mut pjmedia_sdp_attr,
    pub media_count: c_int,
    pub media: *mut *mut pjmedia_sdp_media,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_origin {
    pub user: pj_str_t,
    pub id: u32,
    pub version: u32,
    pub net_type: pj_str_t,
    pub addr_type: pj_str_t,
    pub addr: pj_str_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_conn {
    pub net_type: pj_str_t,
    pub addr_type: pj_str_t,
    pub addr: pj_str_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_bandw {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_time {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_attr {
    pub name: pj_str_t,
    pub value: pj_str_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_media {
    pub desc: pjmedia_sdp_media_desc,
    pub conn: *mut pjmedia_sdp_conn,
    pub bandwidth_count: c_int,
    pub bandwidth: *mut pjmedia_sdp_bandw,
    pub attr_count: c_int,
    pub attr: *mut *mut pjmedia_sdp_attr,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_sdp_media_desc {
    pub media: pj_str_t,
    pub port: u16,
    pub port_count: c_int,
    pub transport: pj_str_t,
    pub fmt_count: c_int,
    pub fmt: [pj_str_t; 32],
}

pub const PJSIP_H_FROM: *const c_char = b"From\0".as_ptr() as *const c_char;
pub const PJSIP_H_TO: *const c_char = b"To\0".as_ptr() as *const c_char;
pub const PJSIP_H_CALL_ID: *const c_char = b"Call-ID\0".as_ptr() as *const c_char;
pub const PJSIP_H_CSEQ: *const c_char = b"CSeq\0".as_ptr() as *const c_char;
pub const PJSIP_H_VIA: *const c_char = b"Via\0".as_ptr() as *const c_char;
pub const PJSIP_H_CONTACT: *const c_char = b"Contact\0".as_ptr() as *const c_char;

// Audio device types
pub const PJMEDIA_AUD_DEV_CAP_INPUT_MUTE: c_int = 0x01;
pub const PJMEDIA_AUD_DEV_CAP_OUTPUT_MUTE: c_int = 0x02;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_aud_dev_info {
    pub name: [c_char; 64],
    pub input_count: c_int,
    pub output_count: c_int,
    pub default_samples_per_sec: c_int,
    pub driver: [c_char; 32],
    pub caps: c_int,
    pub routes: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_aud_stream {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_aud_param {
    pub dir: c_int,
    pub rec_id: c_int,
    pub play_id: c_int,
    pub clock_rate: c_int,
    pub channel_count: c_int,
    pub samples_per_frame: c_int,
    pub bits_per_sample: c_int,
    pub flags: c_int,
    pub format: c_int,
    pub input_latency_ms: c_int,
    pub output_latency_ms: c_int,
}

pub const PJMEDIA_DIR_CAPTURE: c_int = 1;
pub const PJMEDIA_DIR_PLAYBACK: c_int = 2;
pub const PJMEDIA_DIR_CAPTURE_PLAYBACK: c_int = 3;

unsafe extern "C" {
    pub unsafe fn pjmedia_aud_dev_count() -> c_int;
    pub unsafe fn pjmedia_aud_dev_get_info(id: c_int, info: *mut pjmedia_aud_dev_info) -> pj_status_t;
    pub unsafe fn pjmedia_aud_dev_default_param(id: c_int, param: *mut pjmedia_aud_param) -> pj_status_t;
    pub unsafe fn pjmedia_aud_stream_create(
        param: *const pjmedia_aud_param,
        rec_cb: Option<
            unsafe extern "C" fn(
                *mut pjmedia_aud_stream,
                *mut c_void,
                *mut c_void,
                c_int,
            ) -> pj_status_t,
        >,
        play_cb: Option<
            unsafe extern "C" fn(
                *mut pjmedia_aud_stream,
                *mut c_void,
                *mut c_void,
                c_int,
            ) -> pj_status_t,
        >,
        user_data: *mut c_void,
        p_strm: *mut *mut pjmedia_aud_stream,
    ) -> pj_status_t;
    pub unsafe fn pjmedia_aud_stream_start(strm: *mut pjmedia_aud_stream) -> pj_status_t;
    pub unsafe fn pjmedia_aud_stream_stop(strm: *mut pjmedia_aud_stream) -> pj_status_t;
    pub unsafe fn pjmedia_aud_stream_destroy(strm: *mut pjmedia_aud_stream) -> pj_status_t;
    pub unsafe fn pjmedia_aud_stream_set_cap(
        strm: *mut pjmedia_aud_stream,
        cap: c_int,
        value: *const c_void,
    ) -> pj_status_t;
}

unsafe extern "C" {
    pub unsafe fn pjmedia_sdp_parse(
        pool: *mut pj_pool_t,
        buf: *mut c_char,
        len: c_int,
        p_sdp: *mut *mut pjmedia_sdp_session,
    ) -> pj_status_t;
}

// RTP/SRTP transport
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_transport {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_rtp_session {
    pub out_pt: c_int,
    pub out_clock_rate: c_int,
    pub out_seq: u16,
    pub out_ts: u32,
    pub peer_ssrc: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_srtp_crypto {
    pub key: pj_str_t,
    pub name: pj_str_t,
    pub flags: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_srtp_info {
    pub active: pj_bool_t,
    pub rx_policy: pjmedia_srtp_crypto,
    pub tx_policy: pjmedia_srtp_crypto,
}

pub const PJMEDIA_SRTP_DISABLED: c_int = 0;
pub const PJMEDIA_SRTP_OPTIONAL: c_int = 1;
pub const PJMEDIA_SRTP_MANDATORY: c_int = 2;

unsafe extern "C" {
    pub unsafe fn pjmedia_transport_udp_create(
        endpt: *mut pjmedia_endpt,
        name: *const c_char,
        port: c_int,
        options: c_int,
        p_tp: *mut *mut pjmedia_transport,
    ) -> pj_status_t;

    pub unsafe fn pjmedia_transport_srtp_create(
        endpt: *mut pjmedia_endpt,
        tp: *mut pjmedia_transport,
        opt: *const pjmedia_srtp_setting,
        p_tp: *mut *mut pjmedia_transport,
    ) -> pj_status_t;

    pub unsafe fn pjmedia_transport_media_start(
        tp: *mut pjmedia_transport,
        pool: *mut pj_pool_t,
        local_sdp: *const pjmedia_sdp_session,
        remote_sdp: *const pjmedia_sdp_session,
        media_idx: c_int,
    ) -> pj_status_t;

    pub unsafe fn pjmedia_transport_media_stop(tp: *mut pjmedia_transport) -> pj_status_t;

    pub unsafe fn pjmedia_transport_close(tp: *mut pjmedia_transport) -> pj_status_t;

    pub unsafe fn pjmedia_endpt_create(
        pf: *mut pj_pool_factory,
        ioqueue: *mut c_void,
        worker_cnt: c_int,
        p_endpt: *mut *mut pjmedia_endpt,
    ) -> pj_status_t;

    pub unsafe fn pjmedia_endpt_destroy(endpt: *mut pjmedia_endpt) -> pj_status_t;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_endpt {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjmedia_srtp_setting {
    pub crypto_count: c_int,
    pub crypto: [pjmedia_srtp_crypto; 16],
    pub use_: c_int,
    pub close_member_tp: pj_bool_t,
}

impl Default for pjmedia_srtp_setting {
    fn default() -> Self {
        Self {
            crypto_count: 0,
            crypto: unsafe { std::mem::zeroed() },
            use_: PJMEDIA_SRTP_DISABLED,
            close_member_tp: PJ_TRUE,
        }
    }
}

// Dialog creation for INVITE
unsafe extern "C" {
    pub unsafe fn pjsip_dlg_create_uac(
        ua: *mut pjsip_user_agent,
        local_uri: *const pj_str_t,
        local_contact: *const pj_str_t,
        remote_uri: *const pj_str_t,
        target: *const pj_str_t,
        p_dlg: *mut *mut pjsip_dialog,
    ) -> pj_status_t;

    pub unsafe fn pjsip_inv_invite(
        inv: *mut pjsip_inv_session,
        p_tdata: *mut *mut pjsip_tx_data,
    ) -> pj_status_t;

    pub unsafe fn pjsip_inv_end_session(
        inv: *mut pjsip_inv_session,
        st_code: c_int,
        st_text: *const pj_str_t,
        p_tdata: *mut *mut pjsip_tx_data,
    ) -> pj_status_t;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pjsip_user_agent {
    _unused: [u8; 0],
}
