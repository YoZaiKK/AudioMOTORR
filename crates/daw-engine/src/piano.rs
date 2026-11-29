use crate::{RenderError, Tempo};
use daw_domain::{PianoError, PianoRoll, TICKS_PER_BEAT};

const SCALE: u128 = 1 << 48;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PianoSnapshot {
    pub duration_ticks: u32,
    pub whole_ticks: u64,
    pub phase_numerator: u128,
    pub phase_denominator: u128,
    pub musical_frames: u64,
    pub completed: bool,
    pub active_voices: u8,
    pub attempted: u64,
    pub started: u64,
    pub pool_full: u64,
}
#[derive(Clone, Copy)]
struct Event {
    tick: u32,
    row: usize,
    id: usize,
    on: bool,
    increment: f64,
    velocity: f64,
}
#[derive(Clone, Copy)]
struct Voice {
    row: usize,
    id: usize,
    phase: f64,
    increment: f64,
    velocity: f64,
    age: u32,
    release: Option<u32>,
    level: f64,
}

pub(super) struct PianoPlayer {
    live_increments: [f64; 61],
    events: [Option<Event>; 512],
    next: usize,
    voices: [Option<Voice>; 16],
    phase: u128,
    denominator: u128,
    duration: u32,
    envelope_frames: u32,
    frames: u64,
    attempted: u64,
    started: u64,
    pool_full: u64,
    completed: bool,
}
impl PianoPlayer {
    pub fn voice_rows(&self) -> [Option<usize>; 16] {
        self.voices.map(|voice| voice.map(|v| v.row))
    }
    pub fn new(rate: u32, document: PianoRoll) -> Result<Self, PianoError> {
        let mut events = [None; 512];
        let mut count = 0;
        for row in 0..4 {
            for id in 0..64 {
                if let Some(n) = document.note(row, id)? {
                    let frequency = 440.0 * 2.0_f64.powf((f64::from(n.pitch()) - 69.0) / 12.0);
                    if frequency >= f64::from(rate) / 2.0 {
                        return Err(PianoError);
                    }
                    for (tick, on) in [(n.start(), true), (n.end(), false)] {
                        events[count] = Some(Event {
                            tick,
                            row,
                            id,
                            on,
                            increment: frequency / f64::from(rate),
                            velocity: f64::from(n.velocity()) / 127.0,
                        });
                        count += 1;
                    }
                }
            }
        }
        events[..count].sort_unstable_by_key(|e| {
            let e = e.unwrap();
            (e.tick, e.on, e.row, e.id)
        });
        Ok(Self {
            live_increments: std::array::from_fn(|i| {
                440.0 * 2.0_f64.powf((i as f64 + 24.0 - 69.0) / 12.0) / f64::from(rate)
            }),
            events,
            next: 0,
            voices: [None; 16],
            phase: 0,
            denominator: u128::from(rate) * 60 * SCALE,
            duration: document.duration_ticks(),
            envelope_frames: rate.div_ceil(200),
            frames: 0,
            attempted: 0,
            started: 0,
            pool_full: 0,
            completed: false,
        })
    }
    pub fn reset(&mut self) {
        self.next = 0;
        self.voices.fill(None);
        self.phase = 0;
        self.frames = 0;
        self.completed = false;
    }
    pub fn live_note(
        &mut self,
        row: u8,
        channel: u8,
        pitch: u8,
        velocity: u8,
    ) -> Result<bool, PianoError> {
        if row >= 4 || channel >= 16 || !(24..=84).contains(&pitch) || velocity > 127 {
            return Err(PianoError);
        }
        let increment = self.live_increments[usize::from(pitch - 24)];
        if increment >= 0.5 {
            return Err(PianoError);
        }
        let id = 64 + usize::from(channel) * 128 + usize::from(pitch);
        for voice in self.voices.iter_mut().flatten() {
            if voice.row == usize::from(row) && voice.id == id && voice.release.is_none() {
                voice.release = Some(self.envelope_frames);
            }
        }
        if velocity == 0 {
            return Ok(true);
        }
        let Some(slot) = self.voices.iter_mut().find(|v| v.is_none()) else {
            return Ok(false);
        };
        *slot = Some(Voice {
            row: usize::from(row),
            id,
            phase: 0.0,
            increment,
            velocity: f64::from(velocity) / 127.0,
            age: 0,
            release: None,
            level: 0.0,
        });
        Ok(true)
    }
    pub fn release_live(&mut self) {
        for voice in self.voices.iter_mut().flatten() {
            if voice.id >= 64 && voice.release.is_none() {
                voice.release = Some(self.envelope_frames);
            }
        }
    }
    pub fn seek(&mut self, phase: u128, due_from: u128) {
        self.voices.fill(None);
        self.phase = phase;
        self.frames = 0;
        self.completed = phase >= u128::from(self.duration) * self.denominator;
        self.next = self.events.partition_point(|e| {
            e.is_some_and(|e| u128::from(e.tick) * self.denominator < due_from)
        });
    }
    pub fn validate_loop(&self, frames: u64) -> Result<(), RenderError> {
        let notes = frames
            .checked_mul(256)
            .ok_or(RenderError::CounterOverflow)?;
        for count in [self.attempted, self.started, self.pool_full] {
            count
                .checked_add(notes)
                .ok_or(RenderError::CounterOverflow)?;
        }
        Ok(())
    }
    pub fn snapshot(&self) -> PianoSnapshot {
        PianoSnapshot {
            duration_ticks: self.duration,
            whole_ticks: (self.phase / self.denominator) as u64,
            phase_numerator: self.phase % self.denominator,
            phase_denominator: self.denominator,
            musical_frames: self.frames,
            completed: self.completed,
            active_voices: self.voices.iter().flatten().count() as u8,
            attempted: self.attempted,
            started: self.started,
            pool_full: self.pool_full,
        }
    }
    pub fn validate(&self, frames: u64) -> Result<(), RenderError> {
        // At most 256 note-ons can occur in a run, even when tempo skips ticks.
        self.frames
            .checked_add(frames)
            .ok_or(RenderError::CounterOverflow)?;
        self.attempted
            .checked_add(256)
            .ok_or(RenderError::CounterOverflow)?;
        self.started
            .checked_add(256)
            .ok_or(RenderError::CounterOverflow)?;
        self.pool_full
            .checked_add(256)
            .ok_or(RenderError::CounterOverflow)?;
        Ok(())
    }
    pub fn frame(&mut self, tempo: Tempo, schedule: bool) -> [[f32; 2]; 4] {
        if schedule && !self.completed {
            while let Some(e) = self.events.get(self.next).copied().flatten() {
                if u128::from(e.tick) * self.denominator > self.phase {
                    break;
                }
                self.next += 1;
                if e.on {
                    self.attempted += 1;
                    if let Some(slot) = self.voices.iter_mut().find(|v| v.is_none()) {
                        *slot = Some(Voice {
                            row: e.row,
                            id: e.id,
                            phase: 0.0,
                            increment: e.increment,
                            velocity: e.velocity,
                            age: 0,
                            release: None,
                            level: 0.0,
                        });
                        self.started += 1;
                    } else {
                        self.pool_full += 1;
                    }
                } else {
                    for v in self.voices.iter_mut().flatten() {
                        if v.row == e.row && v.id == e.id {
                            v.release = Some(self.envelope_frames);
                        }
                    }
                }
            }
            if self.phase >= u128::from(self.duration) * self.denominator {
                self.completed = true;
            }
        }
        let mut sums = [[0.0; 2]; 4];
        for slot in &mut self.voices {
            if let Some(v) = slot {
                let level = if let Some(remaining) = v.release {
                    v.level * f64::from(remaining) / f64::from(self.envelope_frames)
                } else {
                    v.age = v.age.saturating_add(1).min(self.envelope_frames);
                    v.level = f64::from(v.age) / f64::from(self.envelope_frames);
                    v.level
                };
                let sample = ((v.phase * std::f64::consts::TAU).sin() * v.velocity * level) as f32;
                sums[v.row][0] += sample;
                sums[v.row][1] += sample;
                v.phase = (v.phase + v.increment).fract();
                if let Some(remaining) = v.release {
                    if remaining <= 1 {
                        *slot = None;
                    } else {
                        v.release = Some(remaining - 1);
                    }
                }
            }
        }
        if schedule && !self.completed {
            self.phase = (self.phase
                + (tempo.bpm() * SCALE as f64) as u128 * u128::from(TICKS_PER_BEAT))
            .min(u128::from(self.duration) * self.denominator);
            self.frames += 1;
        }
        sums
    }
}
