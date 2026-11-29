use super::{dto::*, state::DesktopState};
use daw_app::recording::{CaptureOptions, PerformanceOpen};
use daw_app::{AudioError, Backend, EngineConfig, ErrorCode};
use std::sync::Arc;
use tauri::State;
fn invalid(s: impl Into<String>) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, s)
}
#[tauri::command]
pub async fn list_midi_inputs(
    state: State<'_, Arc<DesktopState>>,
) -> Result<Vec<MidiInputPortDto>, ApiError> {
    super::commands::with_app(state, |app| {
        app.list_midi_inputs().map(|p| {
            p.into_iter()
                .map(|p| MidiInputPortDto {
                    id: p.id,
                    name: p.name,
                })
                .collect()
        })
    })
    .await
}
#[tauri::command]
pub async fn list_audio_inputs(
    state: State<'_, Arc<DesktopState>>,
) -> Result<Vec<OutputDeviceDto>, ApiError> {
    super::commands::with_app(state, |app| {
        app.list_audio_inputs()
            .map(|p| p.into_iter().map(Into::into).collect())
    })
    .await
}
#[tauri::command]
pub async fn get_recording_status(
    state: State<'_, Arc<DesktopState>>,
) -> Result<RecordingStatusDto, ApiError> {
    super::commands::with_app(state, |app| app.recording_status().map(Into::into)).await
}
#[tauri::command]
pub async fn midi_monitor_open(
    state: State<'_, Arc<DesktopState>>,
    request: MidiMonitorRequestDto,
) -> Result<ServiceSnapshotDto, ApiError> {
    super::commands::with_app(state, move |app| {
        let channel = request
            .channel
            .map(|c| {
                c.checked_sub(1)
                    .filter(|v| *v < 16)
                    .ok_or_else(|| invalid("MIDI channel must be 1..16 or all"))
            })
            .transpose()?;
        let config = EngineConfig::new(request.sample_rate, request.channels)
            .map_err(|e| invalid(e.to_string()))?;
        app.open_midi_monitor(PerformanceOpen {
            backend: Backend::Native,
            input_id: Some(request.input_id),
            output_id: request.output_id,
            config,
            tempo: app.get_project_summary().tempo,
            mixer: app.get_mixer_settings(),
            row: request.row,
            channel,
        })
        .map(Into::into)
    })
    .await
}
#[tauri::command]
pub async fn midi_take_start(
    state: State<'_, Arc<DesktopState>>,
    request: MidiTakeStartDto,
) -> Result<CommandAcceptedDto, ApiError> {
    super::commands::with_app(state, move |app| {
        app.start_midi_take(request.count_in_bars).map(Into::into)
    })
    .await
}
#[tauri::command]
pub async fn midi_take_finish(
    state: State<'_, Arc<DesktopState>>,
) -> Result<CommandAcceptedDto, ApiError> {
    super::commands::with_app(state, |app| app.finish_midi_take().map(Into::into)).await
}
#[tauri::command]
pub async fn midi_take_discard(
    state: State<'_, Arc<DesktopState>>,
) -> Result<RecordingStatusDto, ApiError> {
    super::commands::with_app(state, |app| {
        app.discard_midi_take()?;
        app.recording_status().map(Into::into)
    })
    .await
}
#[tauri::command]
pub async fn midi_take_apply(
    state: State<'_, Arc<DesktopState>>,
    request: MidiTakeApplyDto,
) -> Result<ProjectDocumentDto, ApiError> {
    super::commands::with_app(state, move |app| {
        let id = request
            .take_id
            .parse::<u64>()
            .map_err(|_| invalid("Invalid MIDI take identity"))?;
        if id.to_string() != request.take_id {
            return Err(invalid("Invalid MIDI take identity"));
        }
        app.apply_midi_take(id, request.quantize_ticks)
            .map(Into::into)
    })
    .await
}
#[tauri::command]
pub async fn audio_capture_start(
    state: State<'_, Arc<DesktopState>>,
    request: AudioCaptureRequestDto,
) -> Result<AudioCaptureDto, ApiError> {
    super::commands::with_app(state, move |app| {
        if request.seconds == 0 || request.seconds > 10 {
            return Err(invalid("Audio take duration must be 1..10 seconds"));
        }
        app.start_audio_capture(CaptureOptions {
            backend: Backend::Native,
            device_id: Some(request.input_id),
            path: request.path.into(),
            sample_rate: request.sample_rate,
            channels: request.channels,
            max_frames: u64::from(request.sample_rate) * u64::from(request.seconds),
        })
        .map(Into::into)
    })
    .await
}
#[tauri::command]
pub async fn audio_capture_finish(
    state: State<'_, Arc<DesktopState>>,
) -> Result<AudioCaptureDto, ApiError> {
    super::commands::with_app(state, |app| app.finish_audio_capture().map(Into::into)).await
}
#[tauri::command]
pub async fn audio_capture_cancel(
    state: State<'_, Arc<DesktopState>>,
) -> Result<AudioCaptureDto, ApiError> {
    super::commands::with_app(state, |app| Ok(app.cancel_audio_capture().into())).await
}
#[tauri::command]
pub async fn audio_capture_prepare(
    state: State<'_, Arc<DesktopState>>,
    request: CapturePrepareRequestDto,
) -> Result<PreparationSnapshotDto, ApiError> {
    super::commands::with_app(state, move |app| {
        app.prepare_captured_sample(usize::from(request.slot))
            .map(Into::into)
    })
    .await
}
