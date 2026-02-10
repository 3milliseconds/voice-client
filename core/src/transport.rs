use crate::{Config, VoiceError, VoiceResult};
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use tokio::net::{TcpStream, UdpSocket};
use tracing::{debug, info};

pub struct Transport {
    transport_type: TransportType,
    tls_config: Option<TlsConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransportType {
    Tls,
    Udp,
}

pub struct TlsConfig {
    pub ca_path: String,
    pub cert_path: String,
    pub key_path: String,
    pub verify_server: bool,
    pub verify_client: bool,
    pub tls_version: TlsVersion,
    pub cipher_suites: Vec<CipherSuite>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TlsVersion {
    Tls1_2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CipherSuite {
    RsaWithAes256CbcSha256,
    RsaWithAes128CbcSha256,
    RsaWithAes128CbcSha,
    EcdheRsaWithAes128GcmSha256,
    EcdheRsaWithAes256GcmSha384,
}

impl CipherSuite {
    pub fn openssl_name(&self) -> &'static str {
        match self {
            CipherSuite::RsaWithAes256CbcSha256 => "AES256-SHA256",
            CipherSuite::RsaWithAes128CbcSha256 => "AES128-SHA256",
            CipherSuite::RsaWithAes128CbcSha => "AES128-SHA",
            CipherSuite::EcdheRsaWithAes128GcmSha256 => "ECDHE-RSA-AES128-GCM-SHA256",
            CipherSuite::EcdheRsaWithAes256GcmSha384 => "ECDHE-RSA-AES256-GCM-SHA384",
        }
    }
}

impl Transport {
    pub fn from_config(config: &Config) -> VoiceResult<Self> {
        let transport_type = match config.sip.transport.as_str() {
            "tls" => TransportType::Tls,
            "udp" => TransportType::Udp,
            _ => {
                return Err(VoiceError::ConfigError(format!(
                    "Invalid transport type: {}",
                    config.sip.transport
                )));
            }
        };

        let tls_config = if transport_type == TransportType::Tls && config.sip.use_mtls {
            if let Some(ref tls) = config.tls {
                Some(TlsConfig {
                    ca_path: tls.ca_path.to_string_lossy().to_string(),
                    cert_path: tls.client_cert_path.to_string_lossy().to_string(),
                    key_path: tls.client_key_path.to_string_lossy().to_string(),
                    verify_server: true,
                    verify_client: false,
                    tls_version: TlsVersion::Tls1_2,
                    cipher_suites: vec![
                        CipherSuite::RsaWithAes256CbcSha256,
                        CipherSuite::RsaWithAes128CbcSha256,
                        CipherSuite::RsaWithAes128CbcSha,
                        CipherSuite::EcdheRsaWithAes128GcmSha256,
                        CipherSuite::EcdheRsaWithAes256GcmSha384,
                    ],
                })
            } else {
                return Err(VoiceError::ConfigError(
                    "TLS configuration required for mTLS".to_string(),
                ));
            }
        } else {
            None
        };

        Ok(Transport {
            transport_type,
            tls_config,
        })
    }

    pub async fn connect(&self, server_ip: &str, server_port: u16) -> VoiceResult<()> {
        let ip: IpAddr = server_ip.parse().map_err(|e| {
            VoiceError::TransportError(format!("Invalid SIP server IP '{}': {}", server_ip, e))
        })?;
        let server_addr = SocketAddr::new(ip, server_port);

        info!(
            "Connecting to {}:{} via {:?}",
            server_ip, server_port, self.transport_type
        );

        match self.transport_type {
            TransportType::Tls => {
                if let Some(ref tls) = self.tls_config {
                    debug!("Using mTLS with cert: {}", tls.cert_path);
                    for (label, path) in [
                        ("ca_path", &tls.ca_path),
                        ("client_cert_path", &tls.cert_path),
                        ("client_key_path", &tls.key_path),
                    ] {
                        if !Path::new(path).is_file() {
                            return Err(VoiceError::TlsError(format!(
                                "Configured {} does not exist or is not a file: {}",
                                label, path
                            )));
                        }
                    }
                }
                TcpStream::connect(server_addr).await.map_err(|e| {
                    VoiceError::TransportError(format!(
                        "Failed to reach TLS endpoint {}: {}",
                        server_addr, e
                    ))
                })?;
                debug!("Transport reachability check passed for {}", server_addr);
            }
            TransportType::Udp => {
                let bind_addr = match ip {
                    IpAddr::V4(_) => "0.0.0.0:0",
                    IpAddr::V6(_) => "[::]:0",
                };
                let socket = UdpSocket::bind(bind_addr).await.map_err(|e| {
                    VoiceError::TransportError(format!(
                        "Failed to bind local UDP socket {}: {}",
                        bind_addr, e
                    ))
                })?;
                socket.connect(server_addr).await.map_err(|e| {
                    VoiceError::TransportError(format!(
                        "Failed to reach UDP endpoint {}: {}",
                        server_addr, e
                    ))
                })?;
                debug!("Transport reachability check passed for {}", server_addr);
            }
        }

        Ok(())
    }

    pub fn disconnect(&self) -> VoiceResult<()> {
        info!("Disconnecting transport");
        Ok(())
    }

    pub fn transport_type(&self) -> TransportType {
        self.transport_type
    }

    pub fn tls_config(&self) -> Option<&TlsConfig> {
        self.tls_config.as_ref()
    }
}
