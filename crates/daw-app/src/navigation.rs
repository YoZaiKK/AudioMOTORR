use crate::{
    Application, AudioError, AudioServiceState, CommandAccepted, ErrorCode, LoopSettings, Result,
};
impl Application {
    pub fn get_loop_settings(&self) -> LoopSettings {
        self.project.loop_settings()
    }
    pub fn set_loop_settings(&mut self, settings: LoopSettings) -> Result<()> {
        let observed = self.get_engine_snapshot()?;
        if let Some(error) = observed.error {
            return Err(error);
        }
        if observed.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before editing loop markers",
            ));
        }
        let mut next = self.project.clone();
        next.set_loop_settings(settings);
        next.validate_navigation()
            .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string()))?;
        self.project = next;
        Ok(())
    }
    pub fn transport_seek(&self, tick: u32) -> Result<CommandAccepted> {
        self.audio.handle().seek(tick)
    }
    pub(crate) fn validate_project_navigation(project: &daw_domain::Project) -> Result<()> {
        project
            .validate_navigation()
            .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string()))
    }
}
