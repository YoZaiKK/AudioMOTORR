import { afterEach, expect, it, vi } from "vitest";
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { MidiImportPanel } from "./MidiImportPanel";
import type { DawSession } from "./useDawSession";
import type { MidiPreviewDto } from "../../shared/api/generated/api";
afterEach(cleanup);
function preview(): MidiPreviewDto {
  return {
    id: "9007199254740993",
    source: "song.mid",
    format: 1,
    ppqn: 480,
    bpm: 120,
    ignoredEvents: 0,
    ignoredMetadata: 0,
    issues: [],
    parts: Array.from({ length: 5 }, (_, id) => ({
      id,
      track: id,
      channel: id + 1,
      name: "Piano",
      noteCount: 1,
      durationTicks: 384,
      roundedNotes: 0,
      issues: [],
      notes: [{ pitch: 60, velocity: 100, start: 0, length: 96 }],
    })),
  };
}
function fixture(p = preview()): DawSession {
  return {
    native: true,
    connected: true,
    busy: false,
    snapshot: { state: "uninitialized" },
    preparation: null,
    previewMidi: vi.fn().mockResolvedValue(p),
    importMidi: vi.fn().mockResolvedValue({ dirty: true }),
  } as unknown as DawSession;
}
async function analyze(s: DawSession) {
  render(<MidiImportPanel session={s} />);
  fireEvent.change(screen.getByLabelText("Archivo MIDI"), {
    target: { value: "song.mid" },
  });
  fireEvent.click(screen.getByText("Analizar MIDI"));
  await screen.findByTestId("midi-summary");
}
it("allows explicit silent parts to preserve empty exported piano rows", async () => {
  const p = preview();
  p.parts = p.parts.slice(0, 4);
  p.parts[1] = { ...p.parts[1], noteCount: 0, notes: [] };
  const s = fixture(p);
  await analyze(s);
  for (let row = 0; row < 4; row++)
    fireEvent.click(
      screen.getByLabelText(`Importar pista ${row + 1} canal ${row + 1}`),
    );
  fireEvent.click(screen.getByText("Reemplazar piano con selección MIDI"));
  await screen.findByTestId("midi-applied");
  expect(s.importMidi).toHaveBeenCalledWith({
    previewId: p.id,
    parts: [0, 1, 2, 3],
    allowLossy: false,
  });
});
it("previews without import, maps explicit selection order and caps four rows", async () => {
  const s = fixture();
  await analyze(s);
  expect(s.importMidi).not.toHaveBeenCalled();
  for (const row of [3, 0, 2, 1])
    fireEvent.click(
      screen.getByLabelText(`Importar pista ${row + 1} canal ${row + 1}`),
    );
  expect(
    (screen.getByLabelText("Importar pista 5 canal 5") as HTMLInputElement)
      .disabled,
  ).toBe(true);
  expect(screen.getAllByRole("img")).toHaveLength(4);
  fireEvent.click(screen.getByText("Reemplazar piano con selección MIDI"));
  await screen.findByTestId("midi-applied");
  expect(s.importMidi).toHaveBeenCalledWith({
    previewId: "9007199254740993",
    parts: [3, 0, 2, 1],
    allowLossy: false,
  });
});
it("requires explicit acknowledgement for discarded messages or tick rounding", async () => {
  const p = preview();
  p.ignoredEvents = 1;
  p.parts[0].roundedNotes = 2;
  await analyze(fixture(p));
  fireEvent.click(screen.getByLabelText("Importar pista 1 canal 1"));
  const button = screen.getByText(
    "Reemplazar piano con selección MIDI",
  ) as HTMLButtonElement;
  expect(button.disabled).toBe(true);
  fireEvent.click(screen.getByLabelText(/Acepto descartar/));
  expect(button.disabled).toBe(false);
});
it("blocks unsupported parts/global tempo changes and clears stale file preview", async () => {
  const p = preview();
  p.issues = ["Variable tempo unsupported"];
  p.parts[0].issues = ["Pitch out of range"];
  await analyze(fixture(p));
  expect(
    (screen.getByLabelText("Importar pista 1 canal 1") as HTMLInputElement)
      .disabled,
  ).toBe(true);
  fireEvent.click(screen.getByLabelText("Importar pista 2 canal 2"));
  expect(
    (
      screen.getByText(
        "Reemplazar piano con selección MIDI",
      ) as HTMLButtonElement
    ).disabled,
  ).toBe(true);
  fireEvent.change(screen.getByLabelText("Archivo MIDI"), {
    target: { value: "other.mid" },
  });
  expect(screen.queryByTestId("midi-summary")).toBeNull();
});
it("gates browser, active audio and sample preparation", async () => {
  const s = fixture();
  await analyze(s);
  fireEvent.click(screen.getByLabelText("Importar pista 1 canal 1"));
  cleanup();
  for (const patch of [
    { native: false },
    { busy: true },
    { connected: false },
  ]) {
    const v = render(<MidiImportPanel session={{ ...s, ...patch }} />);
    expect(
      (screen.getByText("Analizar MIDI") as HTMLButtonElement).disabled,
    ).toBe(true);
    v.unmount();
  }
  const live = { ...s, snapshot: { state: "ready" } } as unknown as DawSession;
  await analyze(live);
  fireEvent.click(screen.getByLabelText("Importar pista 1 canal 1"));
  expect(
    (
      screen.getByText(
        "Reemplazar piano con selección MIDI",
      ) as HTMLButtonElement
    ).disabled,
  ).toBe(true);
});
it("blocks replacement while sample preparation is held", async () => {
  const s = fixture();
  await analyze({
    ...s,
    preparation: { state: "ready" },
  } as unknown as DawSession);
  fireEvent.click(screen.getByLabelText("Importar pista 1 canal 1"));
  expect(
    (
      screen.getByText(
        "Reemplazar piano con selección MIDI",
      ) as HTMLButtonElement
    ).disabled,
  ).toBe(true);
});
it("discards a late analysis result after editing the file path", async () => {
  let finish!: (p: MidiPreviewDto) => void;
  const s = fixture();
  s.previewMidi = vi.fn().mockReturnValue(
    new Promise<MidiPreviewDto>((resolve) => {
      finish = resolve;
    }),
  );
  render(<MidiImportPanel session={s} />);
  fireEvent.change(screen.getByLabelText("Archivo MIDI"), {
    target: { value: "first.mid" },
  });
  fireEvent.click(screen.getByText("Analizar MIDI"));
  fireEvent.change(screen.getByLabelText("Archivo MIDI"), {
    target: { value: "second.mid" },
  });
  await act(async () => {
    finish(preview());
  });
  await waitFor(() => expect(s.previewMidi).toHaveBeenCalled());
  expect(screen.queryByTestId("midi-summary")).toBeNull();
});
