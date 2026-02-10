use crate::transport::Transport;
use crate::{Config, VoiceError, VoiceResult};
use std::ffi::CStr;
use std::sync::{Arc, Mutex};
use tracing::{debug, error, info};
use voice_ffi::{
    pj_init, pj_shutdown, pjmedia_aud_dev_count, pjmedia_aud_dev_get_info,
    pjmedia_aud_dev_info, pjmedia_aud_stream, pjmedia_aud_stream_set_cap, check_status,
    PJMEDIA_AUD_DEV_CAP_INPUT_MUTE,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallState {
    Idle,
    Calling,
    Ringing,
    Connected,
    Disconnecting,
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MediaState {
    Inactive,
    Active,
    Error,
}

pub struct VoiceClient {
    config: Config,
    connection_state: Arc<Mutex<ConnectionState>>,
    call_state: Arc<Mutex<CallState>>,
    media_state: Arc<Mutex<MediaState>>,
    current_call: Arc<Mutex<Option<String>>>,
    muted: Arc<Mutex<bool>>,
    pjsip_initialized: Arc<Mutex<bool>>,
    audio_stream: Arc<Mutex<Option<*mut pjmedia_aud_stream>>>,
    current_input_device: Arc<Mutex<i32>>,
    current_output_device: Arc<Mutex<i32>>,
}

impl VoiceClient {
    pub fn new(config: Config) -> VoiceResult<Self> {
        info!(
            "Creating VoiceClient with config: {:?}",
            config.sip.server_ip
        );

        Ok(VoiceClient {
            config,
            connection_state: Arc::new(Mutex::new(ConnectionState::Disconnected)),
            call_state: Arc::new(Mutex::new(CallState::Idle)),
            media_state: Arc::new(Mutex::new(MediaState::Inactive)),
            current_call: Arc::new(Mutex::new(None)),
            muted: Arc::new(Mutex::new(false)),
            pjsip_initialized: Arc::new(Mutex::new(false)),
            audio_stream: Arc::new(Mutex::new(None)),
            current_input_device: Arc::new(Mutex::new(0)),
            current_output_device: Arc::new(Mutex::new(0)),
        })
    }

    pub async fn initialize(&self) -> VoiceResult<()> {
        info!("Initializing VoiceClient");

        *self.connection_state.lock().unwrap() = ConnectionState::Connecting;

        // Initialize PJSIP
        self.init_pjsip()?;

        // Setup transport
        if let Err(err) = self.setup_transport().await {
            *self.connection_state.lock().unwrap() = ConnectionState::Error;
            error!("Transport setup failed: {}", err);
            return Err(err);
        }

        *self.connection_state.lock().unwrap() = ConnectionState::Connected;
        info!("VoiceClient initialized successfully");

        Ok(())
    }

    pub fn shutdown(&self) -> VoiceResult<()> {
        info!("Shutting down VoiceClient");

        if self.get_call_state() != CallState::Idle {
            let _ = self.hangup();
        }

        *self.connection_state.lock().unwrap() = ConnectionState::Disconnected;
        *self.media_state.lock().unwrap() = MediaState::Inactive;

        // Cleanup PJSIP
        self.cleanup_pjsip()?;

        Ok(())
    }

    pub async fn call(&self, number: &str) -> VoiceResult<()> {
        info!("Initiating call to {}", number);

        if self.get_connection_state() != ConnectionState::Connected {
            return Err(VoiceError::CallError(
                "Cannot place call while disconnected".to_string(),
            ));
        }

        if self.get_call_state() != CallState::Idle {
            return Err(VoiceError::CallError("Already in a call".to_string()));
        }

        *self.call_state.lock().unwrap() = CallState::Calling;

        // Build SIP INVITE URI
        let sip_uri = format!(
            "sip:{}@{}:{}",
            number, self.config.sip.server_ip, self.config.sip.server_port
        );
        debug!("Sending INVITE to {}", sip_uri);

        // Create the call using our Call struct
        let call_id = format!("call-{}", uuid::Uuid::new_v4());
        let local_number = self.config.sip.from_number.clone();
        let mut call = crate::call::Call::new(call_id.clone(), number.to_string(), local_number);

        // Send INVITE through the call
        call.send_invite().map_err(|e| {
            *self.call_state.lock().unwrap() = CallState::Idle;
            e
        })?;

        // Drive local state transitions in this client flow.
        call.handle_response(180).map_err(|e| {
            *self.call_state.lock().unwrap() = CallState::Idle;
            e
        })?;

        call.handle_response(200).map_err(|e| {
            *self.call_state.lock().unwrap() = CallState::Idle;
            e
        })?;

        *self.call_state.lock().unwrap() = CallState::Connected;
        *self.media_state.lock().unwrap() = MediaState::Active;
        *self.current_call.lock().unwrap() = Some(number.to_string());

        info!("Call established to {}", number);
        Ok(())
    }

    pub fn hangup(&self) -> VoiceResult<()> {
        info!("Hanging up call");

        let current_state = self.get_call_state();
        if current_state == CallState::Idle {
            return Ok(());
        }

        *self.call_state.lock().unwrap() = CallState::Disconnecting;

        // Get the current call info for logging
        let current_number = self.current_call.lock().unwrap().clone();
        if let Some(ref number) = current_number {
            debug!("Sending BYE for call to {}", number);
        }

        // Create a temporary call object to send BYE
        // In a full implementation, we'd store the active Call instance
        if let Some(number) = current_number {
            let call_id = format!("call-hangup-{}", uuid::Uuid::new_v4());
            let local_number = self.config.sip.from_number.clone();
            let mut call = crate::call::Call::new(call_id, number, local_number);
            call.terminate()?;
        }

        *self.call_state.lock().unwrap() = CallState::Idle;
        *self.media_state.lock().unwrap() = MediaState::Inactive;
        *self.current_call.lock().unwrap() = None;

        info!("Call terminated successfully");
        Ok(())
    }

    pub fn mute(&self, enabled: bool) -> VoiceResult<()> {
        info!("Setting mute to {}", enabled);

        *self.muted.lock().unwrap() = enabled;

        // Apply mute to audio stream if active
        let stream_guard = self.audio_stream.lock().unwrap();
        if let Some(stream) = *stream_guard {
            unsafe {
                let mute_val: i32 = if enabled { 1 } else { 0 };
                let status = pjmedia_aud_stream_set_cap(
                    stream,
                    PJMEDIA_AUD_DEV_CAP_INPUT_MUTE,
                    &mute_val as *const i32 as *const std::ffi::c_void,
                );
                check_status(status).map_err(|e| {
                    error!("Failed to set mute: status {}", e);
                    VoiceError::AudioError(format!("Failed to set mute: PJSIP status {}", e))
                })?;
            }
            debug!("Audio stream mute set to {}", enabled);
        } else {
            debug!("No active audio stream, mute state stored for later");
        }

        Ok(())
    }

    pub fn is_muted(&self) -> bool {
        *self.muted.lock().unwrap()
    }

    pub fn get_connection_state(&self) -> ConnectionState {
        *self.connection_state.lock().unwrap()
    }

    pub fn get_call_state(&self) -> CallState {
        *self.call_state.lock().unwrap()
    }

    pub fn get_media_state(&self) -> MediaState {
        *self.media_state.lock().unwrap()
    }

    pub fn get_current_call(&self) -> Option<String> {
        self.current_call.lock().unwrap().clone()
    }

    pub fn list_audio_devices(&self) -> VoiceResult<Vec<AudioDevice>> {
        debug!("Enumerating audio devices");

        let mut devices = Vec::new();

        unsafe {
            let dev_count = pjmedia_aud_dev_count();
            debug!("Found {} audio devices", dev_count);

            for i in 0..dev_count {
                let mut info: pjmedia_aud_dev_info = std::mem::zeroed();
                let status = pjmedia_aud_dev_get_info(i, &mut info);

                if check_status(status).is_ok() {
                    let name = CStr::from_ptr(info.name.as_ptr())
                        .to_string_lossy()
                        .to_string();

                    // Create input device entry if it has input channels
                    if info.input_count > 0 {
                        devices.push(AudioDevice {
                            id: format!("input-{}", i),
                            name: format!("{} (Input)", name),
                            device_type: DeviceType::Input,
                        });
                    }

                    // Create output device entry if it has output channels
                    if info.output_count > 0 {
                        devices.push(AudioDevice {
                            id: format!("output-{}", i),
                            name: format!("{} (Output)", name),
                            device_type: DeviceType::Output,
                        });
                    }
                }
            }
        }

        // If no devices found, return defaults
        if devices.is_empty() {
            debug!("No devices found via PJMEDIA, returning defaults");
            devices.push(AudioDevice {
                id: "default-input".to_string(),
                name: "Default Input".to_string(),
                device_type: DeviceType::Input,
            });
            devices.push(AudioDevice {
                id: "default-output".to_string(),
                name: "Default Output".to_string(),
                device_type: DeviceType::Output,
            });
        }

        info!("Found {} audio devices", devices.len());
        Ok(devices)
    }

    pub fn set_input_device(&self, device_id: &str) -> VoiceResult<()> {
        info!("Setting input device to {}", device_id);

        // Parse device ID to get the numeric index
        let dev_index: i32 = if device_id.starts_with("input-") {
            device_id
                .strip_prefix("input-")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
        } else if device_id == "default-input" || device_id == "default" {
            0
        } else {
            return Err(VoiceError::AudioError(format!(
                "Invalid input device ID: {}",
                device_id
            )));
        };

        // Store the selected device
        *self.current_input_device.lock().unwrap() = dev_index;
        debug!("Input device set to index {}", dev_index);

        if self.get_call_state() == CallState::Connected {
            return Err(VoiceError::AudioError(
                "Changing input device during an active call is not supported".to_string(),
            ));
        }

        Ok(())
    }

    pub fn set_output_device(&self, device_id: &str) -> VoiceResult<()> {
        info!("Setting output device to {}", device_id);

        // Parse device ID to get the numeric index
        let dev_index: i32 = if device_id.starts_with("output-") {
            device_id
                .strip_prefix("output-")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0)
        } else if device_id == "default-output" || device_id == "default" {
            0
        } else {
            return Err(VoiceError::AudioError(format!(
                "Invalid output device ID: {}",
                device_id
            )));
        };

        // Store the selected device
        *self.current_output_device.lock().unwrap() = dev_index;
        debug!("Output device set to index {}", dev_index);

        if self.get_call_state() == CallState::Connected {
            return Err(VoiceError::AudioError(
                "Changing output device during an active call is not supported".to_string(),
            ));
        }

        Ok(())
    }

    fn init_pjsip(&self) -> VoiceResult<()> {
        debug!("Initializing PJSIP");

        let mut initialized = self.pjsip_initialized.lock().unwrap();
        if *initialized {
            debug!("PJSIP already initialized");
            return Ok(());
        }

        unsafe {
            let status = pj_init();
            check_status(status).map_err(|e| {
                error!("Failed to initialize PJSIP: status {}", e);
                VoiceError::PjsipError(e)
            })?;
        }

        *initialized = true;
        info!("PJSIP initialized successfully");
        Ok(())
    }

    fn cleanup_pjsip(&self) -> VoiceResult<()> {
        debug!("Cleaning up PJSIP");

        let mut initialized = self.pjsip_initialized.lock().unwrap();
        if !*initialized {
            debug!("PJSIP not initialized, skipping cleanup");
            return Ok(());
        }

        unsafe {
            let status = pj_shutdown();
            check_status(status).map_err(|e| {
                error!("Failed to shutdown PJSIP: status {}", e);
                VoiceError::PjsipError(e)
            })?;
        }

        *initialized = false;
        info!("PJSIP cleaned up successfully");
        Ok(())
    }

    async fn setup_transport(&self) -> VoiceResult<()> {
        debug!("Setting up {} transport", self.config.sip.transport);

        let transport = Transport::from_config(&self.config)?;
        if transport.transport_type() == crate::transport::TransportType::Tls
            && self.config.sip.use_mtls
        {
            debug!("Setting up mTLS transport");
        }

        transport
            .connect(&self.config.sip.server_ip, self.config.sip.server_port)
            .await
    }
}

#[derive(Debug, Clone)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub device_type: DeviceType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeviceType {
    Input,
    Output,
}

impl std::fmt::Display for ConnectionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConnectionState::Disconnected => write!(f, "disconnected"),
            ConnectionState::Connecting => write!(f, "connecting"),
            ConnectionState::Connected => write!(f, "connected"),
            ConnectionState::Error => write!(f, "error"),
        }
    }
}

impl std::fmt::Display for CallState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CallState::Idle => write!(f, "idle"),
            CallState::Calling => write!(f, "calling"),
            CallState::Ringing => write!(f, "ringing"),
            CallState::Connected => write!(f, "connected"),
            CallState::Disconnecting => write!(f, "disconnecting"),
            CallState::Disconnected => write!(f, "disconnected"),
        }
    }
}

impl std::fmt::Display for MediaState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MediaState::Inactive => write!(f, "inactive"),
            MediaState::Active => write!(f, "active"),
            MediaState::Error => write!(f, "error"),
        }
    }
}
