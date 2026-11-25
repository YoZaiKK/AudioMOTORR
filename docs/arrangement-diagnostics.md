# Arrangement diagnostics — stage 14.4

Commands are release-only and opt-in. `offline-diagnostics` runs without CPAL;
`rt-diagnostics` additionally enables native audio. Explicit device selection is
required for `arrangement-native-check`; disabled-native, invalid options and
missing device IDs fail before file/device work. Neither command infers listening.

## Offline matrix

`arrangement-bench` defaults to 48 kHz stereo, four bars, blocks 1/127/256/4096,
Empty/Beat/Dense and BPM 95.5/127.25/300: 36 cases per channel layout. Options allow
mono/stereo, four to eight bars and BPM 20 as well. The graph includes leading/
intermediate gaps, repeated clips, adjacent regions, stable reverse-time identities
and a missing sample in the final row region.

A separate sample-by-sample reference computes event frames with rational
quarter-BPM arithmetic, selects placements without querying the engine/domain,
allocates voices in its own fixed pool and simulates source PCM, routes, gain,
pan, mute and master attack. The reference and expected buffers are prepared
outside the measured section. Each rendered sample is checked with tolerance
`1e-7`; final note outcomes, missing/full-pool counts, last event, end phase,
completion and voices must match. The 14.3.b export suite separately checks
byte-identical partitions, low-rate end rounding and silent-tail behavior.

64 stopped renders warm the kernel before timing. Only render time is measured;
reference construction, allocation/sorting, output formatting and owner destruction
are excluded. Processing measurement includes render/comparison/observation and
requires zero allocations/frees/bytes. Owner-side destruction must free exactly
four PCM buffers with their expected sizes. Output reports p50/p99/max and load
against the nominal block budget. Offline maximum load is not a hardware callback
deadline measurement.

## Native lifecycle

The native command loads four bounded real WAVs through application preparation,
installs the selected project mode as Arrangement and verifies the exact backend/
device/configuration. `--sections 1|2` creates a four/eight-bar graph. The phases
are stopped warmup, Play with initial rational-phase verification, Pause/freeze,
paused tempo change, resume to completion/natural tails, stopped reset, shutdown,
fresh preparation/open and a new explicit Play/trigger/Stop. Empty graphs issue a
manual trigger after completion to test the output path separately from scheduled
notes. The initial graph deliberately includes a missing sample region.

The completed reference checks every expected placement note count, missing/full
outcome partition, exclusive end, boundary count and frozen observations after
completion. Physical metrics cover the entire session, including stopped warmup
and controls. Snapshot publication can lag the final recorded callback; no exact
inter-callback acoustic continuity, loopback latency, unplug/stress or other-device
claim follows from these values. A second fresh session verifies discarded intent
and independent source ownership/metrics.

Kernel memory/reference and manual-WAV lifecycle tests run without hardware.
Physical execution, selected device/driver, source hashes, raw logs and listening
must be recorded independently in the
[four-delivery report](../progress/etapas-14-proyecto-editor-diagnosticos.md).
Hosted CI belongs to its exact published revision; local checks or an older CI
run are not evidence for a newly edited source revision.
