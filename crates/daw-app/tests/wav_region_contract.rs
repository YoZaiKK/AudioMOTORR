#[path = "support/sample_files.rs"]
mod files;

use daw_app::project_file::{decode_project, read_project_with_version};
use daw_app::project_render::{BeatRender, BeatRenderOptions, TailPolicy};
use daw_app::{Application, Clip, ClipRegion, EngineConfig, PlaybackMode};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

fn wav(path: &Path, rate: u32, samples: &[f32]) {
    let mut writer = hound::WavWriter::create(
        path,
        hound::WavSpec {
            channels: 1,
            sample_rate: rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        },
    )
    .unwrap();
    for &value in samples {
        writer.write_sample(value).unwrap();
    }
    writer.finalize().unwrap();
}

fn render(path: &Path, block_size: usize, rate: u32) -> Vec<f32> {
    let mut samples = Vec::new();
    let report = BeatRender::open(
        path,
        BeatRenderOptions {
            config: EngineConfig::new(rate, 1).unwrap(),
            block_size,
            bars: 1,
            tail: TailPolicy::Finish,
        },
    )
    .unwrap()
    .render(|block| {
        samples.extend_from_slice(block);
        Ok(())
    })
    .unwrap();
    assert_eq!(report.total_frames as usize, samples.len());
    assert_eq!(report.tail_frames, 0);
    samples
}

#[test]
fn relocated_wav_and_clip_mix_at_exact_fractional_tempo_and_trim_independent_of_partition() {
    let files = files::SampleFiles::new();
    let source = files.0.join("markers.wav");
    let hit = files.0.join("clip.wav");
    wav(&source, 8_000, &[0.125, 0.25, -0.5, 0.75, 0.0]);
    wav(&hit, 8_000, &[0.25, 0.25]);
    let mut app = Application::new().unwrap();
    app.project_set_playback_mode(PlaybackMode::Arrangement)
        .unwrap();
    app.project_set_tempo(95.5).unwrap();
    app.import_wav_region(0, 0, &hit, 0).unwrap();
    app.edit_wav_region(0, 0, None).unwrap(); // Keep the asset for clip slot 0.
    let mut clip = Clip::new(0).unwrap();
    clip.set_step(0, true).unwrap();
    app.launcher_set_clip(0, 0, clip).unwrap();
    let mut arrangement = app.get_arrangement();
    arrangement
        .set_region(
            0,
            0,
            ClipRegion::new(0, 1, 1).unwrap(),
            &app.get_launcher_settings().launcher,
        )
        .unwrap();
    app.set_arrangement(arrangement).unwrap();

    app.import_wav_region(0, 0, &source, 0).unwrap();
    app.edit_wav_region(0, 0, Some((1, 1, 1, 3))).unwrap();
    let before = app.project_status();
    assert!(app.import_wav_region(0, 1, &source, 1).is_err());
    assert!(app.edit_wav_region(0, 0, Some((1, 1, 4, 2))).is_err());
    assert_eq!(app.project_status(), before);

    let folder = files.0.join("saved");
    fs::create_dir(&folder).unwrap();
    let path = folder.join("arrangement.json");
    let saved = app.save_project(&path, false).unwrap();
    assert_eq!(saved.document.version, 7);
    let moved = files.0.join("relocated");
    fs::rename(folder, &moved).unwrap();
    let path = moved.join("arrangement.json");
    let opened = app.open_project(&path).unwrap();
    assert_eq!(opened.document, saved.document);
    let (_, _, version) = read_project_with_version(&path).unwrap();
    assert_eq!(version, 7);

    let output = render(&path, 127, 8_000);
    assert_eq!(output, render(&path, 1, 8_000));
    assert_eq!(output, render(&path, 4096, 8_000));
    let numerator = 8_000usize * 240 * 2;
    let start = numerator.div_ceil(191); // BPM 95.5 = 191/2.
    assert_eq!(output.len(), (numerator * 2).div_ceil(191));
    assert!(output[..start].iter().all(|&value| value == 0.0));
    for (sample, expected) in output[start..start + 3]
        .iter()
        .zip([0.025, -0.0125, 0.0375])
    {
        assert!((sample - expected).abs() < 1e-7, "{sample} vs {expected}");
    }
    assert!(output[start + 3..].iter().all(|&value| value == 0.0));

    let config = EngineConfig::new(8_000, 1).unwrap();
    let preparation = app
        .prepare_project_samples(config)
        .unwrap()
        .preparation_id
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while app.sample_preparation().state == daw_app::sampler_session::PreparationState::Loading {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    app.initialize_manual_project_sampler(preparation).unwrap();
    assert!(app.project_set_tempo(120.0).is_err());
    assert!(app.edit_wav_region(0, 0, None).is_err());
    app.transport_play().unwrap();
    for count in [4096, 4096, 4096, 4096, start - 4 * 4096] {
        assert!(app.render_manual(count).unwrap().silent);
    }
    assert!(!app.render_manual(3).unwrap().silent);
    app.shutdown_audio().unwrap();

    fs::remove_file(moved.join(opened.document.assets[1].as_ref().unwrap())).unwrap();
    assert!(app.open_project(&path).is_err());
    assert_eq!(app.project_status(), opened);
}

#[test]
fn audio_section_is_versioned_and_checks_bounds_assets_and_source_rate() {
    let files = files::SampleFiles::new();
    let path = files.0.join("source.wav");
    wav(&path, 8_000, &[0.5; 8]);
    let mut app = Application::new().unwrap();
    assert_eq!(app.project_status().document.version, 6);
    let broken = files.write("broken.wav", b"not a WAV");
    let empty = app.project_status();
    assert!(app.import_wav_region(3, 7, &broken, 2).is_err());
    assert_eq!(app.project_status(), empty);
    app.import_wav_region(3, 7, &path, 2).unwrap();
    assert!(app.import_wav_region(3, 8, &path, 0).is_err());
    let mut value = serde_json::to_value(app.project_status().document).unwrap();
    value["assets"][0] = serde_json::json!("source.wav");
    let encode = |v: &serde_json::Value| serde_json::to_vec(v).unwrap();
    assert!(decode_project(&encode(&value)).is_ok());
    let audio = value["audio_regions"].clone();
    value["version"] = 6.into();
    assert!(decode_project(&encode(&value)).is_err());
    value["version"] = 7.into();
    value["audio_regions"][3][7]["source_start"] = 1_048_576.into();
    assert!(decode_project(&encode(&value)).is_err());
    value["audio_regions"] = audio;
    value["assets"][0] = serde_json::Value::Null;
    assert!(decode_project(&encode(&value)).is_err());

    let other = files.0.join("different rate.wav");
    wav(&other, 48_000, &[0.25; 8]);
    let before = app.project_status();
    assert!(app.import_wav_region(2, 0, &other, 0).is_err());
    assert_eq!(app.project_status(), before);
}
