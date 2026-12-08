//! BeeRoll: removes the computer sound that the microphone hears from the
//! speakers (echo), the way a video call does. Without it, talking over a
//! video with speakers on records a roomy copy of that video in the mic track,
//! and Studio Sound boosts it into a "tin can" sound.
//!
//! Runs once, when the editor opens a recording: the mic is cleaned with the
//! system audio as the reference (WebRTC AEC3 via `sonora`) and saved next to
//! the original as `<name>-echo-free.m4a`. The recording then points to that
//! file, so playback, Studio Sound, the waveform and export all use it. The
//! original mic file is kept untouched.
//!
//! At the same moment, the System Audio Volume slider is set once so the
//! computer sound sits a little under the voice. Studio Sound lifts the voice
//! to a fixed loudness but leaves the system track as captured, which left a
//! played video far quieter than the voice.

use std::path::Path;

use cap_audio::AudioData;
use cap_enc_ffmpeg::aac::AACEncoder;
use cap_media_info::AudioInfo;
use cap_project::{ProjectConfiguration, RecordingMeta, RecordingMetaInner, StudioRecordingMeta};
use ffmpeg::{
    ChannelLayout,
    format::{self, Sample, sample::Type},
    frame,
};
use sonora::config::EchoCanceller;
use sonora::{AudioProcessing, Config, StreamConfig};
use tracing::info;

const SUFFIX: &str = "-echo-free.m4a";
const RATE: u32 = AudioData::SAMPLE_RATE;
/// How far under the voice the system sound sits after the first open.
const SYSTEM_UNDER_VOICE_DB: f32 = 4.0;
/// The loudness Studio Sound brings the voice to (`cap_audio::voice_level`).
const STUDIO_SOUND_VOICE_DB: f32 = -16.0;

/// Cleans every segment's mic that has system audio beside it. Returns `true`
/// if any segment was cleaned. A segment already cleaned is skipped.
pub fn remove_mic_echo(project_path: &Path) -> anyhow::Result<bool> {
    let mut meta = RecordingMeta::load_for_project(project_path)
        .map_err(|e| anyhow::anyhow!("failed to load recording meta: {e}"))?;
    let RecordingMetaInner::Studio(studio) = &mut meta.inner else {
        return Ok(false);
    };
    let StudioRecordingMeta::MultipleSegments { inner } = studio.as_mut() else {
        return Ok(false);
    };
    let mut changed = false;
    // Levels of the first cleaned segment, for the system volume slider.
    let mut levels: Option<(Option<f32>, Option<f32>)> = None;
    for segment in &mut inner.segments {
        let (Some(mic), Some(system)) = (segment.mic.as_mut(), segment.system_audio.as_ref()) else {
            continue;
        };
        let mic_rel = mic.path.as_str().replace('\\', "/");
        if mic_rel.ends_with(SUFFIX) {
            continue;
        }
        let mic_path = project_path.join(&mic_rel);
        let system_path = project_path.join(system.path.as_str());
        if !mic_path.is_file() || !system_path.is_file() {
            continue;
        }
        let mic_audio = AudioData::from_file(&mic_path).map_err(anyhow::Error::msg)?;
        let system_audio = AudioData::from_file(&system_path).map_err(anyhow::Error::msg)?;
        // Mic sample i was heard at the same moment as system sample i - lag.
        let lag = ((system.start_time.unwrap_or(0.0) - mic.start_time.unwrap_or(0.0))
            * f64::from(RATE))
        .round() as i64;
        let system_mono = mono(&system_audio);
        let clean = cancel_echo(&mono(&mic_audio), &system_mono, lag)?;
        levels.get_or_insert_with(|| {
            let system_channels = usize::from(system_audio.channels());
            (active_level_db(&clean, 1), active_level_db(system_audio.samples(), system_channels))
        });

        let stem = mic_rel.rsplit_once('.').map_or(mic_rel.as_str(), |(stem, _)| stem);
        let new_rel = format!("{stem}{SUFFIX}");
        let new_path = project_path.join(&new_rel);
        let temp_path = new_path.with_extension("m4a.part");
        write_m4a(&temp_path, &clean)?;
        std::fs::rename(&temp_path, &new_path)?;
        info!(original = %mic_rel, cleaned = %new_rel, "Removed speaker echo from the microphone");
        mic.path = new_rel.as_str().into();
        changed = true;
    }
    if changed {
        meta.save_for_project()
            .map_err(|e| anyhow::anyhow!("failed to save recording meta: {e:?}"))?;
    }
    if let Some((mic_db, system_db)) = levels {
        if let Err(error) = balance_system_audio(project_path, mic_db, system_db) {
            tracing::warn!("System audio balance skipped: {error:#}");
        }
    }
    Ok(changed)
}

/// True when a segment's mic already points to its echo-free copy. The
/// preview shown while a recording finishes decodes the raw mic, so after
/// echo removal it can no longer be handed to the editor.
pub fn uses_echo_free_mic(project_path: &Path) -> bool {
    let Ok(meta) = RecordingMeta::load_for_project(project_path) else {
        return false;
    };
    let RecordingMetaInner::Studio(studio) = &meta.inner else {
        return false;
    };
    let StudioRecordingMeta::MultipleSegments { inner } = studio.as_ref() else {
        return false;
    };
    inner.segments.iter().any(|segment| {
        segment
            .mic
            .as_ref()
            .is_some_and(|mic| mic.path.as_str().replace('\\', "/").ends_with(SUFFIX))
    })
}

/// Sets the System Audio Volume slider so the system sound sits
/// `SYSTEM_UNDER_VOICE_DB` under the voice as it will play. Runs only on the
/// first open (with echo removal) and never moves a slider already set.
fn balance_system_audio(
    project_path: &Path,
    clean_mic_db: Option<f32>,
    system_db: Option<f32>,
) -> anyhow::Result<()> {
    let Some(system_db) = system_db else {
        return Ok(()); // silent system track: nothing to balance
    };
    // No config = not a fresh BeeRoll recording (the finish step writes one).
    let Ok(mut config) = ProjectConfiguration::load(project_path) else {
        return Ok(());
    };
    if config.audio.system_volume_db != 0.0 {
        return Ok(());
    }
    let voice_db = if config.audio.improve {
        STUDIO_SOUND_VOICE_DB
    } else {
        let Some(mic_db) = clean_mic_db else {
            return Ok(());
        };
        mic_db
    };
    let gain = system_gain_db(voice_db, system_db);
    if gain.abs() < 0.5 {
        return Ok(());
    }
    config.audio.system_volume_db = gain;
    config.write(project_path)?;
    info!(voice_db, system_db, gain, "Balanced system audio under the voice");
    Ok(())
}

/// Slider value (dB) that puts the system sound `SYSTEM_UNDER_VOICE_DB` under
/// the voice, kept inside the slider's -30..12 range.
pub fn system_gain_db(voice_db: f32, system_db: f32) -> f32 {
    let gain = (voice_db - SYSTEM_UNDER_VOICE_DB - system_db).clamp(-30.0, 12.0);
    (gain * 10.0).round() / 10.0 // the slider moves in 0.1 dB steps
}

/// Loudness (dB) of the parts that have sound, gated the EBU R128 way: 0.4 s
/// blocks above -70 dB, then only blocks within 10 dB of their average.
/// None if the result is under -50 dB (only hiss: nothing to balance).
// ponytail: no K-weighting; within 0.2 dB of ffmpeg ebur128 on her 10:20 PM
// YouTube track. Swap in cap_audio's ebur128 measure if a mix lands off.
/// `samples` are interleaved; like R128, channel powers add (stereo counts both).
fn active_level_db(samples: &[f32], channels: usize) -> Option<f32> {
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let channels = channels.max(1);
    let powers: Vec<f64> = samples
        .chunks_exact(RATE as usize * 2 / 5 * channels)
        .map(|w| w.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / (w.len() / channels) as f64)
        .filter(|p| *p > 1e-7)
        .collect();
    if powers.is_empty() {
        return None;
    }
    let gate = mean(&powers) * 0.1;
    let loud: Vec<f64> = powers.into_iter().filter(|p| *p >= gate).collect();
    let db = (10.0 * mean(&loud).log10()) as f32;
    (db > -50.0).then_some(db)
}

fn mono(audio: &AudioData) -> Vec<f32> {
    let channels = usize::from(audio.channels().max(1));
    audio
        .samples()
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

/// Echo removal on mono 48 kHz audio. `lag` = how many samples the system
/// track starts after the mic track.
pub fn cancel_echo(mic: &[f32], speaker: &[f32], lag: i64) -> anyhow::Result<Vec<f32>> {
    let config = StreamConfig::new(RATE, 1);
    let n = config.num_frames();
    let mut apm = AudioProcessing::builder()
        .config(Config {
            echo_canceller: Some(EchoCanceller::default()),
            ..Default::default()
        })
        .capture_config(config)
        .render_config(config)
        .build();
    let mut out = Vec::with_capacity(mic.len());
    let (mut render_out, mut capture_out) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut render_in = vec![0.0f32; n];
    let mut capture_in = vec![0.0f32; n];
    for start in (0..mic.len()).step_by(n) {
        for k in 0..n {
            let j = (start + k) as i64 - lag;
            // Outside the system track = silence as the reference.
            render_in[k] = usize::try_from(j).ok().and_then(|j| speaker.get(j)).copied().unwrap_or(0.0);
            capture_in[k] = mic.get(start + k).copied().unwrap_or(0.0);
        }
        apm.process_render_f32(&[&render_in], &mut [&mut render_out])
            .map_err(|e| anyhow::anyhow!("echo removal render: {e:?}"))?;
        apm.process_capture_f32(&[&capture_in], &mut [&mut capture_out])
            .map_err(|e| anyhow::anyhow!("echo removal capture: {e:?}"))?;
        out.extend_from_slice(&capture_out);
    }
    out.truncate(mic.len());
    Ok(out)
}

fn write_m4a(path: &Path, samples: &[f32]) -> anyhow::Result<()> {
    let mut output = format::output_as(path, "mp4")?;
    let mut encoder = AACEncoder::init(
        AudioInfo::new_raw(Sample::F32(Type::Packed), RATE, 1),
        &mut output,
    )?;
    output.write_header()?;
    const CHUNK: usize = 4_800;
    for (index, chunk) in samples.chunks(CHUNK).enumerate() {
        let mut audio = frame::Audio::new(Sample::F32(Type::Packed), chunk.len(), ChannelLayout::MONO);
        audio.set_rate(RATE);
        audio.set_pts(Some((index * CHUNK) as i64));
        audio.plane_mut::<f32>(0)[..chunk.len()].copy_from_slice(chunk);
        encoder.send_frame(audio, std::time::Duration::MAX, &mut output)?;
    }
    encoder.flush(&mut output)?;
    output.write_trailer()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(samples: &[f32]) -> f64 {
        let power = samples.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / samples.len() as f64;
        10.0 * power.max(1e-20).log10()
    }

    /// A fake room: the mic hears the speaker 30 ms late and quieter. Echo
    /// removal must cut that copy by more than 20 dB once it has settled, and
    /// must keep a voice that only the mic hears.
    #[test]
    fn speaker_echo_is_removed_and_voice_is_kept() {
        let seconds = 8;
        let len = RATE as usize * seconds;
        let mut seed = 12345u32;
        let speaker: Vec<f32> = (0..len)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                ((seed >> 9) as f32 / (1u32 << 23) as f32 - 0.5) * 0.4
            })
            .collect();
        let delay = RATE as usize * 30 / 1000;
        let echo: Vec<f32> = (0..len)
            .map(|i| i.checked_sub(delay).map_or(0.0, |j| speaker[j] * 0.3))
            .collect();
        let clean = cancel_echo(&echo, &speaker, 0).unwrap();
        let tail = len - RATE as usize * 3..len;
        let cut = db(&echo[tail.clone()]) - db(&clean[tail]);
        assert!(cut > 20.0, "echo only cut by {cut:.1} dB");

        // Voice only (speaker silent): passes through at about the same level.
        let voice: Vec<f32> = (0..len)
            .map(|i| 0.3 * (std::f32::consts::TAU * 220.0 * i as f32 / RATE as f32).sin())
            .collect();
        let kept = cancel_echo(&voice, &vec![0.0; len], 0).unwrap();
        let tail = len - RATE as usize * 3..len;
        let change = (db(&voice[tail.clone()]) - db(&kept[tail])).abs();
        assert!(change < 3.0, "voice level changed by {change:.1} dB");
    }

    /// Her 10:20 PM recording: YouTube at about -28.6 dB, Studio Sound voice at
    /// -16, so the video played 12 dB under her voice. The slider must lift it
    /// to sit 4 dB under, and must never move a slider already set.
    #[test]
    fn quiet_system_sound_is_raised_to_sit_under_the_voice() {
        assert_eq!(system_gain_db(-16.0, -28.6), 8.6);
        assert_eq!(system_gain_db(-16.0, 10.0), -30.0);

        let tone: Vec<f32> = (0..RATE as usize * 2)
            .map(|i| 0.1 * (std::f32::consts::TAU * 440.0 * i as f32 / RATE as f32).sin())
            .collect();
        let level = active_level_db(&tone, 1).unwrap();
        assert!((level + 23.0).abs() < 0.2, "tone measured {level:.1} dB");
        // The same tone in both stereo channels counts 3 dB louder, like R128.
        let stereo: Vec<f32> = tone.iter().flat_map(|s| [*s, *s]).collect();
        let level = active_level_db(&stereo, 2).unwrap();
        assert!((level + 20.0).abs() < 0.2, "stereo tone measured {level:.1} dB");
        assert_eq!(active_level_db(&vec![0.0; RATE as usize], 1), None);

        let dir = tempfile::tempdir().unwrap();
        let mut config = ProjectConfiguration::default();
        config.audio.improve = true;
        config.write(dir.path()).unwrap();
        balance_system_audio(dir.path(), None, Some(-28.6)).unwrap();
        let slider = || ProjectConfiguration::load(dir.path()).unwrap().audio.system_volume_db;
        assert_eq!(slider(), 8.6);
        balance_system_audio(dir.path(), None, Some(-40.0)).unwrap();
        assert_eq!(slider(), 8.6, "a slider already set was moved");
    }
}
