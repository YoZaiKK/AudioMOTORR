import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { NavigationPanel } from "./NavigationPanel";
import { observeSeek } from "./navigation-observation";
import type { DawSession } from "./useDawSession";
import type { ServiceSnapshotDto } from "../../shared/api/generated/api";
afterEach(cleanup);
function fixture(): DawSession {
  return {
    native: true,
    connected: true,
    busy: false,
    launcherSettings: { mode: "pianoRoll" },
    document: {
      loopSettings: { enabled: false, startTick: 0, endTick: 384 },
      pianoRoll: { bars: 2 },
      arrangement: [],
    },
    snapshot: { state: "uninitialized", engine: null },
    seekObservation: null,
    editNavigation: vi.fn(),
    seek: vi.fn(),
  } as unknown as DawSession;
}
function ready(
  session: DawSession,
  transport = "stopped",
  remaining = 0,
): DawSession {
  return {
    ...session,
    snapshot: {
      sequence: "1",
      state: "ready",
      lastAppliedCommand: null,
      engine: {
        transport,
        requestedTransport: transport,
        rampRemainingFrames: remaining,
        navigation: {
          settings: { enabled: true, startTick: 0, endTick: 384 },
          durationTicks: 768,
          wholeTicks: 48,
          phaseNumerator: "0",
          phaseDenominator: "810647932926689280000",
          wraps: "9007199254740993",
          boundaryGain: 1,
          lastSeek: null,
        },
      },
    } as unknown as ServiceSnapshotDto,
  };
}
it("validates loop markers and sends exact ticks only with closed native finite audio", () => {
  const s = fixture();
  const view = render(<NavigationPanel session={s} />);
  fireEvent.click(screen.getByLabelText("Repetir rango"));
  fireEvent.change(screen.getByLabelText("Inicio del bucle en pulsos"), {
    target: { value: "1" },
  });
  fireEvent.change(screen.getByLabelText("Fin del bucle en pulsos"), {
    target: { value: "3" },
  });
  fireEvent.click(screen.getByText("Guardar rango de bucle"));
  expect(s.editNavigation).toHaveBeenCalledWith({
    enabled: true,
    startTick: 96,
    endTick: 288,
  });
  fireEvent.change(screen.getByLabelText("Fin del bucle en pulsos"), {
    target: { value: "1" },
  });
  expect(
    (screen.getByText("Guardar rango de bucle") as HTMLButtonElement).disabled,
  ).toBe(true);
  view.rerender(<NavigationPanel session={{ ...s, native: false }} />);
  expect(
    (screen.getByLabelText("Inicio del bucle en pulsos") as HTMLInputElement)
      .disabled,
  ).toBe(true);
});
it("gates seek during playback/releases and displays acceptance separately from applied state", () => {
  const s = ready(fixture());
  const view = render(<NavigationPanel session={s} />);
  expect(screen.getByTestId("navigation-position").textContent).toContain(
    "9007199254740993",
  );
  fireEvent.change(screen.getByLabelText("Destino de reproducción en pulsos"), {
    target: { value: "4" },
  });
  fireEvent.click(screen.getByText("Mover posición"));
  expect(s.seek).toHaveBeenCalledWith(384);
  view.rerender(
    <NavigationPanel
      session={{
        ...s,
        seekObservation: { commandId: "22", status: "pending" },
      }}
    />,
  );
  expect(screen.getByTestId("navigation-seek-result").textContent).toContain(
    "Aceptado en cola",
  );
  expect(
    (screen.getByText("Mover posición") as HTMLButtonElement).disabled,
  ).toBe(true);
  view.rerender(
    <NavigationPanel
      session={{
        ...s,
        seekObservation: {
          commandId: "22",
          status: "rejected",
          error: "transportBusy",
        },
      }}
    />,
  );
  expect(screen.getByTestId("navigation-seek-result").textContent).toContain(
    "rechazado",
  );
  view.rerender(<NavigationPanel session={ready(fixture(), "playing")} />);
  expect(
    (screen.getByText("Mover posición") as HTMLButtonElement).disabled,
  ).toBe(true);
  view.rerender(<NavigationPanel session={ready(fixture(), "paused", 10)} />);
  expect(
    (screen.getByText("Mover posición") as HTMLButtonElement).disabled,
  ).toBe(true);
  view.rerender(<NavigationPanel session={ready(fixture(), "paused", 0)} />);
  expect(
    (screen.getByText("Mover posición") as HTMLButtonElement).disabled,
  ).toBe(false);
});
it("requires an exact seek result and never treats a watermark as application proof", () => {
  const s = ready(fixture()).snapshot!;
  const id = "9007199254740993";
  expect(observeSeek(s, id).status).toBe("pending");
  const applied = {
    ...s,
    lastAppliedCommand: id,
    engine: {
      ...s.engine!,
      navigation: {
        ...s.engine!.navigation!,
        lastSeek: { commandId: id, tick: 96, error: null },
      },
    },
  };
  expect(observeSeek(applied, id).status).toBe("applied");
  expect(observeSeek({ ...s, lastAppliedCommand: id }, id).status).toBe(
    "unknown",
  );
  expect(
    observeSeek(
      {
        ...applied,
        engine: {
          ...applied.engine,
          navigation: {
            ...applied.engine.navigation,
            lastSeek: { commandId: id, tick: 96, error: "transportBusy" },
          },
        },
      },
      id,
    ).status,
  ).toBe("rejected");
  expect(observeSeek(null, id).status).toBe("unknown");
});
