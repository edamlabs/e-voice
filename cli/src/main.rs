#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]

mod daemon;
mod stt;
mod term;
mod tts;
mod voice;
mod wav;

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use e_voice_device::host::CpalHost;

use crate::daemon::{DaemonError, ListenArgs, SayArgs, StopArgs, TalkArgs};
use crate::stt::{SttArgs, SttError};
use crate::term::{out, status};
use crate::tts::{TtsArgs, TtsError};
use crate::voice::VoiceArgs;

#[derive(Debug, thiserror::Error)]
enum CliError {
    #[error(transparent)]
    Stt(#[from] SttError),
    #[error(transparent)]
    Tts(#[from] TtsError),
    #[error(transparent)]
    Daemon(#[from] DaemonError),
    #[error("write: {0}")]
    Write(#[from] std::io::Error),
}

#[derive(Debug, Subcommand)]
enum CliCommand {
    /// Stream speech to the gateway and print transcripts as they arrive.
    Stt(SttArgs),
    /// Stream text to the TTS gateway and play the voice as it is generated.
    Tts(TtsArgs),
    /// List audio inputs; `*` marks the system default.
    Devices,
    /// Speak a text through the daemon and wait until it has played.
    Say(SayArgs),
    /// Silence the daemon's voice and drop every text waiting.
    Stop(StopArgs),
    /// Listen once through the daemon and print what was heard.
    Listen(ListenArgs),
    /// Start or stop a voice conversation with the agent through the daemon.
    Talk(TalkArgs),
    /// Learn a voice: read a text aloud, the daemon records it and the speech service learns it.
    Voice(VoiceArgs),
}

/// Terminal tester for the e-voice gateway.
#[derive(Debug, Parser)]
#[command(name = "ecli", version = env!("E_VOICE_VERSION"))]
struct Cli {
    #[command(subcommand)]
    command: CliCommand,
}

#[tokio::main]
async fn main() -> ExitCode {
    let outcome = match Cli::parse().command {
        CliCommand::Stt(args) => args.run().await.map_err(CliError::from),
        CliCommand::Tts(args) => args.run().await.map_err(CliError::from),
        CliCommand::Devices => CpalHost::inputs()
            .map_err(|error| CliError::from(SttError::from(error)))
            .and_then(|devices| {
                devices.into_iter().try_for_each(|(name, chosen)| {
                    out(format_args!("{} {name}", if chosen { "*" } else { " " })).map_err(CliError::from)
                })
            }),
        CliCommand::Say(args) => args.run().await.map_err(CliError::from),
        CliCommand::Stop(args) => args.run().await.map_err(CliError::from),
        CliCommand::Listen(args) => args.run().await.map_err(CliError::from),
        CliCommand::Talk(args) => args.run().await.map_err(CliError::from),
        CliCommand::Voice(args) => args.run().await.map_err(CliError::from),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            status(format_args!("ecli: {error}\n"));
            ExitCode::FAILURE
        }
    }
}
