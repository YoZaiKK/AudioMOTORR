# Piano diagnostics — stage 15.5

`piano-bench` and `piano-native-check` are release-only opt-in commands.
`offline-diagnostics` runs without CPAL; `rt-diagnostics` also enables native
audio. No WAVs are required. Invalid/duplicate options fail before opening;
native requires an explicit nonempty device ID and an exact supported output
configuration. Neither command infers listening from processing metrics.

## Offline reference and measurement

Default matrix per layout: 48 kHz, blocks 1/127/256/4096, Empty/Beat/Dense at
95.5/127.25/300 BPM, one bar plus the 5 ms release. Mono/stereo are selected
with `--channels`; both runs make 72 cases. Optional flags choose a block,
pattern and BPM preset (also 20). Beat has 32 notes over four tracks. Dense has
256 notes, deterministic simultaneous conflicts and reject-newest voice overflow.
Pitches, velocities, note-offs, gain and pan vary; Empty proves silence.

An independent analytic sine/envelope reference converts integer quarter-BPM
event positions to ceil-rounded frames, orders events, assigns its own 16 voices
and renders its own PCM sums. It does not query engine voices or scheduling.
Every sample must agree within 5e-7; completion, phase, voices and attempted/
started/rejected counts must agree exactly. Expected buffers are allocated
outside timing. 64 stopped renders warm the engine, then render alone is timed;
comparison and snapshot work remain inside the allocation measurement. Processing
must allocate/free zero bytes; the owner subsequently frees its one player Box.
p50/p99/max and maximum load use actual rendered frames, including the final
partial block. Offline load is not a native callback deadline measurement.

## Native lifecycle and physical matrix

Defaults: stereo 48 kHz, Beat at 127.25 BPM. Options select supported 8000–192000
Hz mono/stereo and the same pattern/BPM presets. The runner verifies exact output,
fresh stopped state, 66 stopped callbacks, explicit Play and initial rational
phase, Pause/freeze, paused tempo/gain edits, resume to completion/release,
independent note counts, frozen completion, Stop/reset/silence, close and reopen.
The reopened graph is a fresh Beat even if the initial graph was Empty, so silence
and positive output are both checked without synthesizing an imaginary trigger.

Both sessions require zero processing allocations/frees/bytes, nonfinite samples
and deadline misses. The first Empty session requires zero peak; nonempty and
fresh Beat sessions require positive finite peak at most one. Metrics include
stopped warmup and control phases; telemetry can lag a callback. Raw histograms,
maxima, hardware/configuration, binary/source hashes and options belong to each
run. Preserve failed/outlier runs rather than selecting a more favorable maximum.

The physical protocol is all three workloads × all three normal BPM presets on
an identified supported stereo device, nine runs and nine reopens. Mono is a
separate device capability, never an implicit fallback. Ask for listening during
the run and record the response separately. No loopback/end-to-end latency,
unplug, prolonged stress or Linux/macOS hardware claim follows from this matrix.

Local manual lifecycle tests cover both layouts without hardware; parser/feature
gates and release tests are separate from physical execution. Current run results
and pending exact-revision hosted CI are in the
[delivery report](../progress/etapas-15.5-16.3.md).
