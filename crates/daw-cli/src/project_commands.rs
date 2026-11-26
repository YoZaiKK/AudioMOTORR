//! Device-free inspection/export of versioned musical projects.
use daw_app::{
    project_file::{ProjectResult, read_project_with_version},
    project_render::{BeatRender, BeatRenderOptions, TailPolicy},
};
use daw_engine::EngineConfig;
use std::{collections::HashSet, path::PathBuf};
pub fn run(command: &str, args: &[String]) -> ProjectResult<()> {
    let (mut project, mut output) = (None, None);
    let mut scene = None;
    let (mut rate, mut channels, mut bars, mut block, mut tail) =
        (48_000, 2, 1, 256, TailPolicy::Finish);
    let mut seen = HashSet::new();
    let mut pairs = args.chunks_exact(2);
    for pair in &mut pairs {
        if !seen.insert(pair[0].as_str()) {
            return Err("Duplicate project command option".into());
        }
        match (command, pair[0].as_str()) {
            (_, "--project") => project = Some(PathBuf::from(&pair[1])),
            ("export-beat", "--output") => output = Some(PathBuf::from(&pair[1])),
            ("export-beat", "--sample-rate") => rate = pair[1].parse()?,
            ("export-beat", "--channels") => channels = pair[1].parse()?,
            ("export-beat", "--bars") => bars = pair[1].parse()?,
            ("export-beat", "--block-size") => block = pair[1].parse()?,
            ("export-beat", "--tail") => tail = TailPolicy::parse(&pair[1])?,
            ("export-beat", "--scene") => scene = Some(pair[1].parse::<usize>()?),
            _ => return Err("Unknown project command option".into()),
        }
    }
    if !pairs.remainder().is_empty() {
        return Err("Missing project command option value".into());
    }
    let project = project
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("--project PATH is required")?;
    if command == "project-check" {
        let (document, path, version) = read_project_with_version(&project)?;
        println!(
            "project-check OK: version={version}, id={}, title={:?}, bpm={}, assets={}, path={}",
            document.id().get(),
            document.title(),
            document.tempo().bpm(),
            document.assets().iter().flatten().count(),
            path.display()
        );
        return Ok(());
    }
    let output = output
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("--output PATH is required")?;
    if !(100..=192_000).contains(&rate)
        || ![1, 2].contains(&channels)
        || !(1..=4096).contains(&bars)
        || !(1..=4096).contains(&block)
        || scene.is_some_and(|scene| scene >= 16)
    {
        return Err("Invalid beat export rate/channels/bars/block size or scene".into());
    }
    let options = BeatRenderOptions {
        config: EngineConfig::new(rate, channels)?,
        bars,
        block_size: block,
        tail,
    };
    let (document, project_path, _) = read_project_with_version(&project)?;
    let effective_bars = if scene.is_none()
        && matches!(
            document.playback_mode(),
            daw_app::PlaybackMode::Arrangement | daw_app::PlaybackMode::PianoRoll
        ) {
        if document.playback_mode() == daw_app::PlaybackMode::PianoRoll {
            u64::from(document.piano_roll().bars())
        } else {
            document.arrangement().duration_bars() as u64
        }
    } else {
        bars
    };
    let render = if let Some(scene) = scene {
        BeatRender::from_scene(&document, Some(&project_path), scene, options)?
    } else {
        BeatRender::from_project(&document, Some(&project_path), options)?
    };
    let report = render.write_wav(&output)?;
    println!(
        "export-beat OK: sample_rate={rate}, channels={channels}, bars={effective_bars}, tail={tail:?}, musical_frames={}, tail_frames={}, frames={}, notes={:?}, output={}",
        report.musical_frames,
        report.tail_frames,
        report.total_frames,
        report.counters,
        output.display()
    );
    Ok(())
}
