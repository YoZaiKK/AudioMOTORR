import { useLayoutEffect, useRef, useState } from "react";
import type { KeyboardEvent, ReactNode } from "react";
import { AutomationPanel } from "../features/audio/AutomationPanel";
import { NavigationPanel } from "../features/audio/NavigationPanel";
import { PianoPanel } from "../features/audio/PianoPanel";
import { MidiImportPanel } from "../features/audio/MidiImportPanel";
import { MidiExportPanel } from "../features/audio/MidiExportPanel";
import { RecordingPanel } from "../features/audio/RecordingPanel";
import { AudioPanel } from "../features/audio/AudioPanel";
import { useDawSession } from "../features/audio/useDawSession";
import { SignalGain, TransportBar } from "../features/transport/TransportBar";
import { EngineStatusPanel } from "../features/engine-status/EngineStatusPanel";
import { SamplerPanel } from "../features/audio/SamplerPanel";
import { MixerPanel } from "../features/audio/MixerPanel";
import { SequencerPanel } from "../features/audio/SequencerPanel";
import { ProjectPanel } from "../features/project/ProjectPanel";
import { LauncherPanel } from "../features/audio/LauncherPanel";
import { ArrangementPanel } from "../features/audio/ArrangementPanel";
import type { PlaybackModeDto } from "../shared/api/generated/api";

const views = [
  { id: "editor", label: "Editor" },
  { id: "files", label: "Archivos" },
  { id: "samples", label: "Sampler" },
  { id: "mixer", label: "Mezclador" },
  { id: "inputs", label: "Entradas" },
  { id: "diagnostics", label: "Diagnóstico" },
] as const;
type View = (typeof views)[number]["id"];

const modes: Record<PlaybackModeDto, string> = {
  pattern: "Patrón",
  launcher: "Clips y escenas",
  arrangement: "Arreglo",
  pianoRoll: "Piano roll",
};

const audioLabels = {
  uninitialized: "Audio cerrado",
  ready: "Audio listo",
  error: "Error de audio",
  shuttingDown: "Cerrando audio",
};

export function App() {
  const session = useDawSession();
  const [view, setView] = useState<View>("editor");
  const [draft, setDraft] = useState<{ version: number; title: string } | null>(
    null,
  );
  const content = useRef<HTMLElement>(null);
  const nextFocus = useRef<string | null>(null);
  const version = session.documentVersion;
  const doc = session.document;
  const savedTitle = doc?.summary.title ?? session.project?.title ?? "Proyecto";
  const title = draft?.version === version ? draft.title : savedTitle;
  const mode = session.launcherSettings?.mode ?? "pattern";
  const state = session.snapshot?.state;
  const nativeReady = session.native && session.connected && !session.busy;
  const closingDisabled =
    !nativeReady ||
    !state ||
    state === "uninitialized" ||
    state === "shuttingDown";
  const preparationHeld =
    !!session.preparation &&
    ["loading", "cancelling", "ready"].includes(session.preparation.state);
  const fileState = !doc
    ? "Proyecto sin consultar"
    : doc.dirty || title.trim() !== savedTitle
      ? "Cambios sin guardar"
      : doc.path
        ? "Proyecto guardado"
        : "Proyecto nuevo";

  useLayoutEffect(() => {
    if (content.current) content.current.scrollTop = 0;
    if (nextFocus.current) {
      document.getElementById(nextFocus.current)?.focus();
      nextFocus.current = null;
    }
  }, [view, mode, version]);

  function selectView(next: View, focus?: string) {
    if (next === view) {
      if (focus) document.getElementById(focus)?.focus();
      return;
    }
    nextFocus.current = focus ?? null;
    setView(next);
  }

  function onTabKey(event: KeyboardEvent<HTMLButtonElement>, index: number) {
    let target: number;
    switch (event.key) {
      case "ArrowRight":
        target = (index + 1) % views.length;
        break;
      case "ArrowLeft":
        target = (index + views.length - 1) % views.length;
        break;
      case "Home":
        target = 0;
        break;
      case "End":
        target = views.length - 1;
        break;
      default:
        return;
    }
    event.preventDefault();
    const next = views[target].id;
    selectView(next, `tab-${next}`);
  }

  const panels: Record<View, ReactNode> = {
    editor: (
      <>
        <div hidden={mode !== "pattern"}>
          <SequencerPanel session={session} />
        </div>
        <div hidden={mode !== "arrangement"}>
          <ArrangementPanel key={version} session={session} />
        </div>
        <div hidden={mode !== "pianoRoll"}>
          <PianoPanel key={version} session={session} />
        </div>
        <div hidden={mode !== "arrangement" && mode !== "pianoRoll"}>
          <NavigationPanel key={version} session={session} />
        </div>
        <div hidden={mode !== "launcher" && mode !== "arrangement"}>
          <LauncherPanel key={version} session={session} />
        </div>
        <div hidden={mode !== "pianoRoll"}>
          <MidiImportPanel session={session} />
          <MidiExportPanel session={session} />
        </div>
        <AutomationPanel key={version} session={session} />
      </>
    ),
    files: (
      <ProjectPanel
        key={version}
        session={session}
        title={title}
        setTitle={(value) => setDraft({ version, title: value })}
        onOpened={() => selectView("editor", "tab-editor")}
      />
    ),
    samples: <SamplerPanel session={session} />,
    mixer: <MixerPanel session={session} />,
    inputs: <RecordingPanel session={session} />,
    diagnostics: (
      <>
        <AudioPanel session={session} />
        <SignalGain session={session} />
        <EngineStatusPanel snapshot={session.snapshot} />
      </>
    ),
  };
  return (
    <div className="workspace">
      <header className="workspace-header">
        <div className="workspace-top">
          <div className="workspace-identity">
            <span className="workspace-brand">AudioMOTORR</span>
            <h1 title={savedTitle}>{savedTitle}</h1>
            <span
              role="status"
              data-testid="project-file-state"
              className={
                fileState === "Cambios sin guardar" ? "notice" : "muted"
              }
            >
              {fileState}
            </span>
          </div>
          <div className="workspace-file-actions">
            <button
              type="button"
              disabled={
                !nativeReady || state !== "uninitialized" || preparationHeld
              }
              onClick={() => selectView("files", "project-path")}
            >
              Abrir…
            </button>
            <button
              type="button"
              disabled={!nativeReady || !doc}
              onClick={() => selectView("files", "project-title")}
            >
              Guardar…
            </button>
          </div>
          <label className="workspace-mode">
            Modo del proyecto
            <select
              value={mode}
              disabled={
                !nativeReady ||
                !session.launcherSettings ||
                state !== "uninitialized"
              }
              onChange={async (event) => {
                const selected = await session.setPlaybackMode(
                  event.target.value as PlaybackModeDto,
                );
                if (selected) selectView("editor");
              }}
            >
              {Object.entries(modes).map(([id, label]) => (
                <option key={id} value={id}>
                  {label}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className="workspace-transport">
          <TransportBar session={session} />
          <div className="workspace-audio">
            <span
              role="status"
              className={state === "ready" ? "audio-ready" : "muted"}
            >
              {state
                ? audioLabels[state]
                : session.native
                  ? "Conectando con el servicio…"
                  : "Audio de escritorio"}
            </span>
            {state && state !== "uninitialized" && (
              <button
                disabled={closingDisabled}
                onClick={() => void session.shutdown()}
              >
                Cerrar audio
              </button>
            )}
            {session.recording?.audio.state === "recording" && (
              <span role="status" className="notice">
                Capturando WAV
              </span>
            )}
            {session.recording?.midi.take.state === "recording" && (
              <span role="status" className="notice">
                Toma MIDI en curso
              </span>
            )}
          </div>
        </div>
        <nav
          className="workspace-tabs"
          role="tablist"
          aria-label="Vistas del proyecto"
        >
          {views.map(({ id, label }, index) => (
            <button
              key={id}
              type="button"
              id={`tab-${id}`}
              role="tab"
              aria-controls={`view-${id}`}
              aria-selected={view === id}
              tabIndex={view === id ? 0 : -1}
              onKeyDown={(event) => onTabKey(event, index)}
              onClick={() => selectView(id)}
            >
              {label}
            </button>
          ))}
        </nav>
      </header>
      <main
        className="workspace-content"
        ref={content}
        aria-label="Área de trabajo"
      >
        {!session.native && (
          <p className="browser-notice">
            Vista de interfaz: requiere Tauri para audio
          </p>
        )}
        {session.error && (
          <div className="error" role="alert">
            <strong>{session.error.code}</strong>: {session.error.message}
          </div>
        )}
        {views.map(({ id }) => (
          <div
            key={id}
            id={`view-${id}`}
            className="workspace-view"
            role="tabpanel"
            aria-labelledby={`tab-${id}`}
            tabIndex={0}
            hidden={id !== view}
          >
            {panels[id]}
          </div>
        ))}
      </main>
    </div>
  );
}
