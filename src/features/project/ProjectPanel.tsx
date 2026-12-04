import { useEffect, useRef, useState } from "react";
import type { DawSession } from "../audio/useDawSession";
import type { BeatTailDto } from "../../shared/api/generated/api";

export function ProjectPanel({
  session,
  title,
  setTitle,
  onOpened,
}: {
  session: DawSession;
  title: string;
  setTitle: (title: string) => void;
  onOpened: () => void;
}) {
  const doc = session.document;
  const [path, setPath] = useState(doc?.path ?? "beat.json");
  const [replace, setReplace] = useState(false);
  const [openTarget, setOpenTarget] = useState<string | null>(null);
  const [saveBeforeOpenPath, setSaveBeforeOpenPath] = useState("");
  const [openErrorAfterSave, setOpenErrorAfterSave] = useState<string | null>(
    null,
  );
  const confirmDialog = useRef<HTMLDialogElement>(null);
  const openButton = useRef<HTMLButtonElement>(null);
  const cancelOpenButton = useRef<HTMLButtonElement>(null);
  const [output, setOutput] = useState("beat.wav");
  const [selectedRate, setRate] = useState<string | null>(null);
  const regionRate = doc?.audioRegions
    ?.flat()
    .find((region) => region !== null)?.sampleRate;
  const rate = selectedRate ?? String(regionRate ?? 48000);
  const [channels, setChannels] = useState("2");
  const [bars, setBars] = useState("1");
  const [tail, setTail] = useState<BeatTailDto>("finish");
  const disabled = !session.native || !session.connected || session.busy;
  const held =
    session.preparation != null &&
    ["loading", "cancelling", "ready"].includes(session.preparation.state);
  const canOpen =
    !disabled && session.snapshot?.state === "uninitialized" && !held;
  const draftTitle =
    doc && title.trim() !== doc.summary.title ? title : undefined;
  const savedPath = doc?.path;
  const saveDestination = savedPath ?? saveBeforeOpenPath.trim();

  useEffect(() => {
    const dialog = confirmDialog.current;
    if (!dialog) return;
    if (openTarget !== null && !dialog.open) {
      dialog.showModal();
      cancelOpenButton.current?.focus();
    } else if (openTarget === null && dialog.open) {
      dialog.close();
      openButton.current?.focus();
    }
  }, [openTarget]);

  async function requestOpen() {
    if (!canOpen || openTarget !== null || !path.trim()) return;
    const target = path.trim();
    setOpenErrorAfterSave(null);
    const result = await session.openProject(target, {
      action: "check",
      draftTitle,
    });
    if (result?.kind === "confirm") {
      if (draftTitle === undefined) setTitle(result.document.summary.title);
      setSaveBeforeOpenPath("");
      setOpenTarget(target);
    }
    if (result?.kind === "opened") onOpened();
  }

  async function confirmOpen(save: boolean) {
    if (
      !canOpen ||
      openTarget === null ||
      (save && (!saveDestination || !title.trim()))
    )
      return;
    const result = await session.openProject(
      openTarget,
      save
        ? {
            action: "save",
            path: saveDestination,
            overwrite: !!savedPath,
            title,
          }
        : { action: "discard" },
    );
    if (result?.kind === "saved") {
      setPath(result.document.path ?? saveDestination);
      setTitle(result.document.summary.title);
      setOpenErrorAfterSave(result.error.message);
    }
    if (result?.kind === "opened" || result?.kind === "saved") {
      setOpenTarget(null);
    }
    if (result?.kind === "opened") onOpened();
  }
  const validRate =
    Number.isInteger(Number(rate)) &&
    Number(rate) >= 100 &&
    Number(rate) <= 192000;
  const pianoMode = session.launcherSettings?.mode === "pianoRoll";
  const arrangementMode =
    pianoMode || session.launcherSettings?.mode === "arrangement";
  const validBars =
    arrangementMode ||
    (Number.isInteger(Number(bars)) &&
      Number(bars) >= 1 &&
      Number(bars) <= 4096);
  const assets =
    doc?.assets.flatMap((asset, slot) => (asset ? [{ slot, asset }] : [])) ??
    [];
  return (
    <section className="panel project-panel" aria-labelledby="project-heading">
      <h2 id="project-heading">Proyecto y exportación</h2>
      <p>
        Exportación:{" "}
        {pianoMode
          ? "canción completa del piano roll"
          : arrangementMode
            ? "arreglo completo de la línea de tiempo"
            : session.launcherSettings?.mode === "launcher"
              ? `escena inicial ${session.launcherSettings.initialScene} de clips`
              : "patrón de 16 pasos"}
        . Los lanzamientos en vivo no cambian esta selección.
      </p>
      <p className="muted">
        Guardar copia los samples junto al proyecto para poder moverlo. Abrir
        requiere audio cerrado y ninguna preparación pendiente.
      </p>
      {openErrorAfterSave && openErrorAfterSave === session.error?.message && (
        <p className="error">
          El proyecto se guardó, pero el otro archivo no se pudo abrir.{" "}
          {openErrorAfterSave}
        </p>
      )}
      <div className="project-fields">
        <label>
          Título del proyecto
          <input
            id="project-title"
            value={title}
            disabled={disabled}
            onChange={(event) => setTitle(event.target.value)}
          />
        </label>
        <label>
          Archivo de proyecto
          <input
            id="project-path"
            value={path}
            disabled={disabled}
            onChange={(event) => setPath(event.target.value)}
          />
        </label>
      </div>
      <div className="actions">
        <button
          disabled={disabled || !doc || !path.trim() || !title.trim()}
          onClick={() =>
            void (async () => {
              const saved = await session.saveProject(
                path,
                replace || doc?.path === path,
                title,
              );
              if (saved) {
                setPath(saved.path ?? path);
                setTitle(saved.summary.title);
              }
            })()
          }
        >
          Guardar proyecto
        </button>
        <button
          ref={openButton}
          disabled={!canOpen || !path.trim()}
          onClick={() => void requestOpen()}
        >
          Abrir proyecto
        </button>
        <button
          disabled={disabled}
          onClick={() => void session.refreshDocument()}
        >
          Consultar proyecto
        </button>
        <label>
          <input
            type="checkbox"
            checked={replace}
            disabled={disabled}
            onChange={(event) => setReplace(event.target.checked)}
          />{" "}
          Reemplazar otro archivo existente
        </label>
      </div>
      <dialog
        ref={confirmDialog}
        className="project-open-dialog"
        aria-labelledby="project-open-heading"
        aria-describedby="project-open-description"
        onCancel={(event) => {
          event.preventDefault();
          if (!session.busy) setOpenTarget(null);
        }}
      >
        {openTarget !== null && (
          <>
            <h3 id="project-open-heading">Cambios sin guardar</h3>
            <div
              className="project-open-paths"
              role="region"
              aria-label="Archivos de la operación"
              tabIndex={0}
            >
              <p id="project-open-description">
                Elige qué hacer con el proyecto actual antes de abrir{" "}
                <strong>{openTarget}</strong>.
              </p>
              {savedPath ? (
                <p>
                  Guardar el proyecto actual en <strong>{savedPath}</strong>.
                </p>
              ) : (
                <label>
                  Archivo para guardar el proyecto actual
                  <input
                    value={saveBeforeOpenPath}
                    disabled={disabled}
                    onChange={(event) =>
                      setSaveBeforeOpenPath(event.target.value)
                    }
                  />
                </label>
              )}
              {session.error && (
                <p className="error" role="alert">
                  {session.error.message}
                </p>
              )}
            </div>
            <div className="actions">
              <button
                className="primary"
                disabled={!canOpen || !saveDestination || !title.trim()}
                onClick={() => void confirmOpen(true)}
              >
                Guardar y abrir
              </button>
              <button
                disabled={!canOpen}
                onClick={() => void confirmOpen(false)}
              >
                Descartar y abrir
              </button>
              <button
                ref={cancelOpenButton}
                disabled={session.busy}
                onClick={() => setOpenTarget(null)}
              >
                Cancelar
              </button>
            </div>
          </>
        )}
      </dialog>
      <details>
        <summary>Samples del proyecto ({assets.length})</summary>
        {assets.length === 0 ? (
          <p className="muted">
            Carga WAV en el sampler para asignarlos al proyecto.
          </p>
        ) : (
          <ul>
            {assets.map(({ slot, asset }) => (
              <li key={slot}>
                Slot {slot}: {asset}
              </li>
            ))}
          </ul>
        )}
      </details>
      <div className="project-fields">
        <label>
          Frecuencia para preparar/exportar (Hz)
          <input
            type="number"
            min="100"
            max="192000"
            value={rate}
            disabled={disabled}
            onChange={(event) => setRate(event.target.value)}
          />
        </label>
        <label>
          Canales para preparar/exportar
          <select
            value={channels}
            disabled={disabled}
            onChange={(event) => setChannels(event.target.value)}
          >
            <option value="1">Mono</option>
            <option value="2">Estéreo</option>
          </select>
        </label>
      </div>
      <div className="actions">
        <button
          disabled={!canOpen || !validRate || assets.length === 0}
          onClick={() =>
            void session.prepareProjectSamples(Number(rate), Number(channels))
          }
        >
          Preparar samples del proyecto
        </button>
      </div>
      <p className="muted">
        Preparar no abre audio. Después, inicializa el proyecto desde el
        sampler. Exportar usa el modo, el contenido y la mezcla seleccionados y
        conserva la reproducción actual.
      </p>
      <div className="project-fields">
        <label>
          Archivo WAV del beat
          <input
            value={output}
            disabled={disabled}
            onChange={(event) => setOutput(event.target.value)}
          />
        </label>
        <label>
          Compases a exportar
          <input
            type="number"
            min="1"
            max="4096"
            value={arrangementMode ? "1" : bars}
            disabled={disabled || arrangementMode}
            onChange={(event) => setBars(event.target.value)}
          />
        </label>
        <label>
          Final del beat
          <select
            value={tail}
            disabled={disabled}
            onChange={(event) => setTail(event.target.value as BeatTailDto)}
          >
            <option value="finish">Completar colas de samples</option>
            <option value="cut">Cortar al final de los compases</option>
          </select>
        </label>
      </div>
      <div className="actions">
        <button
          disabled={
            disabled || !doc || !output.trim() || !validRate || !validBars
          }
          onClick={() =>
            void session.exportBeat({
              outputPath: output,
              sampleRate: Number(rate),
              channels: Number(channels),
              bars: arrangementMode ? 1 : Number(bars),
              blockSize: 256,
              tail,
            })
          }
        >
          Exportar beat
        </button>
      </div>
      {session.beatExport && (
        <p role="status" data-testid="beat-export-result">
          Última exportación: {session.beatExport.path} ·{" "}
          {session.beatExport.report.totalFrames} frames (
          {session.beatExport.report.musicalFrames} musicales +{" "}
          {session.beatExport.report.tailFrames} de cola) ·{" "}
          {session.beatExport.report.counters.started} notas iniciadas ·{" "}
          {session.beatExport.report.counters.poolFull} rechazadas por voces
          llenas.
        </p>
      )}
    </section>
  );
}
