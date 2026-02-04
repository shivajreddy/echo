/// Text-to-Speech module
///
/// This module handles the core TTS functionality.
/// In a full Piper implementation, this would interface with ONNX runtime.
/// For this reference, we use the cross-platform `tts` crate.
pub mod synthesizer;
pub mod voice;

pub use synthesizer::Synthesizer;
pub use voice::{Voice, VoiceManager};
