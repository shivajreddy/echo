/// Voice management module
///
/// Handles voice selection, listing, and metadata.
/// In a full Piper implementation, this would manage ONNX models.
use crate::error::{EchoError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub language: String,
    pub quality: VoiceQuality,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VoiceQuality {
    Low,
    Medium,
    High,
}

impl std::fmt::Display for VoiceQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VoiceQuality::Low => write!(f, "low"),
            VoiceQuality::Medium => write!(f, "medium"),
            VoiceQuality::High => write!(f, "high"),
        }
    }
}

pub struct VoiceManager {
    voices: Vec<Voice>,
}

impl VoiceManager {
    /// Create a new voice manager with default voices
    pub fn new() -> Self {
        Self {
            voices: Self::get_default_voices(),
        }
    }

    /// Get list of default/available voices
    ///
    /// In a full implementation, this would:
    /// 1. Scan the voices/ directory for .onnx models
    /// 2. Parse model config files
    /// 3. Query the system TTS for available voices
    fn get_default_voices() -> Vec<Voice> {
        vec![
            Voice {
                id: "en-us-default".to_string(),
                name: "English (US) - Default".to_string(),
                language: "en-US".to_string(),
                quality: VoiceQuality::Medium,
                description: "Default English voice".to_string(),
            },
            Voice {
                id: "en-gb-default".to_string(),
                name: "English (GB) - Default".to_string(),
                language: "en-GB".to_string(),
                quality: VoiceQuality::Medium,
                description: "British English voice".to_string(),
            },
        ]
    }

    /// List all available voices
    pub fn list_voices(&self) -> &[Voice] {
        &self.voices
    }

    /// Find a voice by ID
    pub fn find_voice(&self, voice_id: &str) -> Result<&Voice> {
        self.voices
            .iter()
            .find(|v| v.id == voice_id)
            .ok_or_else(|| EchoError::VoiceNotAvailable(voice_id.to_string()))
    }

    /// Get the default voice
    pub fn default_voice(&self) -> &Voice {
        &self.voices[0]
    }

    /// Display voices in a formatted table
    pub fn display_voices(&self) {
        println!(
            "\n{:<20} {:<30} {:<10} {:<10}",
            "ID", "NAME", "LANGUAGE", "QUALITY"
        );
        println!("{}", "-".repeat(70));

        for voice in &self.voices {
            println!(
                "{:<20} {:<30} {:<10} {:<10}",
                voice.id, voice.name, voice.language, voice.quality
            );
        }
        println!();
    }
}

impl Default for VoiceManager {
    fn default() -> Self {
        Self::new()
    }
}
