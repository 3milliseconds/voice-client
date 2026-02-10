use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient) -> VoiceResult<()> {
    info!("Executing status command");
    
    println!("Connection: {}", client.get_connection_state());
    println!("Call State: {}", client.get_call_state());
    println!("Media State: {}", client.get_media_state());
    
    if let Some(ref call) = client.get_current_call() {
        println!("Current Call: {}", call);
    }
    
    println!("Muted: {}", client.is_muted());
    
    Ok(())
}
