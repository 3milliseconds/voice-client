use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient) -> VoiceResult<()> {
    info!("Executing hangup command");
    
    client.hangup()?;
    
    println!("Call hung up");
    
    Ok(())
}
