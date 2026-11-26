use crate::{AudioEngine, EngineSnapshot, RenderError, Tempo, TransportState};
pub use daw_domain::{LoopSettings, NavigationError};
const SCALE: u128 = 1 << 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeekReport {
    pub command_id: u64,
    pub tick: u32,
    pub result: Result<(), NavigationError>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavigationSnapshot {
    pub settings: LoopSettings,
    pub duration_ticks: u32,
    pub whole_ticks: u32,
    pub phase_numerator: u128,
    pub phase_denominator: u128,
    pub wraps: u64,
    pub boundary_gain: f32,
    pub last_seek: Option<SeekReport>,
}
pub(super) struct Navigation {
    pub settings: LoopSettings,
    pub phase: u128,
    pub denominator: u128,
    pub duration: u32,
    wraps: u64,
    entry_frames: u32,
    pub gain: f32,
    pub last_seek: Option<SeekReport>,
    rate: u32,
}
impl Navigation {
    pub fn new(rate: u32, duration: u32) -> Self {
        Self {
            settings: LoopSettings::default(),
            phase: 0,
            denominator: u128::from(rate) * 60 * SCALE,
            duration,
            wraps: 0,
            entry_frames: u32::MAX,
            gain: 1.0,
            last_seek: None,
            rate,
        }
    }
    pub fn snapshot(&self) -> NavigationSnapshot {
        NavigationSnapshot {
            settings: self.settings,
            duration_ticks: self.duration,
            whole_ticks: (self.phase / self.denominator) as u32,
            phase_numerator: self.phase % self.denominator,
            phase_denominator: self.denominator,
            wraps: self.wraps,
            boundary_gain: self.gain,
            last_seek: self.last_seek,
        }
    }
    pub fn reset(&mut self) {
        self.phase = 0;
        self.wraps = 0;
        self.entry_frames = u32::MAX;
        self.gain = 1.0;
    }
    pub fn seek(&mut self, phase: u128) {
        self.phase = phase;
        self.entry_frames = 0;
        self.gain = 0.0;
    }
    fn increment(tempo: Tempo) -> u128 {
        (tempo.bpm() * SCALE as f64) as u128 * 96
    }
    pub fn validate(&self, frames: u64, tempo: Tempo) -> Result<(), RenderError> {
        if frames == 0 || !self.settings.enabled() {
            return Ok(());
        }
        let end = u128::from(self.settings.end()) * self.denominator;
        let total = self.phase + u128::from(frames) * Self::increment(tempo);
        if total >= end {
            let span = u128::from(self.settings.end() - self.settings.start()) * self.denominator;
            let wraps = 1 + (total - end) / span;
            u128::from(self.wraps)
                .checked_add(wraps)
                .filter(|v| *v <= u128::from(u64::MAX))
                .ok_or(RenderError::CounterOverflow)?;
        }
        Ok(())
    }
    pub fn normalize(&mut self) -> Option<u128> {
        let end = u128::from(self.settings.end()) * self.denominator;
        if !self.settings.enabled() || self.phase < end {
            return None;
        }
        let span = u128::from(self.settings.end() - self.settings.start()) * self.denominator;
        let over = self.phase - end;
        self.wraps += (1 + over / span) as u64;
        self.seek(u128::from(self.settings.start()) * self.denominator + over % span);
        Some(self.phase)
    }
    pub fn envelope(&mut self, tempo: Tempo) -> f32 {
        let mut fade = u64::from(self.rate.div_ceil(200));
        if self.settings.enabled() {
            let span = u128::from(self.settings.end() - self.settings.start()) * self.denominator;
            fade = fade.min((span / Self::increment(tempo) / 2).max(1) as u64);
        }
        let entering = (f64::from(self.entry_frames.saturating_add(1)) / fade as f64).min(1.0);
        let leaving = if self.settings.enabled() {
            let end = u128::from(self.settings.end()) * self.denominator;
            (end.saturating_sub(self.phase)
                .div_ceil(Self::increment(tempo)) as f64
                / fade as f64)
                .min(1.0)
        } else {
            1.0
        };
        self.gain = entering.min(leaving) as f32;
        self.entry_frames = self.entry_frames.saturating_add(1);
        self.gain
    }
    pub fn advance(&mut self, frames: u64, tempo: Tempo) {
        let phase = self.phase + u128::from(frames) * Self::increment(tempo);
        self.phase = if self.settings.enabled() {
            phase
        } else {
            phase.min(u128::from(self.duration) * self.denominator)
        };
    }
    pub fn needs_frames(&self) -> bool {
        self.settings.enabled() || self.entry_frames < self.rate.div_ceil(200)
    }
}
impl AudioEngine {
    pub fn with_loop_settings(mut self, settings: LoopSettings) -> Result<Self, NavigationError> {
        let n = self
            .navigation
            .as_mut()
            .ok_or(NavigationError::NoFiniteSong)?;
        settings.validate_duration(n.duration)?;
        n.settings = settings;
        Ok(self)
    }
    pub fn seek_tick(&mut self, tick: u32) -> Result<(), NavigationError> {
        let n = self
            .navigation
            .as_ref()
            .ok_or(NavigationError::NoFiniteSong)?;
        if tick > n.duration {
            return Err(NavigationError::OutOfRange);
        }
        if self.state.transport == TransportState::Playing
            || self.state.requested_transport == TransportState::Playing
            || self.state.ramp_remaining_frames != 0
        {
            return Err(NavigationError::TransportBusy);
        }
        let phase = u128::from(tick) * n.denominator;
        self.seek_sources(phase, phase);
        self.navigation.as_mut().unwrap().seek(phase);
        Ok(())
    }
    /// Processing-owner outcome; queue acceptance is represented separately by audio.
    pub fn apply_seek(&mut self, command_id: u64, tick: u32) {
        let result = self.seek_tick(tick);
        if let Some(n) = &mut self.navigation {
            n.last_seek = Some(SeekReport {
                command_id,
                tick,
                result,
            });
        }
    }
    fn seek_sources(&mut self, phase: u128, due_from: u128) {
        if let Some(p) = &mut self.piano_roll {
            p.seek(phase, due_from);
        }
        if let Some(a) = &mut self.arrangement {
            a.seek(phase, due_from);
        }
        if let Some(s) = &mut self.sampler {
            s.clear_voices();
        }
        if let Some(m) = &mut self.mixer {
            m.seek_automation(phase);
        }
    }
    pub(super) fn render_navigation(&mut self, output: &mut [f32]) -> Result<(), RenderError> {
        output.fill(0.0);
        let progress = self.render_progress(output.len())?;
        if output.is_empty() {
            return Ok(());
        }
        if let Some(m) = &mut self.mixer {
            m.begin_window((output.len() / progress.channels) as u64);
        }
        for frame in output.chunks_exact_mut(progress.channels) {
            let advance = self.state.transport == TransportState::Playing
                && self.state.requested_transport == TransportState::Playing;
            if advance {
                if let Some(phase) = self.navigation.as_mut().unwrap().normalize() {
                    let from = u128::from(self.navigation.as_ref().unwrap().settings.start())
                        * self.navigation.as_ref().unwrap().denominator;
                    self.seek_sources(phase, from);
                }
                let gain = self.navigation.as_mut().unwrap().envelope(self.state.tempo);
                self.mixer.as_mut().unwrap().set_navigation_gain(gain);
            }
            self.render_core(frame, false)?;
            if advance {
                self.navigation
                    .as_mut()
                    .unwrap()
                    .advance(1, self.state.tempo);
                if let Some(phase) = self.navigation.as_mut().unwrap().normalize() {
                    let from = u128::from(self.navigation.as_ref().unwrap().settings.start())
                        * self.navigation.as_ref().unwrap().denominator;
                    self.seek_sources(phase, from);
                }
            }
        }
        Ok(())
    }
    pub(super) fn navigation_state(&self, snapshot: &mut EngineSnapshot) {
        snapshot.navigation = self.navigation.as_ref().map(Navigation::snapshot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EngineCommand, EngineConfig, MixerSettings, PianoRoll};
    #[test]
    fn wrap_overflow_preflight_silences_whole_buffer_without_partial_navigation() {
        let mut e = AudioEngine::with_piano_roll(
            EngineConfig::new(8000, 1).unwrap(),
            Tempo::new(300.0).unwrap(),
            MixerSettings::default(),
            PianoRoll::default(),
        )
        .unwrap()
        .with_loop_settings(LoopSettings::new(true, 0, 1).unwrap())
        .unwrap();
        e.navigation.as_mut().unwrap().wraps = u64::MAX;
        e.apply_command(EngineCommand::Play);
        let before = e.snapshot();
        let mix = e.mixer_snapshot();
        let mut out = [1.0; 127];
        assert_eq!(
            e.render_interleaved(&mut out),
            Err(RenderError::CounterOverflow)
        );
        assert!(out.iter().all(|v| *v == 0.0));
        assert_eq!(e.snapshot(), before);
        assert_eq!(e.mixer_snapshot(), mix);
    }
    #[test]
    fn low_rate_multiple_wraps_are_bounded_and_keep_exact_overshoot() {
        let mut e = AudioEngine::with_piano_roll(
            EngineConfig::new(1, 1).unwrap(),
            Tempo::new(300.0).unwrap(),
            MixerSettings::default(),
            PianoRoll::default(),
        )
        .unwrap()
        .with_loop_settings(LoopSettings::new(true, 0, 7).unwrap())
        .unwrap();
        e.apply_command(EngineCommand::Play);
        e.render_interleaved(&mut [0.0; 1]).unwrap();
        let n = e.snapshot().navigation.unwrap();
        assert_eq!(n.wraps, 68);
        assert_eq!(n.whole_ticks, 4);
        assert_eq!(n.phase_numerator, 0);
    }
}
