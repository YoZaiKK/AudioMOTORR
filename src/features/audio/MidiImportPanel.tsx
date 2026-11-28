import { useRef, useState } from "react";
import type { DawSession } from "./useDawSession";
import type { MidiPreviewDto } from "../../shared/api/generated/api";

export function MidiImportPanel({ session }: { session: DawSession }) {
  const [path, setPath] = useState("");
  const [preview, setPreview] = useState<MidiPreviewDto | null>(null);
  const [selected, setSelected] = useState<number[]>([]);
  const [allowLossy, setAllowLossy] = useState(false);
  const [applied, setApplied] = useState(false);
  const generation = useRef(0);
  const enabled = session.native && session.connected && !session.busy;
  const closed = session.snapshot?.state === "uninitialized";
  const held =
    !!session.preparation &&
    ["loading", "cancelling", "ready"].includes(session.preparation.state);
  const parts = selected.map((id) => preview!.parts.find((p) => p.id === id)!);
  const lossy =
    !!preview &&
    (preview.ignoredEvents > 0 || parts.some((p) => p.roundedNotes > 0));
  const valid =
    !!preview &&
    preview.issues.length === 0 &&
    parts.length > 0 &&
    parts.length <= 4 &&
    parts.every(
      (p) => p.issues.length === 0 && p.noteCount > 0 && p.noteCount <= 64,
    ) &&
    (!lossy || allowLossy);
  async function analyze() {
    const current = ++generation.current;
    setPreview(null);
    setSelected([]);
    setApplied(false);
    setAllowLossy(false);
    const next = await session.previewMidi(path);
    if (current === generation.current && next) setPreview(next);
  }
  async function apply() {
    if (!preview || !valid) return;
    const result = await session.importMidi({
      previewId: preview.id,
      parts: selected,
      allowLossy,
    });
    if (result) {
      setApplied(true);
      setPreview(null);
      setSelected([]);
    }
  }
  return (
    <section className="panel midi-panel" aria-labelledby="midi-heading">
      <span className="eyebrow">Archivos MIDI · selección y vista previa</span>
      <h2 id="midi-heading">Importar MIDI al piano</h2>
      <p>
        Analiza un archivo .mid y elige hasta cuatro partes (pista y canal).
        Cada parte ocupa una pista del piano, en el orden de selección.
      </p>
      <label>
        Archivo MIDI
        <input
          value={path}
          disabled={!enabled}
          placeholder="C:/música/canción.mid"
          onChange={(e) => {
            generation.current++;
            setPath(e.target.value);
            setPreview(null);
            setSelected([]);
            setApplied(false);
          }}
        />
      </label>
      <div className="actions">
        <button
          onClick={() => void analyze()}
          disabled={!enabled || !path.trim()}
        >
          Analizar MIDI
        </button>
      </div>
      {preview && (
        <>
          <p role="status" data-testid="midi-summary">
            Formato {preview.format} · {preview.ppqn} ticks por negra ·{" "}
            {preview.bpm.toFixed(3)} BPM · {preview.parts.length} partes
          </p>
          <p className="muted">{preview.source}</p>
          {preview.issues.length > 0 && (
            <p role="alert">{preview.issues.join(" · ")}</p>
          )}
          <div className="midi-parts">
            {preview.parts.map((p) => (
              <label key={p.id}>
                <input
                  type="checkbox"
                  aria-label={`Importar pista ${p.track + 1} canal ${p.channel}`}
                  checked={selected.includes(p.id)}
                  disabled={
                    !enabled ||
                    p.issues.length > 0 ||
                    (!selected.includes(p.id) && selected.length >= 4)
                  }
                  onChange={(e) =>
                    setSelected(
                      e.target.checked
                        ? [...selected, p.id]
                        : selected.filter((id) => id !== p.id),
                    )
                  }
                />
                <span>
                  Pista {p.track + 1} · canal {p.channel}
                  {p.name ? ` · ${p.name}` : ""} · {p.noteCount} notas ·{" "}
                  {(p.durationTicks / 384).toFixed(2)} compases
                  {selected.includes(p.id)
                    ? ` → piano ${selected.indexOf(p.id) + 1}`
                    : ""}
                  {p.roundedNotes > 0 && (
                    <span className="muted">
                      {" "}
                      · {p.roundedNotes} ajustes de tiempo
                    </span>
                  )}
                  {p.issues.length > 0 && (
                    <span className="error"> · {p.issues.join(" · ")}</span>
                  )}
                </span>
              </label>
            ))}
          </div>
          {parts.map((p, row) => (
            <figure key={p.id} className="midi-preview">
              <figcaption>
                Piano {row + 1} · {p.noteCount} notas seleccionadas
              </figcaption>
              <svg
                viewBox="0 0 960 132"
                role="img"
                aria-label={`Vista previa MIDI piano ${row + 1}`}
              >
                <rect width="960" height="132" fill="#131a23" />
                {p.notes.map((n, i) => (
                  <rect
                    key={i}
                    x={(n.start / Math.max(1, p.durationTicks)) * 960}
                    y={(84 - n.pitch) * 2 + 4}
                    width={Math.max(
                      1,
                      (n.length / Math.max(1, p.durationTicks)) * 960,
                    )}
                    height="2"
                    fill="#79d9bb"
                  />
                ))}
              </svg>
            </figure>
          ))}
          <p>
            Se descartan {preview.ignoredEvents} mensajes de interpretación
            (controles, programas, presión, pitch bend o SysEx) y{" "}
            {preview.ignoredMetadata} metadatos descriptivos. Se usa el
            instrumento de senoide y el mezclador actual.
          </p>
          {lossy && (
            <label className="midi-ack">
              <input
                type="checkbox"
                checked={allowLossy}
                disabled={!enabled}
                onChange={(e) => setAllowLossy(e.target.checked)}
              />
              Acepto descartar esos mensajes y redondear tiempos a 96 ticks por
              negra
            </label>
          )}
          <p>
            Al aplicar se reemplaza el piano completo y el tempo; se reinician
            bucles y automatización y se activa el modo Piano roll. El proyecto
            queda modificado, sin guardar ni iniciar audio.
          </p>
          <div className="actions">
            <button
              className="primary"
              disabled={!enabled || !closed || held || !valid}
              onClick={() => void apply()}
            >
              Reemplazar piano con selección MIDI
            </button>
          </div>
          {(!closed || held) && (
            <p>
              Cierra audio y libera la preparación de samples antes de aplicar.
            </p>
          )}
        </>
      )}
      {applied && (
        <p role="status" data-testid="midi-applied">
          MIDI importado al piano. Guarda el proyecto para conservarlo.
        </p>
      )}
    </section>
  );
}
