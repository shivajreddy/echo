/// Echo - Fast Text-to-Speech CLI
///
/// A command-line tool for converting text to speech using modern TTS engines.
///
/// This reference implementation demonstrates:
/// - CLI design with clap
/// - Error handling with anyhow/thiserror
/// - Module organization
/// - Audio file I/O
/// - TTS integration patterns
///
/// For a full Piper implementation, see the architecture notes in each module.
mod audio;
mod cli;
mod error;
mod tts;

use clap::Parser;
use cli::{Cli, Commands};
use error::Result;
use std::fs;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Cli::parse();

    if args.verbose {
        println!("Echo TTS v{}", env!("CARGO_PKG_VERSION"));
        println!("Initializing...\n");
    }

    // Initialize voice manager
    let voice_manager = tts::VoiceManager::new();

    // Handle subcommands
    match args.command {
        Some(Commands::ListVoices) => {
            voice_manager.display_voices();
            return Ok(());
        }
        Some(Commands::FromFile {
            path,
            output,
            voice,
        }) => {
            let text = fs::read_to_string(&path).map_err(|e| error::EchoError::IoError(e))?;

            if args.verbose {
                println!("Read {} characters from {:?}", text.len(), path);
            }

            return synthesize_to_file(
                &text,
                &output,
                voice.as_deref(),
                &voice_manager,
                args.verbose,
            );
        }
        None => {
            // Direct text input
            if let Some(text) = args.get_text() {
                return synthesize_to_file(
                    text,
                    &args.output,
                    args.voice.as_deref(),
                    &voice_manager,
                    args.verbose,
                );
            } else {
                eprintln!("Error: No text provided");
                eprintln!("\nUsage:");
                eprintln!("  echo \"Hello world\"");
                eprintln!("  echo \"Hello world\" -o output.wav");
                eprintln!("  echo from-file input.txt -o output.wav");
                eprintln!("\nFor more information, run: echo --help");
                std::process::exit(1);
            }
        }
    }
}

/// Synthesize text and write to file
fn synthesize_to_file(
    text: &str,
    output_path: &std::path::Path,
    voice_id: Option<&str>,
    voice_manager: &tts::VoiceManager,
    verbose: bool,
) -> Result<()> {
    // Select voice
    let voice = if let Some(id) = voice_id {
        voice_manager.find_voice(id)?
    } else {
        voice_manager.default_voice()
    };

    if verbose {
        println!("Using voice: {} ({})", voice.name, voice.id);
        println!("Synthesizing text: \"{}\"", text);
    }

    // Initialize synthesizer
    let mut synthesizer = tts::Synthesizer::new()?;
    synthesizer.set_voice(&voice.id)?;

    if verbose {
        println!("Running TTS synthesis...");
    }

    // Synthesize audio
    let samples = synthesizer.synthesize(text)?;
    let sample_rate = synthesizer.sample_rate();

    if verbose {
        println!(
            "Generated {} samples at {} Hz ({:.2}s)",
            samples.len(),
            sample_rate,
            samples.len() as f32 / sample_rate as f32
        );
    }

    // Write WAV file
    audio::WavWriter::write_wav(output_path, &samples, sample_rate)?;

    println!("✓ Audio written to: {}", output_path.display());

    if verbose {
        let info = audio::WavWriter::get_wav_info(output_path)?;
        println!("\nOutput file info:");
        println!("  {}", info);
    }

    Ok(())
}
