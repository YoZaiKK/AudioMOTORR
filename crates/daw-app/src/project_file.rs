//! Versioned document I/O. Never call from audio processing.
pub use crate::project_arrangement_document::{
    ArrangementDocument, AudioRegionDocument, RegionDocument,
};
pub use crate::project_launcher_document::{
    ClipDocument, LauncherDocument, PlaybackModeDocument, QuantizationDocument, SceneActionDocument,
};
use crate::{
    Application, AudioError, AudioServiceState, EngineConfig, ErrorCode,
    sampler_session::{PreparationSnapshot, SampleFileSelection},
};
use daw_domain::{ClipLauncher, MixerChannel, Project, ProjectId, Tempo};
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub use crate::project_automation_document::{
    AutomationDocument, AutomationPointDocument, CurveDocument,
};
pub use crate::project_piano_document::{PianoDocument, PianoNoteDocument};
pub type ProjectResult<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
pub const MAX_PROJECT_BYTES: usize = 1024 * 1024;
pub const PROJECT_VERSION: u32 = 7;
static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChannelDocument {
    pub gain: f64,
    pub pan: f64,
    pub muted: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PatternDocument {
    pub steps: [[bool; 16]; 4],
    pub slots: [u8; 4],
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MixerDocument {
    pub channels: [ChannelDocument; 4],
    pub routes: [u8; 16],
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct LegacyProjectDocument {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub pattern: PatternDocument,
    pub mixer: MixerDocument,
    pub assets: [Option<String>; 16],
}
impl LegacyProjectDocument {
    fn from_project(project: &Project) -> Self {
        Self {
            format: "audiomotorr-project".into(),
            version: 1,
            id: project.id().get().to_string(),
            title: project.title().into(),
            bpm: project.tempo().bpm(),
            pattern: PatternDocument {
                steps: std::array::from_fn(|row| {
                    std::array::from_fn(|step| project.pattern().step(row, step).unwrap())
                }),
                slots: std::array::from_fn(|row| project.pattern().row_slot(row).unwrap() as u8),
            },
            mixer: MixerDocument {
                channels: std::array::from_fn(|channel| {
                    let c = project.mixer().channel(channel).unwrap();
                    ChannelDocument {
                        gain: c.gain(),
                        pan: c.pan(),
                        muted: c.muted(),
                    }
                }),
                routes: std::array::from_fn(|slot| project.mixer().route(slot).unwrap() as u8),
            },
            assets: project.assets().clone(),
        }
    }
    fn into_project(self) -> ProjectResult<Project> {
        if self.format != "audiomotorr-project" || self.version != 1 {
            return Err(
                "Unsupported project format/version; expected audiomotorr-project v1".into(),
            );
        }
        let id = self.id.parse::<u64>()?;
        if id.to_string() != self.id {
            return Err("Project ID must be a canonical decimal string".into());
        }
        let mut project = Project::new(ProjectId::new(id)?, &self.title, Tempo::new(self.bpm)?)?;
        for row in 0..4 {
            project
                .pattern_mut()
                .set_row_slot(row, usize::from(self.pattern.slots[row]))?;
            for step in 0..16 {
                project
                    .pattern_mut()
                    .set_step(row, step, self.pattern.steps[row][step])?;
            }
            let c = &self.mixer.channels[row];
            project
                .mixer_mut()
                .set_channel(row, MixerChannel::new(c.gain, c.pan, c.muted)?)?;
        }
        for slot in 0..16 {
            project
                .mixer_mut()
                .set_route(slot, usize::from(self.mixer.routes[slot]))?;
            if let Some(path) = &self.assets[slot] {
                validate_relative(path)?;
            }
            project.set_asset(slot, self.assets[slot].clone())?;
        }
        let launcher = ClipLauncher::from_pattern(project.pattern());
        *project.launcher_mut() = launcher;
        Ok(project)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Version2ProjectDocument {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub pattern: PatternDocument,
    pub mixer: MixerDocument,
    pub assets: [Option<String>; 16],
    pub playback_mode: PlaybackModeDocument,
    pub quantization: QuantizationDocument,
    pub initial_scene: u8,
    pub launcher: LauncherDocument,
}
impl Version2ProjectDocument {
    pub fn from_project(project: &Project) -> Self {
        let base = LegacyProjectDocument::from_project(project);
        Self {
            format: base.format,
            version: 2,
            id: base.id,
            title: base.title,
            bpm: base.bpm,
            pattern: base.pattern,
            mixer: base.mixer,
            assets: base.assets,
            playback_mode: project.playback_mode().into(),
            quantization: project.launch_quantization().into(),
            initial_scene: project.initial_scene() as u8,
            launcher: LauncherDocument::from_launcher(project.launcher()),
        }
    }
    pub fn into_project(self) -> ProjectResult<Project> {
        if self.version != 2
            || self.format != "audiomotorr-project"
            || matches!(
                self.playback_mode,
                PlaybackModeDocument::Arrangement | PlaybackModeDocument::PianoRoll
            )
        {
            return Err(
                "Unsupported project format/version; expected audiomotorr-project v2".into(),
            );
        }
        let mut project = LegacyProjectDocument {
            format: self.format,
            version: 1,
            id: self.id,
            title: self.title,
            bpm: self.bpm,
            pattern: self.pattern,
            mixer: self.mixer,
            assets: self.assets,
        }
        .into_project()?;
        *project.launcher_mut() = self.launcher.into_launcher()?;
        project.set_playback_mode(self.playback_mode.into());
        project.set_launch_quantization(self.quantization.into());
        project.set_initial_scene(self.initial_scene as usize)?;
        Ok(project)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Version3ProjectDocument {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub pattern: PatternDocument,
    pub mixer: MixerDocument,
    pub assets: [Option<String>; 16],
    pub playback_mode: PlaybackModeDocument,
    pub quantization: QuantizationDocument,
    pub initial_scene: u8,
    pub launcher: LauncherDocument,
    pub arrangement: ArrangementDocument,
}
impl Version3ProjectDocument {
    pub fn into_project(self) -> ProjectResult<Project> {
        if self.version != 3
            || self.playback_mode == PlaybackModeDocument::PianoRoll
            || self.format != "audiomotorr-project"
        {
            return Err("Expected audiomotorr-project v3".into());
        }
        let mode = self.playback_mode;
        let mut project = Version2ProjectDocument {
            format: self.format,
            version: 2,
            id: self.id,
            title: self.title,
            bpm: self.bpm,
            pattern: self.pattern,
            mixer: self.mixer,
            assets: self.assets,
            playback_mode: PlaybackModeDocument::Pattern,
            quantization: self.quantization,
            initial_scene: self.initial_scene,
            launcher: self.launcher,
        }
        .into_project()?;
        project.set_arrangement(self.arrangement.into_arrangement(project.launcher())?)?;
        project.set_playback_mode(mode.into());
        Ok(project)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Version4ProjectDocument {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub pattern: PatternDocument,
    pub mixer: MixerDocument,
    pub assets: [Option<String>; 16],
    pub playback_mode: PlaybackModeDocument,
    pub quantization: QuantizationDocument,
    pub initial_scene: u8,
    pub launcher: LauncherDocument,
    pub arrangement: ArrangementDocument,
    pub piano_roll: PianoDocument,
}
impl Version4ProjectDocument {
    pub fn into_project(self) -> ProjectResult<Project> {
        if self.version != 4 || self.format != "audiomotorr-project" {
            return Err("Expected audiomotorr-project v4".into());
        }
        let mode = self.playback_mode;
        let mut project = Version2ProjectDocument {
            format: self.format,
            version: 2,
            id: self.id,
            title: self.title,
            bpm: self.bpm,
            pattern: self.pattern,
            mixer: self.mixer,
            assets: self.assets,
            playback_mode: PlaybackModeDocument::Pattern,
            quantization: self.quantization,
            initial_scene: self.initial_scene,
            launcher: self.launcher,
        }
        .into_project()?;
        project.set_arrangement(self.arrangement.into_arrangement(project.launcher())?)?;
        project.set_piano_roll(self.piano_roll.into_piano()?);
        project.set_playback_mode(mode.into());
        Ok(project)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Version5ProjectDocument {
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub pattern: PatternDocument,
    pub mixer: MixerDocument,
    pub assets: [Option<String>; 16],
    pub playback_mode: PlaybackModeDocument,
    pub quantization: QuantizationDocument,
    pub initial_scene: u8,
    pub launcher: LauncherDocument,
    pub arrangement: ArrangementDocument,
    pub piano_roll: PianoDocument,
    pub automation: AutomationDocument,
}
impl Version5ProjectDocument {
    pub fn into_project(self) -> ProjectResult<Project> {
        if self.version != 5 || self.format != "audiomotorr-project" {
            return Err("Expected audiomotorr-project v5".into());
        }
        let mode = self.playback_mode;
        let mut project = Version2ProjectDocument {
            format: self.format,
            version: 2,
            id: self.id,
            title: self.title,
            bpm: self.bpm,
            pattern: self.pattern,
            mixer: self.mixer,
            assets: self.assets,
            playback_mode: PlaybackModeDocument::Pattern,
            quantization: self.quantization,
            initial_scene: self.initial_scene,
            launcher: self.launcher,
        }
        .into_project()?;
        project.set_arrangement(self.arrangement.into_arrangement(project.launcher())?)?;
        project.set_piano_roll(self.piano_roll.into_piano()?);
        project.set_automation(self.automation.into_automation()?);
        project.set_playback_mode(mode.into());
        Ok(project)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LoopDocument {
    pub enabled: bool,
    pub start_tick: u32,
    pub end_tick: u32,
}
impl LoopDocument {
    pub fn from_settings(s: daw_domain::LoopSettings) -> Self {
        Self {
            enabled: s.enabled(),
            start_tick: s.start(),
            end_tick: s.end(),
        }
    }
    pub fn into_settings(self) -> ProjectResult<daw_domain::LoopSettings> {
        Ok(daw_domain::LoopSettings::new(
            self.enabled,
            self.start_tick,
            self.end_tick,
        )?)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ProjectDocument {
    pub loop_settings: LoopDocument,
    pub format: String,
    pub version: u32,
    pub id: String,
    pub title: String,
    pub bpm: f64,
    pub pattern: PatternDocument,
    pub mixer: MixerDocument,
    pub assets: [Option<String>; 16],
    pub playback_mode: PlaybackModeDocument,
    pub quantization: QuantizationDocument,
    pub initial_scene: u8,
    pub launcher: LauncherDocument,
    pub arrangement: ArrangementDocument,
    pub piano_roll: PianoDocument,
    pub automation: AutomationDocument,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_regions:
        Option<[[Option<AudioRegionDocument>; daw_domain::AUDIO_REGIONS_PER_ROW]; 4]>,
}
impl ProjectDocument {
    pub fn from_project(project: &Project) -> Self {
        let base = Version2ProjectDocument::from_project(project);
        let audio = project.arrangement().has_audio();
        Self {
            format: base.format,
            version: if audio { PROJECT_VERSION } else { 6 },
            id: base.id,
            title: base.title,
            bpm: base.bpm,
            pattern: base.pattern,
            mixer: base.mixer,
            assets: base.assets,
            playback_mode: base.playback_mode,
            quantization: base.quantization,
            initial_scene: base.initial_scene,
            launcher: base.launcher,
            arrangement: ArrangementDocument::from_arrangement(project.arrangement()),
            piano_roll: PianoDocument::from_piano(project.piano_roll()),
            automation: AutomationDocument::from_automation(project.automation()),
            loop_settings: LoopDocument::from_settings(project.loop_settings()),
            audio_regions: audio.then(|| {
                project
                    .arrangement()
                    .audio_regions()
                    .map(|row| row.map(|r| r.map(Into::into)))
            }),
        }
    }
    pub fn into_project(self) -> ProjectResult<Project> {
        if !matches!(
            (self.version, self.audio_regions.is_some()),
            (6, false) | (PROJECT_VERSION, true)
        ) || self.format != "audiomotorr-project"
        {
            return Err("Expected audiomotorr-project v6 or v7 with audio regions".into());
        }
        let settings = self.loop_settings.into_settings()?;
        let mode = self.playback_mode;
        let mut project = Version2ProjectDocument {
            format: self.format,
            version: 2,
            id: self.id,
            title: self.title,
            bpm: self.bpm,
            pattern: self.pattern,
            mixer: self.mixer,
            assets: self.assets,
            playback_mode: PlaybackModeDocument::Pattern,
            quantization: self.quantization,
            initial_scene: self.initial_scene,
            launcher: self.launcher,
        }
        .into_project()?;
        let mut arrangement = self.arrangement.into_arrangement(project.launcher())?;
        if let Some(rows) = self.audio_regions {
            for (row, regions) in rows.into_iter().enumerate() {
                for (slot, region) in regions.into_iter().enumerate() {
                    if let Some(region) = region {
                        arrangement.set_audio_region(row, slot, Some(region.into()))?;
                    }
                }
            }
        }
        project.set_arrangement(arrangement)?;
        project.set_piano_roll(self.piano_roll.into_piano()?);
        project.set_automation(self.automation.into_automation()?);
        project.set_playback_mode(mode.into());
        project.set_loop_settings(settings);
        project.validate_navigation()?;
        Ok(project)
    }
}

// Keep large schema temporaries out of the dispatch frame. Debug Windows CLI
// uses the default main-thread stack; accumulating all six layouts there can overflow it.
#[inline(never)]
fn decode_typed<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
    convert: fn(T) -> ProjectResult<Project>,
) -> ProjectResult<Project> {
    convert(serde_json::from_slice(bytes)?)
}
fn decode_versioned(bytes: &[u8]) -> ProjectResult<(Project, u32)> {
    if bytes.len() > MAX_PROJECT_BYTES {
        return Err("Project exceeds 1 MiB".into());
    }
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    let version = value
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .ok_or("Missing project version")?;
    if version == 6 && value.get("audio_regions").is_some() {
        return Err("Audio regions require project version 7".into());
    }
    // A strict typed second pass preserves duplicate-field rejection and float round trips.
    let decode: fn(&[u8]) -> ProjectResult<Project> = match version {
        1 => |b| decode_typed(b, LegacyProjectDocument::into_project),
        2 => |b| decode_typed(b, Version2ProjectDocument::into_project),
        3 => |b| decode_typed(b, Version3ProjectDocument::into_project),
        4 => |b| decode_typed(b, Version4ProjectDocument::into_project),
        5 => |b| decode_typed(b, Version5ProjectDocument::into_project),
        6 | 7 => |b| decode_typed(b, ProjectDocument::into_project),
        _ => return Err("Unsupported project version; expected v1 through v7".into()),
    };
    Ok((decode(bytes)?, version as u32))
}

pub fn decode_project(bytes: &[u8]) -> ProjectResult<Project> {
    Ok(decode_versioned(bytes)?.0)
}
pub fn validate_relative(path: &str) -> ProjectResult<()> {
    if path.len() > 4096
        || path.contains(['\\', ':', '\0'])
        || path
            .split('/')
            .any(|c| c.is_empty() || c == "." || c == "..")
    {
        return Err(format!("Invalid relative asset reference: {path:?}").into());
    }
    Ok(())
}
fn asset_metadata(path: &Path) -> ProjectResult<()> {
    let metadata =
        fs::metadata(path).map_err(|e| format!("Cannot read asset {}: {e}", path.display()))?;
    if !metadata.is_file()
        || metadata.len() == 0
        || metadata.len() > crate::sample_loading::MAX_ENCODED_FILE_BYTES
    {
        return Err(format!("Asset is not a nonempty bounded file: {}", path.display()).into());
    }
    Ok(())
}
pub fn resolved_assets(
    project: &Project,
    project_path: Option<&Path>,
) -> ProjectResult<Vec<SampleFileSelection>> {
    let base = match project_path.and_then(Path::parent) {
        Some(parent) => parent.to_owned(),
        None => std::env::current_dir()?,
    };
    Ok(project
        .assets()
        .iter()
        .enumerate()
        .filter_map(|(slot, path)| {
            path.as_ref().map(|path| SampleFileSelection {
                slot,
                path: base.join(path),
            })
        })
        .collect())
}
pub fn read_project(path: &Path) -> ProjectResult<(Project, PathBuf)> {
    let (project, path, _) = read_project_with_version(path)?;
    Ok((project, path))
}
pub fn read_project_with_version(path: &Path) -> ProjectResult<(Project, PathBuf, u32)> {
    let path = fs::canonicalize(path)
        .map_err(|e| format!("Cannot open project {}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    File::open(&path)?
        .take((MAX_PROJECT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    let (project, version) = decode_versioned(&bytes)?;
    for selection in resolved_assets(&project, Some(&path))? {
        asset_metadata(&selection.path)?;
        crate::audio_regions::validate_wav_regions(&project, selection.slot, &selection.path)?;
    }
    Ok((project, path, version))
}
struct Writes {
    parent: PathBuf,
    temporary: Option<PathBuf>,
    directory: Option<PathBuf>,
}
impl Drop for Writes {
    fn drop(&mut self) {
        if let Some(path) = &self.temporary {
            let _ = fs::remove_file(path);
        }
        if let Some(path) = &self.directory {
            // Only the fresh directory this operation exclusively created is owned.
            if path.parent() == Some(self.parent.as_path()) {
                let _ = fs::remove_dir_all(path);
            }
        }
    }
}
pub fn save_project(
    project: &Project,
    previous_path: Option<&Path>,
    destination: &Path,
    overwrite: bool,
) -> ProjectResult<(Project, PathBuf)> {
    project.validate_navigation()?;
    project.arrangement().resolve(project.launcher())?;
    let name = destination
        .file_name()
        .ok_or("Project destination requires a file name")?;
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent =
        fs::canonicalize(parent).map_err(|e| format!("Cannot access project directory: {e}"))?;
    let destination = parent.join(name);
    if !overwrite && destination.try_exists()? {
        return Err("Project destination exists; overwrite must be explicit".into());
    }
    let mut writes = Writes {
        parent: parent.clone(),
        temporary: None,
        directory: None,
    };
    let mut next = project.clone();
    let selections = resolved_assets(project, previous_path)?;
    if !selections.is_empty() {
        let folder = loop {
            let name = format!(
                "audiomotorr-assets-{}-{}",
                std::process::id(),
                NEXT_FILE.fetch_add(1, Ordering::Relaxed)
            );
            let path = parent.join(&name);
            match fs::create_dir(&path) {
                Ok(()) => {
                    writes.directory = Some(path);
                    break name;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        };
        for selection in selections {
            asset_metadata(&selection.path)?;
            let relative = format!("{folder}/slot-{}.wav", selection.slot);
            let mut input = File::open(&selection.path)?
                .take(crate::sample_loading::MAX_ENCODED_FILE_BYTES + 1);
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(parent.join(&relative))?;
            let copied = std::io::copy(&mut input, &mut output)?;
            if copied == 0 || copied > crate::sample_loading::MAX_ENCODED_FILE_BYTES {
                return Err("Asset grew beyond its encoded size limit".into());
            }
            output.sync_all()?;
            drop(output);
            crate::audio_regions::validate_wav_regions(
                project,
                selection.slot,
                &parent.join(&relative),
            )?;
            next.set_asset(selection.slot, Some(relative))?;
        }
    }
    let bytes = serde_json::to_vec_pretty(&ProjectDocument::from_project(&next))?;
    if bytes.len() > MAX_PROJECT_BYTES {
        return Err("Project exceeds 1 MiB".into());
    }
    let mut temporary = loop {
        let path = parent.join(format!(
            ".audiomotorr-project-{}-{}.tmp",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => {
                writes.temporary = Some(path);
                break file;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    };
    temporary.write_all(&bytes)?;
    temporary.write_all(b"\n")?;
    temporary.sync_all()?;
    drop(temporary);
    let source = writes.temporary.as_ref().unwrap();
    if overwrite {
        fs::rename(source, &destination)?;
    } else {
        fs::hard_link(source, &destination)?;
    }
    writes.directory = None; // committed JSON owns its newly copied resources
    Ok((next, destination))
}
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectStatus {
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub document: ProjectDocument,
}
fn app_error(error: impl std::fmt::Display) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, error.to_string())
}
impl Application {
    pub fn project_status(&self) -> ProjectStatus {
        ProjectStatus {
            path: self.project_path.clone(),
            dirty: self.project_baseline != self.project,
            document: ProjectDocument::from_project(&self.project),
        }
    }
    pub fn project_set_title(&mut self, title: &str) -> crate::Result<ProjectStatus> {
        self.project.set_title(title).map_err(app_error)?;
        Ok(self.project_status())
    }
    pub fn save_project(&mut self, path: &Path, overwrite: bool) -> crate::Result<ProjectStatus> {
        let title = self.project.title().to_owned();
        self.save_project_titled(path, overwrite, &title)
    }
    pub fn save_project_titled(
        &mut self,
        path: &Path,
        overwrite: bool,
        title: &str,
    ) -> crate::Result<ProjectStatus> {
        let mut candidate = self.project.clone();
        candidate.set_title(title).map_err(app_error)?;
        let (project, path) =
            save_project(&candidate, self.project_path.as_deref(), path, overwrite)
                .map_err(app_error)?;
        self.project = project;
        self.project_path = Some(path);
        self.project_baseline = self.project.clone();
        Ok(self.project_status())
    }
    pub fn open_project(&mut self, path: &Path) -> crate::Result<ProjectStatus> {
        self.sample_preparation();
        self.samples.ensure_idle()?;
        if self.get_engine_snapshot()?.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before opening a project",
            ));
        }
        let (project, path) = read_project(path).map_err(app_error)?;
        self.project = project;
        self.project_path = Some(path);
        self.project_baseline = self.project.clone();
        Ok(self.project_status())
    }
    pub fn prepare_project_samples(
        &mut self,
        config: EngineConfig,
    ) -> crate::Result<PreparationSnapshot> {
        let files =
            resolved_assets(&self.project, self.project_path.as_deref()).map_err(app_error)?;
        self.start_sample_preparation(config, files, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daw_domain::{Clip, LaunchQuantization, PlaybackMode, Scene, SceneAction};

    #[test]
    fn dirty_status_tracks_all_new_launcher_document_fields() {
        let mut app = Application::new().unwrap();
        assert!(app.project_status().path.is_none());
        assert!(!app.project_status().dirty);
        for edit in 0..5 {
            match edit {
                0 => app.project.set_playback_mode(PlaybackMode::Launcher),
                1 => app
                    .project
                    .set_launch_quantization(LaunchQuantization::Beat),
                2 => app.project.set_initial_scene(15).unwrap(),
                3 => app
                    .project
                    .launcher_mut()
                    .set_clip(3, 15, Clip::new(15).unwrap())
                    .unwrap(),
                4 => {
                    let mut scene = Scene::default();
                    scene.set_action(3, SceneAction::Stop).unwrap();
                    app.project.launcher_mut().set_scene(15, scene).unwrap();
                }
                _ => unreachable!(),
            }
            assert!(app.project_status().dirty, "edit {edit}");
            app.project = app.project_baseline.clone();
            assert!(!app.project_status().dirty);
        }
    }
}
