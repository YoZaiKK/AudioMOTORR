use std::fmt;

pub const PIANO_ROWS: usize = 4;
pub const NOTES_PER_ROW: usize = 64;
pub const TICKS_PER_BEAT: u32 = 96;
pub const TICKS_PER_BAR: u32 = 384;
pub const PIANO_MAX_BARS: u16 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PianoError;
impl fmt::Display for PianoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid piano row/identity, pitch 24..84, velocity 1..127 or tick range")
    }
}
impl std::error::Error for PianoError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PianoNote {
    pitch: u8,
    velocity: u8,
    start: u32,
    length: u32,
}
impl PianoNote {
    pub fn new(pitch: u8, velocity: u8, start: u32, length: u32) -> Result<Self, PianoError> {
        if !(24..=84).contains(&pitch)
            || !(1..=127).contains(&velocity)
            || length == 0
            || start
                .checked_add(length)
                .is_none_or(|end| end > u32::from(PIANO_MAX_BARS) * TICKS_PER_BAR)
        {
            return Err(PianoError);
        }
        Ok(Self {
            pitch,
            velocity,
            start,
            length,
        })
    }
    pub const fn pitch(self) -> u8 {
        self.pitch
    }
    pub const fn velocity(self) -> u8 {
        self.velocity
    }
    pub const fn start(self) -> u32 {
        self.start
    }
    pub const fn length(self) -> u32 {
        self.length
    }
    pub const fn end(self) -> u32 {
        self.start + self.length
    }
}

/// Finite, independent note song. Array coordinates are stable identities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PianoRoll {
    bars: u16,
    rows: [[Option<PianoNote>; NOTES_PER_ROW]; PIANO_ROWS],
}
impl Default for PianoRoll {
    fn default() -> Self {
        Self {
            bars: 4,
            rows: [[None; NOTES_PER_ROW]; PIANO_ROWS],
        }
    }
}
impl PianoRoll {
    pub const fn bars(&self) -> u16 {
        self.bars
    }
    pub const fn duration_ticks(&self) -> u32 {
        self.bars as u32 * TICKS_PER_BAR
    }
    pub fn note(&self, row: usize, id: usize) -> Result<Option<PianoNote>, PianoError> {
        self.rows
            .get(row)
            .and_then(|r| r.get(id))
            .copied()
            .ok_or(PianoError)
    }
    pub fn set_note(&mut self, row: usize, id: usize, note: PianoNote) -> Result<(), PianoError> {
        if note.end() > self.duration_ticks() {
            return Err(PianoError);
        }
        *self
            .rows
            .get_mut(row)
            .and_then(|r| r.get_mut(id))
            .ok_or(PianoError)? = Some(note);
        Ok(())
    }
    pub fn remove_note(&mut self, row: usize, id: usize) -> Result<(), PianoError> {
        *self
            .rows
            .get_mut(row)
            .and_then(|r| r.get_mut(id))
            .ok_or(PianoError)? = None;
        Ok(())
    }
    pub fn set_bars(&mut self, bars: u16) -> Result<(), PianoError> {
        if !(1..=PIANO_MAX_BARS).contains(&bars)
            || self
                .rows
                .iter()
                .flatten()
                .flatten()
                .any(|note| note.end() > u32::from(bars) * TICKS_PER_BAR)
        {
            return Err(PianoError);
        }
        self.bars = bars;
        Ok(())
    }
}
