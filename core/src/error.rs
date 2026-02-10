#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("SIP error: {0}")]
    SipError(String),

    #[error("Transport error: {0}")]
    TransportError(String),

    #[error("Media error: {0}")]
    MediaError(String),

    #[error("Call error: {0}")]
    CallError(String),

    #[error("Audio error: {0}")]
    AudioError(String),

    #[error("TLS error: {0}")]
    TlsError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Internal error: {0}")]
    InternalError(String),

    #[error("PJSIP error: status {0}")]
    PjsipError(i32),
}

pub type VoiceResult<T> = Result<T, VoiceError>;
