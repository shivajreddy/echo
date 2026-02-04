# Echo - Text-to-Speech CLI Tool

**Reference Implementation**

A fast, command-line text-to-speech tool built in Rust. This is a reference implementation demonstrating the architecture and patterns for building a TTS CLI application.

## Overview

Echo converts text to speech audio files using a modular architecture. This reference implementation uses system TTS for simplicity, but includes detailed documentation on how to integrate Piper TTS with ONNX runtime for production use.

## Features

- ✅ Simple CLI interface with clap
- ✅ Multiple voice support
- ✅ WAV file output
- ✅ Clean error handling
- ✅ Modular architecture
- ✅ Well-documented code

## Installation

### Prerequisites

```bash
# Rust toolchain (1.70+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Build from source

```bash
cd echo-agent
cargo build --release
```

The binary will be at `target/release/echo` (or `echo.exe` on Windows).

## Usage

### Basic Usage

```bash
# Synthesize text to audio
echo "Hello world"

# Specify output file
echo "Hello world" -o greeting.wav

# Use verbose mode
echo "Hello world" -V

# Use a specific voice
echo "Hello world" -v en-us-default
```

### Subcommands

```bash
# List available voices
echo list-voices

# Synthesize from a text file
echo from-file input.txt -o output.wav
```

### Command-Line Options

```
Options:
  -o, --output <FILE>     Output file path [default: output.wav]
  -v, --voice <VOICE>     Voice to use for synthesis
  -V, --verbose           Enable verbose output
  -h, --help              Print help
      --version           Print version

Subcommands:
  list-voices             List all available voices
  from-file               Synthesize text from a file
```

## Architecture

### Project Structure

```
src/
├── main.rs              # Entry point, CLI logic
├── cli.rs               # Argument parsing with clap
├── error.rs             # Error types and handling
├── tts/
│   ├── mod.rs           # TTS module exports
│   ├── synthesizer.rs   # Core synthesis logic
│   └── voice.rs         # Voice management
└── audio/
    ├── mod.rs           # Audio module exports
    └── wav.rs           # WAV file I/O
```

### Data Flow

```
Input Text
    ↓
[Text Processing]
    ↓
[TTS Synthesis] ← Voice Selection
    ↓
Audio Samples (f32)
    ↓
[WAV Writer]
    ↓
Output File (.wav)
```

## For Production: Piper TTS Integration

This reference implementation uses system TTS for simplicity. To integrate Piper TTS with ONNX runtime:

### Required Changes

1. **Add Dependencies** (in `Cargo.toml`):
```toml
onnxruntime = "0.0.14"
espeak-ng-sys = "0.1"  # or use FFI bindings
```

2. **Phonemization** (in `tts/synthesizer.rs`):
```rust
// Use espeak-ng to convert text → phonemes
let phonemes = espeak::text_to_phonemes(text, language)?;
let phoneme_ids = map_to_ids(&phonemes, &model_config.phoneme_map)?;
```

3. **ONNX Inference** (in `tts/synthesizer.rs`):
```rust
// Load ONNX model
let session = onnxruntime::Session::new(&model_path)?;

// Prepare input tensor
let input = Array::from_shape_vec((1, phoneme_ids.len()), phoneme_ids)?;

// Run inference
let outputs = session.run(vec![input])?;

// Extract audio samples
let audio_tensor = outputs[0].try_extract::<f32>()?;
```

4. **Model Management** (in `tts/voice.rs`):
```rust
// Download models from Hugging Face
const MODEL_REPO: &str = "rhasspy/piper-voices";

// Model structure:
// voices/
//   ├── en-us-amy-low.onnx
//   ├── en-us-amy-low.onnx.json
//   ├── en-us-amy-medium.onnx
//   └── en-us-amy-medium.onnx.json
```

### Piper Model Details

**Model Format:**
- `.onnx` - Neural network model (VITS architecture)
- `.onnx.json` - Configuration (sample rate, phoneme mapping, etc.)

**Sample Config:**
```json
{
  "audio": {
    "sample_rate": 22050
  },
  "espeak": {
    "voice": "en-us"
  },
  "inference": {
    "noise_scale": 0.667,
    "length_scale": 1.0,
    "noise_w": 0.8
  },
  "phoneme_id_map": {
    "^": [0],
    "$": [1],
    " ": [2],
    "!": [3]
    // ... more phonemes
  }
}
```

## Code Examples

### Example 1: Basic Synthesis

```rust
use echo::tts::Synthesizer;
use echo::audio::WavWriter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut synth = Synthesizer::new()?;
    let samples = synth.synthesize("Hello world")?;
    let sample_rate = synth.sample_rate();
    
    WavWriter::write_wav("output.wav", &samples, sample_rate)?;
    Ok(())
}
```

### Example 2: Voice Selection

```rust
use echo::tts::VoiceManager;

fn main() {
    let manager = VoiceManager::new();
    
    // List all voices
    manager.display_voices();
    
    // Find specific voice
    if let Ok(voice) = manager.find_voice("en-us-default") {
        println!("Found voice: {}", voice.name);
    }
}
```

### Example 3: Error Handling

```rust
use echo::error::{EchoError, Result};

fn synthesize_safe(text: &str) -> Result<Vec<f32>> {
    if text.is_empty() {
        return Err(EchoError::NoTextProvided);
    }
    
    let mut synth = Synthesizer::new()?;
    let samples = synth.synthesize(text)?;
    Ok(samples)
}
```

## Learning Resources

### Module Documentation

Each module contains detailed inline documentation explaining:
- What the code does
- Why design decisions were made
- How it would work in a full Piper implementation
- Examples and technical details

**Key files to study:**
1. `src/main.rs` - Overall program flow
2. `src/cli.rs` - CLI design patterns
3. `src/error.rs` - Error handling
4. `src/tts/synthesizer.rs` - TTS architecture (see comments)
5. `src/audio/wav.rs` - Audio file format

### Understanding the Code

**Rust Patterns Demonstrated:**
- Module organization and visibility
- Error handling with `thiserror`
- CLI with `clap` derive macros
- Result type aliases
- Trait implementations (`Display`, `Error`, `Default`)

**TTS Concepts Explained:**
- Phonemization (text → IPA phonemes)
- ONNX model inference
- Audio sample formats (f32 vs i16 PCM)
- WAV file structure

### Comparison with Full Piper

| Feature | Reference Impl | Full Piper |
|---------|----------------|------------|
| TTS Engine | System TTS | ONNX + espeak-ng |
| Voice Models | N/A | Downloadable .onnx |
| Phonemization | N/A | espeak-ng FFI |
| Audio Quality | System-dependent | High-quality VITS |
| Customization | Limited | Full control |

## Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_write_wav
```

## Development

```bash
# Check code without building
cargo check

# Run with debug output
cargo run -- "Hello world" -V

# Run clippy (linter)
cargo clippy

# Format code
cargo fmt
```

## Troubleshooting

### Build Errors

**Problem:** `onnxruntime` not found  
**Solution:** This reference implementation doesn't use ONNX. If you're implementing Piper integration, install ONNX runtime libraries.

**Problem:** Audio file is silent  
**Solution:** The reference implementation generates placeholder audio. For real speech, integrate Piper TTS.

### Runtime Errors

**Problem:** Voice not found  
**Solution:** Check available voices with `echo list-voices`

**Problem:** Permission denied writing output  
**Solution:** Ensure write permissions for the output directory

## Future Enhancements

- [ ] Real-time audio streaming
- [ ] Multiple output formats (MP3, OGG)
- [ ] Batch processing
- [ ] Voice cloning support
- [ ] Speed/pitch adjustment
- [ ] SSML support
- [ ] Progress indicators for long text

## Contributing

This is a reference implementation for learning. For contributions:
1. Study the existing code structure
2. Maintain documentation standards
3. Add tests for new features
4. Follow Rust conventions (rustfmt, clippy)

## License

MIT License - See LICENSE file

## Acknowledgments

- **Piper TTS**: https://github.com/rhasspy/piper
- **ONNX Runtime**: https://onnxruntime.ai/
- **Rust Audio Ecosystem**: hound, cpal, and other crates

---

**This is a learning reference. For production use, integrate actual Piper TTS models and ONNX runtime.**
