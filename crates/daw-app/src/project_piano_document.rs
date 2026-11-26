use daw_domain::{PianoNote, PianoRoll};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PianoNoteDocument {
    pub pitch: u8,
    pub velocity: u8,
    pub start: u32,
    pub length: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PianoDocument {
    pub bars: u16,
    pub rows: [Vec<Option<PianoNoteDocument>>; 4],
}
impl PianoDocument {
    pub fn from_piano(value: &PianoRoll) -> Self {
        Self {
            bars: value.bars(),
            rows: std::array::from_fn(|row| {
                (0..64)
                    .map(|id| {
                        value.note(row, id).unwrap().map(|n| PianoNoteDocument {
                            pitch: n.pitch(),
                            velocity: n.velocity(),
                            start: n.start(),
                            length: n.length(),
                        })
                    })
                    .collect()
            }),
        }
    }
    pub fn into_piano(self) -> Result<PianoRoll, daw_domain::PianoError> {
        let mut piano = PianoRoll::default();
        piano.set_bars(self.bars)?;
        for (row, notes) in self.rows.into_iter().enumerate() {
            if notes.len() != 64 {
                return Err(daw_domain::PianoError);
            }
            for (id, note) in notes.into_iter().enumerate() {
                if let Some(n) = note {
                    piano.set_note(
                        row,
                        id,
                        PianoNote::new(n.pitch, n.velocity, n.start, n.length)?,
                    )?;
                }
            }
        }
        Ok(piano)
    }
}
