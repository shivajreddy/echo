/// WAV file writing module
///
/// Handles conversion of audio samples to WAV file format using the hound crate.
///
/// WAV File Structure:
/// - RIFF Header (4 bytes): "RIFF"
/// - File Size (4 bytes): Total file size - 8
/// - Format (4 bytes): "WAVE"
/// - Format Chunk:
///   - "fmt " marker
///   - Format data (sample rate, channels, bit depth)
/// - Data Chunk:
///   - "data" marker
///   - Audio samples
use crate::error::Result;
use hound::{WavSpec, WavWriter as HoundWriter};
use std::path::Path;

pub struct WavWriter;

impl WavWriter {
    /// Write audio samples to a WAV file
    ///
    /// # Arguments
    /// * `path` - Output file path
    /// * `samples` - Audio samples (f32 format, range: -1.0 to 1.0)
    /// * `sample_rate` - Sample rate in Hz (typically 22050 for Piper)
    ///
    /// # WAV Format Details
    /// - Channels: 1 (mono)
    /// - Bit Depth: 16 bits
    /// - Sample Format: PCM (Pulse Code Modulation)
    ///
    /// The function converts f32 samples [-1.0, 1.0] to i16 [-32768, 32767]
    pub fn write_wav<P: AsRef<Path>>(path: P, samples: &[f32], sample_rate: u32) -> Result<()> {
        let spec = WavSpec {
            channels: 1,         // Mono audio
            sample_rate,         // Typically 22050 Hz for Piper
            bits_per_sample: 16, // 16-bit PCM
            sample_format: hound::SampleFormat::Int,
        };

        let mut writer = HoundWriter::create(path, spec)?;

        // Convert f32 samples to i16 PCM format
        for &sample in samples {
            // Clamp to valid range
            let sample = sample.clamp(-1.0, 1.0);

            // Convert to 16-bit integer
            // Multiply by i16::MAX (32767) to scale the range
            let pcm_sample = (sample * i16::MAX as f32) as i16;

            writer.write_sample(pcm_sample)?;
        }

        writer.finalize()?;
        Ok(())
    }

    /// Get information about a WAV file
    ///
    /// This is useful for debugging and verification
    pub fn get_wav_info<P: AsRef<Path>>(path: P) -> Result<WavInfo> {
        let reader = hound::WavReader::open(path)?;
        let spec = reader.spec();

        Ok(WavInfo {
            sample_rate: spec.sample_rate,
            channels: spec.channels,
            bits_per_sample: spec.bits_per_sample,
            duration_samples: reader.duration(),
        })
    }
}

/// Information about a WAV file
#[derive(Debug)]
pub struct WavInfo {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    pub duration_samples: u32,
}

impl WavInfo {
    /// Get duration in seconds
    pub fn duration_secs(&self) -> f32 {
        self.duration_samples as f32 / self.sample_rate as f32
    }
}

impl std::fmt::Display for WavInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Sample Rate: {} Hz | Channels: {} | Bit Depth: {} | Duration: {:.2}s",
            self.sample_rate,
            self.channels,
            self.bits_per_sample,
            self.duration_secs()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_write_wav() {
        let temp_file = NamedTempFile::new().unwrap();
        let samples: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.01).sin()).collect();

        WavWriter::write_wav(temp_file.path(), &samples, 22050).unwrap();

        let info = WavWriter::get_wav_info(temp_file.path()).unwrap();
        assert_eq!(info.sample_rate, 22050);
        assert_eq!(info.channels, 1);
        assert_eq!(info.duration_samples, 1000);
    }
}
