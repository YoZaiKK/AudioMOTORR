#[path = "support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application,
    project_file::{ProjectDocument, decode_project, read_project, save_project},
    project_render::{BeatRender, BeatRenderOptions, TailPolicy},
};
use daw_domain::{Arrangement, Clip, ClipRegion, PlaybackMode, Project, Tempo};
use daw_engine::EngineConfig;

fn project(files: &sample_files::SampleFiles, rate: u32, bpm: f64) -> Project {
    let mut project = Project::default();
    project.set_tempo(Tempo::new(bpm).unwrap());
    let path = files.0.join(format!("source-{rate}.wav"));
    let mut wav = hound::WavWriter::create(
        &path,
        hound::WavSpec {
            channels: 1,
            sample_rate: rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        },
    )
    .unwrap();
    for age in 0..137 {
        wav.write_sample(source(age)).unwrap();
    }
    wav.finalize().unwrap();
    project
        .set_asset(0, Some(path.to_string_lossy().into()))
        .unwrap();
    let mut clip = Clip::new(0).unwrap();
    clip.set_step(0, true).unwrap();
    clip.set_step(15, true).unwrap();
    project.launcher_mut().set_clip(0, 15, clip).unwrap();
    let mut arrangement = Arrangement::default();
    for (id, start, len) in [(31, 0, 2), (0, 3, 1)] {
        arrangement
            .set_region(
                0,
                id,
                ClipRegion::new(15, start, len).unwrap(),
                project.launcher(),
            )
            .unwrap();
    }
    project.set_arrangement(arrangement).unwrap();
    project.set_playback_mode(PlaybackMode::Arrangement);
    project
}
fn source(age: usize) -> f32 {
    (age % 17) as f32 / 32.0 - 0.25
}

#[test]
fn v3_relocation_roundtrip_and_v2_migration_preserve_graph_and_explicit_mode() {
    let files = sample_files::SampleFiles::new();
    let project = project(&files, 800, 127.25);
    let (saved, path) = save_project(&project, None, &files.0.join("song.json"), false).unwrap();
    let read = read_project(&path).unwrap().0;
    assert_eq!(read, saved);
    assert_eq!(read.arrangement(), project.arrangement());
    let bytes = serde_json::to_vec(&ProjectDocument::from_project(&saved)).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()["version"],
        6
    );
    let mut legacy: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    legacy["version"] = 2.into();
    legacy["playback_mode"] = "launcher".into();
    legacy.as_object_mut().unwrap().remove("arrangement");
    legacy.as_object_mut().unwrap().remove("piano_roll");
    legacy.as_object_mut().unwrap().remove("automation");
    legacy.as_object_mut().unwrap().remove("loop_settings");
    let migrated = decode_project(&serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert_eq!(migrated.playback_mode(), PlaybackMode::Launcher);
    assert_eq!(migrated.arrangement().duration_bars(), 0);
    assert_eq!(migrated.launcher(), saved.launcher());
    assert_eq!(migrated.tempo(), saved.tempo());
    assert_eq!(migrated.mixer(), saved.mixer());
    legacy["playback_mode"] = "arrangement".into();
    assert!(decode_project(&serde_json::to_vec(&legacy).unwrap()).is_err());
    let moved = files.0.join("moved");
    std::fs::create_dir(&moved).unwrap();
    let (_, moved_path) =
        save_project(&saved, Some(&path), &moved.join("song.json"), false).unwrap();
    assert_eq!(
        read_project(&moved_path).unwrap().0.arrangement(),
        project.arrangement()
    );
}

#[test]
fn invalid_v3_graphs_are_atomic_and_referenced_clip_deletion_is_protected() {
    let files = sample_files::SampleFiles::new();
    let project = project(&files, 800, 120.0);
    let (_, path) = save_project(&project, None, &files.0.join("song.json"), false).unwrap();
    let mut app = Application::new().unwrap();
    app.open_project(&path).unwrap();
    let before = app.project_status();
    for region in [
        serde_json::json!({"clip_slot":14,"start_bar":0,"length_bars":1}),
        serde_json::json!({"clip_slot":15,"start_bar":0,"length_bars":0}),
        serde_json::json!({"clip_slot":15,"start_bar":4095,"length_bars":2}),
        serde_json::json!({"clip_slot":15,"start_bar":1,"length_bars":1}),
        serde_json::json!({"clip_slot":15,"start_bar":2,"length_bars":1,"unknown":true}),
    ] {
        let mut value = serde_json::to_value(&before.document).unwrap();
        value["arrangement"]["rows"][0][1] = region;
        let invalid = files.write("bad.json", &serde_json::to_vec(&value).unwrap());
        assert!(app.open_project(&invalid).is_err());
        assert_eq!(app.project_status(), before);
    }
    assert!(app.launcher_remove_clip(0, 15).is_err());
    assert_eq!(app.project_status(), before);
    app.set_arrangement(Arrangement::default()).unwrap();
    app.launcher_remove_clip(0, 15).unwrap();
}

#[test]
fn arrangement_export_matches_independent_note_and_pcm_reference_including_end_frame_notes() {
    let files = sample_files::SampleFiles::new();
    for rate in [1, 7, 800] {
        for bpm in [20.0, 127.25, 300.0] {
            for channels in [1, 2] {
                for tail in [TailPolicy::Cut, TailPolicy::Finish] {
                    let project = project(&files, rate, bpm);
                    let end = (64.0 * f64::from(rate) * 15.0 / bpm).ceil() as usize;
                    let events: Vec<usize> = [0, 15, 16, 31, 48, 63]
                        .into_iter()
                        .map(|k| (f64::from(k) * f64::from(rate) * 15.0 / bpm).ceil() as usize)
                        .filter(|frame| {
                            if tail == TailPolicy::Cut {
                                *frame < end
                            } else {
                                *frame <= end
                            }
                        })
                        .collect();
                    let total = if tail == TailPolicy::Cut {
                        end
                    } else {
                        end.max(events.iter().map(|frame| frame + 137).max().unwrap_or(0))
                    };
                    let expected: Vec<f32> = (0..total)
                        .flat_map(|frame| {
                            let sum: f32 = events
                                .iter()
                                .filter(|start| frame >= **start && frame - **start < 137)
                                .map(|start| source(frame - *start))
                                .sum();
                            let gain = ((frame + 1) as f32 / rate.div_ceil(200) as f32).min(1.0);
                            std::iter::repeat_n((sum / 16.0) * gain, channels as usize)
                        })
                        .collect();
                    let mut baseline = None;
                    for block in [1, 127, 4096] {
                        let render = BeatRender::from_project(
                            &project,
                            None,
                            BeatRenderOptions {
                                config: EngineConfig::new(rate, channels).unwrap(),
                                bars: 1,
                                block_size: block,
                                tail,
                            },
                        )
                        .unwrap();
                        assert!(render.frames_upper_bound() >= total as u64);
                        let mut actual = Vec::new();
                        let report = render
                            .render(|samples| {
                                actual.extend_from_slice(samples);
                                Ok(())
                            })
                            .unwrap();
                        assert_eq!(
                            (
                                report.musical_frames,
                                report.total_frames,
                                report.counters.attempted
                            ),
                            (end as u64, total as u64, events.len() as u64)
                        );
                        assert_eq!(actual.len(), expected.len());
                        for (a, b) in actual.iter().zip(&expected) {
                            assert!((a - b).abs() <= 1e-7, "rate={rate} bpm={bpm}");
                        }
                        if let Some(previous) = &baseline {
                            assert_eq!(&actual, previous);
                        } else {
                            baseline = Some(actual);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn empty_arrangement_and_missing_used_assets_fail_before_creating_output() {
    let files = sample_files::SampleFiles::new();
    let mut project = project(&files, 800, 120.0);
    let options = BeatRenderOptions {
        config: EngineConfig::new(800, 2).unwrap(),
        bars: 1,
        block_size: 127,
        tail: TailPolicy::Finish,
    };
    project.set_asset(0, None).unwrap();
    assert!(BeatRender::from_project(&project, None, options).is_err());
    project.set_arrangement(Arrangement::default()).unwrap();
    assert!(BeatRender::from_project(&project, None, options).is_err());
}
