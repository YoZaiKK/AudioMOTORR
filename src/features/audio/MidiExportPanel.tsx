import { useState } from "react";
import type { DawSession } from "./useDawSession";
import type {
  MidiExportPreviewDto,
  MidiExportReportDto,
} from "../../shared/api/generated/api";
export function MidiExportPanel({ session }: { session: DawSession }) {
  const [path, setPath] = useState("piano.mid");
  const [review, setReview] = useState<{
    preview: MidiExportPreviewDto;
    document: DawSession["document"];
  } | null>(null);
  const [allowRounding, setAllowRounding] = useState(false);
  const [saved, setResult] = useState<{
    report: MidiExportReportDto;
    document: DawSession["document"];
  } | null>(null);
  const enabled =
    session.native && session.connected && !session.busy && !!session.document;
  const preview = review?.document === session.document ? review.preview : null;
  const result = saved?.document === session.document ? saved.report : null;
  const valid =
    !!preview &&
    preview.issues.length === 0 &&
    (!preview.tempoRounded || allowRounding) &&
    !!path.trim();
  async function analyze() {
    const document = session.document;
    setReview(null);
    setResult(null);
    setAllowRounding(false);
    const p = await session.previewMidiExport();
    if (p) setReview({ preview: p, document });
  }
  async function save() {
    if (!valid) return;
    const document = session.document;
    setResult(null);
    const r = await session.exportMidi({
      path,
      allowTempoRounding: allowRounding,
    });
    if (r) setResult({ report: r, document });
  }
  return (
    <section
      className="panel midi-export-panel"
      aria-labelledby="midi-export-heading"
    >
      <span className="eyebrow">Intercambio de notas · archivo .mid</span>
      <h2 id="midi-export-heading">Exportar piano a MIDI</h2>
      <p>
        Exporta todas las notas y el tempo del piano, con sus cuatro pistas y la
        canción completa. Mezclador, automatización, instrumento y bucles de
        ensayo conservan su estado en la app y no se incluyen en el MIDI.
      </p>
      <div className="project-fields">
        <label>
          Archivo MIDI de salida
          <input
            value={path}
            disabled={!enabled}
            onChange={(e) => {
              setPath(e.target.value);
              setResult(null);
            }}
          />
        </label>
      </div>
      <div className="actions">
        <button disabled={!enabled} onClick={() => void analyze()}>
          Revisar exportación MIDI
        </button>
      </div>
      {preview && (
        <>
          <p role="status" data-testid="midi-export-preview">
            {preview.notes} notas · {preview.bars} compases · MIDI{" "}
            {preview.format} · {preview.tracks} tracks · {preview.ppqn} ticks
            por negra
          </p>
          <p>
            Tempo del proyecto: {preview.sourceBpm.toFixed(6)} BPM. Tempo del
            archivo: {preview.encodedBpm.toFixed(9)} BPM.
          </p>
          {preview.issues.length > 0 && (
            <p role="alert">{preview.issues.join(" · ")}</p>
          )}
          {preview.tempoRounded && (
            <label className="midi-ack">
              <input
                type="checkbox"
                checked={allowRounding}
                disabled={!enabled}
                onChange={(e) => setAllowRounding(e.target.checked)}
              />
              Acepto el redondeo de tempo del archivo MIDI; el tempo del
              proyecto se conserva
            </label>
          )}
        </>
      )}
      {!preview && review && (
        <p role="status">El proyecto cambió. Revisa de nuevo la exportación.</p>
      )}
      <p>
        El destino debe ser un archivo nuevo. Puedes exportar con audio activo;
        el archivo recorre la canción completa y la reproducción continúa.
      </p>
      <div className="actions">
        <button
          className="primary"
          disabled={!enabled || !valid}
          onClick={() => void save()}
        >
          Guardar MIDI del piano
        </button>
      </div>
      {result && (
        <p role="status" data-testid="midi-export-result">
          MIDI guardado: {result.path} · {result.bytes} bytes ·{" "}
          {result.preview.notes} notas
        </p>
      )}
    </section>
  );
}
