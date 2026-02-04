# Echo - Development Plan & Progress Tracker

**Project Start Date:** 2026-02-03  
**Current Phase:** Phase 1 - Project Setup  
**Overall Progress:** 5%

---

## 📋 Development Checklist

### ✅ Phase 0: Project Initialization (COMPLETED)
- [x] Choose project name: Echo
- [x] Create project directory structure
- [x] Define project vision and goals
- [x] Create comprehensive documentation

---

### 🔄 Phase 1: Project Setup & Architecture (IN PROGRESS - 10%)

#### 1.1 Cargo Setup
- [x] Initialize Cargo project structure
- [ ] **CURRENT:** Configure Cargo.toml with dependencies
- [ ] Set up proper edition and metadata
- [ ] Add development dependencies (testing, etc.)

**Learning Focus:** Understanding Rust dependency management, semantic versioning

#### 1.2 Module Structure
- [ ] Create `src/cli.rs` module
- [ ] Create `src/error.rs` module
- [ ] Create `src/tts/` directory and modules
- [ ] Create `src/audio/` directory and modules
- [ ] Create `src/models/` directory and modules
- [ ] Set up proper module exports in `mod.rs` files

**Learning Focus:** Rust module system, public/private APIs, code organization

#### 1.3 Basic Error Handling
- [ ] Define custom error enum
- [ ] Implement Display and Error traits
- [ ] Add Result type aliases
- [ ] Set up anyhow integration

**Learning Focus:** Rust error handling patterns, trait implementation

**Estimated Time:** 2-3 hours  
**Deliverable:** Compilable project with module structure

---

### Phase 2: CLI Interface (PENDING - 0%)

#### 2.1 Argument Parsing
- [ ] Define CLI struct with clap derive
- [ ] Add input text argument
- [ ] Add voice selection option
- [ ] Add output file option
- [ ] Add verbose/quiet flags
- [ ] Implement --list-voices command
- [ ] Implement --version command

**Learning Focus:** Clap derive macros, command-line argument patterns

#### 2.2 Configuration
- [ ] Define config file structure (TOML/JSON)
- [ ] Implement config file reading
- [ ] Add default voice setting
- [ ] Merge CLI args with config

**Learning Focus:** Configuration management, precedence rules

#### 2.3 User Experience
- [ ] Add help text and examples
- [ ] Implement colored output (optional)
- [ ] Add progress indicators
- [ ] Design error message format

**Estimated Time:** 3-4 hours  
**Deliverable:** Functional CLI that parses arguments

---

### Phase 3: Phonemization System (PENDING - 0%)

#### 3.1 espeak-ng Integration
- [ ] Research espeak-ng FFI bindings
- [ ] Add espeak-ng-sys or similar dependency
- [ ] Set up FFI unsafe bindings
- [ ] Initialize espeak-ng library
- [ ] Handle espeak-ng memory management

**Learning Focus:** FFI (Foreign Function Interface), unsafe Rust, C interop

**Technical Challenge:** Calling C libraries from Rust safely

#### 3.2 Text-to-Phoneme Conversion
- [ ] Implement phonemization function
- [ ] Convert text to IPA phonemes
- [ ] Map IPA phonemes to phoneme IDs
- [ ] Handle phoneme vocabulary mapping
- [ ] Add phoneme caching (optional optimization)

**Learning Focus:** Phonetics, IPA system, text processing

#### 3.3 Language Support
- [ ] Add language detection
- [ ] Support en-US (primary)
- [ ] Add language configuration
- [ ] Test with different languages

**Estimated Time:** 6-8 hours  
**Deliverable:** Function that converts "Hello" → phoneme IDs

---

### Phase 4: ONNX Model Integration (PENDING - 0%)

#### 4.1 ONNX Runtime Setup
- [ ] Add onnxruntime dependency
- [ ] Initialize ONNX environment
- [ ] Create session management
- [ ] Handle ONNX errors properly

**Learning Focus:** Machine learning inference, ONNX runtime API

#### 4.2 Model Loading
- [ ] Download a test Piper model manually
- [ ] Load .onnx file into memory
- [ ] Parse .json config file
- [ ] Extract model metadata (sample rate, etc.)
- [ ] Validate model compatibility

**Learning Focus:** File I/O, JSON parsing, model inspection

#### 4.3 Inference Pipeline
- [ ] Prepare input tensors from phoneme IDs
- [ ] Run ONNX inference
- [ ] Extract output tensors
- [ ] Convert tensors to audio samples
- [ ] Handle different tensor shapes

**Learning Focus:** Tensor operations, neural network I/O

**Technical Challenge:** Understanding tensor shapes and data types

#### 4.4 Model Configuration
- [ ] Define ModelConfig struct
- [ ] Parse JSON config with serde
- [ ] Extract phoneme ID mappings
- [ ] Store sample rate and audio config
- [ ] Validate config completeness

**Estimated Time:** 8-10 hours  
**Deliverable:** Pipeline that converts phoneme IDs → raw audio

---

### Phase 5: Audio Synthesis (PENDING - 0%)

#### 5.1 Audio Processing
- [ ] Convert ONNX output to PCM samples
- [ ] Normalize audio levels
- [ ] Apply any necessary post-processing
- [ ] Handle sample rate conversions

**Learning Focus:** Digital audio fundamentals, PCM format

#### 5.2 WAV File Output
- [ ] Integrate hound crate
- [ ] Write WAV file headers
- [ ] Write audio samples
- [ ] Set proper sample rate and bit depth
- [ ] Test with audio players

**Learning Focus:** WAV file format, audio encoding

#### 5.3 Audio Quality
- [ ] Check for clipping
- [ ] Implement normalization
- [ ] Remove silence padding (optional)
- [ ] Add fade in/out (optional)

**Estimated Time:** 4-5 hours  
**Deliverable:** Working TTS that outputs playable WAV files

---

### Phase 6: Voice Model Management (PENDING - 0%)

#### 6.1 Voice Registry
- [ ] Define Voice struct (name, path, language, quality)
- [ ] Create voices directory structure
- [ ] Scan for installed voices
- [ ] Store voice metadata

**Learning Focus:** File system operations, data structures

#### 6.2 Model Downloader
- [ ] Research Hugging Face API
- [ ] Implement HTTP download with reqwest
- [ ] Add download progress bar
- [ ] Handle download errors and retries
- [ ] Verify downloaded files (checksums)

**Learning Focus:** HTTP clients, async operations (if needed)

#### 6.3 Voice Selection
- [ ] Implement --list-voices command
- [ ] Display available voices with details
- [ ] Validate voice selection
- [ ] Handle missing voices gracefully

#### 6.4 Caching System
- [ ] Store models in user cache directory
- [ ] Implement cache management
- [ ] Add cache clearing command
- [ ] Calculate disk usage

**Estimated Time:** 6-7 hours  
**Deliverable:** Multiple voice support with auto-download

---

### Phase 7: Real-time Streaming (PENDING - 0%)

#### 7.1 Stream Architecture
- [ ] Research streaming audio output
- [ ] Integrate cpal for audio playback
- [ ] Implement audio buffer management
- [ ] Handle chunk-based synthesis

**Learning Focus:** Real-time audio, buffering strategies

#### 7.2 Implementation
- [ ] Add --stream CLI flag
- [ ] Process text in chunks
- [ ] Stream audio to device
- [ ] Handle playback timing

#### 7.3 Performance Optimization
- [ ] Minimize latency
- [ ] Optimize buffer sizes
- [ ] Profile bottlenecks
- [ ] Multi-threading for synthesis (if needed)

**Estimated Time:** 6-8 hours  
**Deliverable:** Real-time audio playback

---

### Phase 8: Error Handling & Quality (PENDING - 0%)

#### 8.1 Error Types
- [ ] Define comprehensive error enum
- [ ] Add context to errors
- [ ] Implement proper error propagation
- [ ] Add error recovery strategies

#### 8.2 Input Validation
- [ ] Validate text input (length, encoding)
- [ ] Validate file paths
- [ ] Check voice availability
- [ ] Validate model files

#### 8.3 User-Friendly Messages
- [ ] Write clear error messages
- [ ] Add suggestions for fixes
- [ ] Implement warning messages
- [ ] Add debug output mode

**Estimated Time:** 3-4 hours  
**Deliverable:** Robust error handling

---

### Phase 9: Testing & Documentation (PENDING - 0%)

#### 9.1 Unit Tests
- [ ] Test phonemization functions
- [ ] Test model loading
- [ ] Test audio output
- [ ] Test CLI parsing

#### 9.2 Integration Tests
- [ ] End-to-end TTS test
- [ ] Test multiple voices
- [ ] Test error scenarios
- [ ] Test streaming mode

#### 9.3 Documentation
- [ ] Write comprehensive README
- [ ] Add usage examples
- [ ] Document installation steps
- [ ] Create troubleshooting guide
- [ ] Add architecture documentation

#### 9.4 Code Quality
- [ ] Run clippy linter
- [ ] Format code with rustfmt
- [ ] Add inline documentation
- [ ] Review code comments

**Estimated Time:** 4-5 hours  
**Deliverable:** Production-ready tool

---

## 📊 Progress Tracking

### Current Sprint
**Focus:** Phase 1 - Project Setup  
**Next Task:** Configure Cargo.toml with dependencies  
**Blockers:** None

### Time Estimates
- **Total Estimated Time:** 45-55 hours
- **Time Spent:** ~1 hour
- **Remaining:** ~44-54 hours

### Milestone Targets
- **Week 1:** Complete Phases 1-3 (Setup, CLI, Phonemization)
- **Week 2:** Complete Phases 4-5 (ONNX, Audio Output)
- **Week 3:** Complete Phases 6-7 (Voice Management, Streaming)
- **Week 4:** Complete Phases 8-9 (Testing, Documentation)

---

## 🎯 Assessment Criteria

As your senior architect and project manager, I'll assess you on:

### Technical Skills (40%)
- [ ] Correct use of Rust idioms and patterns
- [ ] Proper error handling
- [ ] Efficient memory management
- [ ] Understanding of async/concurrency (if applicable)
- [ ] FFI safety and correctness

### Code Quality (25%)
- [ ] Clean, readable code
- [ ] Proper module organization
- [ ] Meaningful variable names
- [ ] Appropriate comments
- [ ] Following Rust conventions

### Problem Solving (20%)
- [ ] Debugging approach
- [ ] Research skills
- [ ] Asking good questions
- [ ] Breaking down complex problems
- [ ] Finding solutions independently

### Project Management (15%)
- [ ] Task planning and prioritization
- [ ] Time management
- [ ] Documentation discipline
- [ ] Testing thoroughness
- [ ] Progress tracking

---

## 🔥 Current Focus

**IMMEDIATE NEXT STEP:**  
Configure `Cargo.toml` with all necessary dependencies and understand what each dependency does.

**What You'll Learn:**
- Rust crate ecosystem
- Dependency versioning
- Feature flags
- Build optimization

**Expected Output:**
A `Cargo.toml` file with:
- Correct crate versions
- Necessary feature flags
- Development dependencies
- Proper metadata

---

## 📝 Development Log

### 2026-02-03
- ✅ Project initialization
- ✅ Created documentation structure
- ✅ Defined project architecture
- 🔄 **READY TO START:** Cargo.toml configuration

---

**Ready to proceed with configuring Cargo.toml?**  
I'll guide you through each dependency and explain why we need it.
