# Navigation diagnostics — stage 17.5

Dedicated release commands verify enabled loops and seeking on **piano and
arrangement** sources, with eight active automation lanes and channel 3 muted.
They do not reuse non-looping piano/automation measurements as loop evidence.

```powershell
cargo build -p daw-cli --release --features rt-diagnostics --locked
.\target\release\daw-cli.exe navigation-bench --channels 1
.\target\release\daw-cli.exe navigation-bench --channels 2
node scripts/sequencer-fixtures.mjs target/navigation-assets
.\target\release\daw-cli.exe devices
.\target\release\daw-cli.exe navigation-native-check --device 'EXACT_ID' --source piano --range offset --bpm 127.25
.\target\release\daw-cli.exe navigation-native-check --device 'EXACT_ID' --source arrangement --input-dir target/navigation-assets --range offset --bpm 127.25
```

`offline-diagnostics` enables device-free diagnostics. Native execution requires
`rt-diagnostics`, explicit supported device/configuration and, for arrangement,
matching kick/snare/hat/accent WAVs lasting >0 through two seconds. The fixture
generator creates those assets exclusively. Invalid/duplicate/missing options
and disabled-native gates fail before opening devices or loading files.

## Independent offline oracle

Defaults: both sources, ranges `beat` [0,96), `offset` [13,157), `short` [97,103),
BPM 95.5/127.25/300, blocks 1/127/256/4096, two seconds, 48000 Hz stereo.
That is **72 cases per layout**, 144 for mono and stereo. BPM 20, source/range,
individual block and duration 1..4 seconds can be selected explicitly.

The reference owns a separate 16-voice event pool, chronological note-on/off
events, analytical sine/envelopes or known synthetic PCM, and independently
scanned linear/hold curves. It integrates integer quarter-BPM rational phase,
retains fractional wrap overshoot, requeues events due from loop start, drops
voices at wraps and computes boundary fades separately. It never invokes the
engine scheduler, navigation player or automation evaluator to construct PCM.

Every sample is checked with absolute tolerance 5e-7, alongside attempted/
started/full counts, exact wrap count and phase, and aligned automation clock.
The short range intentionally contains no note-on: after its lead-in, expected
silence must still retain progressing loop clocks. It tests a valid empty
musical interval rather than inferring broken playback from silence.

PCM/reference creation, engine setup and 64 stopped warmups are outside timing.
Render alone is timed. Comparisons and snapshots stay inside the allocation
counter; require zero processing allocations/frees/bytes. Owner cleanup later
frees two boxes for piano (instrument/automation) or five for arrangement
(four PCM resources/automation). p50/p99/max and maximum load use actual final
partial-block frames. Offline load is not a CPAL callback deadline result.

## Native protocol and matrix

Measure both sources × three ranges × BPM 95.5/127.25/300 on one inventoried
supported output. Each case repeats its complete lifecycle in a fresh session:
**18 cases and 18 reopenings**. Record binary/source/asset/log hashes and actual
device/configuration, OS and driver. Preserve all failures and timing maxima.

Each session starts stopped at zero with no old seek result/counters, warms at
least 66 callbacks, plays at least three wraps and compares exact phase and note
counts with the independent reference for the observed transport-frame count.
Then it verifies a queued seek rejected during Play, Pause/frozen navigation,
an inclusive-end seek and a zero seek without autoplay, paused tempo/gain edits,
resumed loops against a new phase/event baseline, Stop/reset and later silence.
Close/reprepare/reopen must discard prior runtime intent and select the same
output. Manual tests execute this protocol for both sources/ranges/layouts.

Observations also compare source/navigation/automation clocks and full coefficient
vectors against an independent scan; telemetry may report current or immediately
preceding-frame coefficients. Mute remains dominant. Native references are
computed on the control thread, outside measured callback processing; physical
WAV content is not compared to an acoustic capture.

Require measured progress, positive bounded finite cumulative peak, zero
processing allocations/frees/bytes, nonfinite samples and deadline misses.
Metrics include stopped warmup and controls and may lag the final callback.
Request explicit hearing feedback during this identified run. Counters/pics or
general approval do not confirm listening, acoustic continuity, loopback latency,
unplug/stress or other physical platforms/devices.

## Delivery

Run full local checks and release contracts, then build the bundled desktop.
Freeze the measured release CLI; update v6 examples, current captures, instructions,
metrics and SHA256SUMS. Extract the ZIP into a path with spaces and verify GUI/CLI,
legacy/v6 project reading and identical one-pass exports. Hosted CI applies only
to its exact published SHA; local commit and package do not establish it.
