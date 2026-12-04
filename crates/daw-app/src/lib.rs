//! Application use cases shared by desktop and CLI, independent of Tauri.

mod arrangement;
mod audio_regions;
mod automation;
pub mod midi;
mod navigation;
mod piano;
pub mod recording;
pub use daw_domain::{LoopSettings, NavigationError};
pub use daw_engine::{NavigationSnapshot, SeekReport};
mod project_automation_document;
mod project_piano_document;
pub use arrangement::{ArrangementInstallation, ArrangementStatus};
mod launcher;
mod mixer;
pub mod offline;
mod project_arrangement_document;
pub mod project_file;
mod project_launcher_document;
pub mod project_render;
pub mod sample_loading;
pub mod sampler_session;
mod sequencer;
pub use daw_domain::{
    Arrangement, AudioRegion, Automation, AutomationError, AutomationPoint, Clip, ClipLauncher,
    ClipRegion, Curve, LaunchQuantization, MixerChannel, MixerSettings, Pattern, PianoError,
    PianoNote, PianoRoll, PlaybackMode, Scene, SceneAction, Tempo,
};
pub use launcher::{
    LauncherLaunch, LauncherProgress, LauncherSettings, LauncherStatus, LauncherTarget, TempoEdit,
};
pub use mixer::MixerEdit;
pub use sequencer::PatternEdit;

pub use daw_audio::{
    AudioError, AudioServiceState, Backend, ClipLaunchReport, CommandAccepted, ErrorCode,
    LauncherTelemetry, MemoryActivity, OutputDevice, RealtimeMetrics, RenderReport, Result,
    SamplerTelemetry, ServiceSnapshot, TriggerReport,
};
use daw_domain::{Project, ProjectId};
pub use daw_engine::{
    ArrangementSnapshot, AutomationSnapshot, EngineConfig, PianoSnapshot, SamplerTriggerError,
    SequencerBoundary, SequencerCounters, SequencerEvent, SequencerSnapshot, TransportState,
};
use daw_engine::{EngineCommand, Gain};

pub struct ProjectSummary {
    pub id: ProjectId,
    pub title: String,
    pub tempo: Tempo,
}

pub struct Application {
    pending_midi_take: Option<(u64, Project)>,
    midi_preview: Option<midi::MidiPreview>,
    next_midi_preview: u64,
    project: Project,
    audio: daw_audio::AudioService,
    capture: daw_audio::capture::AudioCapture,
    samples: sampler_session::SamplePreparation,
    project_path: Option<std::path::PathBuf>,
    project_baseline: Project,
    launcher_intent: std::cell::Cell<Option<LauncherLaunch>>,
    arrangement_installation: std::cell::Cell<Option<ArrangementInstallation>>,
}

impl Application {
    pub fn new() -> Result<Self> {
        let project = Project::default();
        Ok(Self {
            capture: Default::default(),
            pending_midi_take: None,
            midi_preview: None,
            next_midi_preview: 0,
            project_baseline: project.clone(),
            project,
            audio: daw_audio::AudioService::new()?,
            samples: sampler_session::SamplePreparation::default(),
            project_path: None,
            launcher_intent: std::cell::Cell::new(None),
            arrangement_installation: std::cell::Cell::new(None),
        })
    }
    pub fn get_project_summary(&self) -> ProjectSummary {
        ProjectSummary {
            id: self.project.id(),
            title: self.project.title().to_owned(),
            tempo: self.project.tempo(),
        }
    }
    pub fn list_output_devices(&self) -> Result<Vec<OutputDevice>> {
        self.audio.handle().list_output_devices()
    }
    pub fn initialize_audio(&self, device_id: Option<String>) -> Result<ServiceSnapshot> {
        self.samples.ensure_idle()?;
        self.audio
            .handle()
            .initialize_native(device_id, self.project.tempo())
    }
    pub fn initialize_manual(&self, config: EngineConfig) -> Result<ServiceSnapshot> {
        self.samples.ensure_idle()?;
        self.audio
            .handle()
            .initialize_manual(config, self.project.tempo())
    }
    pub fn initialize_audio_with_sine(
        &self,
        device_id: Option<String>,
        frequency_hz: f64,
    ) -> Result<ServiceSnapshot> {
        self.samples.ensure_idle()?;
        self.audio
            .handle()
            .initialize_native_sine(device_id, self.project.tempo(), frequency_hz)
    }
    pub fn initialize_manual_sine(
        &self,
        config: EngineConfig,
        frequency_hz: f64,
    ) -> Result<ServiceSnapshot> {
        self.samples.ensure_idle()?;
        self.audio
            .handle()
            .initialize_manual_sine(config, self.project.tempo(), frequency_hz)
    }
    pub fn signal_set_gain(&self, value: f64) -> Result<CommandAccepted> {
        let gain = Gain::new(value)
            .map_err(|error| AudioError::new(ErrorCode::InvalidArgument, error.to_string()))?;
        self.audio.handle().command(EngineCommand::SetGain(gain))
    }
    pub fn shutdown_audio(&self) -> Result<()> {
        self.audio.handle().shutdown()?;
        self.launcher_intent.set(None);
        self.arrangement_installation.set(None);
        Ok(())
    }
    pub fn get_engine_snapshot(&self) -> Result<ServiceSnapshot> {
        let snapshot = self.audio.handle().snapshot()?;
        if snapshot.state != AudioServiceState::Ready || snapshot.arrangement.is_none() {
            self.arrangement_installation.set(None);
        }
        if snapshot.state != AudioServiceState::Ready || snapshot.launcher.is_none() {
            self.launcher_intent.set(None);
        }
        Ok(snapshot)
    }
    pub fn transport_play(&self) -> Result<CommandAccepted> {
        self.audio.handle().command(EngineCommand::Play)
    }
    pub fn transport_pause(&self) -> Result<CommandAccepted> {
        self.audio.handle().command(EngineCommand::Pause)
    }
    pub fn transport_stop(&self) -> Result<CommandAccepted> {
        self.audio.handle().command(EngineCommand::Stop)
    }
    /// The editable document changes only after the service accepts the command.
    /// Playback confirmation still comes from last_applied_command in snapshots.
    pub fn transport_set_tempo(&mut self, bpm: f64) -> Result<CommandAccepted> {
        if self.project.arrangement().has_audio()
            && self.get_engine_snapshot()?.arrangement.is_some()
        {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before changing the tempo of an arrangement with WAV regions",
            ));
        }
        let tempo = Tempo::new(bpm)
            .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string()))?;
        let accepted = self
            .audio
            .handle()
            .command(EngineCommand::SetTempo(tempo))?;
        self.project.set_tempo(tempo);
        Ok(accepted)
    }
    pub fn render_manual(&self, frames: usize) -> Result<RenderReport> {
        self.audio.handle().render_manual(frames)
    }
}

/// Información de la aplicación que pueden reutilizar desktop y la futura CLI.
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
}

pub const fn app_info() -> AppInfo {
    AppInfo {
        name: "Rust DAW",
        version: env!("CARGO_PKG_VERSION"),
    }
}
