use crate::{Application, AudioError, AudioServiceState, Automation, ErrorCode, Result};
impl Application {
    pub fn get_automation(&self) -> Automation {
        *self.project.automation()
    }
    pub fn set_automation(&mut self, value: Automation) -> Result<()> {
        let observed = self.get_engine_snapshot()?;
        if let Some(error) = observed.error {
            return Err(error);
        }
        if observed.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before editing automation",
            ));
        }
        self.project.set_automation(value);
        Ok(())
    }
    pub(crate) fn project_audio_handle(&self) -> daw_audio::AudioHandle {
        self.audio
            .handle()
            .with_automation(self.get_automation())
            .with_loop_settings(self.get_loop_settings())
    }
}
