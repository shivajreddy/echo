# Echo - Fast Text-to-Speech CLI Tool

**Project Status:** In Development  
**Tech Stack:** Rust + Piper TTS (ONNX) + espeak-ng  
**Goal:** Build a high-performance CLI tool for text-to-speech with multiple voices and real-time streaming

---

## 🎯 Project Vision

Echo is a fast, lightweight text-to-speech CLI tool built in Rust using the open-source Piper TTS engine. It provides:
- **Multiple high-quality voices** from the Piper voice library
- **Real-time audio streaming** for instant feedback
- **Fast synthesis** optimized for speed and quality
- **Simple CLI interface** for easy integration into scripts and workflows

---

## 🏗️ Architecture

### Project Structure
```
echo/
├── src/
│   ├── main.rs              # Entry point, CLI initialization
│   ├── cli.rs               # Command-line argument parsing (clap)
│   ├── error.rs             # Custom error types and handling
│   ├── tts/
│   │   ├── mod.rs           # TTS module exports
│   │   ├── phonemizer.rs    # Text → Phonemes (espeak-ng FFI)
│   │   ├── synthesizer.rs   # Phonemes → Audio (ONNX inference)
│   │   └── config.rs        # Model configuration parser
│   ├── audio/
│   │   ├── mod.rs           # Audio module exports
│   │   ├── wav.rs           # WAV file writer
│   │   └── stream.rs        # Real-time audio streaming
│   └── models/
│       ├── mod.rs           # Models module exports
│       ├── manager.rs       # Model downloading & caching
│       └── voices.rs        # Voice registry and metadata
├── voices/                  # Downloaded ONNX models (.onnx + .json)
├── tests/                   # Integration tests
├── Cargo.toml               # Dependencies and project metadata
├── README.md                # User documentation
└── PROJECT_OUTLINE.md       # This file
```

### Data Flow Pipeline
```
┌─────────────┐
│ Input Text  │
└──────┬──────┘
       │
       ▼
┌─────────────────────┐
│  Phonemizer         │  Convert text to IPA phonemes
│  (espeak-ng)        │  Example: "hello" → "həˈloʊ"
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  ONNX Model         │  Neural network inference
│  (Piper TTS)        │  Phonemes → Mel Spectrogram
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Vocoder            │  Spectrogram → Waveform
│  (Built into model) │  Generate PCM audio samples
└──────┬──────────────┘
       │
       ▼
┌─────────────────────┐
│  Audio Output       │  Write WAV file or stream
│  (hound/cpal)       │  to stdout/audio device
└─────────────────────┘
```

---

## 🔧 Technical Components

### 1. CLI Interface (clap)
**Purpose:** Parse command-line arguments and provide user-friendly interface

**Key Arguments:**
```bash
echo "Hello world" -v en-us-amy-low -o output.wav
echo "Hello world" --voice en-us-amy-low --output output.wav
echo --list-voices
echo --download-voice en-us-amy-medium
echo "Hello" --stream  # Real-time audio playback
```

### 2. Phonemization (espeak-ng)
**Purpose:** Convert text into International Phonetic Alphabet (IPA) representation

**Technical Details:**
- Uses espeak-ng C library via FFI or rust bindings
- Supports multiple languages (en, es, fr, de, etc.)
- Outputs phoneme IDs that map to model's vocabulary

**Example:**
```
Input:  "The quick brown fox"
Output: [ð, ə, k, w, ɪ, k, b, r, aʊ, n, f, ɑ, k, s]
IDs:    [4, 2, 15, 23, 9, 15, 8, 18, 26, 14, 11, 25, 15, 19]
```

### 3. ONNX Model Inference (onnxruntime)
**Purpose:** Run Piper's neural TTS model to generate audio

**Model Architecture (Piper uses VITS):**
- Input: Phoneme IDs (tensor)
- Output: Raw audio samples (PCM float32)
- Single-stage synthesis (phonemes → audio directly)

**Key Operations:**
- Load .onnx model file
- Create inference session
- Feed phoneme tensors
- Extract audio output tensor

### 4. Audio Output (hound)
**Purpose:** Write audio data to files or streams

**Features:**
- WAV file writing with proper headers
- Support for different sample rates (22050 Hz typical)
- Real-time streaming to audio device (stretch goal)

### 5. Model Management
**Purpose:** Download, cache, and manage voice models

**Voice Sources:**
- Hugging Face: rhasspy/piper-voices
- Models are ~10-50MB each
- Each voice has .onnx + .json config

---

## 📚 Dependencies

```toml
[dependencies]
# CLI
clap = { version = "4.5", features = ["derive"] }

# TTS Engine
onnxruntime = "0.0.14"
espeak-ng-sys = "0.1"  # or similar FFI bindings

# Audio
hound = "3.5"          # WAV file I/O
cpal = "0.15"          # Real-time audio (optional)

# Utilities
anyhow = "1.0"         # Error handling
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"     # Parse model configs
reqwest = { version = "0.12", features = ["blocking"] }  # Download models
dirs = "5.0"           # Cross-platform paths
```

---

## 🎯 Development Phases

### Phase 1: MVP (Minimum Viable Product)
**Goal:** Basic text-to-speech with one voice
- ✅ Project setup
- ⬜ CLI argument parsing
- ⬜ Load one Piper voice model
- ⬜ Text → Phonemes (espeak-ng)
- ⬜ Phonemes → Audio (ONNX)
- ⬜ Save to WAV file
- ⬜ Test with "Hello World"

### Phase 2: Multiple Voices
**Goal:** Support multiple downloadable voices
- ⬜ Voice registry system
- ⬜ Model downloader
- ⬜ Voice selection via CLI
- ⬜ List available voices

### Phase 3: Real-time Features
**Goal:** Streaming and performance
- ⬜ Real-time audio streaming
- ⬜ Progress indicators
- ⬜ Optimize for speed

### Phase 4: Polish
**Goal:** Production-ready
- ⬜ Error handling
- ⬜ Input validation
- ⬜ Documentation
- ⬜ Tests
- ⬜ CI/CD

---

## 🎓 Learning Objectives

As you build this project, you'll learn:

1. **Rust Systems Programming**
   - FFI (Foreign Function Interface) with C libraries
   - Unsafe code for low-level operations
   - Memory management with tensors

2. **Machine Learning Integration**
   - ONNX runtime and model inference
   - Neural network inputs/outputs
   - Tensor manipulation

3. **Audio Processing**
   - Digital audio fundamentals (sample rate, PCM)
   - WAV file format structure
   - Real-time audio streaming

4. **CLI Development**
   - Argument parsing patterns
   - User experience design
   - Error messages and help text

5. **Project Architecture**
   - Module organization
   - Separation of concerns
   - Dependency management

---

## 📊 Success Metrics

**Performance Targets:**
- Synthesis speed: > 100x real-time (1s audio in <10ms)
- Memory usage: < 500MB per voice model
- Binary size: < 20MB

**Quality Targets:**
- Natural-sounding speech
- Multiple voice options
- Clean audio output (no artifacts)

**Usability Targets:**
- Single command execution
- Clear error messages
- Comprehensive help text

---

## 🔗 Resources

**Piper TTS:**
- GitHub: https://github.com/rhasspy/piper
- Models: https://huggingface.co/rhasspy/piper-voices
- Architecture: VITS (Variational Inference TTS)

**Rust Libraries:**
- onnxruntime-rs: https://docs.rs/onnxruntime
- hound: https://docs.rs/hound
- clap: https://docs.rs/clap

**Audio/TTS Concepts:**
- Mel Spectrograms: https://en.wikipedia.org/wiki/Mel_scale
- IPA (International Phonetic Alphabet)
- ONNX format: https://onnx.ai/

---

## 📝 Notes

- Start simple, iterate quickly
- Test each component independently
- Use existing Piper models (don't train your own)
- Focus on clean, readable code
- Document as you go

---

**Last Updated:** 2026-02-03  
**Status:** Phase 1 - Initial Setup
