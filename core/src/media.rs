use crate::{VoiceError, VoiceResult};
use base64::Engine;
use rand::RngCore;
use std::ffi::CString;
use std::ptr;
use tracing::{debug, info};
use voice_ffi::{
    check_status, pj_create_memory_pool, pj_pool_factory, pj_pool_release, pj_pool_t,
    pjmedia_endpt, pjmedia_sdp_parse, pjmedia_sdp_session, pjmedia_transport,
    pjmedia_transport_close, pjmedia_transport_media_stop, pjmedia_transport_srtp_create,
    pjmedia_transport_udp_create, PJ_SUCCESS,
};

#[derive(Debug)]
pub struct MediaSession {
    local_port: u16,
    remote_port: u16,
    remote_ip: String,
    local_ip: String,
    codec: Codec,
    srtp_enabled: bool,
    srtp_crypto_suite: Option<SrtpCryptoSuite>,
    dtmf_payload_type: u8,
    ptime_ms: u32,
    transport: Option<*mut pjmedia_transport>,
    pool: Option<*mut pj_pool_t>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Codec {
    Pcmu,
    Pcma,
}

impl Codec {
    pub fn payload_type(&self) -> u8 {
        match self {
            Codec::Pcmu => 0,
            Codec::Pcma => 8,
        }
    }

    pub fn clock_rate(&self) -> u32 {
        8000
    }

    pub fn name(&self) -> &'static str {
        match self {
            Codec::Pcmu => "PCMU",
            Codec::Pcma => "PCMA",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SrtpCryptoSuite {
    AesCm128HmacSha1_80,
    AesCm128HmacSha1_32,
}

impl SrtpCryptoSuite {
    pub fn name(&self) -> &'static str {
        match self {
            SrtpCryptoSuite::AesCm128HmacSha1_80 => "AES_CM_128_HMAC_SHA1_80",
            SrtpCryptoSuite::AesCm128HmacSha1_32 => "AES_CM_128_HMAC_SHA1_32",
        }
    }
}

impl MediaSession {
    pub fn new(
        local_port: u16,
        local_ip: String,
        remote_ip: String,
        remote_port: u16,
        codec: Codec,
        srtp_enabled: bool,
        dtmf_payload_type: u8,
        ptime_ms: u32,
    ) -> Self {
        debug!("Creating media session on port {}", local_port);

        MediaSession {
            local_port,
            remote_port,
            remote_ip,
            local_ip,
            codec,
            srtp_enabled,
            srtp_crypto_suite: if srtp_enabled {
                Some(SrtpCryptoSuite::AesCm128HmacSha1_80)
            } else {
                None
            },
            dtmf_payload_type,
            ptime_ms,
            transport: None,
            pool: None,
        }
    }

    pub fn generate_sdp(&self) -> String {
        let transport = if self.srtp_enabled {
            "RTP/SAVP"
        } else {
            "RTP/AVP"
        };
        let mut sdp = format!(
            "v=0\r\n\
             o=- 0 0 IN IP4 {}\r\n\
             s=Voice Call\r\n\
             c=IN IP4 {}\r\n\
             t=0 0\r\n\
             m=audio {} {} {} {}\r\n",
            self.local_ip.as_str(),
            self.local_ip.as_str(),
            self.local_port,
            transport,
            self.codec.payload_type(),
            self.dtmf_payload_type
        );

        // Add SRTP crypto attribute if enabled
        if self.srtp_enabled {
            if let Some(ref suite) = self.srtp_crypto_suite {
                sdp.push_str(&format!(
                    "a=crypto:1 {} inline:{}/32\r\n",
                    suite.name(),
                    self.generate_srtp_key()
                ));
            }
        }

        // Add codec rtpmap
        sdp.push_str(&format!(
            "a=rtpmap:{} {}/{}\r\n",
            self.codec.payload_type(),
            self.codec.name(),
            self.codec.clock_rate()
        ));

        // Add DTMF rtpmap
        sdp.push_str(&format!(
            "a=rtpmap:{} telephone-event/{}\r\n",
            self.dtmf_payload_type,
            self.codec.clock_rate()
        ));

        // Add ptime
        sdp.push_str(&format!("a=ptime:{}\r\n", self.ptime_ms));

        // Add sendrecv
        sdp.push_str("a=sendrecv\r\n");

        sdp
    }

    pub fn start(
        &mut self,
        pf: *mut pj_pool_factory,
        endpt: *mut pjmedia_endpt,
    ) -> VoiceResult<()> {
        info!(
            "Starting media session {}:{} -> {}:{}",
            self.local_ip, self.local_port, self.remote_ip, self.remote_port
        );

        if self.transport.is_some() {
            debug!("Media session already started");
            return Ok(());
        }

        unsafe {
            let pool_name = CString::new("media-session")
                .map_err(|e| VoiceError::InternalError(e.to_string()))?;
            let pool = pj_create_memory_pool(pf, pool_name.as_ptr(), 4096, 4096, ptr::null_mut());

            if pool.is_null() {
                return Err(VoiceError::InternalError(
                    "Failed to create memory pool".to_string(),
                ));
            }
            self.pool = Some(pool);

            let tp_name =
                CString::new("rtp-udp").map_err(|e| VoiceError::InternalError(e.to_string()))?;
            let mut tp: *mut pjmedia_transport = ptr::null_mut();

            let status = pjmedia_transport_udp_create(
                endpt,
                tp_name.as_ptr(),
                self.local_port as i32,
                0,
                &mut tp,
            );
            check_status(status).map_err(|e| {
                VoiceError::MediaError(format!("Failed to create UDP transport: {}", e))
            })?;

            if self.srtp_enabled {
                let mut srtp_tp: *mut pjmedia_transport = ptr::null_mut();
                let status = pjmedia_transport_srtp_create(endpt, tp, ptr::null(), &mut srtp_tp);
                if status != PJ_SUCCESS {
                    // Cleanup UDP transport on failure - manual cleanup needed?
                    // Usually closing UDP transport is enough, but here we failed wrapping.
                    // pjmedia_transport_close handles underlying transports if configured,
                    // but here srtp creation failed, so tp is still valid UDP transport.
                    pjmedia_transport_close(tp);
                    return Err(VoiceError::MediaError(format!(
                        "Failed to create SRTP transport: {}",
                        status
                    )));
                }
                tp = srtp_tp;
            }
            self.transport = Some(tp);

            // Parse local SDP
            let sdp_str = self.generate_sdp();
            let sdp_cstr =
                CString::new(sdp_str).map_err(|e| VoiceError::InternalError(e.to_string()))?;
            let mut local_sdp: *mut pjmedia_sdp_session = ptr::null_mut();

            let status = pjmedia_sdp_parse(
                pool,
                sdp_cstr.as_ptr() as *mut i8,
                sdp_cstr.as_bytes().len() as i32,
                &mut local_sdp,
            );
            check_status(status)
                .map_err(|e| VoiceError::MediaError(format!("Failed to parse local SDP: {}", e)))?;

            info!("Media session transport created successfully");
        }

        Ok(())
    }

    pub fn stop(&mut self) -> VoiceResult<()> {
        info!("Stopping media session");

        if let Some(tp) = self.transport {
            unsafe {
                pjmedia_transport_media_stop(tp);
                pjmedia_transport_close(tp);
            }
            self.transport = None;
        }

        if let Some(pool) = self.pool {
            unsafe {
                pj_pool_release(pool);
            }
            self.pool = None;
        }

        Ok(())
    }

    fn generate_srtp_key(&self) -> String {
        let mut key = [0u8; 30];
        rand::rngs::OsRng.fill_bytes(&mut key);
        base64::engine::general_purpose::STANDARD_NO_PAD.encode(key)
    }
}

pub fn parse_codec(codec_str: &str) -> VoiceResult<Codec> {
    match codec_str.to_lowercase().as_str() {
        "pcmu" => Ok(Codec::Pcmu),
        "pcma" => Ok(Codec::Pcma),
        _ => Err(VoiceError::MediaError(format!(
            "Unknown codec: {}",
            codec_str
        ))),
    }
}
