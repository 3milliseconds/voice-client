use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient, device_id: &str) -> VoiceResult<()> {
    info!("Executing set-input command with device: {}", device_id);
    
    client.set_input_device(device_id)?;
    
    println!("Input device set to: {}", device_id);
    
    Ok(())
}
