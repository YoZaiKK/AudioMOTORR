import { useState } from "react";
import type { DawSession } from "./useDawSession";
import type { RegionDto } from "../../shared/api/generated/api";
import { AudioRegionPanel, type AudioRegionCell } from "./AudioRegionPanel";

export function ArrangementPanel({ session }: { session: DawSession }) {
  const initial = session.document?.arrangement?.[0]?.[0];
  const [row, setRow] = useState(0);
  const [slot, setSlot] = useState(0);
  const [clip, setClip] = useState(initial?.clipSlot ?? 0);
  const [start, setStart] = useState((initial?.startBar ?? 0) + 1);
  const [length, setLength] = useState(initial?.lengthBars ?? 1);
  const [wavCell, setWavCell] = useState<AudioRegionCell>({ row: 0, slot: 0 });
  const rows = session.document?.arrangement;
  const audio = session.document?.audioRegions;
  const observed =
    session.snapshot?.state === "ready" ? session.snapshot.arrangement : null;
  const editable =
    session.native &&
    session.connected &&
    !session.busy &&
    session.snapshot?.state === "uninitialized" &&
    !!rows;
  const clips = session.launcherSettings?.clips[row] ?? [];
  const duration = Math.max(
    0,
    ...(rows?.flatMap((r) =>
      r.flatMap((region) =>
        region ? [region.startBar + region.lengthBars] : [],
      ),
    ) ?? []),
    ...(audio
      ?.flat()
      .flatMap((region) =>
        region ? [region.startBar + region.lengthBars] : [],
      ) ?? []),
  );
  const visibleBars = Math.max(8, duration);
  const region: RegionDto = {
    clipSlot: clip,
    startBar: start - 1,
    lengthBars: length,
  };
  const overlap = rows?.[row].some(
    (other, identity) =>
      identity !== slot &&
      other &&
      region.startBar < other.startBar + other.lengthBars &&
      other.startBar < region.startBar + region.lengthBars,
  );
  const valid =
    [row, slot, clip, start, length].every(Number.isInteger) &&
    row >= 0 &&
    row < 4 &&
    slot >= 0 &&
    slot < 32 &&
    clip >= 0 &&
    clip < 16 &&
    start >= 1 &&
    length >= 1 &&
    start - 1 + length <= 4096 &&
    !!clips[clip] &&
    !overlap;
  function select(r: number, identity: number, content: RegionDto) {
    setRow(r);
    setSlot(identity);
    setClip(content.clipSlot);
    setStart(content.startBar + 1);
    setLength(content.lengthBars);
  }
  function choose(r: number, identity: number) {
    const content = rows?.[r]?.[identity];
    if (content) select(r, identity, content);
    else {
      setRow(r);
      setSlot(identity);
      setStart(1);
      setLength(1);
      const first = session.launcherSettings?.clips[r].findIndex(Boolean) ?? -1;
      setClip(first < 0 ? 0 : first);
    }
  }
  const position = observed
    ? Number(
        BigInt(observed.wholeSteps) > BigInt(observed.durationSteps)
          ? BigInt(observed.durationSteps)
          : BigInt(observed.wholeSteps),
      ) / 16
    : 0;
  return (
    <section
      className="panel arrangement-panel"
      aria-labelledby="arrangement-heading"
    >
      <span className="eyebrow">4 pistas · hasta 4096 compases</span>
      <h2 id="arrangement-heading">Línea de tiempo</h2>
      <p>
        Coloca clips y WAV por compases. Edita con el audio cerrado y elige el
        modo Arreglo para reproducir o exportar la canción.
      </p>
      <p role="status" data-testid="arrangement-status">
        {duration} compases en el documento ·{" "}
        {observed
          ? observed.completed
            ? "Arreglo finalizado; colas naturales"
            : `Posición observada: compás ${BigInt(observed.wholeSteps) / 16n + 1n}`
          : "Arreglo sin sesión activa"}
      </p>
      <div
        className="arrangement-scroll"
        tabIndex={0}
        aria-label="Línea de tiempo con desplazamiento horizontal"
      >
        <div
          className={`arrangement-timeline${audio ? " arrangement-with-wav" : ""}`}
          style={{ width: visibleBars * 44 }}
        >
          <div className="arrangement-ruler">
            {Array.from(
              { length: Math.ceil(visibleBars / Math.ceil(visibleBars / 32)) },
              (_, i) => {
                const bar = i * Math.ceil(visibleBars / 32);
                return (
                  <span key={bar} style={{ left: bar * 44 }}>
                    {bar + 1}
                  </span>
                );
              },
            )}
          </div>
          {[0, 1, 2, 3].map((r) => (
            <div
              key={r}
              className="arrangement-track"
              aria-label={`Pista ${r}`}
            >
              {rows?.[r].map(
                (content, identity) =>
                  content && (
                    <button
                      key={identity}
                      type="button"
                      aria-label={`Fila ${r}, región ${identity}, clip ${content.clipSlot}, compases ${content.startBar + 1} a ${content.startBar + content.lengthBars}`}
                      aria-pressed={row === r && slot === identity}
                      className={
                        observed?.active[r]?.regionSlot === identity
                          ? "region region-active"
                          : "region"
                      }
                      style={{
                        left: content.startBar * 44,
                        width: content.lengthBars * 44 - 3,
                      }}
                      onClick={() => select(r, identity, content)}
                    >
                      F{r} · C{content.clipSlot}
                    </button>
                  ),
              )}
              {audio?.[r].map(
                (region, slot) =>
                  region && (
                    <button
                      key={`wav-${slot}`}
                      type="button"
                      className="region region-wav"
                      aria-label={`WAV pista ${r + 1}, región ${slot + 1}, compás ${region.startBar + 1}, ${region.frameCount} frames`}
                      aria-pressed={r === wavCell.row && slot === wavCell.slot}
                      style={{
                        left: region.startBar * 44,
                        width: region.lengthBars * 44 - 3,
                      }}
                      onClick={() => {
                        setWavCell({ row: r, slot });
                        document
                          .getElementById("audio-region-heading")
                          ?.focus();
                      }}
                    >
                      WAV {slot + 1}
                    </button>
                  ),
              )}
            </div>
          ))}
          {observed && (
            <div
              className="arrangement-playhead"
              style={{ left: position * 44 }}
              aria-hidden="true"
            />
          )}
        </div>
      </div>
      <button
        type="button"
        onClick={() => document.getElementById("audio-region-heading")?.focus()}
      >
        Ir a regiones WAV
      </button>
      <div className="project-fields">
        <label>
          Fila del arreglo
          <select
            value={row}
            disabled={!editable}
            onChange={(e) => choose(Number(e.target.value), slot)}
          >
            {[0, 1, 2, 3].map((r) => (
              <option key={r} value={r}>
                {r}
              </option>
            ))}
          </select>
        </label>
        <label>
          Identidad de región
          <input
            type="number"
            min="0"
            max="31"
            value={slot}
            disabled={!editable}
            onChange={(e) => choose(row, Number(e.target.value))}
          />
        </label>
        <label>
          Clip de origen
          <select
            value={clip}
            disabled={!editable}
            onChange={(e) => setClip(Number(e.target.value))}
          >
            {Array.from({ length: 16 }, (_, s) => (
              <option key={s} value={s} disabled={!clips[s]}>
                Clip {s}
                {!clips[s] ? " (vacío)" : ""}
              </option>
            ))}
          </select>
        </label>
        <label>
          Compás inicial
          <input
            type="number"
            min="1"
            max="4096"
            value={start}
            disabled={!editable}
            onChange={(e) => setStart(Number(e.target.value))}
          />
        </label>
        <label>
          Longitud en compases
          <input
            type="number"
            min="1"
            max="4096"
            value={length}
            disabled={!editable}
            onChange={(e) => setLength(Number(e.target.value))}
          />
        </label>
      </div>
      {overlap && (
        <p role="alert">La región se superpone con otra de la misma fila.</p>
      )}
      {!clips.some(Boolean) && (
        <p className="muted">
          Crea un clip en esta fila desde Clips y escenas para añadir una
          región.
        </p>
      )}
      <div className="actions">
        <button
          disabled={!editable || !valid}
          onClick={() =>
            void session.editArrangement({ edit: "set", row, slot, region })
          }
        >
          Guardar región
        </button>
        <button
          disabled={!editable || !rows?.[row][slot]}
          onClick={() =>
            void session.editArrangement({ edit: "remove", row, slot })
          }
        >
          Eliminar región
        </button>
        <button
          disabled={!editable || !rows?.[row].some((r) => !r)}
          onClick={() => {
            setSlot(rows?.[row].findIndex((r) => !r) ?? 0);
            setStart(duration + 1);
            setLength(1);
          }}
        >
          Nueva región
        </button>
      </div>
      <p className="muted">
        Selecciona una región y cambia inicio o longitud para moverla o
        redimensionarla. Los huecos no disparan notas; las colas de samples
        terminan naturalmente.
      </p>
      <AudioRegionPanel
        session={session}
        cell={wavCell}
        select={setWavCell}
        editable={editable && session.launcherSettings?.mode === "arrangement"}
      />
    </section>
  );
}
