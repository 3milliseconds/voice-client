use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient, state: &str) -> VoiceResult<()> {
    info!("Executing mute command with state: {}", state);
    
    let enable = match state.to_lowercase().as_str() {
        "on" => true,
        "off" => false,
        _ => {
            eprintln!("Error: Invalid mute state. Use 'on' or 'off'");
            return Ok(());
        }
    };
    
    client.mute(enable)?;
    
    println!("Microphone {}", if enable { "muted" } else { "unmuted" });
    
    Ok(())
}
