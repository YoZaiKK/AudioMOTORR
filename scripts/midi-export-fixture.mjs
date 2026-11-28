import { readFile, writeFile } from "node:fs/promises";
import process from "node:process";
import console from "node:console";
// Reuse the portable v6 shell; replace only composition and descriptive fields.
const project = JSON.parse(
  await readFile("docs/examples/navigation-loop.json", "utf8"),
);
project.title = "Intercambio MIDI: pistas y silencio";
project.bpm = 127.25;
project.piano_roll = {
  bars: 8,
  rows: Array.from({ length: 4 }, () => Array(64).fill(null)),
};
for (const [row, id, pitch, velocity, start, length] of [
  [0, 17, 60, 100, 0, 96],
  [0, 63, 60, 90, 96, 96],
  [0, 0, 64, 80, 0, 192],
  [2, 32, 24, 1, 1, 1],
  [3, 61, 84, 127, 383, 385],
])
  project.piano_roll.rows[row][id] = { pitch, velocity, start, length };
const output = process.argv[2] ?? "docs/examples/midi-export.json";
await writeFile(output, JSON.stringify(project, null, 2) + "\n", {
  flag: "wx",
});
console.log(output);
