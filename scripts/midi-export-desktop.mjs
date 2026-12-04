import assert from "node:assert/strict";
import { Buffer } from "node:buffer";
import process from "node:process";
import console from "node:console";
import { setTimeout, clearTimeout } from "node:timers";
import { readFile, writeFile, mkdir } from "node:fs/promises";
import { resolve, join } from "node:path";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { setTimeout as delay } from "node:timers/promises";
const [port, cli, fixture, output, executable, native, captureDocs] =
  process.argv.slice(2);
const root = resolve(output, `case-${Date.now()}`);
await mkdir(root, { recursive: true });
const hash = (b) => createHash("sha256").update(b).digest("hex");
async function until(check, name) {
  const end = Date.now() + 30000;
  while (Date.now() < end) {
    const value = await check();
    if (value) return value;
    await delay(60);
  }
  throw Error(`Timeout: ${name}`);
}
const page = await until(async () => {
  try {
    return (
      await (
        await globalThis.fetch(`http://127.0.0.1:${port}/json/list`)
      ).json()
    ).find((p) => p.type === "page" && p.url.includes("tauri.localhost"));
  } catch {
    return null;
  }
}, "WebView2 page");
const socket = new globalThis.WebSocket(page.webSocketDebuggerUrl);
await new Promise((ok, no) => {
  socket.addEventListener("open", ok, { once: true });
  socket.addEventListener("error", no, { once: true });
});
let next = 0;
const pending = new Map(),
  errors = [];
socket.addEventListener("message", (e) => {
  const m = JSON.parse(String(e.data));
  if (m.method === "Runtime.exceptionThrown") errors.push(m.params);
  const entry = pending.get(m.id);
  if (entry) {
    pending.delete(m.id);
    clearTimeout(entry.timer);
    if (m.error) entry.reject(Error(JSON.stringify(m.error)));
    else entry.resolve(m.result);
  }
});
function send(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++next,
      timer = setTimeout(() => {
        pending.delete(id);
        reject(Error(`CDP timeout: ${method}`));
      }, 20000);
    pending.set(id, { resolve, reject, timer });
    socket.send(JSON.stringify({ id, method, params }));
  });
}
async function evaluate(expression) {
  const r = await send("Runtime.evaluate", {
    expression,
    awaitPromise: true,
    returnByValue: true,
  });
  if (r.exceptionDetails) throw Error(JSON.stringify(r.exceptionDetails));
  return r.result.value;
}
const invoke = (name, args = {}) =>
  evaluate(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(name)},${JSON.stringify(args)})`,
  );
const document = () => invoke("get_project_document"),
  snapshot = () => invoke("get_engine_snapshot");
const control = (name) =>
  `[...document.querySelectorAll('label')].find(l=>l.textContent.trim().startsWith(${JSON.stringify(name)}))?.control`;
async function change(name, value) {
  await until(
    () => evaluate(`!!(${control(name)})&&!(${control(name)}).disabled`),
    name,
  );
  await evaluate(
    `(()=>{const e=${control(name)};Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?HTMLSelectElement.prototype:HTMLInputElement.prototype,'value').set.call(e,${JSON.stringify(String(value))});e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));})()`,
  );
}
const button = (name) =>
  `[...document.querySelectorAll('button')].find(b=>b.textContent.trim()===${JSON.stringify(name)})`;
async function click(name) {
  await until(
    () => evaluate(`!!(${button(name)})&&!(${button(name)}).disabled`),
    name,
  );
  await evaluate(`${button(name)}.click()`);
}
const disabled = () => evaluate(`${button("Guardar MIDI del piano")}.disabled`);
const visit = (id) =>
  evaluate(`document.getElementById(${JSON.stringify(`tab-${id}`)}).click()`);
async function refreshDocument() {
  await visit("files");
  await click("Consultar proyecto");
  await until(
    () => evaluate(`!(${button("Consultar proyecto")}).disabled`),
    "document refreshed",
  );
  await visit("editor");
}
async function open(discardChanges = false) {
  await click("Abrir…");
  await change("Archivo de proyecto", fixture);
  await click("Abrir proyecto");
  if (discardChanges) await click("Descartar y abrir");
  return until(async () => {
    const d = await document();
    return d.summary.title === "Intercambio MIDI: pistas y silencio" &&
      !d.dirty &&
      (await evaluate(
        "document.getElementById('tab-editor').getAttribute('aria-selected') === 'true'",
      ))
      ? d
      : null;
  }, "fixture opened");
}
async function review() {
  await click("Revisar exportación MIDI");
  await until(
    () =>
      evaluate("!!document.querySelector('[data-testid=midi-export-preview]')"),
    "export review",
  );
}
async function acknowledge() {
  await evaluate(
    "document.querySelector('.midi-export-panel input[type=checkbox]').click()",
  );
  await until(async () => !(await disabled()), "rounding acknowledged");
}
async function save(path) {
  await change("Archivo MIDI de salida", path);
  await click("Guardar MIDI del piano");
  await until(
    () =>
      evaluate(
        "document.querySelector('[data-testid=midi-export-result]')?.textContent.includes(" +
          JSON.stringify(path) +
          ")",
      ),
    "MIDI saved",
  );
  return readFile(path);
}
function command(args) {
  const r = spawnSync(cli, args, { encoding: "utf8" });
  assert.equal(r.status, 0, r.stderr);
  return r.stdout;
}
const notes = (rows) =>
  rows.map((row) =>
    row
      .filter(Boolean)
      .map((n) => [n.pitch, n.velocity, n.start, n.length])
      .sort((a, b) => JSON.stringify(a).localeCompare(JSON.stringify(b))),
  );
// Independent byte-level decoder for the export subset. It does not use the app parser.
function inspect(bytes) {
  assert.equal(bytes.toString("ascii", 0, 4), "MThd");
  assert.equal(bytes.readUInt32BE(4), 6);
  assert.equal(bytes.readUInt16BE(8), 1);
  assert.equal(bytes.readUInt16BE(10), 5);
  assert.equal(bytes.readUInt16BE(12), 96);
  let at = 14;
  const tracks = [];
  for (let track = 0; track < 5; track++) {
    assert.equal(bytes.toString("ascii", at, at + 4), "MTrk");
    const end = at + 8 + bytes.readUInt32BE(at + 4);
    at += 8;
    let tick = 0;
    const active = new Map(),
      result = { notes: [], meta: [], end: 0 };
    function vlq() {
      let value = 0;
      for (let n = 0; n < 4; n++) {
        assert.ok(at < end);
        const b = bytes[at++];
        value = value * 128 + (b & 127);
        if (b < 128) return value;
      }
      throw Error("Invalid VLQ");
    }
    while (at < end) {
      tick += vlq();
      const status = bytes[at++];
      if (status === 255) {
        const kind = bytes[at++],
          length = vlq(),
          data = [...bytes.subarray(at, at + length)];
        at += length;
        result.meta.push({ tick, kind, data });
        if (kind === 47) {
          assert.equal(at, end);
          assert.equal(length, 0);
          result.end = tick;
        }
      } else {
        assert.ok((status & 240) === 144 || (status & 240) === 128);
        const pitch = bytes[at++],
          velocity = bytes[at++],
          channel = status & 15,
          key = `${channel}/${pitch}`;
        assert.equal(channel, track - 1);
        if ((status & 240) === 144) {
          assert.ok(velocity > 0 && !active.has(key));
          active.set(key, { tick, velocity });
        } else {
          assert.equal(velocity, 0);
          const start = active.get(key);
          assert.ok(start);
          result.notes.push({
            pitch,
            velocity: start.velocity,
            start: start.tick,
            length: tick - start.tick,
          });
          active.delete(key);
        }
      }
    }
    assert.equal(at, end);
    assert.equal(active.size, 0);
    assert.equal(result.end, 3072);
    tracks.push(result);
  }
  assert.equal(at, bytes.length);
  assert.deepEqual(tracks[0].meta[0], {
    tick: 0,
    kind: 81,
    data: [7, 49, 217],
  });
  assert.deepEqual(tracks[0].meta[1], {
    tick: 0,
    kind: 88,
    data: [4, 2, 24, 8],
  });
  for (let row = 0; row < 4; row++)
    assert.deepEqual(tracks[row + 1].meta[0], {
      tick: 0,
      kind: 32,
      data: [row],
    });
  return tracks;
}
async function capture() {
  const captures = [];
  for (const width of [1000, 360]) {
    await send("Emulation.setDeviceMetricsOverride", {
      width,
      height: 900,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await evaluate(
      "document.querySelector('.workspace-content').scrollTop = 0",
    );
    await evaluate(
      "new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))",
    );
    const layout = await evaluate(
      "(()=>{const content=document.querySelector('.workspace-content');const r=document.querySelector('.midi-export-panel').getBoundingClientRect();const header=content.getBoundingClientRect().top;return{top:Math.floor(r.top+content.scrollTop-header-8),height:Math.ceil(header+r.height+16),width:innerWidth,pageWidth:document.documentElement.scrollWidth};})()",
    );
    assert.ok(layout.pageWidth <= width);
    await send("Emulation.setDeviceMetricsOverride", {
      width,
      height: layout.height,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await evaluate(
      `document.querySelector('.workspace-content').scrollTop = ${layout.top}`,
    );
    await evaluate(
      "new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))",
    );
    const visible = await evaluate(
      "(()=>{const r=document.querySelector('.midi-export-panel').getBoundingClientRect();return{top:r.top,bottom:r.bottom,height:innerHeight,header:document.querySelector('.workspace-content').getBoundingClientRect().top};})()",
    );
    assert.ok(
      visible.top >= visible.header && visible.bottom <= visible.height,
      "Clipped export panel",
    );
    const png = Buffer.from(
      (
        await send("Page.captureScreenshot", {
          format: "png",
          captureBeyondViewport: false,
        })
      ).data,
      "base64",
    );
    const path =
      captureDocs === "True"
        ? `docs/screenshots/midi-export-${width}.png`
        : join(root, `midi-export-${width}.png`);
    await writeFile(path, png);
    captures.push({ path, sha256: hash(png), layout });
  }
  return captures;
}
try {
  await send("Runtime.enable");
  await until(
    () =>
      evaluate(
        `!!(${control("Archivo MIDI de salida")})&&!(${control("Archivo MIDI de salida")}).disabled`,
      ),
    "connected UI",
  );
  const before = await open();
  assert.equal(await disabled(), true);
  await review();
  assert.equal(await disabled(), true);
  await acknowledge();
  await change("Archivo MIDI de salida", " ");
  assert.equal(await disabled(), true);
  await change("Archivo MIDI de salida", join(root, "piano.mid"));
  const captures = await capture(),
    bytes = await save(join(root, "piano.mid")),
    tracks = inspect(bytes);
  assert.deepEqual(
    notes(tracks.slice(1).map((t) => t.notes)),
    notes(before.pianoRoll.rows),
  );
  assert.deepEqual(await document(), before);
  const cliOutput = join(root, "cli.mid");
  const cliReport = JSON.parse(
    command([
      "export-midi",
      "--project",
      fixture,
      "--output",
      cliOutput,
      "--allow-tempo-rounding",
    ]),
  );
  assert.deepEqual(await readFile(cliOutput), bytes);
  await click("Guardar MIDI del piano");
  await until(
    () =>
      evaluate(
        "document.querySelector('[role=alert]')?.textContent.includes('not overwritten')",
      ),
    "existing output rejected",
  );
  assert.deepEqual(await readFile(join(root, "piano.mid")), bytes);
  assert.deepEqual(await document(), before);
  assert.equal(
    await evaluate(
      "!!document.querySelector('[data-testid=midi-export-result]')",
    ),
    false,
  );
  let live = null;
  if (native === "True") {
    const devices = await invoke("list_output_devices"),
      device = devices.find((d) => d.isDefault) ?? devices[0];
    assert.ok(device, "Native output required");
    await change("Salida del piano", device.id);
    await click("Inicializar instrumento de piano");
    await click("Play");
    const playing = await until(async () => {
      const s = await snapshot();
      return s.engine?.transport === "playing" ? s : null;
    }, "native playing");
    assert.deepEqual(await save(join(root, "active.mid")), bytes);
    const after = await snapshot();
    assert.equal(after.state, "ready");
    assert.equal(after.engine.transport, "playing");
    assert.deepEqual(await document(), before);
    await click("Stop");
    await click("Cerrar audio");
    await until(
      async () => (await snapshot()).state === "uninitialized",
      "audio closed",
    );
    live = { device, playing, after };
  }
  await refreshDocument();
  await until(
    () =>
      evaluate(
        "document.querySelector('.midi-export-panel')?.textContent.includes('El proyecto cambió')",
      ),
    "review invalidated",
  );
  assert.equal(
    await evaluate(
      "!!document.querySelector('[data-testid=midi-export-preview]')",
    ),
    false,
  );
  await invoke("piano_edit", {
    request: {
      edit: "set",
      row: 0,
      id: 1,
      note: { pitch: 60, velocity: 100, start: 48, length: 96 },
    },
  });
  await refreshDocument();
  await review();
  assert.equal(await disabled(), true);
  assert.ok(
    await evaluate(
      "document.querySelector('.midi-export-panel [role=alert]')?.textContent.includes('overlapping')",
    ),
  );
  await invoke("project_set_playback_mode", { mode: "pattern" });
  await refreshDocument();
  assert.ok(
    await evaluate(
      "!!document.querySelector('.midi-export-panel').closest('[hidden]')",
    ),
  );
  const unsupported = await invoke("midi_export_preview");
  assert.ok(
    unsupported.issues.some((issue) => issue.includes("Piano roll mode")),
  );
  await open(true);
  await change("Archivo MIDI", join(root, "piano.mid"));
  await click("Analizar MIDI");
  await until(
    () =>
      evaluate(
        "document.querySelector('[data-testid=midi-summary]')?.textContent.includes('4 partes')",
      ),
    "four MIDI parts",
  );
  for (let row = 0; row < 4; row++)
    await evaluate(
      `document.querySelector('[aria-label="Importar pista ${row + 2} canal ${row + 1}"]').click()`,
    );
  await click("Reemplazar piano con selección MIDI");
  await until(
    () => evaluate("!!document.querySelector('[data-testid=midi-applied]')"),
    "reimported",
  );
  const imported = await document();
  assert.deepEqual(
    notes(imported.pianoRoll.rows),
    notes(before.pianoRoll.rows),
  );
  assert.equal(imported.pianoRoll.bars, 8);
  assert.equal(imported.summary.tempo, 60000000 / 471513);
  assert.equal(imported.loopSettings.enabled, false);
  assert.equal(imported.automation.enabled, false);
  assert.deepEqual(imported.mixer, before.mixer);
  const importedPath = join(root, "roundtrip.json");
  await click("Guardar…");
  await change("Archivo de proyecto", importedPath);
  await click("Guardar proyecto");
  await until(async () => !(await document()).dirty, "roundtrip saved");
  // Compare one-pass PCM with source normalized only for MIDI's documented omissions.
  const source = JSON.parse(await readFile(fixture, "utf8"));
  source.bpm = 60000000 / 471513;
  source.loop_settings.enabled = false;
  source.automation.enabled = false;
  const normalized = join(root, "normalized.json");
  await writeFile(normalized, JSON.stringify(source));
  const wavs = [];
  for (const [name, path, block] of [
    ["before", normalized, "127"],
    ["after", importedPath, "4096"],
  ]) {
    const wav = join(root, `${name}.wav`);
    command([
      "export-beat",
      "--project",
      path,
      "--output",
      wav,
      "--sample-rate",
      "8000",
      "--block-size",
      block,
    ]);
    wavs.push(await readFile(wav));
  }
  assert.deepEqual(wavs[0], wavs[1]);
  assert.deepEqual(errors, []);
  const evidence = {
    recorded_utc: new Date().toISOString(),
    runtime: "Bundled Tauri/WebView2 debug",
    executable_sha256: hash(await readFile(executable)),
    cli_sha256: hash(await readFile(cli)),
    fixture_sha256: hash(await readFile(fixture)),
    case_root: root,
    before,
    tracks,
    cliReport,
    midi: { bytes: bytes.length, sha256: hash(bytes) },
    live,
    imported,
    wav: { bytes: wavs[0].length, sha256: hash(wavs[0]) },
    captures,
    errors,
  };
  await writeFile(
    join(root, "acceptance.json"),
    JSON.stringify(evidence, null, 2) + "\n",
  );
  await writeFile(
    resolve(output, "latest.json"),
    JSON.stringify(evidence, null, 2) + "\n",
  );
  console.log(
    JSON.stringify(
      {
        case_root: root,
        midi: evidence.midi,
        wav: evidence.wav,
        native: !!live,
        captures,
      },
      null,
      2,
    ),
  );
} finally {
  socket.close();
}
