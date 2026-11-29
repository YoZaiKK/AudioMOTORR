import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  MidiInputPortDto,
  RecordingStatusDto,
  MidiMonitorRequestDto,
  MidiTakeApplyDto,
  AudioCaptureRequestDto,
  AudioCaptureDto,
  ApiError,
  AppInfoDto,
  ProjectSummaryDto,
  OutputDeviceDto,
  ServiceSnapshotDto,
  CommandAcceptedDto,
  PreparationSnapshotDto,
  SampleFileDto,
  MixerSettingsDto,
  MixerEditDto,
  PatternDto,
  PatternEditDto,
  ProjectDocumentDto,
  BeatExportRequestDto,
  BeatExportDto,
  AutomationEditDto,
  LoopSettingsDto,
  PianoEditDto,
  MidiPreviewDto,
  MidiImportDto,
  MidiExportPreviewDto,
  MidiExportReportDto,
  MidiExportRequestDto,
  ArrangementEditDto,
  LauncherSettingsDto,
  LauncherStatusDto,
  LauncherEditDto,
  LauncherTargetDto,
  LauncherLaunchDto,
  PlaybackModeDto,
  ClipDto,
  TempoEditDto,
} from "./generated/api";

export function apiError(error: unknown): ApiError {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    "message" in error
  )
    return error as ApiError;
  return {
    code: "ipcError",
    message: error instanceof Error ? error.message : String(error),
    details: null,
  };
}
async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!isTauri())
    throw {
      code: "nativeAudioDisabled",
      message: "Requiere la aplicación de escritorio",
      details: null,
    } satisfies ApiError;
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw apiError(error);
  }
}
export const desktopClient = {
  midiInputs: () => call<MidiInputPortDto[]>("list_midi_inputs"),
  audioInputs: () => call<OutputDeviceDto[]>("list_audio_inputs"),
  recordingStatus: () => call<RecordingStatusDto>("get_recording_status"),
  openMidiMonitor: (request: MidiMonitorRequestDto) =>
    call<ServiceSnapshotDto>("midi_monitor_open", { request }),
  startMidiTake: (countInBars: number) =>
    call<CommandAcceptedDto>("midi_take_start", { request: { countInBars } }),
  finishMidiTake: () => call<CommandAcceptedDto>("midi_take_finish"),
  discardMidiTake: () => call<RecordingStatusDto>("midi_take_discard"),
  applyMidiTake: (request: MidiTakeApplyDto) =>
    call<ProjectDocumentDto>("midi_take_apply", { request }),
  startAudioCapture: (request: AudioCaptureRequestDto) =>
    call<AudioCaptureDto>("audio_capture_start", { request }),
  finishAudioCapture: () => call<AudioCaptureDto>("audio_capture_finish"),
  cancelAudioCapture: () => call<AudioCaptureDto>("audio_capture_cancel"),
  prepareCapturedSample: (slot: number) =>
    call<PreparationSnapshotDto>("audio_capture_prepare", {
      request: { slot },
    }),
  available: isTauri,
  appInfo: () => call<AppInfoDto>("get_app_info"),
  project: () => call<ProjectSummaryDto>("get_project_summary"),
  document: () => call<ProjectDocumentDto>("get_project_document"),
  midiExportPreview: () => call<MidiExportPreviewDto>("midi_export_preview"),
  midiExport: (request: MidiExportRequestDto) =>
    call<MidiExportReportDto>("midi_export", { request }),
  midiPreview: (path: string) => call<MidiPreviewDto>("midi_preview", { path }),
  midiImport: (request: MidiImportDto) =>
    call<ProjectDocumentDto>("midi_import", { request }),
  navigationEdit: (request: LoopSettingsDto) =>
    call<ProjectDocumentDto>("navigation_edit", { request }),
  seek: (tick: number) =>
    call<CommandAcceptedDto>("transport_seek", { request: { tick } }),
  automationEdit: (request: AutomationEditDto) =>
    call<ProjectDocumentDto>("automation_edit", { request }),
  pianoEdit: (request: PianoEditDto) =>
    call<ProjectDocumentDto>("piano_edit", { request }),
  initializePiano: (
    deviceId: string | null,
    sampleRate: number,
    channels: number,
  ) =>
    call<ServiceSnapshotDto>("initialize_piano_roll", {
      deviceId,
      sampleRate,
      channels,
    }),
  arrangementEdit: (request: ArrangementEditDto) =>
    call<ProjectDocumentDto>("arrangement_edit", { request }),
  launcherSettings: () => call<LauncherSettingsDto>("get_launcher_settings"),
  launcherStatus: () => call<LauncherStatusDto>("get_launcher_status"),
  launcherEdit: (request: LauncherEditDto) =>
    call<LauncherSettingsDto>("launcher_edit", { request }),
  launcherLaunch: (target: LauncherTargetDto) =>
    call<LauncherLaunchDto>("launcher_launch", { target }),
  launcherReplaceAndLaunch: (row: number, slot: number, clip: ClipDto) =>
    call<LauncherLaunchDto>("launcher_replace_and_launch_clip", {
      row,
      slot,
      clip,
    }),
  playbackMode: (mode: PlaybackModeDto) =>
    call<LauncherSettingsDto>("project_set_playback_mode", { mode }),
  projectTempo: (bpm: number) =>
    call<TempoEditDto>("project_set_tempo", { bpm }),
  initializeProjectSampler: (preparationId: string, deviceId: string | null) =>
    call<ServiceSnapshotDto>("initialize_project_sampler", {
      preparationId,
      deviceId,
    }),
  saveProject: (path: string, overwrite: boolean, title: string) =>
    call<ProjectDocumentDto>("save_project", { path, overwrite, title }),
  openProject: (path: string) =>
    call<ProjectDocumentDto>("open_project", { path }),
  prepareProjectSamples: (sampleRate: number, channels: number) =>
    call<PreparationSnapshotDto>("prepare_project_samples", {
      sampleRate,
      channels,
    }),
  exportBeat: (request: BeatExportRequestDto) =>
    call<BeatExportDto>("export_project_beat", { request }),
  mixer: () => call<MixerSettingsDto>("get_mixer_settings"),
  pattern: () => call<PatternDto>("get_pattern"),
  setPattern: (pattern: PatternDto) =>
    call<PatternEditDto>("sequencer_set_pattern", { pattern }),
  patternStep: (row: number, step: number, enabled: boolean) =>
    call<PatternEditDto>("sequencer_set_step", { row, step, enabled }),
  patternRowSlot: (row: number, slot: number) =>
    call<PatternEditDto>("sequencer_set_row_slot", { row, slot }),
  mixerChannel: (channel: number, gain: number, pan: number, muted: boolean) =>
    call<MixerEditDto>("mixer_set_channel", { channel, gain, pan, muted }),
  mixerRoute: (slot: number, channel: number) =>
    call<MixerEditDto>("mixer_set_route", { slot, channel }),
  devices: () => call<OutputDeviceDto[]>("list_output_devices"),
  initialize: (
    deviceId: string | null,
    sineFrequencyHz: number | null = null,
  ) =>
    call<ServiceSnapshotDto>("initialize_audio", { deviceId, sineFrequencyHz }),
  shutdown: () => call<void>("shutdown_audio"),
  snapshot: () => call<ServiceSnapshotDto>("get_engine_snapshot"),
  play: () => call<CommandAcceptedDto>("transport_play"),
  pause: () => call<CommandAcceptedDto>("transport_pause"),
  stop: () => call<CommandAcceptedDto>("transport_stop"),
  tempo: (bpm: number) =>
    call<CommandAcceptedDto>("transport_set_tempo", { bpm }),
  gain: (gain: number) => call<CommandAcceptedDto>("signal_set_gain", { gain }),
  prepareSamples: (
    sampleRate: number,
    channels: number,
    files: SampleFileDto[],
  ) =>
    call<PreparationSnapshotDto>("prepare_samples", {
      sampleRate,
      channels,
      files,
    }),
  preparation: () => call<PreparationSnapshotDto>("get_sample_preparation"),
  cancelPreparation: (preparationId: string) =>
    call<PreparationSnapshotDto>("cancel_sample_preparation", {
      preparationId,
    }),
  initializeSampler: (preparationId: string, deviceId: string | null) =>
    call<ServiceSnapshotDto>("initialize_sampler", { preparationId, deviceId }),
  initializeMixedSampler: (preparationId: string, deviceId: string | null) =>
    call<ServiceSnapshotDto>("initialize_mixed_sampler", {
      preparationId,
      deviceId,
    }),
  initializeSequencedSampler: (
    preparationId: string,
    deviceId: string | null,
  ) =>
    call<ServiceSnapshotDto>("initialize_sequenced_sampler", {
      preparationId,
      deviceId,
    }),
  triggerSample: (slot: number, gain: number) =>
    call<CommandAcceptedDto>("trigger_sample", { slot, gain }),
  async snapshots(callback: (snapshot: ServiceSnapshotDto) => void) {
    if (!isTauri())
      throw {
        code: "nativeAudioDisabled",
        message: "Requiere Tauri para eventos",
        details: null,
      } satisfies ApiError;
    try {
      return await listen<ServiceSnapshotDto>("engine-snapshot", (event) =>
        callback(event.payload),
      );
    } catch (error) {
      throw apiError(error);
    }
  },
};
