use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient, device_id: &str) -> VoiceResult<()> {
    info!("Executing set-output command with device: {}", device_id);
    
    client.set_output_device(device_id)?;
    
    println!("Output device set to: {}", device_id);
    
    Ok(())
}
