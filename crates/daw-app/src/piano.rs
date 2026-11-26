use crate::{
    Application, AudioError, AudioServiceState, EngineConfig, ErrorCode, PianoRoll, PlaybackMode,
    Result, ServiceSnapshot,
};
impl Application {
    pub fn get_piano_roll(&self) -> PianoRoll {
        *self.project.piano_roll()
    }
    pub fn set_piano_roll(&mut self, piano: PianoRoll) -> Result<()> {
        let observed = self.get_engine_snapshot()?;
        if let Some(error) = observed.error {
            return Err(error);
        }
        if observed.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before editing piano notes",
            ));
        }
        self.project.set_piano_roll(piano);
        Ok(())
    }
    pub fn initialize_piano_roll(
        &self,
        config: EngineConfig,
        device: Option<String>,
    ) -> Result<ServiceSnapshot> {
        self.samples.ensure_idle()?;
        self.require_project_mode(PlaybackMode::PianoRoll)?;
        self.project_audio_handle().initialize_native_piano_roll(
            device,
            config,
            self.project.tempo(),
            *self.project.mixer(),
            self.get_piano_roll(),
        )
    }
    pub fn initialize_manual_piano_roll(&self, config: EngineConfig) -> Result<ServiceSnapshot> {
        self.samples.ensure_idle()?;
        self.require_project_mode(PlaybackMode::PianoRoll)?;
        self.project_audio_handle().initialize_manual_piano_roll(
            config,
            self.project.tempo(),
            *self.project.mixer(),
            self.get_piano_roll(),
        )
    }
}
