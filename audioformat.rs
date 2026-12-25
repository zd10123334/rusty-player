// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

//! Audio sample format utility routines.

pub trait AudioFormat {
    type SampleType;
}

/// Converts between audio formats on the CPU.
pub trait ConvertAudioFormat<To: AudioFormat>: AudioFormat {
    fn convert(
        &self,
        to: &To,
        output_samples: &mut [&mut [To::SampleType]],
        input_samples: &[&[Self::SampleType]],
        channels: usize,
    ) -> Result<(), ()>;
}

/// Planar 32-bit floating point.
#[derive(Copy, Clone, Debug)]
pub struct Float32Planar;

impl AudioFormat for Float32Planar {
    type SampleType = f32;
}

/// Interleaved (non-planar) 32-bit floating point.
#[derive(Copy, Clone, Debug)]
pub struct Float32Interleaved;

impl AudioFormat for Float32Interleaved {
    type SampleType = f32;
}

impl ConvertAudioFormat<Float32Interleaved> for Float32Planar {
    fn convert(
        &self,
        _: &Float32Interleaved,
        output_samples: &mut [&mut [f32]],
        input_samples: &[&[f32]],
        channels: usize,
    ) -> Result<(), ()> {
        if channels == 0 || input_samples.len() < channels || output_samples.is_empty() {
            return Err(());
        }
        let sample_len = input_samples[0].len();
        if sample_len * channels > output_samples[0].len() {
            return Err(());
        }
        if !input_samples[..channels]
            .iter()
            .all(|samples| samples.len() == sample_len)
        {
            return Err(());
        }

        let mut output_index = 0;
        for sample in 0..sample_len {
            for channel in 0..channels {
                output_samples[0][output_index] = input_samples[channel][sample];
                output_index += 1;
            }
        }
        Ok(())
    }
}

impl ConvertAudioFormat<Float32Planar> for Float32Interleaved {
    fn convert(
        &self,
        _: &Float32Planar,
        output_samples: &mut [&mut [f32]],
        input_samples: &[&[f32]],
        channels: usize,
    ) -> Result<(), ()> {
        if channels == 0 || input_samples.is_empty() || output_samples.len() < channels {
            return Err(());
        }
        let interleaved = input_samples[0];
        let frames = interleaved.len() / channels;
        for ch in 0..channels {
            if output_samples[ch].len() < frames {
                return Err(());
            }
        }
        for frame in 0..frames {
            for ch in 0..channels {
                output_samples[ch][frame] = interleaved[frame * channels + ch];
            }
        }
        Ok(())
    }
}
