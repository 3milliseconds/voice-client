use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(rename = "sip")]
    pub sip: SipConfig,
    #[serde(rename = "tls")]
    pub tls: Option<TlsConfig>,
    #[serde(rename = "media")]
    pub media: MediaConfig,
    #[serde(rename = "audio")]
    pub audio: AudioConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SipConfig {
    pub server_ip: String,
    pub server_port: u16,
    pub from_number: String,
    pub transport: String,
    pub use_mtls: bool,
    pub local_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TlsConfig {
    pub ca_path: PathBuf,
    pub client_cert_path: PathBuf,
    pub client_key_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaConfig {
    pub codecs: Vec<String>,
    pub ptime_ms: u32,
    pub srtp_mode: String,
    pub dtmf_payload_type: u8,
    pub local_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub input_device: String,
    pub output_device: String,
}

impl Config {
    pub fn from_file(path: &std::path::Path) -> crate::VoiceResult<Self> {
        let contents = std::fs::read_to_string(path).map_err(|e| {
            crate::VoiceError::ConfigError(format!("Failed to read config file: {}", e))
        })?;

        let config: Config = toml::from_str(&contents).map_err(|e| {
            crate::VoiceError::ConfigError(format!("Failed to parse config: {}", e))
        })?;

        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> crate::VoiceResult<()> {
        if !is_valid_ip(&self.sip.server_ip) {
            return Err(crate::VoiceError::ConfigError(
                "sip.server_ip must be a valid IP address".to_string(),
            ));
        }

        if !is_valid_ip(&self.sip.local_ip) {
            return Err(crate::VoiceError::ConfigError(
                "sip.local_ip must be a valid IP address".to_string(),
            ));
        }

        if !is_valid_ip(&self.media.local_ip) {
            return Err(crate::VoiceError::ConfigError(
                "media.local_ip must be a valid IP address".to_string(),
            ));
        }

        if self.sip.transport != "tls" && self.sip.transport != "udp" {
            return Err(crate::VoiceError::ConfigError(
                "sip.transport must be 'tls' or 'udp'".to_string(),
            ));
        }

        if self.sip.transport == "udp" && self.sip.use_mtls {
            return Err(crate::VoiceError::ConfigError(
                "sip.use_mtls cannot be true when sip.transport is 'udp'".to_string(),
            ));
        }

        if self.sip.transport == "tls" && self.sip.use_mtls {
            if self.tls.is_none() {
                return Err(crate::VoiceError::ConfigError(
                    "TLS config required when using mTLS".to_string(),
                ));
            }
        }

        if self.media.srtp_mode != "mandatory" && self.media.srtp_mode != "disabled" {
            return Err(crate::VoiceError::ConfigError(
                "SRTP mode must be 'mandatory' or 'disabled'".to_string(),
            ));
        }

        if self.media.ptime_ms != 20 {
            return Err(crate::VoiceError::ConfigError(
                "media.ptime_ms must be 20".to_string(),
            ));
        }

        if self.media.dtmf_payload_type != 101 {
            return Err(crate::VoiceError::ConfigError(
                "media.dtmf_payload_type must be 101".to_string(),
            ));
        }

        for codec in &self.media.codecs {
            let codec_lower = codec.to_lowercase();
            if codec_lower != "pcmu" && codec_lower != "pcma" {
                return Err(crate::VoiceError::ConfigError(format!(
                    "Unsupported codec: {}. Only pcmu and pcma are supported.",
                    codec
                )));
            }
        }

        if self.media.codecs.is_empty() {
            return Err(crate::VoiceError::ConfigError(
                "media.codecs must include at least one codec".to_string(),
            ));
        }

        if !is_valid_e164_cc_dnis(&self.sip.from_number) {
            return Err(crate::VoiceError::ConfigError(
                "sip.from_number must be E.164 with CC + 10-digit DNIS".to_string(),
            ));
        }

        if self.is_conformant_profile() {
            if !is_public_ip(&self.sip.server_ip) {
                return Err(crate::VoiceError::ConfigError(
                    "sip.server_ip must be a public IP in the conformant profile".to_string(),
                ));
            }

            if !is_public_ip(&self.sip.local_ip) {
                return Err(crate::VoiceError::ConfigError(
                    "sip.local_ip must be a public IP in the conformant profile".to_string(),
                ));
            }

            if !is_public_ip(&self.media.local_ip) {
                return Err(crate::VoiceError::ConfigError(
                    "media.local_ip must be a public IP in the conformant profile".to_string(),
                ));
            }

            if self.sip.transport != "tls" {
                return Err(crate::VoiceError::ConfigError(
                    "sip.transport must be 'tls' in the conformant profile".to_string(),
                ));
            }

            if !self.sip.use_mtls {
                return Err(crate::VoiceError::ConfigError(
                    "sip.use_mtls must be true in the conformant profile".to_string(),
                ));
            }

            if self.sip.server_port != 5061 {
                return Err(crate::VoiceError::ConfigError(
                    "sip.server_port must be 5061 in the conformant profile".to_string(),
                ));
            }

            if self.media.srtp_mode != "mandatory" {
                return Err(crate::VoiceError::ConfigError(
                    "media.srtp_mode must be 'mandatory' in the conformant profile".to_string(),
                ));
            }
        }

        Ok(())
    }

    fn is_conformant_profile(&self) -> bool {
        self.sip.transport == "tls" && self.sip.use_mtls && self.media.srtp_mode == "mandatory"
    }
}

fn is_valid_ip(ip: &str) -> bool {
    ip.parse::<std::net::IpAddr>().is_ok()
}

fn is_public_ip(ip: &str) -> bool {
    let addr: std::net::IpAddr = match ip.parse() {
        Ok(addr) => addr,
        Err(_) => return false,
    };

    match addr {
        std::net::IpAddr::V4(v4) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_unspecified())
        }
        std::net::IpAddr::V6(v6) => {
            !(v6.is_loopback()
                || v6.is_unique_local()
                || v6.is_unicast_link_local()
                || v6.is_multicast()
                || v6.is_unspecified())
        }
    }
}

fn is_valid_e164_cc_dnis(number: &str) -> bool {
    let Some(digits) = number.strip_prefix('+') else {
        return false;
    };
    let len = digits.len();
    len >= 11 && len <= 13 && digits.chars().all(|c| c.is_ascii_digit())
}
