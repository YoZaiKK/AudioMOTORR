import { useState } from "react";
import type { DawSession } from "./useDawSession";
export function NavigationPanel({ session }: { session: DawSession }) {
  const selected = session.document?.loopSettings;
  const [start, setStart] = useState((selected?.startTick ?? 0) / 96);
  const [end, setEnd] = useState((selected?.endTick ?? 384) / 96);
  const [enabled, setEnabled] = useState(selected?.enabled ?? false);
  const [target, setTarget] = useState(0);
  const finite =
    session.launcherSettings?.mode === "pianoRoll" ||
    session.launcherSettings?.mode === "arrangement";
  const duration =
    session.launcherSettings?.mode === "pianoRoll"
      ? (session.document?.pianoRoll?.bars ?? 0) * 384
      : Math.max(
          0,
          ...(session.document?.arrangement ?? [])
            .flat()
            .map((r) => (r ? (r.startBar + r.lengthBars) * 384 : 0)),
          ...(session.document?.audioRegions ?? [])
            .flat()
            .map((r) => (r ? (r.startBar + r.lengthBars) * 384 : 0)),
        );
  const engine =
      session.snapshot?.state === "ready" ? session.snapshot.engine : null,
    observed = engine?.navigation;
  const editable =
    session.native &&
    session.connected &&
    !session.busy &&
    session.snapshot?.state === "uninitialized" &&
    finite &&
    !!selected;
  const integerTick = (v: number) =>
    Number.isFinite(v) && Math.abs(v * 96 - Math.round(v * 96)) < 1e-7;
  const valid =
    [start, end].every(integerTick) &&
    start >= 0 &&
    end > start &&
    end * 96 <= 4096 * 384 &&
    (!enabled || end * 96 <= duration);
  const seekable =
    session.native &&
    session.connected &&
    !session.busy &&
    !!observed &&
    engine?.transport !== "playing" &&
    engine?.requestedTransport !== "playing" &&
    engine?.rampRemainingFrames === 0 &&
    session.seekObservation?.status !== "pending";
  const validTarget =
    integerTick(target) &&
    target >= 0 &&
    target * 96 <= (observed?.durationTicks ?? 0);
  const position = observed
    ? (observed.wholeTicks +
        Number(observed.phaseNumerator) / Number(observed.phaseDenominator)) /
      96
    : 0;
  const receipt = session.seekObservation;
  const status = receipt
    ? {
        pending: "Aceptado en cola; esperando aplicación",
        applied: "Posición aplicada por el motor",
        rejected: "Movimiento rechazado por el motor",
        unknown: "Resultado no observado; no se reintenta automáticamente",
      }[receipt.status]
    : "Sin movimiento pendiente";
  return (
    <section className="panel navigation-panel">
      <span className="eyebrow">Canción · posición y rango de ensayo</span>
      <h2>Navegación y bucle</h2>
      <p>
        Disponible en piano roll y arreglo. Mueve la posición con audio detenido
        o pausado. Las notas anteriores al destino no se reconstruyen.
      </p>
      <div
        className="navigation-status"
        aria-live="polite"
        data-testid="navigation-position"
      >
        {observed
          ? `Posición observada: ${position.toFixed(3)} pulsos · vueltas: ${observed.wraps}`
          : "Inicializa una canción para observar su posición"}
      </div>
      <label className="navigation-enabled">
        <input
          type="checkbox"
          checked={enabled}
          disabled={!editable}
          onChange={(e) => setEnabled(e.target.checked)}
        />
        Repetir rango
      </label>
      <div className="form-grid">
        <label>
          Inicio del bucle en pulsos
          <input
            aria-label="Inicio del bucle en pulsos"
            type="number"
            min="0"
            step={1 / 96}
            value={start}
            disabled={!editable}
            onChange={(e) => setStart(e.target.valueAsNumber)}
          />
        </label>
        <label>
          Fin del bucle en pulsos
          <input
            aria-label="Fin del bucle en pulsos"
            type="number"
            min="0"
            step={1 / 96}
            value={end}
            disabled={!editable}
            onChange={(e) => setEnd(e.target.valueAsNumber)}
          />
        </label>
      </div>
      <button
        disabled={!editable || !valid}
        onClick={() =>
          void session.editNavigation({
            enabled,
            startTick: Math.round(start * 96),
            endTick: Math.round(end * 96),
          })
        }
      >
        Guardar rango de bucle
      </button>
      <p>
        Los marcadores se guardan en el proyecto. Cierra audio para cambiarlos;
        la exportación WAV recorre la canción completa una sola vez.
      </p>
      <div className="form-grid">
        <label>
          Destino de reproducción en pulsos
          <input
            aria-label="Destino de reproducción en pulsos"
            type="number"
            min="0"
            max={(observed?.durationTicks ?? 0) / 96}
            step={1 / 96}
            value={target}
            disabled={!seekable}
            onChange={(e) => setTarget(e.target.valueAsNumber)}
          />
        </label>
        <div className="navigation-actions">
          <button
            disabled={!seekable || !validTarget}
            onClick={() => void session.seek(Math.round(target * 96))}
          >
            Mover posición
          </button>
        </div>
      </div>
      <p role="status" data-testid="navigation-seek-result">
        {status}
        {receipt ? ` · comando ${receipt.commandId}` : ""}
        {receipt?.error ? ` · ${receipt.error}` : ""}
      </p>
      {observed && (
        <progress
          aria-label="Posición observada de la canción"
          max={observed.durationTicks || 1}
          value={observed.wholeTicks}
        />
      )}
    </section>
  );
}
