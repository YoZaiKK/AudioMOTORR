//! Explicit device input, non-destructive MIDI takes and finite WAV capture.
use crate::{
    Application, AudioError, AudioServiceState, CommandAccepted, EngineConfig, ErrorCode,
    PianoNote, PlaybackMode, Result,
};
pub use daw_audio::{
    capture::{CaptureFeeder, CaptureOptions, CaptureState, CaptureStatus},
    performance::{LiveMidiEvent, MidiPort, PerformanceOpen, PerformanceStatus, TakeState},
};
pub struct RecordingStatus {
    pub midi: PerformanceStatus,
    pub audio: CaptureStatus,
    pub pending_take_id: Option<u64>,
}
fn invalid(s: impl Into<String>) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, s)
}
impl Application {
    pub fn list_midi_inputs(&self) -> Result<Vec<MidiPort>> {
        self.audio.handle().midi_ports()
    }
    pub fn list_audio_inputs(&self) -> Result<Vec<crate::OutputDevice>> {
        daw_audio::capture::input_devices()
    }
    pub fn open_midi_monitor(
        &self,
        mut options: PerformanceOpen,
    ) -> Result<crate::ServiceSnapshot> {
        if self.pending_midi_take.is_some() {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Accept or discard the pending MIDI take before reopening monitoring",
            ));
        }
        self.samples.ensure_idle()?;
        if self.project.playback_mode() != PlaybackMode::PianoRoll {
            return Err(invalid(
                "Select Piano roll mode before opening MIDI monitoring",
            ));
        }
        options.tempo = self.project.tempo();
        options.mixer = *self.project.mixer();
        self.audio.handle().performance_open(options)
    }
    pub fn start_midi_take(&mut self, count_in_bars: u8) -> Result<CommandAccepted> {
        if self.pending_midi_take.is_some() {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Accept or discard the previous MIDI take first",
            ));
        }
        let accepted = self
            .audio
            .handle()
            .record_performance(self.project.piano_roll().bars(), count_in_bars)?;
        self.pending_midi_take = Some((accepted.command_id, self.project.clone()));
        Ok(accepted)
    }
    pub fn finish_midi_take(&self) -> Result<CommandAccepted> {
        self.audio.handle().finish_performance()
    }
    pub fn discard_midi_take(&mut self) -> Result<()> {
        let status = self.audio.handle().performance_status()?;
        if status.connected
            && self
                .pending_midi_take
                .as_ref()
                .is_some_and(|p| p.0 != status.snapshot.take_id)
        {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Wait for the MIDI take request to apply before discarding",
            ));
        }
        if matches!(
            status.snapshot.state,
            TakeState::Recording | TakeState::CountIn
        ) && status.connected
        {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Finish the take or close MIDI audio before discarding",
            ));
        }
        self.pending_midi_take = None;
        Ok(())
    }
    pub fn apply_midi_take(
        &mut self,
        take_id: u64,
        grid: u32,
    ) -> Result<crate::project_file::ProjectStatus> {
        self.sample_preparation();
        self.samples.ensure_idle()?;
        if self.get_engine_snapshot()?.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before accepting a MIDI take",
            ));
        }
        if ![0, 6, 12, 24, 48, 96].contains(&grid) {
            return Err(invalid("Quantization must be off or 6/12/24/48/96 ticks"));
        }
        let (pending, baseline) = self
            .pending_midi_take
            .as_ref()
            .ok_or_else(|| invalid("No pending MIDI take"))?;
        if *pending != take_id || baseline != &self.project {
            return Err(invalid(
                "Take identity or project changed; preserve the current project and discard/re-record the take",
            ));
        }
        let take = self.audio.handle().performance_status()?.snapshot;
        if take.take_id != take_id || take.state != TakeState::Ready || take.issue.is_some() {
            return Err(invalid(
                "MIDI take is not ready or has input/capacity errors",
            ));
        }
        let mut piano = *self.project.piano_roll();
        let row = usize::from(take.row);
        let end = piano.duration_ticks();
        let quantize = |t: u32| {
            if grid == 0 {
                t
            } else {
                ((t + grid / 2) / grid * grid).min(end)
            }
        };
        let mut notes = Vec::new();
        for n in take.notes.into_iter().flatten() {
            let start = quantize(n.start);
            let stop = quantize(n.start + n.length)
                .max(start.saturating_add(1))
                .min(end);
            notes.push(
                PianoNote::new(n.pitch, n.velocity, start, stop.saturating_sub(start))
                    .map_err(|e| invalid(e.to_string()))?,
            );
        }
        if notes.is_empty() {
            return Err(invalid("Empty MIDI take"));
        }
        let mut ordered = notes.clone();
        ordered.sort_by_key(|n| (n.pitch(), n.start()));
        if ordered
            .windows(2)
            .any(|p| p[0].pitch() == p[1].pitch() && p[1].start() < p[0].end())
        {
            return Err(invalid(
                "Take/quantization creates same-pitch overlaps; try quantization off or discard the take",
            ));
        }
        for id in 0..64 {
            piano
                .remove_note(row, id)
                .map_err(|e| invalid(e.to_string()))?;
        }
        for (id, n) in notes.into_iter().enumerate() {
            piano
                .set_note(row, id, n)
                .map_err(|e| invalid(e.to_string()))?;
        }
        let mut next = self.project.clone();
        next.set_piano_roll(piano);
        Self::validate_project_navigation(&next)?;
        self.project = next;
        self.pending_midi_take = None;
        Ok(self.project_status())
    }
    pub fn recording_status(&mut self) -> Result<RecordingStatus> {
        Ok(RecordingStatus {
            midi: self.audio.handle().performance_status()?,
            audio: self.capture.status(),
            pending_take_id: self.pending_midi_take.as_ref().map(|p| p.0),
        })
    }
    pub fn inject_manual_midi(&self, event: LiveMidiEvent) -> Result<()> {
        self.audio.handle().performance_event(event)
    }
    pub fn start_audio_capture(&mut self, options: CaptureOptions) -> Result<CaptureStatus> {
        self.capture.start_native(options)
    }
    pub fn start_manual_audio_capture(&mut self, options: CaptureOptions) -> Result<CaptureFeeder> {
        self.capture.start_manual(options)
    }
    pub fn finish_audio_capture(&mut self) -> Result<CaptureStatus> {
        self.capture.finish()
    }
    pub fn cancel_audio_capture(&mut self) -> CaptureStatus {
        self.capture.cancel()
    }
    pub fn prepare_captured_sample(
        &mut self,
        slot: usize,
    ) -> Result<crate::sampler_session::PreparationSnapshot> {
        if slot >= 16 {
            return Err(invalid("Choose a sample slot 0..15"));
        }
        let take = self.capture.status();
        if take.state != CaptureState::Ready {
            return Err(invalid(
                "Finish a successful audio take before preparing it",
            ));
        }
        let config = EngineConfig::new(take.sample_rate, take.channels)
            .map_err(|e| invalid(e.to_string()))?;
        let path = take.path.unwrap();
        let mut files: Vec<_> = self
            .project
            .assets()
            .iter()
            .enumerate()
            .filter_map(|(s, p)| {
                if s == slot {
                    None
                } else {
                    p.as_ref()
                        .map(|p| crate::sampler_session::SampleFileSelection {
                            slot: s,
                            path: p.clone().into(),
                        })
                }
            })
            .collect();
        files.push(crate::sampler_session::SampleFileSelection {
            slot,
            path: path.into(),
        });
        self.prepare_samples(config, files)
    }
}
