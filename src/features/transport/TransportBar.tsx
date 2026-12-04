import type { FormEvent } from "react";
import type { DawSession } from "../audio/useDawSession";
export function TransportBar({ session }: { session: DawSession }) {
  const disabled = !session.ready || session.busy || session.pending !== null;
  const tempoDisabled =
    !session.native ||
    !session.connected ||
    session.busy ||
    session.pending !== null ||
    !(session.ready || session.snapshot?.state === "uninitialized");
  const engine = session.snapshot?.engine;
  const appliedTempo = engine?.tempo ?? session.project?.tempo ?? 120;
  const labels = {
    stopped: "Detenido",
    playing: "Reproduciendo",
    paused: "Pausado",
  };
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void session.setTempo(Number(new FormData(event.currentTarget).get("bpm")));
  }
  return (
    <section className="transport-bar" aria-label="Transporte">
      <div className="transport-controls">
        <div className="transport-actions">
          <button
            className="primary"
            onClick={() => void session.play()}
            disabled={disabled}
          >
            Play
          </button>
          <button onClick={() => void session.pause()} disabled={disabled}>
            Pause
          </button>
          <button onClick={() => void session.stop()} disabled={disabled}>
            Stop
          </button>
        </div>
        <form onSubmit={submit} className="tempo-form">
          <label htmlFor="tempo">BPM</label>
          <input
            key={appliedTempo}
            id="tempo"
            name="bpm"
            type="number"
            min="20"
            max="300"
            step="any"
            required
            defaultValue={appliedTempo}
            disabled={tempoDisabled}
          />
          <button type="submit" disabled={tempoDisabled}>
            Aplicar BPM
          </button>
        </form>
      </div>
      <div className="transport-feedback">
        <strong data-testid="transport-state" role="status">
          {engine ? labels[engine.transport] : "Sin motor"}
        </strong>
        {engine && <span>Aplicado: {engine.tempo} BPM</span>}
        {engine && engine.requestedTransport !== engine.transport && (
          <span role="status">
            Transición a {labels[engine.requestedTransport]} · rampa pendiente
          </span>
        )}
        <span role="status">
          {session.busy
            ? "Procesando solicitud…"
            : session.pending
              ? `Comando ${session.pending} aceptado. Esperando aplicación…`
              : "Sin comandos pendientes"}
        </span>
      </div>
    </section>
  );
}

export function SignalGain({ session }: { session: DawSession }) {
  const engine = session.snapshot?.engine;
  if (
    !engine ||
    (engine.sineFrequencyHz == null && session.snapshot?.sampler == null)
  )
    return null;
  const disabled = !session.ready || session.busy || session.pending !== null;
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void session.setGain(Number(new FormData(event.currentTarget).get("gain")));
  }
  return (
    <section className="panel" aria-label="Volumen de salida">
      <form onSubmit={submit} className="tempo-form">
        <label htmlFor="signal-gain">Volumen (0–1)</label>
        <input
          key={engine.targetGain}
          id="signal-gain"
          name="gain"
          type="number"
          min="0"
          max="1"
          step="0.01"
          required
          defaultValue={engine.targetGain}
          disabled={disabled}
        />
        <button type="submit" disabled={disabled}>
          Aplicar volumen
        </button>
        <span className="muted">
          Ganancia observada: {engine.gain.toFixed(3)}
        </span>
      </form>
    </section>
  );
}
