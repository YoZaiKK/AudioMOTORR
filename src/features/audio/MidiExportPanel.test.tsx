import { afterEach, expect, it, vi } from "vitest";
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { MidiExportPanel } from "./MidiExportPanel";
import type { DawSession } from "./useDawSession";
import type { MidiExportPreviewDto } from "../../shared/api/generated/api";
afterEach(cleanup);
function preview(): MidiExportPreviewDto {
  return {
    format: 1,
    ppqn: 96,
    tracks: 5,
    notes: 12,
    bars: 4,
    durationTicks: 1536,
    sourceBpm: 120,
    encodedBpm: 120,
    microsecondsPerQuarter: 500000,
    tempoRounded: false,
    issues: [],
  };
}
function fixture(p = preview()): DawSession {
  return {
    native: true,
    connected: true,
    busy: false,
    document: { dirty: false },
    snapshot: { state: "ready", engine: { transport: "playing" } },
    previewMidiExport: vi.fn().mockResolvedValue(p),
    exportMidi: vi
      .fn()
      .mockResolvedValue({ path: "song.mid", bytes: 256, preview: p }),
  } as unknown as DawSession;
}
const disabled = () =>
  (screen.getByText("Guardar MIDI del piano") as HTMLButtonElement).disabled;
async function analyze() {
  fireEvent.click(screen.getByText("Revisar exportación MIDI"));
  await screen.findByTestId("midi-export-preview");
}
it("requires review, sends the chosen path and exports with audio active", async () => {
  const s = fixture();
  render(<MidiExportPanel session={s} />);
  expect(disabled()).toBe(true);
  await analyze();
  expect(disabled()).toBe(false);
  expect(s.exportMidi).not.toHaveBeenCalled();
  fireEvent.change(screen.getByLabelText("Archivo MIDI de salida"), {
    target: { value: "C:/music/song.mid" },
  });
  fireEvent.click(screen.getByText("Guardar MIDI del piano"));
  await screen.findByTestId("midi-export-result");
  expect(s.exportMidi).toHaveBeenCalledWith({
    path: "C:/music/song.mid",
    allowTempoRounding: false,
  });
  expect(s.document?.dirty).toBe(false);
});
it("requires tempo acknowledgement and blocks incompatible notes or an empty path", async () => {
  const p = {
    ...preview(),
    tempoRounded: true,
    sourceBpm: 127.25,
    encodedBpm: 60000000 / 471513,
  };
  const s = fixture(p);
  render(<MidiExportPanel session={s} />);
  await analyze();
  expect(disabled()).toBe(true);
  fireEvent.click(screen.getByRole("checkbox"));
  expect(disabled()).toBe(false);
  fireEvent.change(screen.getByLabelText("Archivo MIDI de salida"), {
    target: { value: "  " },
  });
  expect(disabled()).toBe(true);
  fireEvent.change(screen.getByLabelText("Archivo MIDI de salida"), {
    target: { value: "rounded.mid" },
  });
  fireEvent.click(screen.getByText("Guardar MIDI del piano"));
  await screen.findByTestId("midi-export-result");
  expect(s.exportMidi).toHaveBeenCalledWith({
    path: "rounded.mid",
    allowTempoRounding: true,
  });
  vi.mocked(s.previewMidiExport).mockResolvedValue({
    ...p,
    issues: ["overlapping pitch 60"],
  });
  await analyze();
  expect(screen.getByRole("alert").textContent).toContain("overlapping");
  expect(disabled()).toBe(true);
  expect((screen.getByRole("checkbox") as HTMLInputElement).checked).toBe(
    false,
  );
});
it("invalidates review and old success when the document changes", async () => {
  const s = fixture();
  const view = render(<MidiExportPanel session={s} />);
  await analyze();
  fireEvent.click(screen.getByText("Guardar MIDI del piano"));
  await screen.findByTestId("midi-export-result");
  view.rerender(
    <MidiExportPanel session={{ ...s, document: { ...s.document! } }} />,
  );
  expect(disabled()).toBe(true);
  expect(screen.queryByTestId("midi-export-preview")).toBeNull();
  expect(screen.queryByTestId("midi-export-result")).toBeNull();
  expect(
    screen.getByText("El proyecto cambió. Revisa de nuevo la exportación."),
  ).toBeTruthy();
});
it("discards a review that completes after the document changed and invents no success after failure", async () => {
  const s = fixture();
  let finish!: (p: MidiExportPreviewDto) => void;
  vi.mocked(s.previewMidiExport).mockReturnValueOnce(
    new Promise((r) => {
      finish = r;
    }),
  );
  const view = render(<MidiExportPanel session={s} />);
  fireEvent.click(screen.getByText("Revisar exportación MIDI"));
  view.rerender(
    <MidiExportPanel session={{ ...s, document: { ...s.document! } }} />,
  );
  await act(async () => finish(preview()));
  expect(disabled()).toBe(true);
  expect(screen.queryByTestId("midi-export-preview")).toBeNull();
  await analyze();
  vi.mocked(s.exportMidi).mockResolvedValue(undefined);
  await act(async () =>
    fireEvent.click(screen.getByText("Guardar MIDI del piano")),
  );
  expect(screen.queryByTestId("midi-export-result")).toBeNull();
});
it.each([
  { native: false },
  { connected: false },
  { busy: true },
  { document: null },
])(
  "disables export controls when the session is unavailable: %j",
  async (override) => {
    render(<MidiExportPanel session={{ ...fixture(), ...override }} />);
    expect(disabled()).toBe(true);
    expect(
      (screen.getByText("Revisar exportación MIDI") as HTMLButtonElement)
        .disabled,
    ).toBe(true);
  },
);
