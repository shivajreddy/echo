/// CLI argument parsing module
///
/// This module defines the command-line interface using clap's derive API.
/// It demonstrates best practices for CLI design in Rust.
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "echo",
    version,
    about = "Fast text-to-speech CLI tool",
    long_about = "Echo is a command-line text-to-speech tool that converts text to audio files.\n\
                  It supports multiple voices and output formats."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Text to synthesize (if not using a subcommand)
    #[arg(value_name = "TEXT")]
    pub text: Option<String>,

    /// Output file path (defaults to output.wav)
    #[arg(short, long, value_name = "FILE", default_value = "output.wav")]
    pub output: PathBuf,

    /// Voice to use for synthesis
    #[arg(short, long, value_name = "VOICE")]
    pub voice: Option<String>,

    /// Enable verbose output
    #[arg(short = 'V', long)]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// List all available voices
    ListVoices,

    /// Synthesize text from a file
    FromFile {
        /// Input text file path
        #[arg(value_name = "FILE")]
        path: PathBuf,

        /// Output audio file path
        #[arg(short, long, value_name = "FILE", default_value = "output.wav")]
        output: PathBuf,

        /// Voice to use
        #[arg(short, long)]
        voice: Option<String>,
    },
}

impl Cli {
    /// Get the text to synthesize, either from direct input or command
    pub fn get_text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// Validate that we have text to synthesize
    pub fn has_text_input(&self) -> bool {
        self.text.is_some() || matches!(self.command, Some(Commands::FromFile { .. }))
    }
}
