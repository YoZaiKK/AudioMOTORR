# Automation diagnostics — stage 16.4

The dedicated release commands exercise **enabled** volume and pan automation
on the built-in piano instrument. No WAV assets are needed. These measurements
are separate from the stage 15 piano matrix, which had curves disabled.

```powershell
cargo build -p daw-cli --release --features rt-diagnostics --locked
.\target\release\daw-cli.exe automation-bench --channels 1
.\target\release\daw-cli.exe automation-bench --channels 2
.\target\release\daw-cli.exe devices
.\target\release\daw-cli.exe automation-native-check --device 'EXACT_INVENTORIED_ID' --sample-rate 48000 --channels 2 --curves dense --pattern dense --bpm 127.25
```

`offline-diagnostics` enables the benchmark without CPAL. Diagnostics require a
release build. Native execution additionally requires `native-audio` (included
in `rt-diagnostics`) and a nonempty explicit device ID; no fallback is accepted.
Duplicate, unknown, missing and out-of-range options fail before opening audio.

## Offline matrix and reference

Defaults are 48000 Hz stereo, dense one-bar piano, BPM 95.5/127.25/300, blocks
1/127/256/4096 and `--curves linear|hold|dense`: 36 cases per output layout.
`--pattern empty|beat|dense` and BPM 20 are optional additional cases.

Linear/hold fixtures have three points on each of eight lanes, at ticks
12/288/480, covering before-first holding and clamping at a song end inside a
segment. Dense fixtures fill all eight lanes × 32 points at ticks 0..372,
alternating outgoing linear/hold segments and exercising after-last holding.
Point identities are reversed to require chronological sorting at installation.
Values vary per channel across the full legal volume/pan ranges. Channel 3 is
muted throughout; active automation must preserve that mute. Mono ignores pan.

The existing independent analytical sine/voice/envelope reference accepts
per-frame mixer coefficients. A separate full scan of chronological fixtures
computes the expected curve values from an independently expressed rational
clock; it never calls the engine automation evaluator or reads its output to
construct reference PCM. Every sample, musical clock, final coefficient,
completion and voice counter is checked. A 5e-7 absolute PCM tolerance permits
floating-point interpolation/oscillator rounding. Tests cover all three note
workloads and partitions 1/127/4096 in both layouts.

Reference buffers, sorted fixtures, engine allocation and stopped warmup are
outside timing. Render alone is timed, while comparisons/snapshots remain
inside the processing allocation counter. Cases require zero allocations,
frees and bytes during processing; the control owner later frees two boxes.
p50/p99/max and maximum load use the actual final partial block size. Offline
load is diagnostic data, not a native callback deadline result.

## Native protocol

Run linear/hold/dense × BPM 95.5/127.25/300 on an inventoried supported output.
Record binary/source/log hashes, exact device/configuration and OS/driver data.
Keep every result, including failures and timing maxima.

Each case starts stopped with automation explicitly installed, warms at least
66 callbacks, plays, verifies the initial rational phase, pauses and verifies
frozen clocks, edits tempo/master gain while paused, resumes through song end
and natural tails, verifies completion, stops/resets and checks silence. It
then closes and repeats the full lifecycle in a fresh Beat session with the
same active curves/output. Empty first workloads remain silent; reopen still
requires positive finite signal.

At each control-side observation, the automation clock must match the piano
clock and independently scanned coefficients must match the whole reported
vector. Telemetry reports next phase and last applied coefficients, so either
the current or immediately preceding frame is valid during transport changes.
The muted channel must have zero meters. Manual-backend tests execute the same
protocol for all curve/note/layout combinations and fresh reopenings.

Require measured callbacks/frames, zero processing allocations/frees/bytes,
nonfinite samples and deadline misses. Metrics include stopped warmup and
controls. Collect explicit listening feedback during the identified session;
positive peak/counters do not establish hearing. No acoustic loopback,
end-to-end latency, unplug/stress or other-platform hardware claim is made.

## Acceptance and delivery

Revalidate actual desktop point edits, migration v4→v5 without rewrite on open,
portable save/relocation/reopen and byte-identical GUI/CLI exports across
partitions. Existing contract tests cover older migrations and strict errors.
Rebuild the bundled GUI after workspace tests, freeze the measured CLI and
package both with examples, screenshots, checksums and these observations.
Extract into a path with spaces; verify every hash and both GUI/CLI operation.
Record hosted CI only for the exact published SHA. Pending listening/CI remains
explicit and does not prevent recording completed local implementation.
