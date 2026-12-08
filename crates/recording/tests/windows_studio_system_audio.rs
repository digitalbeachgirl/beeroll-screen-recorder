//! BeeRoll: end-to-end check that studio mode really records system audio on Windows.
//!
//! `windows_loopback` only proves the raw WASAPI capture hears sound. This runs the
//! real studio recorder (fragmented, the shape the app uses) with system audio on,
//! plays a 440 Hz tone on the default speaker in the middle, then decodes
//! `system_audio.m4a` and requires real sound in it (not digital silence).
//! Skips when there is no speaker. Run: cargo test -p cap-recording --test windows_studio_system_audio
#![cfg(windows)]

use cap_recording::{sources::screen_capture::ScreenCaptureTarget, studio_recording};
use std::{path::Path, time::Duration};

fn play_tone() -> Option<cpal::Stream> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let device = cpal::default_host().default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let channels = supported.channels() as usize;
    let rate = supported.sample_rate().0 as f32;
    let config: cpal::StreamConfig = supported.clone().into();
    let mut n: u64 = 0;
    let mut next = move || {
        n += 1;
        (n as f32 * 440.0 * 2.0 * std::f32::consts::PI / rate).sin() * 0.2
    };
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => device
            .build_output_stream(
                &config,
                move |data: &mut [f32], _| data.chunks_mut(channels).for_each(|f| f.fill(next())),
                |_| {},
                None,
            )
            .ok()?,
        cpal::SampleFormat::I16 => device
            .build_output_stream(
                &config,
                move |data: &mut [i16], _| {
                    data.chunks_mut(channels)
                        .for_each(|f| f.fill((next() * f32::from(i16::MAX)) as i16))
                },
                |_| {},
                None,
            )
            .ok()?,
        _ => return None,
    };
    stream.play().ok()?;
    Some(stream)
}

/// Loudest absolute sample in the file's first audio stream (0.0 to 1.0).
fn peak(path: &Path) -> f32 {
    let mut input = ffmpeg::format::input(path).expect("open system_audio.m4a");
    let stream = input
        .streams()
        .best(ffmpeg::media::Type::Audio)
        .expect("audio stream");
    let index = stream.index();
    let mut decoder = ffmpeg::codec::context::Context::from_parameters(stream.parameters())
        .unwrap()
        .decoder()
        .audio()
        .unwrap();
    let mut frame = ffmpeg::frame::Audio::empty();
    let mut loudest = 0f32;
    let mut take = |decoder: &mut ffmpeg::decoder::Audio, loudest: &mut f32| {
        while decoder.receive_frame(&mut frame).is_ok() {
            // ponytail: AAC decodes to f32 (planar), the only format this check reads
            for plane in 0..frame.planes() {
                for v in frame.plane::<f32>(plane) {
                    *loudest = loudest.max(v.abs());
                }
            }
        }
    };
    for (s, packet) in input.packets() {
        if s.index() == index {
            decoder.send_packet(&packet).unwrap();
            take(&mut decoder, &mut loudest);
        }
    }
    decoder.send_eof().ok();
    take(&mut decoder, &mut loudest);
    loudest
}

// ponytail: debug builds make the recorder futures huge, so give every thread a big stack
#[test]
fn studio_recording_captures_system_audio() {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_stack_size(16 << 20)
                .build()
                .unwrap()
                .block_on(record_and_check())
        })
        .unwrap()
        .join()
        .unwrap();
}

async fn record_and_check() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init()
        .ok();
    ffmpeg::init().unwrap();

    use cpal::traits::HostTrait;
    if cpal::default_host().default_output_device().is_none() {
        eprintln!("skipping: no speaker");
        return;
    }

    let temp = tempfile::TempDir::new().unwrap();
    let dir = temp.path().join("system-audio.cap");
    // The app holds capture behind a start gate and opens it after its start sound.
    let gate = cap_recording::RecordingStartGate::new();
    let handle = studio_recording::Actor::builder(
        dir.clone(),
        ScreenCaptureTarget::Display {
            id: scap_targets::Display::primary().id(),
        },
    )
    .with_fragmented(true)
    .with_system_audio(true)
    .with_max_fps(30)
    .with_keyboard_capture(false)
    .with_start_gate(gate.clone())
    .build()
    .await
    .expect("start studio recording");
    tokio::time::sleep(Duration::from_millis(300)).await;
    gate.arm();

    tokio::time::sleep(Duration::from_secs(2)).await;
    // ponytail: BEEROLL_EXTERNAL_SOUND=1 = no tone here, another program plays sound during 10 s
    let external = std::env::var("BEEROLL_EXTERNAL_SOUND").is_ok();
    let tone = (!external).then(|| play_tone().expect("play tone"));
    tokio::time::sleep(Duration::from_secs(if external { 10 } else { 3 })).await;
    drop(tone);
    tokio::time::sleep(Duration::from_secs(1)).await;
    handle.stop().await.expect("stop recording");

    let file = dir.join("content/segments/segment-0/system_audio.m4a");
    assert!(file.exists(), "no system_audio.m4a at {}", file.display());
    let loudest = peak(&file);
    eprintln!("system_audio.m4a peak = {loudest:.4} ({:.1} dB)", 20.0 * loudest.max(1e-9).log10());
    assert!(
        loudest > 0.02,
        "system_audio.m4a is silent (peak {loudest}) while a 440 Hz tone played"
    );
}
