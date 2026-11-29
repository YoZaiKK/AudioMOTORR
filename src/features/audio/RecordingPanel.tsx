import { useState } from "react";
import type { DawSession } from "./useDawSession";
const takeLabels = {
  idle: "Sin toma",
  countIn: "Conteo previo",
  recording: "Grabando MIDI",
  ready: "Toma MIDI lista",
  failed: "Toma MIDI rechazada",
};
const audioLabels = {
  idle: "Sin captura",
  recording: "Grabando audio",
  ready: "WAV listo",
  cancelled: "Captura cancelada",
  failed: "Captura fallida",
};
export function RecordingPanel({ session }: { session: DawSession }) {
  const [port, setPort] = useState(""),
    [output, setOutput] = useState("");
  const [row, setRow] = useState(0),
    [channel, setChannel] = useState(0),
    [countIn, setCountIn] = useState(0),
    [grid, setGrid] = useState(0);
  const [input, setInput] = useState(""),
    [path, setPath] = useState("captura.wav"),
    [rate, setRate] = useState(48000),
    [channels, setChannels] = useState(1),
    [seconds, setSeconds] = useState(3),
    [slot, setSlot] = useState(0);
  const enabled = session.native && session.connected && !session.busy;
  const closed = session.snapshot?.state === "uninitialized";
  const piano = session.launcherSettings?.mode === "pianoRoll";
  const held =
    !!session.preparation &&
    ["loading", "cancelling", "ready"].includes(session.preparation.state);
  const status = session.recording,
    midi = status?.midi,
    take = midi?.take,
    audio = status?.audio;
  const taking = take?.state === "countIn" || take?.state === "recording";
  const pending = !!status?.pendingTakeId;
  const takeMatchesRequest = !pending || take?.id === status?.pendingTakeId;
  const waitingForTake = pending && !!midi?.connected && !takeMatchesRequest;
  const canApply =
    enabled &&
    closed &&
    !held &&
    pending &&
    take?.state === "ready" &&
    take.id === status.pendingTakeId &&
    !take.issue;
  const capturing = audio?.state === "recording";
  const validAudio =
    !!input &&
    !!path.trim() &&
    Number.isInteger(seconds) &&
    seconds >= 1 &&
    seconds <= 10 &&
    rate * seconds <= 1048576;
  return (
    <section
      className="panel recording-panel"
      aria-labelledby="recording-heading"
    >
      <span className="eyebrow">Interpretación · tomas revisables</span>
      <h2 id="recording-heading">Entradas y grabación</h2>
      <div className="actions">
        <button
          disabled={!enabled}
          onClick={() => void session.refreshInputs()}
        >
          Actualizar entradas MIDI y audio
        </button>
        <button
          disabled={!enabled}
          onClick={() => void session.refreshRecording()}
        >
          Consultar tomas
        </button>
      </div>
      <div className="midi-monitor-controls">
        <h3>MIDI en vivo</h3>
        <p>
          Abre un puerto para tocar la senoide del piano. La monitorización
          inicia audio y transporte con un instrumento vacío; las notas del
          proyecto se conservan. Selecciona primero el modo Piano roll.
        </p>
        <div className="project-fields">
          <label>
            Puerto MIDI de entrada
            <select
              value={port}
              disabled={!enabled || !closed}
              onChange={(e) => setPort(e.target.value)}
            >
              <option value="">Selecciona un puerto</option>
              {(session.midiInputs ?? []).map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            Salida del monitor MIDI
            <select
              value={output}
              disabled={!enabled || !closed}
              onChange={(e) => setOutput(e.target.value)}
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
            Pista de la toma MIDI
            <select
              value={row}
              disabled={!enabled || !closed || pending}
              onChange={(e) => setRow(Number(e.target.value))}
            >
              {[0, 1, 2, 3].map((n) => (
                <option key={n} value={n}>
                  Piano {n + 1}
                </option>
              ))}
            </select>
          </label>
          <label>
            Canal MIDI
            <select
              value={channel}
              disabled={!enabled || !closed}
              onChange={(e) => setChannel(Number(e.target.value))}
            >
              <option value="0">Todos</option>
              {Array.from({ length: 16 }, (_, i) => (
                <option key={i} value={i + 1}>
                  {i + 1}
                </option>
              ))}
            </select>
          </label>
        </div>
        {session.inputsLoaded && !session.midiInputs.length && (
          <p>
            No se detectaron puertos MIDI de entrada. Conecta un controlador o
            puerto virtual y actualiza la lista.
          </p>
        )}
        <div className="actions">
          <button
            disabled={!enabled || !closed || !piano || held || !port || pending}
            onClick={() =>
              void session.openMidiMonitor({
                inputId: port,
                outputId: output || null,
                sampleRate: 48000,
                channels: 2,
                row,
                channel: channel || null,
              })
            }
          >
            Abrir MIDI y monitorizar
          </button>
          <button
            disabled={!enabled || !midi?.connected}
            onClick={() => void session.closeMidiMonitor()}
          >
            Cerrar monitor MIDI y audio
          </button>
        </div>
        {midi && (
          <p className="recording-status" data-testid="midi-monitor-status">
            {midi.connected ? "MIDI conectado" : "MIDI cerrado"} ·{" "}
            {midi.received} eventos · {midi.ignored} ignorados · {midi.invalid}{" "}
            inválidos · {midi.lateEvents} tardíos · {midi.voiceRejections}{" "}
            rechazos de voces
          </p>
        )}
        {midi?.inputFailure && <p role="alert">{midi.inputFailure}</p>}
      </div>
      <div className="midi-take-controls">
        <h3>Toma MIDI al piano roll</h3>
        <p>
          La toma usa la duración del piano (
          {session.document?.pianoRoll?.bars ?? 4} compases), reinicia el
          transporte del monitor y conserva el proyecto hasta aceptarla. El
          conteo previo es visual; las notas anteriores al inicio no se graban.
          Sustain, programas y otros controles se ignoran y se cuentan.
        </p>
        <div className="project-fields">
          <label>
            Compases de conteo previo
            <select
              value={countIn}
              disabled={!enabled || taking || pending}
              onChange={(e) => setCountIn(Number(e.target.value))}
            >
              {[0, 1, 2, 3, 4].map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </label>
          <label>
            Cuantización al aceptar
            <select
              value={grid}
              disabled={!enabled || taking}
              onChange={(e) => setGrid(Number(e.target.value))}
            >
              <option value="0">Sin cuantizar</option>
              {[6, 12, 24, 48, 96].map((n) => (
                <option key={n} value={n}>
                  {n} ticks
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className="actions">
          <button
            disabled={
              !enabled ||
              !midi?.connected ||
              !!midi.inputFailure ||
              pending ||
              taking
            }
            onClick={() => void session.startMidiTake(countIn)}
          >
            Grabar toma MIDI
          </button>
          <button
            disabled={!enabled || !taking}
            onClick={() => void session.finishMidiTake()}
          >
            Finalizar toma MIDI
          </button>
        </div>
        {take && (
          <p role="status" data-testid="midi-take-status">
            {waitingForTake
              ? "Inicio de toma solicitado; esperando confirmación del motor"
              : takeLabels[take.state]}{" "}
            · {takeMatchesRequest ? take.notes.length : 0}/64 notas ·{" "}
            {take.state === "countIn"
              ? `${(take.countInRemainingTicks / 96).toFixed(2)} pulsos previos · `
              : ""}
            {(take.tick / 96).toFixed(2)} pulsos · {take.closedHeld} notas
            cerradas al finalizar
          </p>
        )}
        {take?.issue && <p role="alert">{take.issue}</p>}
        {!!take?.notes.length && takeMatchesRequest && (
          <figure className="midi-preview">
            <figcaption>
              Vista previa de la toma · Piano {(midi?.row ?? 0) + 1}
            </figcaption>
            <svg
              viewBox="0 0 960 132"
              role="img"
              aria-label="Notas de la toma MIDI"
            >
              <rect width="960" height="132" fill="#131a23" />
              {take.notes.map((n, id) => (
                <rect
                  key={id}
                  x={(n.start / (take.bars * 384)) * 960}
                  y={(84 - n.pitch) * 2 + 4}
                  width={Math.max(1, (n.length / (take.bars * 384)) * 960)}
                  height="2"
                  fill="#79d9bb"
                />
              ))}
            </svg>
          </figure>
        )}
        <p>
          Finaliza la toma y cierra el monitor antes de aceptarla. Se reemplaza
          solo su pista; las demás notas, mezcla, curvas y bucles se conservan.
          Una toma con errores no se puede aplicar. Cerrar audio durante una
          toma activa la rechaza.
        </p>
        <div className="actions">
          <button
            className="primary"
            disabled={!canApply}
            onClick={() =>
              take &&
              void session.applyMidiTake({
                takeId: take.id,
                quantizeTicks: grid,
              })
            }
          >
            Aceptar toma MIDI en su pista
          </button>
          <button
            disabled={!enabled || !pending || taking || waitingForTake}
            onClick={() => void session.discardMidiTake()}
          >
            Descartar toma MIDI
          </button>
        </div>
      </div>
      <div className="audio-capture-controls">
        <h3>Capturar audio a WAV</h3>
        <p>
          Selecciona una entrada y un archivo nuevo. Se graban hasta 10 segundos
          y 1048576 frames en WAV float32. La captura no activa monitorización
          ni compensa latencia automáticamente.
        </p>
        <div className="project-fields">
          <label>
            Entrada de audio
            <select
              value={input}
              disabled={!enabled || capturing}
              onChange={(e) => {
                setInput(e.target.value);
                const device = session.audioInputs.find(
                  (d) => d.id === e.target.value,
                );
                const supported =
                  device?.configs.find(
                    (c) =>
                      [1, 2].includes(c.channels) &&
                      ["f32", "i16", "u16"].includes(c.sampleFormat) &&
                      c.minSampleRate <= 48000 &&
                      c.maxSampleRate >= 48000,
                  ) ??
                  device?.configs.find(
                    (c) =>
                      [1, 2].includes(c.channels) &&
                      ["f32", "i16", "u16"].includes(c.sampleFormat),
                  );
                if (supported) {
                  setChannels(supported.channels);
                  setRate(
                    supported.minSampleRate <= 48000 &&
                      supported.maxSampleRate >= 48000
                      ? 48000
                      : supported.minSampleRate,
                  );
                }
              }}
            >
              <option value="">Selecciona una entrada</option>
              {(session.audioInputs ?? []).map((d) => (
                <option key={d.id} value={d.id}>
                  {d.name}
                </option>
              ))}
            </select>
          </label>
          <label>
            Archivo WAV de captura
            <input
              value={path}
              disabled={!enabled || capturing}
              onChange={(e) => setPath(e.target.value)}
            />
          </label>
          <label>
            Frecuencia de captura
            <select
              value={rate}
              disabled={!enabled || capturing}
              onChange={(e) => setRate(Number(e.target.value))}
            >
              {[8000, 44100, 48000, 96000, 192000].map((n) => (
                <option key={n} value={n}>
                  {n} Hz
                </option>
              ))}
            </select>
          </label>
          <label>
            Canales de captura
            <select
              value={channels}
              disabled={!enabled || capturing}
              onChange={(e) => setChannels(Number(e.target.value))}
            >
              <option value="1">Mono</option>
              <option value="2">Estéreo</option>
            </select>
          </label>
          <label>
            Segundos de captura
            <input
              type="number"
              min="1"
              max={Math.min(10, Math.floor(1048576 / rate))}
              step="1"
              value={seconds}
              disabled={!enabled || capturing}
              onChange={(e) => setSeconds(Number(e.target.value))}
            />
          </label>
        </div>
        <div className="actions">
          <button
            disabled={!enabled || capturing || !validAudio}
            onClick={() =>
              void session.startAudioCapture({
                inputId: input,
                path,
                sampleRate: rate,
                channels,
                seconds,
              })
            }
          >
            Grabar entrada a WAV
          </button>
          <button
            disabled={!enabled || !capturing}
            onClick={() => void session.finishAudioCapture()}
          >
            Finalizar captura WAV
          </button>
          <button
            disabled={!enabled || !capturing}
            onClick={() => void session.cancelAudioCapture()}
          >
            Cancelar captura y eliminar archivo nuevo
          </button>
        </div>
        {audio && (
          <p
            role="status"
            className="recording-status"
            data-testid="audio-capture-status"
          >
            {audioLabels[audio.state]} · {audio.frames}/{audio.maxFrames} frames
            · pico {audio.peak.toFixed(4)} · {audio.droppedSamples} muestras
            perdidas{audio.path ? ` · ${audio.path}` : ""}
            {audio.captureLatencyUs !== null
              ? ` · retraso observado ${audio.captureLatencyUs} µs`
              : ""}
          </p>
        )}
        {audio?.error && <p role="alert">{audio.error}</p>}
        <label>
          Slot para el WAV capturado
          <select
            value={slot}
            disabled={!enabled || held}
            onChange={(e) => setSlot(Number(e.target.value))}
          >
            {Array.from({ length: 16 }, (_, n) => (
              <option key={n} value={n}>
                {n + 1}
              </option>
            ))}
          </select>
        </label>
        <p>
          Con audio cerrado, puedes preparar el WAV junto a los assets
          existentes. Todos deben usar la frecuencia de captura. Después guarda
          el proyecto para conservar la referencia portable.
        </p>
        <div className="actions">
          <button
            disabled={!enabled || !closed || held || audio?.state !== "ready"}
            onClick={() => void session.prepareCapturedSample(slot)}
          >
            Preparar WAV capturado en sampler
          </button>
        </div>
      </div>
    </section>
  );
}
