use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient) -> VoiceResult<()> {
    info!("Executing devices command");
    
    let devices = client.list_audio_devices()?;
    
    println!("Audio Devices:");
    println!("{:<20} {:<30} {}", "ID", "Name", "Type");
    println!("{}", "-".repeat(70));
    
    for device in devices {
        let device_type = match device.device_type {
            voice_core::client::DeviceType::Input => "Input",
            voice_core::client::DeviceType::Output => "Output",
        };
        println!("{:<20} {:<30} {}", device.id, device.name, device_type);
    }
    
    Ok(())
}
