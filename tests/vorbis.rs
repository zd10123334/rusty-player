// Integration tests for Rusty Player & rust_media core library.

use hound::WavReader;
use lewton::inside_ogg::OggStreamReader;
use rust_media::audioformat::{ConvertAudioFormat, Float32Interleaved, Float32Planar};
use rust_media::dsp::{soft_clip, AudioBoosterConfig, AudioDspProcessor, VisualizerAnalyzer};
use rust_media::pixelformat::{ConvertPixelFormat, I420, Rgb24, Rgba32};
use rust_media::playback::Player;
use rust_media::tools::inspect_media;
use parking_lot::Mutex;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

#[test]
fn test_vorbis_ogg_sample_accuracy() {
    let mut wav_reader = WavReader::open("tests/samples/test.wav").unwrap();
    let mut wav_samples_iter = wav_reader.samples::<i16>();
    let mut ogg_reader = OggStreamReader::new(File::open("tests/samples/test.ogg").unwrap()).unwrap();
    let mut n = 0;
    while let Some(pck) = ogg_reader.read_dec_packet().unwrap() {
        for (s_idx, &ogg_sample) in pck[0].iter().enumerate() {
            if n == 10 && s_idx >= 948 {
                break;
            }
            let wav_sample = wav_samples_iter.next().unwrap().unwrap();
            assert!(
                (ogg_sample - wav_sample).abs() <= 1,
                "Difference in packet {}, sample {}: {} vs {}",
                n,
                s_idx,
                ogg_sample,
                wav_sample
            );
        }
        n += 1;
    }
}

#[test]
fn test_player_decodes_ogg_and_wav() {
    let mut ogg_player = Player::open_path(Path::new("tests/samples/test.ogg")).unwrap();
    assert!(ogg_player.audio_track_number().is_some());
    ogg_player.decode_frame().unwrap();
    let frame = ogg_player.advance().unwrap();
    assert!(frame.audio_samples.is_some());

    let mut wav_player = Player::open_path(Path::new("tests/samples/test.wav")).unwrap();
    assert!(wav_player.audio_track_number().is_some());
    wav_player.decode_frame().unwrap();
    let wav_frame = wav_player.advance().unwrap();
    assert!(!wav_frame.audio_samples.unwrap()[0].is_empty());
}

#[test]
fn test_audio_booster_and_visualizer_dsp() {
    let analyzer = Arc::new(Mutex::new(VisualizerAnalyzer::new()));
    let mut dsp = AudioDspProcessor::new(44100, 2, Arc::clone(&analyzer));
    let cfg = AudioBoosterConfig {
        gain: 4.0, // 400% Turbo Boost
        muted: false,
        soft_limiter: true,
        bass_db: 6.0,
        mid_db: 2.0,
        treble_db: 4.0,
        loudness_punch: true,
    };

    // Generate 440Hz stereo test wave at 0.5 amplitude
    let mut samples = Vec::with_capacity(4096);
    for i in 0..2048 {
        let s = 0.5 * (2.0 * std::f32::consts::PI * 440.0 * (i as f32 / 44100.0)).sin();
        samples.push(s);
        samples.push(s);
    }

    dsp.process_interleaved(&mut samples, &cfg);

    // Soft-clipping guarantees boosted signal never exceeds [-1.0, 1.0]
    assert!(samples.iter().all(|&s| (-1.0001..=1.0001).contains(&s)));
    assert!(soft_clip(3.5) <= 1.0);

    let snap = analyzer.lock().compute_snapshot();
    assert!(snap.peak_level > 0.5);
    assert!(snap.spectrum_bars.iter().any(|&b| b > 0.05));
}

#[test]
fn test_pixel_and_audio_format_conversions() {
    // Planar -> Interleaved audio
    let ch0 = [0.25_f32, 0.5];
    let ch1 = [-0.25_f32, -0.5];
    let mut out = [0.0_f32; 4];
    Float32Planar
        .convert(&Float32Interleaved, &mut [&mut out], &[&ch0, &ch1], 2)
        .unwrap();
    assert_eq!(out, [0.25, -0.25, 0.5, -0.5]);

    // I420 -> RGB24 and RGBA32 chroma conversion
    let y = [235u8; 4];
    let u = [128u8; 1];
    let v = [128u8; 1];
    let mut rgb = [0u8; 12];
    I420.convert(&Rgb24, &mut [&mut rgb], &[6], &[&y, &u, &v], &[2, 1, 1], 2, 2)
        .unwrap();
    assert!(rgb.iter().all(|&px| px >= 250));

    let mut rgba = [0u8; 16];
    I420.convert(
        &Rgba32,
        &mut [&mut rgba],
        &[8],
        &[&y, &u, &v],
        &[2, 1, 1],
        2,
        2,
    )
    .unwrap();
    assert_eq!(rgba[3], 255);
}

#[test]
fn test_media_inspector() {
    let meta = inspect_media(Path::new("tests/samples/test.wav")).unwrap();
    assert!(meta.has_audio);
    assert!(meta.duration_secs > 0.1);
}

#[test]
fn test_updater_semver_comparison() {
    use rust_media::updater::{is_newer_version, parse_semver};
    assert_eq!(parse_semver("v1.0.1"), (1, 0, 1));
    assert!(is_newer_version("1.0.1", "1.0.0"));
    assert!(is_newer_version("v2.0.0", "1.9.9"));
    assert!(!is_newer_version("1.0.0", "1.0.0"));
    assert!(!is_newer_version("0.9.9", "1.0.0"));
}
