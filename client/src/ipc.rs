use std::path::Path;
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tracing::{error, info};
use voice_core::{VoiceClient, VoiceError, VoiceResult};

const SOCKET_PATH: &str = "/tmp/voice-client.sock";
const ERROR_PREFIX: &str = "ERROR: ";

pub async fn send_command(command: &str) -> VoiceResult<()> {
    let mut stream = UnixStream::connect(SOCKET_PATH).await.map_err(|e| {
        VoiceError::TransportError(format!(
            "Failed to connect to daemon at {}: {}",
            SOCKET_PATH, e
        ))
    })?;

    stream.write_all(command.as_bytes()).await?;
    stream.write_all(b"\n").await?;
    stream.shutdown().await?;

    let mut response = String::new();
    stream.read_to_string(&mut response).await?;

    if !response.is_empty() {
        print!("{}", response);
    }

    if response.starts_with(ERROR_PREFIX) {
        let message = response.trim_start_matches(ERROR_PREFIX).trim().to_string();
        return Err(VoiceError::TransportError(message));
    }

    Ok(())
}

pub async fn serve(client: VoiceClient) -> VoiceResult<()> {
    let socket_path = Path::new(SOCKET_PATH);
    if socket_path.exists() {
        std::fs::remove_file(socket_path)?;
    }

    let listener = UnixListener::bind(socket_path)?;
    info!("Daemon listening on {}", SOCKET_PATH);

    let client = Arc::new(client);
    loop {
        let (stream, _) = listener.accept().await?;
        if let Err(err) = handle_stream(stream, Arc::clone(&client)).await {
            error!("IPC error: {}", err);
        }
    }
}

async fn handle_stream(stream: UnixStream, client: Arc<VoiceClient>) -> VoiceResult<()> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();
    reader.read_line(&mut line).await?;

    let response = match process_command(&client, line.trim()).await {
        Ok(response) => response,
        Err(err) => format!("{}{}\n", ERROR_PREFIX, err),
    };
    writer.write_all(response.as_bytes()).await?;

    Ok(())
}

async fn process_command(client: &VoiceClient, command: &str) -> VoiceResult<String> {
    let mut parts = command.split_whitespace();
    let Some(cmd) = parts.next() else {
        return Err(VoiceError::TransportError("Empty command".to_string()));
    };

    match cmd {
        "status" => {
            let mut out = format!("Connection: {}\n", client.get_connection_state());
            out.push_str(&format!("Call State: {}\n", client.get_call_state()));
            out.push_str(&format!("Media State: {}\n", client.get_media_state()));
            if let Some(ref call) = client.get_current_call() {
                out.push_str(&format!("Current Call: {}\n", call));
            }
            out.push_str(&format!("Muted: {}\n", client.is_muted()));
            Ok(out)
        }
        "call" => {
            let number = parts
                .next()
                .ok_or_else(|| VoiceError::CallError("Missing number".to_string()))?;
            if !is_valid_e164(number) {
                return Err(VoiceError::CallError(
                    "Invalid E.164 number format. Expected: +<country code><10-digit DNIS>"
                        .to_string(),
                ));
            }
            client.call(number).await?;
            Ok(format!("Calling {}...\n", number))
        }
        "hangup" => {
            client.hangup()?;
            Ok("Call hung up\n".to_string())
        }
        "mute" => {
            let state = parts
                .next()
                .ok_or_else(|| VoiceError::AudioError("Missing mute state".to_string()))?;
            let enabled = match state {
                "on" => true,
                "off" => false,
                _ => {
                    return Err(VoiceError::AudioError(
                        "Mute state must be 'on' or 'off'".to_string(),
                    ))
                }
            };
            client.mute(enabled)?;
            Ok(format!("Mute: {}\n", enabled))
        }
        "devices" => {
            let devices = client.list_audio_devices()?;
            let mut out = String::new();
            for device in devices {
                out.push_str(&format!("{}: {}\n", device.id, device.name));
            }
            Ok(out)
        }
        "set-input" => {
            let device_id = parts
                .next()
                .ok_or_else(|| VoiceError::AudioError("Missing device id".to_string()))?;
            client.set_input_device(device_id)?;
            Ok(format!("Input device set to {}\n", device_id))
        }
        "set-output" => {
            let device_id = parts
                .next()
                .ok_or_else(|| VoiceError::AudioError("Missing device id".to_string()))?;
            client.set_output_device(device_id)?;
            Ok(format!("Output device set to {}\n", device_id))
        }
        _ => Err(VoiceError::TransportError(format!(
            "Unknown command: {}",
            cmd
        ))),
    }
}

fn is_valid_e164(number: &str) -> bool {
    let Some(digits) = number.strip_prefix('+') else {
        return false;
    };
    let len = digits.len();
    len >= 11 && len <= 13 && digits.chars().all(|c| c.is_ascii_digit())
}
