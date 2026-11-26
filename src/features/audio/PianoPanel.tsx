import { useEffect, useRef, useState } from "react";
import type { DawSession } from "./useDawSession";
import type { PianoNoteDto } from "../../shared/api/generated/api";

const names = [
  "Do",
  "Do♯",
  "Re",
  "Re♯",
  "Mi",
  "Fa",
  "Fa♯",
  "Sol",
  "Sol♯",
  "La",
  "La♯",
  "Si",
];
const name = (pitch: number) =>
  `${names[pitch % 12]}${Math.floor(pitch / 12) - 1}`;
export function PianoPanel({ session }: { session: DawSession }) {
  const piano = session.document?.pianoRoll;
  const initial = piano?.rows[0][0];
  const [row, setRow] = useState(0);
  const [id, setId] = useState(0);
  const [pitch, setPitch] = useState(initial?.pitch ?? 60);
  const [velocity, setVelocity] = useState(initial?.velocity ?? 100);
  const [start, setStart] = useState((initial?.start ?? 0) / 96);
  const [length, setLength] = useState((initial?.length ?? 96) / 96);
  const [bars, setBars] = useState(piano?.bars ?? 4);
  const [device, setDevice] = useState("");
  const [rate, setRate] = useState(48000);
  const viewport = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (viewport.current)
      viewport.current.scrollTop = Math.max(0, (84 - pitch) * 18 - 120);
  }, [pitch]);
  const closed = session.snapshot?.state === "uninitialized";
  const editable =
    session.native && session.connected && !session.busy && closed && !!piano;
  const held =
    !!session.preparation &&
    ["loading", "cancelling", "ready"].includes(session.preparation.state);
  const observed =
    session.snapshot?.state === "ready"
      ? session.snapshot.engine?.pianoRoll
      : null;
  const note: PianoNoteDto = {
    pitch,
    velocity,
    start: Math.round(start * 96),
    length: Math.round(length * 96),
  };
  const valid =
    [row, id, pitch, velocity].every(Number.isInteger) &&
    row >= 0 &&
    row < 4 &&
    id >= 0 &&
    id < 64 &&
    pitch >= 24 &&
    pitch <= 84 &&
    velocity >= 1 &&
    velocity <= 127 &&
    Number.isFinite(start) &&
    Number.isFinite(length) &&
    start >= 0 &&
    length > 0 &&
    Math.abs(start * 96 - note.start) < 1e-7 &&
    Math.abs(length * 96 - note.length) < 1e-7 &&
    note.length > 0 &&
    note.start + note.length <= (piano?.bars ?? 0) * 384;
  const free = piano?.rows[row].findIndex((n) => n === null) ?? -1;
  function select(r: number, identity: number) {
    setRow(r);
    setId(identity);
    const n = piano?.rows[r][identity];
    setPitch(n?.pitch ?? 60);
    setVelocity(n?.velocity ?? 100);
    setStart((n?.start ?? 0) / 96);
    setLength((n?.length ?? 96) / 96);
  }
  const width = 44 + (piano?.bars ?? 4) * 192;
  const position = observed
    ? Number(
        BigInt(observed.wholeTicks) > BigInt(observed.durationTicks)
          ? BigInt(observed.durationTicks)
          : BigInt(observed.wholeTicks),
      )
    : 0;
  return (
    <section className="panel piano-panel" aria-labelledby="piano-heading">
      <span className="eyebrow">
        4 pistas · 64 notas por pista · 16 voces · senoide
      </span>
      <h2 id="piano-heading">Piano roll</h2>
      <p>
        Compón notas con tono, duración y velocidad. El modo Piano roll
        reproduce esta canción independiente; clips y arreglo conservan su
        contenido. Un pulso equivale a una negra.
      </p>
      <p role="status" data-testid="piano-status">
        {piano?.bars ?? 4} compases ·{" "}
        {observed
          ? `${observed.completed ? "Canción finalizada" : `Pulso observado ${Math.floor(position / 96) + 1}`} · ${observed.activeVoices} voces · ${observed.started} notas iniciadas · ${observed.poolFull} rechazadas por límite de voces`
          : "Sin sesión de piano activa"}
      </p>
      <div className="project-fields">
        <label>
          Pista del piano
          <select
            value={row}
            disabled={!editable}
            onChange={(e) => select(Number(e.target.value), 0)}
          >
            {[0, 1, 2, 3].map((r) => (
              <option key={r} value={r}>
                Pista {r + 1}
              </option>
            ))}
          </select>
        </label>
        <label>
          Compases del piano
          <input
            type="number"
            min="1"
            max="64"
            value={bars}
            disabled={!editable}
            onChange={(e) => setBars(Number(e.target.value))}
          />
        </label>
        <button
          disabled={
            !editable ||
            !Number.isInteger(bars) ||
            bars < 1 ||
            bars > 64 ||
            !!piano?.rows
              .flat()
              .some((n) => n && n.start + n.length > bars * 384)
          }
          onClick={() => void session.editPiano({ edit: "bars", bars })}
        >
          Cambiar duración del piano
        </button>
      </div>
      <div
        className="piano-viewport"
        ref={viewport}
        tabIndex={0}
        aria-label="Cuadrícula de notas con desplazamiento"
      >
        <div className="piano-ruler" style={{ width }} aria-hidden="true">
          {Array.from({ length: piano?.bars ?? 4 }, (_, bar) => (
            <span key={bar} style={{ left: 48 + bar * 192 }}>
              Compás {bar + 1}
            </span>
          ))}
        </div>
        <svg
          width={width}
          height={61 * 18 + 24}
          role="img"
          aria-label={`Notas de la pista ${row + 1}`}
        >
          <defs>
            <pattern
              id="piano-grid"
              width="48"
              height="18"
              patternUnits="userSpaceOnUse"
            >
              <path
                d="M 48 0 L 0 0 0 18"
                fill="none"
                stroke="#354352"
                strokeWidth="0.6"
              />
            </pattern>
          </defs>
          <rect
            x="44"
            y="24"
            width={width - 44}
            height={61 * 18}
            fill="url(#piano-grid)"
          />
          {Array.from({ length: 61 }, (_, index) => {
            const key = 84 - index;
            return (
              <g key={key}>
                <rect
                  x="0"
                  y={24 + index * 18}
                  width="43"
                  height="17"
                  fill={
                    [1, 3, 6, 8, 10].includes(key % 12) ? "#11151c" : "#c4ced9"
                  }
                />
                <text
                  x="3"
                  y={37 + index * 18}
                  fontSize="10"
                  fill={
                    [1, 3, 6, 8, 10].includes(key % 12) ? "#c4ced9" : "#11151c"
                  }
                >
                  {name(key)}
                </text>
              </g>
            );
          })}
          {Array.from({ length: piano?.bars ?? 4 }, (_, bar) => (
            <g key={bar}>
              <line
                x1={44 + bar * 192}
                x2={44 + bar * 192}
                y1="24"
                y2={61 * 18 + 24}
                stroke="#607185"
              />
            </g>
          ))}
          {piano?.rows[row].map(
            (n, identity) =>
              n && (
                <rect
                  key={identity}
                  x={44 + n.start / 2}
                  y={25 + (84 - n.pitch) * 18}
                  width={Math.max(2, n.length / 2)}
                  height="15"
                  rx="2"
                  fill={
                    observed &&
                    !observed.completed &&
                    position >= n.start &&
                    position < n.start + n.length
                      ? "#9ee879"
                      : "#48b9bc"
                  }
                  stroke={id === identity ? "#f1d895" : "#16444e"}
                  strokeWidth={id === identity ? 2 : 1}
                  role="button"
                  tabIndex={editable ? 0 : -1}
                  aria-label={`Nota ${identity}, ${name(n.pitch)}, pulso ${n.start / 96}, duración ${n.length / 96}`}
                  onClick={() => {
                    if (editable) select(row, identity);
                  }}
                  onKeyDown={(e) => {
                    if (editable && (e.key === "Enter" || e.key === " ")) {
                      e.preventDefault();
                      select(row, identity);
                    }
                  }}
                >
                  <title>{`${name(n.pitch)} · velocidad ${n.velocity}`}</title>
                </rect>
              ),
          )}
          {observed && (
            <line
              x1={44 + position / 2}
              x2={44 + position / 2}
              y1="24"
              y2={61 * 18 + 24}
              stroke="#ffd57a"
              strokeWidth="2"
            />
          )}
        </svg>
      </div>
      <div className="project-fields">
        <label>
          Identidad de nota
          <input
            type="number"
            min="0"
            max="63"
            value={id}
            disabled={!editable}
            onChange={(e) => {
              const value = Number(e.target.value);
              if (Number.isInteger(value) && value >= 0 && value < 64)
                select(row, value);
            }}
          />
        </label>
        <label>
          Tono · {name(pitch)}
          <input
            aria-label="Tono de la nota"
            type="number"
            min="24"
            max="84"
            value={pitch}
            disabled={!editable}
            onChange={(e) => setPitch(Number(e.target.value))}
          />
        </label>
        <label>
          Velocidad de la nota
          <input
            type="number"
            min="1"
            max="127"
            value={velocity}
            disabled={!editable}
            onChange={(e) => setVelocity(Number(e.target.value))}
          />
        </label>
        <label>
          Inicio en pulsos
          <input
            type="number"
            min="0"
            step="any"
            value={start}
            disabled={!editable}
            onChange={(e) => setStart(Number(e.target.value))}
          />
        </label>
        <label>
          Duración en pulsos
          <input
            type="number"
            min="0"
            step="any"
            value={length}
            disabled={!editable}
            onChange={(e) => setLength(Number(e.target.value))}
          />
        </label>
      </div>
      <div className="actions">
        <button
          disabled={!editable || !valid}
          onClick={() => void session.editPiano({ edit: "set", row, id, note })}
        >
          Guardar nota
        </button>
        <button
          disabled={!editable || !piano?.rows[row][id]}
          onClick={() => void session.editPiano({ edit: "remove", row, id })}
        >
          Eliminar nota
        </button>
        <button
          disabled={!editable || free < 0}
          onClick={() => select(row, free)}
        >
          Nueva nota
        </button>
      </div>
      <p>
        Para oírla, selecciona Piano roll en el modo del proyecto e inicializa
        el instrumento. Después usa Play/Pause/Stop. La edición requiere audio
        cerrado; no necesita cargar WAV.
      </p>
      <div className="project-fields">
        <label>
          Salida del piano
          <select
            value={device}
            disabled={!editable || held}
            onChange={(e) => setDevice(e.target.value)}
          >
            <option value="">Salida predeterminada</option>
            {session.devices.map((d) => (
              <option key={d.id} value={d.id}>
                {d.name}
              </option>
            ))}
          </select>
        </label>
        <label>
          Frecuencia del piano
          <select
            value={rate}
            disabled={!editable || held}
            onChange={(e) => setRate(Number(e.target.value))}
          >
            {[44100, 48000, 96000].map((r) => (
              <option key={r} value={r}>
                {r} Hz
              </option>
            ))}
          </select>
        </label>
      </div>
      <button
        disabled={
          !editable || held || session.launcherSettings?.mode !== "pianoRoll"
        }
        onClick={() => void session.initializePiano(device || null, rate, 2)}
      >
        Inicializar instrumento de piano
      </button>
    </section>
  );
}
