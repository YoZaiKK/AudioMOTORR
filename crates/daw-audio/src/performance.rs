//! Timestamped live MIDI and finite takes. Callback payloads are Copy; all
//! variable-size ownership and OS port lifetime stay on the control thread.
use crate::{AudioError, Backend, ErrorCode, Result};
use daw_engine::{EngineConfig, MixerSettings, Tempo, TransportState};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{AtomicU8, AtomicU64, Ordering},
};
use std::time::Instant;

pub const MIDI_EVENT_CAPACITY: usize = 512;
pub const MIDI_CALLBACK_BUDGET: usize = 128;
pub const PERFORMANCE_SNAPSHOT_CAPACITY: usize = 8;
const SCALE: u128 = 1 << 48;
#[derive(Debug, Clone)]
pub struct MidiPort {
    pub id: String,
    pub name: String,
}
#[derive(Debug, Clone)]
pub struct PerformanceOpen {
    pub backend: Backend,
    pub output_id: Option<String>,
    pub input_id: Option<String>,
    pub config: EngineConfig,
    pub tempo: Tempo,
    pub mixer: MixerSettings,
    pub row: u8,
    pub channel: Option<u8>,
}
impl PerformanceOpen {
    pub fn validate(&self) -> Result<()> {
        if self.row >= 4
            || self.channel.is_some_and(|c| c >= 16)
            || !(8000..=192000).contains(&self.config.sample_rate())
            || ![1, 2].contains(&self.config.channels())
        {
            return Err(invalid(
                "MIDI requires row 0..3, channel 0..15/all and 8000..192000 Hz mono/stereo",
            ));
        }
        if self.backend == Backend::Native
            && self.input_id.as_ref().is_none_or(|s| s.trim().is_empty())
        {
            return Err(invalid("Select an explicit MIDI input port"));
        }
        Ok(())
    }
}
fn invalid(s: impl Into<String>) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, s)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveMidiEvent {
    pub frame: u64,
    pub row: u8,
    pub channel: u8,
    pub pitch: u8,
    pub velocity: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeState {
    Idle,
    CountIn,
    Recording,
    Ready,
    Failed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeIssue {
    Capacity,
    DuplicateNote,
    InputOverflow,
    Disconnected,
    TransportChanged,
    NoNotes,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerformedNote {
    pub pitch: u8,
    pub velocity: u8,
    pub start: u32,
    pub length: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerformanceSnapshot {
    pub enabled: bool,
    pub row: u8,
    pub channel: Option<u8>,
    pub take_id: u64,
    pub state: TakeState,
    pub issue: Option<TakeIssue>,
    pub tick: u32,
    pub bars: u16,
    pub count_in_bars: u8,
    pub count_in_remaining_ticks: u32,
    pub closed_held: u16,
    pub late_events: u64,
    pub voice_rejections: u64,
    pub notes: [Option<PerformedNote>; 64],
}
impl Default for PerformanceSnapshot {
    fn default() -> Self {
        Self {
            enabled: false,
            row: 0,
            channel: None,
            take_id: 0,
            state: TakeState::Idle,
            issue: None,
            tick: 0,
            bars: 4,
            count_in_bars: 0,
            count_in_remaining_ticks: 0,
            closed_held: 0,
            late_events: 0,
            voice_rejections: 0,
            notes: [None; 64],
        }
    }
}
#[derive(Debug, Clone, Default)]
pub struct PerformanceStatus {
    pub input_id: Option<String>,
    pub connected: bool,
    pub received: u64,
    pub ignored: u64,
    pub invalid: u64,
    pub input_failure: u8,
    pub snapshot: PerformanceSnapshot,
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum PerformanceControl {
    Monitor { row: u8, channel: Option<u8> },
    Record { bars: u16, count_in_bars: u8 },
    Finish,
}
pub(crate) struct Shared {
    pub failure: AtomicU8,
    pub received: AtomicU64,
    pub ignored: AtomicU64,
    pub invalid: AtomicU64,
    epoch: Instant,
    sequence: AtomicU64,
    frame: AtomicU64,
    nanos: AtomicU64,
    #[cfg(feature = "native-midi")]
    rate: u32,
}
impl Shared {
    pub fn publish_clock(&self, frame: u64) {
        self.sequence.fetch_add(1, Ordering::AcqRel);
        self.frame.store(frame, Ordering::Relaxed);
        self.nanos.store(
            self.epoch.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64,
            Ordering::Relaxed,
        );
        self.sequence.fetch_add(1, Ordering::Release);
    }
    #[cfg(feature = "native-midi")]
    fn frame_at(&self, nanos: u64) -> u64 {
        for _ in 0..4 {
            let seq = self.sequence.load(Ordering::Acquire);
            if !seq.is_multiple_of(2) {
                continue;
            }
            let frame = self.frame.load(Ordering::Relaxed);
            let start = self.nanos.load(Ordering::Relaxed);
            if seq == self.sequence.load(Ordering::Acquire) {
                return frame
                    .saturating_add(
                        (u128::from(nanos.saturating_sub(start)) * u128::from(self.rate)
                            / 1_000_000_000)
                            .min(u128::from(u64::MAX)) as u64,
                    )
                    .saturating_add(u64::from(self.rate.div_ceil(1000)));
            }
        }
        self.frame
            .load(Ordering::Acquire)
            .saturating_add(u64::from(self.rate.div_ceil(1000)))
    }
}
pub(crate) struct MidiIngress {
    producer: Producer<LiveMidiEvent>,
    pub shared: Arc<Shared>,
    row: u8,
    channel: Option<u8>,
    last_frame: u64,
    #[cfg(feature = "native-midi")]
    anchor: Option<(u64, u64)>,
    #[cfg(feature = "native-midi")]
    last_stamp: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputRejection {
    Invalid,
    Closed,
    Full,
}
impl MidiIngress {
    pub fn configure(&mut self, row: u8, channel: Option<u8>) {
        self.row = row;
        self.channel = channel;
    }
    pub fn push(&mut self, event: LiveMidiEvent) -> Result<()> {
        self.enqueue(event).map_err(|error| match error {
            InputRejection::Invalid => invalid("Invalid or out-of-order MIDI event"),
            InputRejection::Closed => invalid("MIDI input failed; close and reopen monitoring"),
            InputRejection::Full => AudioError::new(
                ErrorCode::QueueFull,
                "MIDI queue overflow; monitoring must be reopened",
            ),
        })
    }
    fn enqueue(&mut self, event: LiveMidiEvent) -> std::result::Result<(), InputRejection> {
        if event.channel >= 16
            || event.row >= 4
            || !(24..=84).contains(&event.pitch)
            || event.velocity > 127
            || event.frame < self.last_frame
        {
            return Err(InputRejection::Invalid);
        }
        if self.shared.failure.load(Ordering::Acquire) != 0 {
            return Err(InputRejection::Closed);
        }
        self.last_frame = event.frame;
        self.shared.received.fetch_add(1, Ordering::Relaxed);
        if self.channel.is_some_and(|c| c != event.channel) {
            self.shared.ignored.fetch_add(1, Ordering::Relaxed);
            return Ok(());
        }
        self.producer
            .push(LiveMidiEvent {
                row: self.row,
                ..event
            })
            .map_err(|_| {
                self.shared.failure.store(1, Ordering::Release);
                InputRejection::Full
            })
    }
    #[cfg(feature = "native-midi")]
    pub fn receive(&mut self, stamp: u64, bytes: &[u8]) {
        if bytes.len() != 3 || !(0x80..=0x9f).contains(&bytes[0]) {
            self.shared.ignored.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if bytes[1] > 127 || bytes[2] > 127 || !(24..=84).contains(&bytes[1]) {
            self.shared.invalid.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if self.anchor.is_some() && stamp < self.last_stamp {
            self.shared.failure.store(1, Ordering::Release);
            return;
        }
        self.last_stamp = stamp;
        let (source, wall) = *self.anchor.get_or_insert_with(|| {
            (
                stamp,
                self.shared
                    .epoch
                    .elapsed()
                    .as_nanos()
                    .min(u128::from(u64::MAX)) as u64,
            )
        });
        let nanos = wall.saturating_add(stamp.saturating_sub(source).saturating_mul(1000));
        let frame = self.shared.frame_at(nanos).max(self.last_frame);
        // Copy rejection codes keep error reporting off the MIDI callback.
        let _ = self.enqueue(LiveMidiEvent {
            frame,
            row: self.row,
            channel: bytes[0] & 15,
            pitch: bytes[1],
            velocity: if bytes[0] & 0xf0 == 0x80 { 0 } else { bytes[2] },
        });
    }
}
pub(crate) struct PerformanceQueues {
    pub ingress: Option<MidiIngress>,
    pub snapshots: Consumer<PerformanceSnapshot>,
    pub shared: Arc<Shared>,
}
pub(crate) struct PerformanceProcessor {
    events: Consumer<LiveMidiEvent>,
    pending: Option<LiveMidiEvent>,
    snapshots: Producer<PerformanceSnapshot>,
    pub shared: Arc<Shared>,
    pub snapshot: PerformanceSnapshot,
    phase: u128,
    denominator: u128,
    held: [Option<usize>; 2048],
    used: usize,
    budget: usize,
    handled_failure: u8,
}
impl PerformanceProcessor {
    pub fn new(rate: u32) -> (PerformanceQueues, Self) {
        let (producer, events) = RingBuffer::new(MIDI_EVENT_CAPACITY);
        let (snapshots, receiver) = RingBuffer::new(PERFORMANCE_SNAPSHOT_CAPACITY);
        let shared = Arc::new(Shared {
            failure: AtomicU8::new(0),
            received: AtomicU64::new(0),
            ignored: AtomicU64::new(0),
            invalid: AtomicU64::new(0),
            epoch: Instant::now(),
            sequence: AtomicU64::new(0),
            frame: AtomicU64::new(0),
            nanos: AtomicU64::new(0),
            #[cfg(feature = "native-midi")]
            rate,
        });
        (
            PerformanceQueues {
                ingress: Some(MidiIngress {
                    producer,
                    shared: shared.clone(),
                    row: 0,
                    channel: None,
                    last_frame: 0,
                    #[cfg(feature = "native-midi")]
                    anchor: None,
                    #[cfg(feature = "native-midi")]
                    last_stamp: 0,
                }),
                snapshots: receiver,
                shared: shared.clone(),
            },
            Self {
                events,
                pending: None,
                snapshots,
                shared,
                snapshot: PerformanceSnapshot::default(),
                phase: 0,
                denominator: u128::from(rate) * 60 * SCALE,
                held: [None; 2048],
                used: 0,
                budget: 0,
                handled_failure: 0,
            },
        )
    }
    pub fn active_take(&self) -> bool {
        matches!(
            self.snapshot.state,
            TakeState::Recording | TakeState::CountIn
        )
    }
    pub fn control(&mut self, id: u64, control: PerformanceControl) {
        match control {
            PerformanceControl::Monitor { row, channel } => {
                self.snapshot.enabled = true;
                self.snapshot.row = row;
                self.snapshot.channel = channel;
            }
            PerformanceControl::Record {
                bars,
                count_in_bars,
            } => {
                let old = self.snapshot;
                self.snapshot = PerformanceSnapshot {
                    enabled: old.enabled,
                    row: old.row,
                    channel: old.channel,
                    take_id: id,
                    state: if count_in_bars == 0 {
                        TakeState::Recording
                    } else {
                        TakeState::CountIn
                    },
                    bars,
                    count_in_bars,
                    count_in_remaining_ticks: u32::from(count_in_bars) * 384,
                    late_events: old.late_events,
                    voice_rejections: old.voice_rejections,
                    ..PerformanceSnapshot::default()
                };
                self.phase = 0;
                self.used = 0;
                self.held.fill(None);
            }
            PerformanceControl::Finish => self.finish(),
        }
    }
    fn rounded_tick(&self) -> u32 {
        ((self.phase + self.denominator / 2) / self.denominator).min(u128::from(u32::MAX)) as u32
    }
    pub fn remaining_frames(&self, tempo: Tempo) -> u64 {
        if !self.active_take() {
            return u64::MAX;
        }
        let end = u128::from(
            u32::from(self.snapshot.bars) * 384 + u32::from(self.snapshot.count_in_bars) * 384,
        ) * self.denominator;
        let step = (tempo.bpm() * SCALE as f64) as u128 * 96;
        end.saturating_sub(self.phase)
            .div_ceil(step)
            .min(u128::from(u64::MAX)) as u64
    }
    pub fn advance(&mut self, frames: u64, tempo: Tempo, transport: TransportState) {
        if !self.active_take() {
            return;
        }
        if transport != TransportState::Playing {
            self.fail(TakeIssue::TransportChanged);
            return;
        }
        self.phase = self
            .phase
            .saturating_add(u128::from(frames) * (tempo.bpm() * SCALE as f64) as u128 * 96);
        let count = u32::from(self.snapshot.count_in_bars) * 384;
        self.snapshot.count_in_remaining_ticks =
            count.saturating_sub((self.phase / self.denominator).min(u128::from(u32::MAX)) as u32);
        self.snapshot.tick = self
            .rounded_tick()
            .saturating_sub(count)
            .min(u32::from(self.snapshot.bars) * 384);
        if self.phase >= u128::from(count) * self.denominator {
            self.snapshot.state = TakeState::Recording;
        }
        if self.remaining_frames(tempo) == 0 {
            self.finish();
        }
    }
    pub fn note(&mut self, event: LiveMidiEvent) {
        if self.snapshot.state != TakeState::Recording {
            return;
        }
        let key = usize::from(event.channel) * 128 + usize::from(event.pitch);
        let tick = self
            .rounded_tick()
            .saturating_sub(u32::from(self.snapshot.count_in_bars) * 384)
            .min(u32::from(self.snapshot.bars) * 384);
        if event.velocity != 0 {
            if self.held[key].is_some() {
                self.fail(TakeIssue::DuplicateNote);
                return;
            }
            if self.used == 64 {
                self.fail(TakeIssue::Capacity);
                return;
            }
            self.snapshot.notes[self.used] = Some(PerformedNote {
                pitch: event.pitch,
                velocity: event.velocity,
                start: tick,
                length: 0,
            });
            self.held[key] = Some(self.used);
            self.used += 1;
        } else if let Some(id) = self.held[key].take() {
            self.close_note(id, tick);
        }
    }
    fn close_note(&mut self, id: usize, tick: u32) {
        if let Some(n) = &mut self.snapshot.notes[id] {
            let end = tick
                .max(n.start.saturating_add(1))
                .min(u32::from(self.snapshot.bars) * 384);
            if end <= n.start {
                self.fail(TakeIssue::Capacity);
            } else {
                n.length = end - n.start;
            }
        }
    }
    pub fn finish(&mut self) {
        if !self.active_take() {
            return;
        }
        if self.snapshot.state == TakeState::CountIn || self.used == 0 {
            self.fail(TakeIssue::NoNotes);
            return;
        }
        let tick = self.snapshot.tick;
        for key in 0..2048 {
            if let Some(id) = self.held[key].take() {
                self.close_note(id, tick);
                self.snapshot.closed_held = self.snapshot.closed_held.saturating_add(1);
            }
        }
        if self.snapshot.state != TakeState::Failed {
            self.snapshot.state = TakeState::Ready;
        }
    }
    pub fn fail(&mut self, issue: TakeIssue) {
        if self.active_take() {
            self.snapshot.state = TakeState::Failed;
            self.snapshot.issue = Some(issue);
            self.held.fill(None);
        }
    }
    pub fn begin(&mut self, frame: u64) -> bool {
        self.budget = MIDI_CALLBACK_BUDGET;
        if self.snapshot.enabled {
            self.shared.publish_clock(frame);
        }
        let failure = self.shared.failure.load(Ordering::Acquire);
        if failure != 0 && failure != self.handled_failure {
            self.handled_failure = failure;
            self.snapshot.enabled = false;
            self.fail(if failure == 2 {
                TakeIssue::Disconnected
            } else {
                TakeIssue::InputOverflow
            });
            self.pending = None;
            for _ in 0..MIDI_EVENT_CAPACITY {
                if self.events.pop().is_err() {
                    break;
                }
            }
            return true;
        }
        false
    }
    pub fn peek(&mut self) -> Option<LiveMidiEvent> {
        if !self.snapshot.enabled || self.budget == 0 {
            return None;
        }
        if self.pending.is_none() {
            self.pending = self.events.pop().ok();
        }
        self.pending
    }
    pub fn pop(&mut self, now: u64) -> Option<LiveMidiEvent> {
        let e = self.pending.take()?;
        self.budget -= 1;
        if e.frame < now {
            self.snapshot.late_events = self.snapshot.late_events.saturating_add(1);
        }
        self.note(e);
        Some(e)
    }
    pub fn publish(&mut self) {
        let _ = self.snapshots.push(self.snapshot);
    }
}

#[cfg(feature = "native-midi")]
pub(crate) mod native {
    use super::*;
    pub fn ports() -> Result<Vec<MidiPort>> {
        let input = midir::MidiInput::new("AudioMOTORR input discovery")
            .map_err(|e| invalid(e.to_string()))?;
        input
            .ports()
            .iter()
            .map(|p| {
                Ok(MidiPort {
                    id: p.id(),
                    name: input.port_name(p).map_err(|e| invalid(e.to_string()))?,
                })
            })
            .collect()
    }
    pub fn connect(
        id: &str,
        ingress: MidiIngress,
    ) -> Result<midir::MidiInputConnection<MidiIngress>> {
        let mut input =
            midir::MidiInput::new("AudioMOTORR input").map_err(|e| invalid(e.to_string()))?;
        input.ignore(midir::Ignore::None);
        let port = input
            .find_port_by_id(id)
            .ok_or_else(|| AudioError::new(ErrorCode::DeviceAbsent, "MIDI input port is absent"))?;
        input
            .connect(
                &port,
                "AudioMOTORR piano",
                |stamp, bytes, data| data.receive(stamp, bytes),
                ingress,
            )
            .map_err(|e| invalid(e.to_string()))
    }
}

#[cfg(all(test, feature = "native-midi"))]
mod input_tests {
    use super::*;
    #[cfg(feature = "rt-diagnostics")]
    #[test]
    fn midi_input_callback_does_not_allocate_or_free_on_full_failed_or_invalid_input() {
        let (mut q, _processor) = PerformanceProcessor::new(8000);
        let mut input = q.ingress.take().unwrap();
        let sysex = [0xf0; 256];
        let info = allocation_counter::measure(|| {
            for stamp in 1..=MIDI_EVENT_CAPACITY as u64 + 1 {
                input.receive(stamp, &[0x90, 60, 100]);
            }
            for stamp in 1000..1064 {
                input.receive(stamp, &[0x80, 60, 0]);
            }
            input.receive(1064, &sysex);
            input.receive(1065, &[0x90, 255, 100]);
            input.receive(0, &[0x90, 60, 100]);
        });
        assert_eq!(
            (
                info.count_total,
                info.bytes_total,
                info.count_current,
                info.bytes_current
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(q.shared.failure.load(Ordering::Acquire), 1);
        assert_eq!(q.shared.invalid.load(Ordering::Relaxed), 1);
        assert_eq!(q.shared.ignored.load(Ordering::Relaxed), 1);
    }
    #[test]
    fn timestamped_midi_messages_filter_channels_and_normalize_velocity_zero_without_copying_sysex()
    {
        let (mut q, mut rt) = PerformanceProcessor::new(8000);
        let mut input = q.ingress.take().unwrap();
        input.configure(3, Some(1));
        rt.control(
            1,
            PerformanceControl::Monitor {
                row: 3,
                channel: Some(1),
            },
        );
        rt.begin(0);
        input.receive(1000, &[0x91, 60, 100]);
        input.receive(2000, &[0x91, 60, 0]);
        input.receive(3000, &[0x90, 64, 100]);
        input.receive(4000, &[0xb1, 64, 127]);
        input.receive(5000, &[0x91, 1, 100]);
        assert_eq!(q.shared.received.load(Ordering::Relaxed), 3);
        assert_eq!(q.shared.ignored.load(Ordering::Relaxed), 2);
        assert_eq!(q.shared.invalid.load(Ordering::Relaxed), 1);
        let first = rt.peek().unwrap();
        assert_eq!(
            (first.row, first.channel, first.pitch, first.velocity),
            (3, 1, 60, 100)
        );
        rt.pop(first.frame);
        let off = rt.peek().unwrap();
        assert_eq!(off.velocity, 0);
        assert!(off.frame >= first.frame);
        input.receive(1, &[0x81, 60, 0]);
        assert_eq!(q.shared.failure.load(Ordering::Acquire), 1);
        assert!(rt.begin(off.frame));
        assert!(!rt.snapshot.enabled);
    }
}
