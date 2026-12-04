import { useState } from "react";
import type { AudioRegionDto } from "../../shared/api/generated/api";
import type { DawSession } from "./useDawSession";

export type AudioRegionCell = { row: number; slot: number };

export function AudioRegionPanel({
  session,
  cell,
  select,
  editable,
}: {
  session: DawSession;
  cell: AudioRegionCell;
  select: (cell: AudioRegionCell) => void;
  editable: boolean;
}) {
  const { row, slot } = cell;
  const regions = session.document?.audioRegions;
  const region = regions?.[row]?.[slot];
  return (
    <section
      className="audio-region-panel"
      aria-labelledby="audio-region-heading"
    >
      <h3 id="audio-region-heading" tabIndex={-1}>
        Regiones WAV
      </h3>
      <p className="muted">
        Cada región reproduce un recorte del archivo dentro de su ventana de
        compases. Los WAV y los clips comparten el mezclador.
      </p>
      <div className="project-fields">
        <label>
          Pista WAV
          <select
            value={row}
            disabled={!editable}
            onChange={(event) =>
              select({ row: Number(event.target.value), slot })
            }
          >
            {[0, 1, 2, 3].map((r) => (
              <option key={r} value={r}>
                Pista {r + 1}
              </option>
            ))}
          </select>
        </label>
        <label>
          Región WAV
          <select
            value={slot}
            disabled={!editable}
            onChange={(event) =>
              select({ row, slot: Number(event.target.value) })
            }
          >
            {Array.from({ length: 8 }, (_, s) => (
              <option key={s} value={s}>
                {s + 1} · {regions?.[row]?.[s] ? "WAV" : "Libre"}
              </option>
            ))}
          </select>
        </label>
      </div>
      <WavRegionForm
        key={`${row}-${slot}-${region?.sampleSlot}-${region?.startBar}-${region?.lengthBars}-${region?.sourceStart}-${region?.frameCount}`}
        session={session}
        cell={cell}
        region={region}
        editable={editable}
      />
    </section>
  );
}

function WavRegionForm({
  session,
  cell,
  region,
  editable,
}: {
  session: DawSession;
  cell: AudioRegionCell;
  region: AudioRegionDto | null | undefined;
  editable: boolean;
}) {
  const [path, setPath] = useState("");
  const [start, setStart] = useState((region?.startBar ?? 0) + 1);
  const [bars, setBars] = useState(region?.lengthBars ?? 1);
  const [sourceStart, setSourceStart] = useState(region?.sourceStart ?? 0);
  const [frameCount, setFrameCount] = useState(region?.frameCount ?? 1);
  const validStart = Number.isInteger(start) && start >= 1 && start <= 4096;
  const validTrim =
    validStart &&
    [bars, sourceStart, frameCount].every(Number.isInteger) &&
    bars > 0 &&
    start - 1 + bars <= 4096 &&
    sourceStart >= 0 &&
    frameCount > 0 &&
    sourceStart + frameCount <= 1048576;
  return (
    <>
      {region && (
        <p className="audio-region-source" role="status">
          Muestra {region.sampleSlot + 1} · {region.sampleRate} Hz ·{" "}
          {session.document?.assets[region.sampleSlot]}
        </p>
      )}
      <div className="project-fields">
        {!region && (
          <label>
            Ruta del WAV para el arreglo
            <input
              value={path}
              disabled={!editable}
              onChange={(e) => setPath(e.target.value)}
            />
          </label>
        )}
        <label>
          Compás inicial WAV
          <input
            type="number"
            min="1"
            max="4096"
            value={start}
            disabled={!editable}
            onChange={(e) => setStart(Number(e.target.value))}
          />
        </label>
        {region && (
          <>
            <label>
              Ventana WAV en compases
              <input
                type="number"
                min="1"
                max="4096"
                value={bars}
                disabled={!editable}
                onChange={(e) => setBars(Number(e.target.value))}
              />
            </label>
            <label>
              Inicio del recorte (frames)
              <input
                type="number"
                min="0"
                max="1048575"
                value={sourceStart}
                disabled={!editable}
                onChange={(e) => setSourceStart(Number(e.target.value))}
              />
            </label>
            <label>
              Duración del recorte (frames)
              <input
                type="number"
                min="1"
                max="1048576"
                value={frameCount}
                disabled={!editable}
                onChange={(e) => setFrameCount(Number(e.target.value))}
              />
            </label>
          </>
        )}
      </div>
      <div className="actions">
        {region ? (
          <>
            <button
              disabled={!editable || !validTrim}
              onClick={() =>
                void session.editArrangement({
                  edit: "setWav",
                  ...cell,
                  trim: {
                    startBar: start - 1,
                    lengthBars: bars,
                    sourceStart,
                    frameCount,
                  },
                })
              }
            >
              Guardar región WAV
            </button>
            <button
              disabled={!editable}
              onClick={() =>
                void session.editArrangement({ edit: "removeWav", ...cell })
              }
            >
              Eliminar región WAV
            </button>
          </>
        ) : (
          <button
            className="primary"
            disabled={!editable || !path.trim() || !validStart}
            onClick={() =>
              void session.editArrangement({
                edit: "importWav",
                ...cell,
                path: path.trim(),
                start: start - 1,
              })
            }
          >
            Importar y colocar WAV
          </button>
        )}
      </div>
    </>
  );
}
