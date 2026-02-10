use voice_core::VoiceClient;
use voice_core::VoiceResult;
use tracing::info;

pub async fn execute(client: &VoiceClient, number: &str) -> VoiceResult<()> {
    info!("Executing call command for number: {}", number);
    
    // Validate E.164 format
    if !is_valid_e164(number) {
        eprintln!("Error: Invalid E.164 number format. Expected: +<country code><10-digit DNIS>");
        return Ok(());
    }
    
    client.call(number).await?;
    
    println!("Calling {}...", number);
    println!("Press Ctrl+C to hang up");
    
    // Wait for the call to complete
    tokio::signal::ctrl_c().await.ok();
    
    client.hangup()?;
    
    Ok(())
}

fn is_valid_e164(number: &str) -> bool {
    // Expect + followed by CC + 10-digit DNIS (CC length 1-3 digits)
    let Some(digits) = number.strip_prefix('+') else {
        return false;
    };
    digits.len() >= 11 && digits.len() <= 13 && digits.chars().all(|c| c.is_ascii_digit())
}
