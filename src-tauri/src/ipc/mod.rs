mod arrangement_dto;
mod automation_dto;
pub mod commands;
pub mod dto;
mod launcher_dto;
mod midi_dto;
mod midi_export_dto;
mod navigation_dto;
mod piano_dto;
mod project_dto;
mod recording_commands;
mod recording_dto;
pub mod state;

mod command_names;
pub use command_names::COMMANDS;

pub fn configure<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
    state: std::sync::Arc<state::DesktopState>,
) -> tauri::Builder<R> {
    builder
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            recording_commands::list_midi_inputs,
            recording_commands::list_audio_inputs,
            recording_commands::get_recording_status,
            recording_commands::midi_monitor_open,
            recording_commands::midi_take_start,
            recording_commands::midi_take_finish,
            recording_commands::midi_take_discard,
            recording_commands::midi_take_apply,
            recording_commands::audio_capture_start,
            recording_commands::audio_capture_finish,
            recording_commands::audio_capture_cancel,
            recording_commands::audio_capture_prepare,
            commands::midi_export_preview,
            commands::midi_export,
            commands::midi_preview,
            commands::midi_import,
            commands::navigation_edit,
            commands::transport_seek,
            commands::get_app_info,
            commands::automation_edit,
            commands::piano_edit,
            commands::initialize_piano_roll,
            commands::arrangement_edit,
            commands::get_launcher_settings,
            commands::get_launcher_status,
            commands::launcher_edit,
            commands::launcher_launch,
            commands::launcher_replace_and_launch_clip,
            commands::project_set_playback_mode,
            commands::project_set_tempo,
            commands::initialize_project_sampler,
            commands::get_project_summary,
            commands::get_project_document,
            commands::save_project,
            commands::open_project,
            commands::prepare_project_samples,
            commands::export_project_beat,
            commands::list_output_devices,
            commands::initialize_audio,
            commands::shutdown_audio,
            commands::get_engine_snapshot,
            commands::transport_play,
            commands::transport_pause,
            commands::transport_stop,
            commands::transport_set_tempo,
            commands::signal_set_gain,
            commands::prepare_samples,
            commands::get_sample_preparation,
            commands::cancel_sample_preparation,
            commands::initialize_sampler,
            commands::trigger_sample,
            commands::get_mixer_settings,
            commands::mixer_set_channel,
            commands::mixer_set_route,
            commands::initialize_mixed_sampler,
            commands::get_pattern,
            commands::sequencer_set_pattern,
            commands::sequencer_set_step,
            commands::sequencer_set_row_slot,
            commands::initialize_sequenced_sampler,
        ])
}
