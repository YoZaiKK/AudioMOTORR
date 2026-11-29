import { afterEach, expect, it, vi } from "vitest";
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { RecordingPanel } from "./RecordingPanel";
import type { DawSession } from "./useDawSession";
import type { RecordingStatusDto } from "../../shared/api/generated/api";
afterEach(cleanup);
function status(): RecordingStatusDto {
  return {
    pendingTakeId: null,
    midi: {
      connected: false,
      enabled: false,
      inputId: null,
      row: 2,
      channel: null,
      received: "0",
      ignored: "0",
      invalid: "0",
      inputFailure: null,
      lateEvents: "0",
      voiceRejections: "0",
      take: {
        id: "0",
        state: "idle",
        issue: null,
        tick: 0,
        bars: 4,
        countInBars: 0,
        countInRemainingTicks: 0,
        closedHeld: 0,
        notes: [],
      },
    },
    audio: {
      state: "idle",
      path: null,
      inputId: null,
      sampleRate: 0,
      channels: 0,
      maxFrames: "0",
      frames: "0",
      peak: 0,
      droppedSamples: "0",
      captureLatencyUs: null,
      error: null,
    },
  };
}
function fixture(s = status()): DawSession {
  return {
    native: true,
    connected: true,
    busy: false,
    snapshot: { state: "uninitialized" },
    launcherSettings: { mode: "pianoRoll" },
    document: { pianoRoll: { bars: 4 } },
    preparation: null,
    recording: s,
    devices: [],
    midiInputs: [{ id: "midi1", name: "Keys" }],
    audioInputs: [
      { id: "audio1", name: "Input", isDefault: true, configs: [] },
    ],
    inputsLoaded: true,
    refreshInputs: vi.fn(),
    refreshRecording: vi.fn(),
    openMidiMonitor: vi.fn(),
    closeMidiMonitor: vi.fn(),
    startMidiTake: vi.fn(),
    finishMidiTake: vi.fn(),
    discardMidiTake: vi.fn(),
    applyMidiTake: vi.fn(),
    startAudioCapture: vi.fn(),
    finishAudioCapture: vi.fn(),
    cancelAudioCapture: vi.fn(),
    prepareCapturedSample: vi.fn(),
  } as unknown as DawSession;
}
const disabled = (name: string) =>
  (screen.getByText(name) as HTMLButtonElement).disabled;
it("only opens an explicitly selected MIDI input with a row/channel and Piano roll mode", () => {
  const s = fixture();
  const view = render(<RecordingPanel session={s} />);
  expect(disabled("Abrir MIDI y monitorizar")).toBe(true);
  fireEvent.change(screen.getByLabelText("Puerto MIDI de entrada"), {
    target: { value: "midi1" },
  });
  fireEvent.change(screen.getByLabelText("Pista de la toma MIDI"), {
    target: { value: "2" },
  });
  fireEvent.change(screen.getByLabelText("Canal MIDI"), {
    target: { value: "16" },
  });
  fireEvent.click(screen.getByText("Abrir MIDI y monitorizar"));
  expect(s.openMidiMonitor).toHaveBeenCalledWith({
    inputId: "midi1",
    outputId: null,
    sampleRate: 48000,
    channels: 2,
    row: 2,
    channel: 16,
  });
  view.rerender(
    <RecordingPanel
      session={{
        ...s,
        launcherSettings: { ...s.launcherSettings!, mode: "pattern" },
      }}
    />,
  );
  expect(disabled("Abrir MIDI y monitorizar")).toBe(true);
});
it("records and finishes a take without applying it and preserves decimal identity on explicit apply", () => {
  const r = status();
  r.midi.connected = true;
  r.midi.enabled = true;
  const s = fixture(r);
  const view = render(
    <RecordingPanel
      session={{ ...s, snapshot: { ...s.snapshot!, state: "ready" } }}
    />,
  );
  fireEvent.change(screen.getByLabelText("Compases de conteo previo"), {
    target: { value: "1" },
  });
  fireEvent.click(screen.getByText("Grabar toma MIDI"));
  expect(s.startMidiTake).toHaveBeenCalledWith(1);
  expect(s.applyMidiTake).not.toHaveBeenCalled();
  r.pendingTakeId = "9007199254740993";
  r.midi.take = { ...r.midi.take, id: r.pendingTakeId, state: "recording" };
  view.rerender(
    <RecordingPanel
      session={{
        ...s,
        recording: r,
        snapshot: { ...s.snapshot!, state: "ready" },
      }}
    />,
  );
  expect(disabled("Grabar toma MIDI")).toBe(true);
  expect(disabled("Descartar toma MIDI")).toBe(true);
  fireEvent.click(screen.getByText("Finalizar toma MIDI"));
  expect(s.finishMidiTake).toHaveBeenCalled();
  r.midi.take = {
    ...r.midi.take,
    state: "ready",
    notes: [{ pitch: 60, velocity: 100, start: 0, length: 96 }],
  };
  view.rerender(
    <RecordingPanel
      session={{
        ...s,
        recording: r,
        snapshot: { ...s.snapshot!, state: "ready" },
      }}
    />,
  );
  expect(disabled("Aceptar toma MIDI en su pista")).toBe(true);
  r.midi.connected = false;
  view.rerender(<RecordingPanel session={{ ...s, recording: r }} />);
  fireEvent.change(screen.getByLabelText("Cuantización al aceptar"), {
    target: { value: "24" },
  });
  fireEvent.click(screen.getByText("Aceptar toma MIDI en su pista"));
  expect(s.applyMidiTake).toHaveBeenCalledWith({
    takeId: "9007199254740993",
    quantizeTicks: 24,
  });
  expect(screen.getByRole("img")).toBeTruthy();
});
it("blocks stale/failed MIDI take application and offers explicit discard", () => {
  const r = status();
  r.pendingTakeId = "3";
  r.midi.take = { ...r.midi.take, id: "2", state: "ready" };
  const s = fixture(r);
  const view = render(<RecordingPanel session={s} />);
  expect(disabled("Aceptar toma MIDI en su pista")).toBe(true);
  r.midi.take = {
    ...r.midi.take,
    id: "3",
    state: "failed",
    issue: "Input overflow",
  };
  view.rerender(<RecordingPanel session={{ ...s, recording: r }} />);
  expect(disabled("Aceptar toma MIDI en su pista")).toBe(true);
  expect(screen.getByRole("alert").textContent).toContain("overflow");
  fireEvent.click(screen.getByText("Descartar toma MIDI"));
  expect(s.discardMidiTake).toHaveBeenCalled();
});
it("waits for the requested take identity before showing its preview or allowing discard", () => {
  const r = status();
  r.pendingTakeId = "3";
  r.midi.connected = true;
  r.midi.take = {
    ...r.midi.take,
    id: "2",
    state: "ready",
    notes: [{ pitch: 60, velocity: 100, start: 0, length: 96 }],
  };
  const s = fixture(r);
  const view = render(<RecordingPanel session={s} />);
  expect(screen.getByText(/esperando confirmación del motor/)).toBeTruthy();
  expect(screen.queryByRole("img")).toBeNull();
  expect(disabled("Descartar toma MIDI")).toBe(true);
  expect(disabled("Aceptar toma MIDI en su pista")).toBe(true);
  r.midi.take = { ...r.midi.take, id: "3", state: "recording", notes: [] };
  view.rerender(<RecordingPanel session={{ ...s, recording: r }} />);
  expect(screen.queryByText(/esperando confirmación del motor/)).toBeNull();
  expect(screen.getByText(/Grabando MIDI/)).toBeTruthy();
  expect(disabled("Descartar toma MIDI")).toBe(true);
  r.midi.connected = false;
  r.midi.take = { ...r.midi.take, id: "0", state: "idle" };
  view.rerender(<RecordingPanel session={{ ...s, recording: r }} />);
  expect(disabled("Descartar toma MIDI")).toBe(false);
});
it("requires input/path/finite limits for capture and keeps sample preparation explicit", () => {
  const s = fixture();
  const view = render(<RecordingPanel session={s} />);
  expect(disabled("Grabar entrada a WAV")).toBe(true);
  fireEvent.change(screen.getByLabelText("Entrada de audio"), {
    target: { value: "audio1" },
  });
  fireEvent.change(screen.getByLabelText("Archivo WAV de captura"), {
    target: { value: "C:/takes/new.wav" },
  });
  fireEvent.click(screen.getByText("Grabar entrada a WAV"));
  expect(s.startAudioCapture).toHaveBeenCalledWith({
    inputId: "audio1",
    path: "C:/takes/new.wav",
    sampleRate: 48000,
    channels: 1,
    seconds: 3,
  });
  expect(s.prepareCapturedSample).not.toHaveBeenCalled();
  fireEvent.change(screen.getByLabelText("Frecuencia de captura"), {
    target: { value: "192000" },
  });
  fireEvent.change(screen.getByLabelText("Segundos de captura"), {
    target: { value: "6" },
  });
  expect(disabled("Grabar entrada a WAV")).toBe(true);
  fireEvent.change(screen.getByLabelText("Segundos de captura"), {
    target: { value: "5" },
  });
  expect(disabled("Grabar entrada a WAV")).toBe(false);
  const r = status();
  r.audio = {
    ...r.audio,
    state: "ready",
    path: "C:/takes/new.wav",
    frames: "144000",
    maxFrames: "144000",
  };
  view.rerender(<RecordingPanel session={{ ...s, recording: r }} />);
  fireEvent.change(screen.getByLabelText("Slot para el WAV capturado"), {
    target: { value: "15" },
  });
  fireEvent.click(screen.getByText("Preparar WAV capturado en sampler"));
  expect(s.prepareCapturedSample).toHaveBeenCalledWith(15);
  view.rerender(
    <RecordingPanel
      session={{
        ...s,
        recording: r,
        snapshot: { ...s.snapshot!, state: "ready" },
      }}
    />,
  );
  expect(disabled("Preparar WAV capturado en sampler")).toBe(true);
});
it("shows capture errors and distinguishes finalizing from cancelling new output", () => {
  const r = status();
  r.audio = {
    ...r.audio,
    state: "recording",
    path: "new.wav",
    frames: "100",
    maxFrames: "24000",
  };
  const s = fixture(r);
  const view = render(<RecordingPanel session={s} />);
  expect(disabled("Grabar entrada a WAV")).toBe(true);
  fireEvent.click(screen.getByText("Finalizar captura WAV"));
  expect(s.finishAudioCapture).toHaveBeenCalled();
  fireEvent.click(
    screen.getByText("Cancelar captura y eliminar archivo nuevo"),
  );
  expect(s.cancelAudioCapture).toHaveBeenCalled();
  r.audio = {
    ...r.audio,
    state: "failed",
    error: "Input overflow",
    droppedSamples: "127",
  };
  view.rerender(<RecordingPanel session={{ ...s, recording: r }} />);
  expect(screen.getByRole("alert").textContent).toContain("overflow");
  expect(disabled("Preparar WAV capturado en sampler")).toBe(true);
});
it.each([{ native: false }, { connected: false }, { busy: true }])(
  "disables operations when unavailable: %j",
  async (override) => {
    render(<RecordingPanel session={{ ...fixture(), ...override }} />);
    await waitFor(() =>
      expect(disabled("Actualizar entradas MIDI y audio")).toBe(true),
    );
    expect(disabled("Grabar entrada a WAV")).toBe(true);
  },
);
