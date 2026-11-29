use super::dto::PianoNoteDto;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiInputPortDto {
    pub id: String,
    pub name: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MidiTakeStateDto {
    Idle,
    CountIn,
    Recording,
    Ready,
    Failed,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiTakeDto {
    pub id: String,
    pub state: MidiTakeStateDto,
    pub issue: Option<String>,
    pub tick: u32,
    pub bars: u16,
    pub count_in_bars: u8,
    pub count_in_remaining_ticks: u32,
    pub closed_held: u16,
    pub notes: Vec<PianoNoteDto>,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiMonitoringDto {
    pub connected: bool,
    pub enabled: bool,
    pub input_id: Option<String>,
    pub row: u8,
    pub channel: Option<u8>,
    pub received: String,
    pub ignored: String,
    pub invalid: String,
    pub input_failure: Option<String>,
    pub late_events: String,
    pub voice_rejections: String,
    pub take: MidiTakeDto,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AudioCaptureStateDto {
    Idle,
    Recording,
    Ready,
    Cancelled,
    Failed,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AudioCaptureDto {
    pub state: AudioCaptureStateDto,
    pub path: Option<String>,
    pub input_id: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
    pub max_frames: String,
    pub frames: String,
    pub peak: f32,
    pub dropped_samples: String,
    pub capture_latency_us: Option<String>,
    pub error: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecordingStatusDto {
    pub midi: MidiMonitoringDto,
    pub audio: AudioCaptureDto,
    pub pending_take_id: Option<String>,
}
impl From<daw_app::recording::CaptureStatus> for AudioCaptureDto {
    fn from(s: daw_app::recording::CaptureStatus) -> Self {
        use daw_app::recording::CaptureState as S;
        Self {
            state: match s.state {
                S::Idle => AudioCaptureStateDto::Idle,
                S::Recording => AudioCaptureStateDto::Recording,
                S::Ready => AudioCaptureStateDto::Ready,
                S::Cancelled => AudioCaptureStateDto::Cancelled,
                S::Failed => AudioCaptureStateDto::Failed,
            },
            path: s.path,
            input_id: s.device_id,
            sample_rate: s.sample_rate,
            channels: s.channels,
            max_frames: s.max_frames.to_string(),
            frames: s.frames.to_string(),
            peak: s.peak,
            dropped_samples: s.dropped_samples.to_string(),
            capture_latency_us: s.capture_latency_us.map(|n| n.to_string()),
            error: s.error,
        }
    }
}
impl From<daw_app::recording::RecordingStatus> for RecordingStatusDto {
    fn from(s: daw_app::recording::RecordingStatus) -> Self {
        use daw_app::recording::TakeState as T;
        let p = s.midi.snapshot;
        Self {
            audio: s.audio.into(),
            pending_take_id: s.pending_take_id.map(|n| n.to_string()),
            midi: MidiMonitoringDto {
                connected: s.midi.connected,
                enabled: p.enabled,
                input_id: s.midi.input_id,
                row: p.row,
                channel: p.channel.map(|c| c + 1),
                received: s.midi.received.to_string(),
                ignored: s.midi.ignored.to_string(),
                invalid: s.midi.invalid.to_string(),
                input_failure: match s.midi.input_failure {
                    0 => None,
                    1 => Some(
                        "MIDI input overflow or invalid timestamp; close and reopen monitoring"
                            .into(),
                    ),
                    _ => Some("MIDI input disconnected; close and reopen monitoring".into()),
                },
                late_events: p.late_events.to_string(),
                voice_rejections: p.voice_rejections.to_string(),
                take: MidiTakeDto {
                    id: p.take_id.to_string(),
                    state: match p.state {
                        T::Idle => MidiTakeStateDto::Idle,
                        T::CountIn => MidiTakeStateDto::CountIn,
                        T::Recording => MidiTakeStateDto::Recording,
                        T::Ready => MidiTakeStateDto::Ready,
                        T::Failed => MidiTakeStateDto::Failed,
                    },
                    issue: p.issue.map(|e| format!("MIDI take rejected: {e:?}")),
                    tick: p.tick,
                    bars: p.bars,
                    count_in_bars: p.count_in_bars,
                    count_in_remaining_ticks: p.count_in_remaining_ticks,
                    closed_held: p.closed_held,
                    notes: p
                        .notes
                        .into_iter()
                        .flatten()
                        .filter(|n| n.length > 0)
                        .map(|n| PianoNoteDto {
                            pitch: n.pitch,
                            velocity: n.velocity,
                            start: n.start,
                            length: n.length,
                        })
                        .collect(),
                },
            },
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MidiMonitorRequestDto {
    pub input_id: String,
    pub output_id: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
    pub row: u8,
    pub channel: Option<u8>,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MidiTakeStartDto {
    pub count_in_bars: u8,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MidiTakeApplyDto {
    pub take_id: String,
    pub quantize_ticks: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AudioCaptureRequestDto {
    pub input_id: String,
    pub path: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub seconds: u8,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CapturePrepareRequestDto {
    pub slot: u8,
}
