use super::*;
use crate::performance::{
    PerformanceControl, PerformanceOpen, PerformanceStatus, TakeIssue, TakeState,
};
impl Controller {
    pub(super) fn close_performance(&mut self) {
        #[cfg(feature = "native-midi")]
        {
            self.midi_connection = None;
        }
        self.midi_ingress = None;
        self.performance.connected = false;
        self.performance.snapshot.enabled = false;
        if matches!(
            self.performance.snapshot.state,
            TakeState::Recording | TakeState::CountIn
        ) || self.requested_take.is_some()
        {
            self.performance.snapshot.state = TakeState::Failed;
            self.performance.snapshot.issue = Some(TakeIssue::Disconnected);
        }
        self.requested_take = None;
    }
    pub(super) fn open_performance(&mut self, options: PerformanceOpen) -> Result<Response> {
        options.validate()?;
        self.can_initialize()?;
        #[cfg(not(feature = "native-midi"))]
        if options.backend == Backend::Native {
            return Err(AudioError::new(
                ErrorCode::NativeAudioDisabled,
                "Build with native-midi to open MIDI input",
            ));
        }
        let source = Source::LivePiano(options.config, options.mixer);
        match options.backend {
            Backend::Manual => {
                self.manual(source.engine(options.config, options.tempo)?)?;
            }
            Backend::Native => {
                self.native(options.output_id, options.tempo, source)?;
            }
        }
        self.performance = PerformanceStatus {
            input_id: options.input_id.clone(),
            ..Default::default()
        };
        let mut ingress = self
            .queues
            .as_mut()
            .ok_or_else(protocol_error)?
            .performance
            .ingress
            .take()
            .ok_or_else(protocol_error)?;
        ingress.configure(options.row, options.channel);
        if options.backend == Backend::Manual {
            self.midi_ingress = Some(ingress);
        } else {
            #[cfg(feature = "native-midi")]
            match crate::performance::native::connect(options.input_id.as_deref().unwrap(), ingress)
            {
                Ok(connection) => {
                    self.midi_connection = Some(connection);
                }
                Err(error) => {
                    self.stop();
                    return Err(error);
                }
            }
        }
        self.performance.connected = true;
        self.midi_last_check = Instant::now();
        if let Err(error) = self
            .enqueue(RealtimeCommand::Performance(PerformanceControl::Monitor {
                row: options.row,
                channel: options.channel,
            }))
            .and_then(|_| self.enqueue(EngineCommand::Play.into()))
        {
            self.stop();
            return Err(error);
        }
        Ok(Response::Snapshot(Box::new(self.snapshot.clone())))
    }
}
