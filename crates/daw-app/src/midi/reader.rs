use super::*;
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> MidiResult<&'a [u8]> {
        let end = self
            .at
            .checked_add(n)
            .ok_or_else(|| invalid("MIDI length overflow"))?;
        let bytes = self
            .bytes
            .get(self.at..end)
            .ok_or_else(|| invalid("Truncated MIDI chunk/event"))?;
        self.at = end;
        Ok(bytes)
    }
    fn byte(&mut self) -> MidiResult<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> MidiResult<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> MidiResult<u32> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn vlq(&mut self) -> MidiResult<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            value = (value << 7) | u32::from(b & 127);
            if b < 128 {
                return Ok(value);
            }
        }
        Err(invalid("MIDI variable length quantity exceeds four bytes"))
    }
}
#[derive(Clone, Copy)]
struct RawNote {
    pitch: u8,
    velocity: u8,
    start: u64,
    end: u64,
}
fn issue(issues: &mut Vec<String>, message: &str) {
    if !issues.iter().any(|s| s == message) {
        issues.push(message.into());
    }
}
fn scaled(tick: u64, ppqn: u16) -> (u64, bool) {
    let n = tick * 96;
    (
        (n + u64::from(ppqn) / 2) / u64::from(ppqn),
        !n.is_multiple_of(u64::from(ppqn)),
    )
}
pub(super) fn parse(bytes: &[u8]) -> MidiResult<MidiPreview> {
    if bytes.len() > MAX_MIDI_BYTES {
        return Err(invalid("MIDI exceeds 1 MiB"));
    }
    let mut r = Reader { bytes, at: 0 };
    if r.take(4)? != b"MThd" {
        return Err(invalid("Expected Standard MIDI File MThd"));
    }
    let header_len = r.u32()? as usize;
    if header_len < 6 {
        return Err(invalid("MIDI header is shorter than six bytes"));
    }
    let header = r.take(header_len)?;
    let mut h = Reader {
        bytes: header,
        at: 0,
    };
    let format = h.u16()?;
    let tracks = h.u16()? as usize;
    let ppqn = h.u16()?;
    if format > 1 || tracks == 0 || tracks > MAX_MIDI_TRACKS || format == 0 && tracks != 1 {
        return Err(invalid(
            "Supported MIDI: format 0 (one track) or 1, 1..64 tracks",
        ));
    }
    if ppqn == 0 || ppqn & 0x8000 != 0 {
        return Err(invalid("MIDI requires PPQN timing; SMPTE is unsupported"));
    }
    let mut out = MidiPreview {
        id: 0,
        source: String::new(),
        format,
        ppqn,
        bpm: 120.0,
        ignored_events: 0,
        ignored_metadata: 0,
        issues: Vec::new(),
        parts: Vec::new(),
    };
    let mut tempos = Vec::new();
    let mut event_count = 0;
    let mut note_count = 0;
    for track in 0..tracks {
        if r.take(4)? != b"MTrk" {
            return Err(invalid("Expected MIDI MTrk chunk"));
        }
        let len = r.u32()? as usize;
        let mut t = Reader {
            bytes: r.take(len)?,
            at: 0,
        };
        let mut tick = 0_u64;
        let mut running = None;
        let mut active = vec![[None::<(u64, u8)>; 128]; 16];
        let mut notes: Vec<Vec<RawNote>> = (0..16).map(|_| Vec::new()).collect();
        let mut name = String::new();
        let mut ended = false;
        let mut empty_channel = None;
        let mut channel_events = false;
        while t.at < t.bytes.len() {
            event_count += 1;
            if event_count > MAX_MIDI_EVENTS {
                return Err(invalid("MIDI exceeds 65536 events"));
            }
            tick = tick
                .checked_add(u64::from(t.vlq()?))
                .ok_or_else(|| invalid("MIDI tick overflow"))?;
            let first = t.byte()?;
            let status = if first < 128 {
                t.at -= 1;
                running.ok_or_else(|| invalid("MIDI data without running status"))?
            } else {
                first
            };
            match status {
                0x80..=0xef => {
                    channel_events = true;
                    running = Some(status);
                    let a = t.byte()?;
                    let b = if status & 0xe0 == 0xc0 { 0 } else { t.byte()? };
                    if a > 127 || b > 127 {
                        return Err(invalid("MIDI channel data exceeds seven bits"));
                    }
                    let channel = usize::from(status & 15);
                    match status & 0xf0 {
                        0x90 if b != 0 => {
                            if active[channel][a as usize].replace((tick, b)).is_some() {
                                return Err(invalid(
                                    "Ambiguous overlapping MIDI note-on for same track/channel/pitch",
                                ));
                            }
                        }
                        0x80 | 0x90 => {
                            let (start, velocity) = active[channel][a as usize]
                                .take()
                                .ok_or_else(|| invalid("Unmatched MIDI note-off"))?;
                            note_count += 1;
                            if note_count > MAX_MIDI_NOTES {
                                return Err(invalid("MIDI exceeds 8192 notes"));
                            }
                            notes[channel].push(RawNote {
                                pitch: a,
                                velocity,
                                start,
                                end: tick,
                            });
                        }
                        _ => out.ignored_events += 1,
                    }
                }
                0xff => {
                    running = None;
                    let kind = t.byte()?;
                    if kind > 127 {
                        return Err(invalid("Invalid MIDI meta-event type"));
                    }
                    let len = t.vlq()? as usize;
                    let data = t.take(len)?;
                    match kind {
                        0x20 => {
                            if data.len() != 1 || data[0] > 15 {
                                return Err(invalid("Invalid MIDI channel prefix"));
                            }
                            // Only a single initial prefix identifies a silent SMF1
                            // track. Normal track/channel splitting stays unchanged.
                            if tick == 0 && empty_channel.is_none() {
                                empty_channel = Some(data[0]);
                            } else {
                                channel_events = true;
                            }
                        }
                        0x2f => {
                            if !data.is_empty() || t.at != t.bytes.len() {
                                return Err(invalid("MIDI end-of-track must be empty and last"));
                            }
                            ended = true;
                        }
                        0x51 => {
                            if data.len() != 3 {
                                return Err(invalid("Invalid MIDI tempo length"));
                            }
                            let micros = (u32::from(data[0]) << 16)
                                | (u32::from(data[1]) << 8)
                                | u32::from(data[2]);
                            if micros == 0 {
                                return Err(invalid("MIDI tempo cannot be zero"));
                            }
                            tempos.push((tick, track, micros));
                        }
                        0x58 => {
                            if data.len() != 4 {
                                return Err(invalid("Invalid MIDI time signature length"));
                            }
                            if data[0] != 4 || data[1] != 2 {
                                issue(&mut out.issues, "Only constant 4/4 MIDI meter is supported");
                            }
                        }
                        0x03 => {
                            name = String::from_utf8_lossy(data)
                                .chars()
                                .filter(|c| !c.is_control())
                                .take(80)
                                .collect()
                        }
                        _ => out.ignored_metadata += 1,
                    }
                }
                0xf0 | 0xf7 => {
                    channel_events = true;
                    running = None;
                    let len = t.vlq()? as usize;
                    t.take(len)?;
                    out.ignored_events += 1;
                }
                _ => return Err(invalid("Unsupported system status in MIDI track")),
            }
        }
        if !ended || active.iter().flatten().any(Option::is_some) {
            return Err(invalid("MIDI requires end-of-track and matched note-offs"));
        }
        for (channel, mut raw) in notes.into_iter().enumerate().filter(|(channel, n)| {
            !n.is_empty()
                || (format == 1
                    && track > 0
                    && tick > 0
                    && !channel_events
                    && empty_channel == Some(*channel as u8))
        }) {
            raw.sort_by_key(|n| (n.start, n.pitch, n.end, n.velocity));
            let (duration, rounded_end) = scaled(tick, ppqn);
            let mut part = MidiPart {
                id: out.parts.len() as u16,
                track: track as u16,
                channel: channel as u8 + 1,
                name: name.clone(),
                note_count: raw.len() as u32,
                duration_ticks: duration.min(u64::from(u32::MAX)) as u32,
                rounded_notes: u32::from(rounded_end),
                issues: Vec::new(),
                notes: Vec::new(),
            };
            if duration > 64 * 384 {
                issue(&mut part.issues, "Track duration exceeds 64 bars");
            }
            if raw.len() > 64 {
                issue(&mut part.issues, "Part exceeds 64 notes");
            }
            for n in raw {
                let (start, a) = scaled(n.start, ppqn);
                let (end, b) = scaled(n.end, ppqn);
                if a || b {
                    part.rounded_notes += 1;
                }
                if !(24..=84).contains(&n.pitch) {
                    issue(&mut part.issues, "Note pitch outside 24..84");
                }
                if end <= start {
                    issue(
                        &mut part.issues,
                        "Note duration is zero after tick conversion",
                    );
                }
                if end > 64 * 384 {
                    issue(&mut part.issues, "Note exceeds 64 bars");
                }
                if start < end && end <= 64 * 384 && (24..=84).contains(&n.pitch) {
                    part.notes.push(MidiNote {
                        pitch: n.pitch,
                        velocity: n.velocity,
                        start: start as u32,
                        length: (end - start) as u32,
                    });
                }
            }
            out.parts.push(part);
        }
    }
    if r.at != bytes.len() {
        return Err(invalid("Trailing data after MIDI tracks"));
    }
    tempos.sort_by_key(|&(tick, track, _)| (tick, track));
    let initial = tempos
        .iter()
        .find(|&&(tick, _, _)| tick == 0)
        .map_or(500000, |t| t.2);
    out.bpm = 60_000_000.0 / f64::from(initial);
    if Tempo::new(out.bpm).is_err() {
        issue(&mut out.issues, "MIDI tempo outside 20..300 BPM");
    }
    if tempos.iter().any(|t| t.2 != initial) {
        issue(
            &mut out.issues,
            "MIDI tempo changes/conflicts are unsupported",
        );
    }
    if out.parts.is_empty() {
        issue(&mut out.issues, "MIDI contains no note parts");
    }
    Ok(out)
}
