/// Error types for the Echo TTS application
///
/// This module demonstrates proper error handling in Rust using thiserror.
/// Each error variant represents a specific failure mode.
use thiserror::Error;

#[derive(Error, Debug)]
pub enum EchoError {
    #[error("TTS engine error: {0}")]
    TtsError(String),

    #[error("Audio file error: {0}")]
    AudioError(#[from] hound::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Invalid voice: {0}")]
    InvalidVoice(String),

    #[error("Voice not available: {0}. Try listing available voices with --list-voices")]
    VoiceNotAvailable(String),

    #[error("No text provided for synthesis")]
    NoTextProvided,

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

/// Result type alias for Echo operations
pub type Result<T> = std::result::Result<T, EchoError>;
