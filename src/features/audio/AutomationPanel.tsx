import { useState } from "react";
import type { DawSession } from "./useDawSession";
import type {
  CurveDto,
  AutomationPointDto,
} from "../../shared/api/generated/api";
export function AutomationPanel({ session }: { session: DawSession }) {
  const document = session.document?.automation;
  const [lane, setLane] = useState(0),
    [id, setId] = useState(0);
  const first = document?.lanes[0][0];
  const [pulse, setPulse] = useState((first?.tick ?? 0) / 96),
    [value, setValue] = useState(first?.value ?? 1),
    [curve, setCurve] = useState<CurveDto>(first?.curve ?? "linear");
  const closed = session.snapshot?.state === "uninitialized";
  const editable =
    session.native &&
    session.connected &&
    !session.busy &&
    closed &&
    !!document;
  const points = document?.lanes[lane] ?? [];
  const sorted = points
    .flatMap((p, identity) => (p ? [{ ...p, identity }] : []))
    .sort((a, b) => a.tick - b.tick);
  const horizon = Math.max(
    (session.document?.pianoRoll?.bars ?? 4) * 384,
    ...sorted.map((p) => p.tick),
    384,
  );
  const minimum = lane % 2 === 0 ? 0 : -1;
  const note: AutomationPointDto = {
    tick: Math.round(pulse * 96),
    value,
    curve,
  };
  const valid =
    Number.isFinite(pulse) &&
    pulse >= 0 &&
    Math.abs(pulse * 96 - note.tick) < 1e-7 &&
    note.tick <= 4096 * 384 &&
    Number.isFinite(value) &&
    value >= minimum &&
    value <= 1 &&
    !points.some((p, identity) => identity !== id && p?.tick === note.tick);
  const free = points.findIndex((p) => p === null);
  const observed =
    session.snapshot?.state === "ready"
      ? session.snapshot.engine?.automation
      : null;
  function select(nextLane: number, identity: number) {
    setLane(nextLane);
    setId(identity);
    const p = document?.lanes[nextLane][identity];
    setPulse((p?.tick ?? 0) / 96);
    setValue(p?.value ?? (nextLane % 2 === 0 ? 1 : 0));
    setCurve(p?.curve ?? "linear");
  }
  const x = (tick: number) => 48 + (tick / horizon) * 720;
  const y = (v: number) => 172 - ((v - minimum) / (1 - minimum)) * 144;
  let path = sorted.length ? `M 48 ${y(sorted[0].value)}` : "";
  for (let i = 0; i < sorted.length; i++) {
    const p = sorted[i];
    if (i > 0 && sorted[i - 1].curve === "hold")
      path += ` L ${x(p.tick)} ${y(sorted[i - 1].value)}`;
    path += ` L ${x(p.tick)} ${y(p.value)}`;
  }
  if (sorted.length) path += ` L 768 ${y(sorted[sorted.length - 1].value)}`;
  return (
    <section
      className="panel automation-panel"
      aria-labelledby="automation-heading"
    >
      <span className="eyebrow">
        4 canales · volumen y panorama · 32 puntos por curva
      </span>
      <h2 id="automation-heading">Automatización</h2>
      <p>
        El volumen relativo multiplica el nivel manual; el panorama automatizado
        reemplaza el panorama manual. Mute sigue actuando. Las curvas avanzan
        con el reloj musical, se congelan en Pause y vuelven al inicio al
        asentarse Stop.
      </p>
      <label className="automation-enabled">
        <input
          type="checkbox"
          checked={document?.enabled ?? false}
          disabled={!editable}
          onChange={(e) =>
            void session.editAutomation({
              edit: "enabled",
              enabled: e.target.checked,
            })
          }
        />
        Activar automatización
      </label>
      <p role="status" data-testid="automation-status">
        {observed
          ? `Posición observada: pulso ${Math.floor(observed.wholeTicks / 96) + 1} · ${observed.completed ? "Fin de curvas" : "Curvas activas"}`
          : document?.enabled
            ? "Seleccionada; se instala al inicializar el proyecto"
            : "Automatización desactivada"}
      </p>
      <div className="project-fields">
        <label>
          Canal de automatización
          <select
            value={Math.floor(lane / 2)}
            disabled={!editable}
            onChange={(e) => select(Number(e.target.value) * 2 + (lane % 2), 0)}
          >
            {[0, 1, 2, 3].map((c) => (
              <option key={c} value={c}>
                Canal {c + 1}
              </option>
            ))}
          </select>
        </label>
        <label>
          Parámetro de automatización
          <select
            value={lane % 2}
            disabled={!editable}
            onChange={(e) =>
              select(Math.floor(lane / 2) * 2 + Number(e.target.value), 0)
            }
          >
            <option value="0">Volumen relativo (0 a 1)</option>
            <option value="1">Panorama (-1 a 1)</option>
          </select>
        </label>
      </div>
      <svg
        className="automation-graph"
        viewBox="0 0 800 210"
        role="img"
        aria-label={`Curva de ${lane % 2 === 0 ? "volumen" : "panorama"} del canal ${Math.floor(lane / 2) + 1}`}
      >
        <rect
          x="48"
          y="24"
          width="720"
          height="148"
          fill="#10151d"
          stroke="#354352"
        />
        {[0, 0.25, 0.5, 0.75, 1].map((t) => (
          <g key={t}>
            <line
              x1={48 + t * 720}
              x2={48 + t * 720}
              y1="24"
              y2="172"
              stroke="#354352"
            />
            <text
              x={48 + t * 720}
              y="195"
              fill="#c4ced9"
              fontSize="12"
              textAnchor="middle"
            >
              {Math.round(((t * horizon) / 96) * 100) / 100}
            </text>
          </g>
        ))}
        <text x="40" y="32" fill="#c4ced9" fontSize="12" textAnchor="end">
          1
        </text>
        <text x="40" y="172" fill="#c4ced9" fontSize="12" textAnchor="end">
          {minimum}
        </text>
        <path d={path} fill="none" stroke="#48b9bc" strokeWidth="2" />
        {sorted.map((p) => (
          <circle
            key={p.identity}
            cx={x(p.tick)}
            cy={y(p.value)}
            r="5"
            fill={p.identity === id ? "#f1d895" : "#48b9bc"}
            role="button"
            tabIndex={editable ? 0 : -1}
            aria-label={`Punto ${p.identity}, pulso ${p.tick / 96}, valor ${p.value}`}
            onClick={() => {
              if (editable) select(lane, p.identity);
            }}
            onKeyDown={(e) => {
              if (editable && (e.key === "Enter" || e.key === " ")) {
                e.preventDefault();
                select(lane, p.identity);
              }
            }}
          />
        ))}
        {observed && (
          <line
            x1={x(Math.min(observed.wholeTicks, horizon))}
            x2={x(Math.min(observed.wholeTicks, horizon))}
            y1="24"
            y2="172"
            stroke="#ffd57a"
            strokeWidth="2"
          />
        )}
      </svg>
      <p className="muted">
        Eje horizontal: pulsos desde cero. Antes del primer punto y después del
        último se mantiene su valor. Curvas vacías conservan el ajuste manual.
      </p>
      <div className="project-fields">
        <label>
          Identidad del punto
          <input
            type="number"
            min="0"
            max="31"
            value={id}
            disabled={!editable}
            onChange={(e) => {
              const n = Number(e.target.value);
              if (Number.isInteger(n) && n >= 0 && n < 32) select(lane, n);
            }}
          />
        </label>
        <label>
          Posición del punto en pulsos
          <input
            type="number"
            min="0"
            max="16384"
            step="any"
            value={pulse}
            disabled={!editable}
            onChange={(e) => setPulse(Number(e.target.value))}
          />
        </label>
        <label>
          Valor del punto
          <input
            type="number"
            min={minimum}
            max="1"
            step="any"
            value={value}
            disabled={!editable}
            onChange={(e) => setValue(Number(e.target.value))}
          />
        </label>
        <label>
          Curva hasta el siguiente punto
          <select
            value={curve}
            disabled={!editable}
            onChange={(e) => setCurve(e.target.value as CurveDto)}
          >
            <option value="linear">Lineal</option>
            <option value="hold">Escalonada</option>
          </select>
        </label>
      </div>
      <div className="actions">
        <button
          disabled={!editable || !valid}
          onClick={() =>
            void session.editAutomation({ edit: "set", lane, id, point: note })
          }
        >
          Guardar punto
        </button>
        <button
          disabled={!editable || !points[id]}
          onClick={() =>
            void session.editAutomation({ edit: "remove", lane, id })
          }
        >
          Eliminar punto
        </button>
        <button
          disabled={!editable || free < 0}
          onClick={() => select(lane, free)}
        >
          Nuevo punto
        </button>
      </div>
      {observed && (
        <p>
          Canal {Math.floor(lane / 2) + 1} observado: volumen relativo{" "}
          {observed.volume[Math.floor(lane / 2)] ?? "manual"} · panorama{" "}
          {observed.pan[Math.floor(lane / 2)] ?? "manual"}.
        </p>
      )}
      <p>
        Cierra el audio para editar. Activa las curvas antes de inicializar el
        proyecto. También se aplican al exportar WAV; no se guardan movimientos
        de controles en vivo.
      </p>
    </section>
  );
}
