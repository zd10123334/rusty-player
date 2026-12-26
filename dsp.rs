// Rusty Player Audio DSP Engine:
// - Volume & Audio Booster up to 400% (+12 dB) with soft-clipping limiter
// - 3-Band Biquad EQ (Bass 100 Hz, Mid 1000 Hz, Treble 8000 Hz)
// - Real-time FFT Spectrum Analyzer (32 logarithmic frequency bars) & Waveform Tap

use parking_lot::Mutex;
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::collections::VecDeque;
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct AudioBoosterConfig {
    /// Volume / Boost multiplier: 0.0 (mute) .. 1.0 (100%) .. 4.0 (400% Turbo Boost)
    pub gain: f32,
    /// Muted state
    pub muted: bool,
    /// Soft-clipping limiter enabled to prevent harsh distortion above 100%
    pub soft_limiter: bool,
    /// Bass shelf gain in dB (-12.0 to +12.0)
    pub bass_db: f32,
    /// Mid peaking gain in dB (-12.0 to +12.0)
    pub mid_db: f32,
    /// Treble shelf gain in dB (-12.0 to +12.0)
    pub treble_db: f32,
    /// Dynamic Loudness Normalizer / Extra Punch
    pub loudness_punch: bool,
}

impl Default for AudioBoosterConfig {
    fn default() -> Self {
        Self {
            gain: 1.0,
            muted: false,
            soft_limiter: true,
            bass_db: 0.0,
            mid_db: 0.0,
            treble_db: 0.0,
            loudness_punch: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl BiquadCoeffs {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    fn low_shelf(sample_rate: f32, freq: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq / sample_rate.max(8000.0)).clamp(0.001, 0.45);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * 2.0_f32.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn peaking(sample_rate: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq / sample_rate.max(8000.0)).clamp(0.001, 0.45);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.max(0.1));

        let a0 = 1.0 + alpha / a;
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn high_shelf(sample_rate: f32, freq: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq / sample_rate.max(8000.0)).clamp(0.001, 0.45);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * 2.0_f32.sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadState {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, x: f32, c: &BiquadCoeffs) -> f32 {
        let y = c.b0 * x + c.b1 * self.x1 + c.b2 * self.x2 - c.a1 * self.y1 - c.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

pub struct VisualizerSnapshot {
    pub waveform: Vec<f32>,
    pub spectrum_bars: [f32; 32],
    pub peak_level: f32,
    pub rms_level: f32,
}

impl Default for VisualizerSnapshot {
    fn default() -> Self {
        Self {
            waveform: vec![0.0; 256],
            spectrum_bars: [0.0; 32],
            peak_level: 0.0,
            rms_level: 0.0,
        }
    }
}

const FFT_SIZE: usize = 1024;

pub struct VisualizerAnalyzer {
    ring: VecDeque<f32>,
    smoothed_bars: [f32; 32],
    fft: Arc<dyn Fft<f32>>,
    hann_window: [f32; FFT_SIZE],
    mono_scratch: Vec<f32>,
    fft_scratch: Vec<Complex<f32>>,
}

impl Default for VisualizerAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl VisualizerAnalyzer {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let mut hann_window = [0.0f32; FFT_SIZE];
        for (i, w) in hann_window.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (2.0 * PI * i as f32 / (FFT_SIZE - 1) as f32).cos());
        }
        Self {
            ring: VecDeque::with_capacity(2048),
            smoothed_bars: [0.0; 32],
            fft,
            hann_window,
            mono_scratch: vec![0.0; FFT_SIZE],
            fft_scratch: vec![Complex::new(0.0, 0.0); FFT_SIZE],
        }
    }

    pub fn push_mono_samples(&mut self, samples: &[f32]) {
        for &s in samples {
            if self.ring.len() >= FFT_SIZE {
                self.ring.pop_front();
            }
            self.ring.push_back(s);
        }
    }

    pub fn clear(&mut self) {
        self.ring.clear();
        for b in &mut self.smoothed_bars {
            *b *= 0.7;
        }
    }

    pub fn compute_snapshot(&mut self) -> VisualizerSnapshot {
        let n = FFT_SIZE;
        if self.ring.len() < 128 {
            for b in &mut self.smoothed_bars {
                *b *= 0.85;
            }
            return VisualizerSnapshot {
                waveform: vec![0.0; 256],
                spectrum_bars: self.smoothed_bars,
                peak_level: 0.0,
                rms_level: 0.0,
            };
        }

        // Fill reusable scratch buffer directly from ring without heap churn
        self.mono_scratch.fill(0.0);
        let ring_len = self.ring.len();
        let skip = ring_len.saturating_sub(n);
        for (dst, &src) in self
            .mono_scratch
            .iter_mut()
            .zip(self.ring.iter().skip(skip))
        {
            *dst = src;
        }

        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f32;
        for (i, &s) in self.mono_scratch.iter().enumerate() {
            peak = peak.max(s.abs());
            sum_sq += s * s;
            self.fft_scratch[i] = Complex::new(s * self.hann_window[i], 0.0);
        }
        let rms = (sum_sq / n as f32).sqrt();

        // Downsample 1024 -> 256 for waveform display
        let mut waveform = Vec::with_capacity(256);
        for chunk in self.mono_scratch.chunks(4) {
            let avg = chunk.iter().sum::<f32>() / chunk.len() as f32;
            waveform.push(avg.clamp(-1.2, 1.2));
        }

        // Run pre-planned 1024-point FFT in-place (zero planner re-creation)
        self.fft.process(&mut self.fft_scratch);

        let half = n / 2; // 512 bins
        let mut raw_bars = [0.0f32; 32];
        for bar_idx in 0..32 {
            // Logarithmic bin grouping from bin 1 to bin 420
            let t0 = bar_idx as f32 / 32.0;
            let t1 = (bar_idx + 1) as f32 / 32.0;
            let start_bin = (1.0 + 410.0 * t0.powf(2.1)) as usize;
            let end_bin = ((1.0 + 410.0 * t1.powf(2.1)) as usize)
                .max(start_bin + 1)
                .min(half);

            let mut energy = 0.0f32;
            for c in &self.fft_scratch[start_bin..end_bin] {
                energy = energy.max(c.norm() / (n as f32 * 0.18));
            }
            // Apply mild perceptual tilt so highs remain lively
            let tilt = 1.0 + (bar_idx as f32) * 0.06;
            let db_mapped = ((energy * tilt).sqrt() * 1.35).clamp(0.0, 1.0);
            raw_bars[bar_idx] = db_mapped;
        }

        for i in 0..32 {
            if raw_bars[i] > self.smoothed_bars[i] {
                self.smoothed_bars[i] = self.smoothed_bars[i] * 0.35 + raw_bars[i] * 0.65;
            } else {
                self.smoothed_bars[i] = self.smoothed_bars[i] * 0.80 + raw_bars[i] * 0.20;
            }
        }

        VisualizerSnapshot {
            waveform,
            spectrum_bars: self.smoothed_bars,
            peak_level: peak.clamp(0.0, 1.5),
            rms_level: rms.clamp(0.0, 1.5),
        }
    }
}

/// Real-time 3-band EQ + 400% Audio Booster + Soft Limiter processor.
pub struct AudioDspProcessor {
    sample_rate: f32,
    channels: usize,
    bass_states: Vec<BiquadState>,
    mid_states: Vec<BiquadState>,
    treble_states: Vec<BiquadState>,
    analyzer: Arc<Mutex<VisualizerAnalyzer>>,
    mono_tap: Vec<f32>,
}

impl AudioDspProcessor {
    pub fn new(
        sample_rate: u32,
        channels: u16,
        analyzer: Arc<Mutex<VisualizerAnalyzer>>,
    ) -> Self {
        let ch = channels.max(1) as usize;
        Self {
            sample_rate: sample_rate.max(8000) as f32,
            channels: ch,
            bass_states: vec![BiquadState::default(); ch],
            mid_states: vec![BiquadState::default(); ch],
            treble_states: vec![BiquadState::default(); ch],
            analyzer,
            mono_tap: Vec::with_capacity(256),
        }
    }

    /// Processes interleaved f32 samples in-place, applying EQ, Boost up to 400%, and soft-clipping.
    pub fn process_interleaved(&mut self, samples: &mut [f32], cfg: &AudioBoosterConfig) {
        if samples.is_empty() {
            return;
        }
        if cfg.muted || cfg.gain <= 0.0001 {
            samples.fill(0.0);
            return;
        }

        let use_eq = cfg.bass_db.abs() >= 0.05
            || cfg.mid_db.abs() >= 0.05
            || cfg.treble_db.abs() >= 0.05;
        let (bass_c, mid_c, treble_c) = if use_eq {
            (
                BiquadCoeffs::low_shelf(self.sample_rate, 110.0, cfg.bass_db),
                BiquadCoeffs::peaking(self.sample_rate, 1100.0, 0.9, cfg.mid_db),
                BiquadCoeffs::high_shelf(self.sample_rate, 7500.0, cfg.treble_db),
            )
        } else {
            (
                BiquadCoeffs::identity(),
                BiquadCoeffs::identity(),
                BiquadCoeffs::identity(),
            )
        };

        let effective_gain = if cfg.loudness_punch {
            cfg.gain * 1.35
        } else {
            cfg.gain
        };

        self.mono_tap.clear();

        for frame in samples.chunks_mut(self.channels) {
            let mut mono_sum = 0.0f32;
            for (ch, sample) in frame.iter_mut().enumerate() {
                let mut x = *sample;
                if use_eq {
                    x = self.bass_states[ch].process(x, &bass_c);
                    x = self.mid_states[ch].process(x, &mid_c);
                    x = self.treble_states[ch].process(x, &treble_c);
                }

                x *= effective_gain;

                if cfg.soft_limiter {
                    // Transparent below 0.80, smooth hyperbolic saturation above 0.80 so 200%-400% boost never crackles!
                    x = soft_clip(x);
                } else {
                    x = x.clamp(-1.0, 1.0);
                }

                *sample = x;
                mono_sum += x;
            }
            self.mono_tap.push(mono_sum / frame.len() as f32);
        }

        if let Some(mut guard) = self.analyzer.try_lock() {
            guard.push_mono_samples(&self.mono_tap);
        }
    }
}

#[inline]
pub fn soft_clip(x: f32) -> f32 {
    let abs_x = x.abs();
    if abs_x <= 0.80 {
        x
    } else {
        let sign = x.signum();
        let excess = abs_x - 0.80;
        sign * (0.80 + 0.20 * (excess / 0.20).tanh())
    }
}
