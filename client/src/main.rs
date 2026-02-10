use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing::info;
use voice_core::{Config, VoiceClient, VoiceResult};
mod ipc;

#[derive(Parser)]
#[command(name = "voice-client")]
#[command(about = "SIP Voice Client for macOS")]
#[command(version = "0.1.0")]
struct Cli {
    #[arg(short, long, value_name = "FILE", default_value = "config.toml")]
    config: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the client daemon (required for other commands)
    Daemon,
    /// Show connection and call status
    Status,
    /// Call a phone number (E.164 format)
    Call { number: String },
    /// Hang up current call
    Hangup,
    /// Mute/unmute microphone
    Mute { state: String },
    /// List audio devices
    Devices,
    /// Set input audio device
    SetInput { device_id: String },
    /// Set output audio device
    SetOutput { device_id: String },
}

#[tokio::main]
async fn main() -> VoiceResult<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("voice_client=debug,voice_core=debug")
        .with_target(false)
        .init();

    info!("Starting voice-client");

    let cli = Cli::parse();

    match cli.command {
        Commands::Daemon => {
            let config = Config::from_file(&cli.config)?;
            info!("Loaded configuration from {:?}", cli.config);
            let client = VoiceClient::new(config)?;
            client.initialize().await?;
            ipc::serve(client).await?;
        }
        Commands::Status => {
            ipc::send_command("status").await?;
        }
        Commands::Call { number } => {
            ipc::send_command(&format!("call {}", number)).await?;
        }
        Commands::Hangup => {
            ipc::send_command("hangup").await?;
        }
        Commands::Mute { state } => {
            ipc::send_command(&format!("mute {}", state)).await?;
        }
        Commands::Devices => {
            ipc::send_command("devices").await?;
        }
        Commands::SetInput { device_id } => {
            ipc::send_command(&format!("set-input {}", device_id)).await?;
        }
        Commands::SetOutput { device_id } => {
            ipc::send_command(&format!("set-output {}", device_id)).await?;
        }
    }

    Ok(())
}
