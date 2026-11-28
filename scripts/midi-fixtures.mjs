import { mkdir, writeFile } from "node:fs/promises";
import process from "node:process";
import { Buffer } from "node:buffer";
import console from "node:console";
import { resolve, join } from "node:path";
import { createHash } from "node:crypto";
const directory = resolve(process.argv[2] ?? "target/midi-fixtures");
function vlq(n) {
  const bytes = [n & 127];
  while ((n >>>= 7) !== 0) bytes.unshift((n & 127) | 128);
  return bytes;
}
function event(t, delta, data) {
  t.push(...vlq(delta), ...data);
}
function smf(format, ppqn, tracks) {
  const header = Buffer.alloc(14);
  header.write("MThd");
  header.writeUInt32BE(6, 4);
  header.writeUInt16BE(format, 8);
  header.writeUInt16BE(tracks.length, 10);
  header.writeUInt16BE(ppqn, 12);
  return Buffer.concat([
    header,
    ...tracks.map((t) => {
      const h = Buffer.alloc(8);
      h.write("MTrk");
      h.writeUInt32BE(t.length, 4);
      return Buffer.concat([h, Buffer.from(t)]);
    }),
  ]);
}
const conductor = [0, 255, 81, 3, 7, 161, 32, 0, 255, 88, 4, 4, 2, 24, 8];
event(conductor, 1920, [255, 47, 0]);
const tracks = [conductor];
for (let row = 0; row < 4; row++) {
  const t = [];
  const name = Buffer.from(`Piano ${row + 1}`);
  event(t, 0, [255, 3, name.length, ...name]);
  for (let id = 0; id < 3; id++) {
    event(t, id === 0 ? 0 : 240, [144 | row, 60 + row * 3 + id, 100 - id * 10]);
    event(t, 240, [128 | row, 60 + row * 3 + id, 0]);
  }
  event(t, 720, [255, 47, 0]);
  tracks.push(t);
}
const running = [0, 192, 5, 0, 144, 60, 100];
event(running, 1, [64, 90]);
event(running, 2, [60, 0]);
event(running, 1, [64, 0]);
event(running, 1, [255, 47, 0]);
const variable = tracks.map((t) => [...t]);
variable[0] = [0, 255, 81, 3, 7, 161, 32];
event(variable[0], 480, [255, 81, 3, 6, 26, 128]);
event(variable[0], 1440, [255, 47, 0]);
await mkdir(directory);
const files = [];
for (const [name, bytes] of [
  ["four-parts.mid", smf(1, 480, tracks)],
  ["running-rounded.mid", smf(0, 100, [running])],
  ["variable-tempo.mid", smf(1, 480, variable)],
  ["truncated.mid", smf(1, 480, tracks).subarray(0, 31)],
]) {
  await writeFile(join(directory, name), bytes, { flag: "wx" });
  files.push({
    name,
    bytes: bytes.length,
    sha256: createHash("sha256").update(bytes).digest("hex"),
  });
}
await writeFile(
  join(directory, "manifest.json"),
  JSON.stringify(
    {
      generator: "scripts/midi-fixtures.mjs",
      copyright: "Original synthetic fixtures; no third-party music",
      files,
      expected: {
        "four-parts.mid": {
          format: 1,
          ppqn: 480,
          bpm: 120,
          parts: 4,
          notes_per_part: 3,
          bars: 1,
          start_ticks: [0, 96, 192],
          length_ticks: 48,
        },
        "running-rounded.mid": "Requires explicit lossy acknowledgement",
        "variable-tempo.mid":
          "Preview reports unsupported tempo changes; import rejected",
        "truncated.mid": "Preview rejected",
      },
    },
    null,
    2,
  ) + "\n",
  { flag: "wx" },
);
console.log(`Prepared MIDI fixtures in ${directory}`);
