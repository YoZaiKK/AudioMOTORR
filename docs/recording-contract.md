# MIDI input, MIDI takes and finite audio capture

Stages 19–21 add input adapters, bounded processing and explicit take acceptance.
The piano/domain and JSON v6 remain compatible. Native MIDI is an opt-in
`native-midi` feature using pinned `midir 0.11.2`; desktop enables it together
with `native-audio`. CPAL remains pinned at 0.18.2. Headless builds need neither
MIDI hardware nor native audio libraries. Engine/domain gain no dependencies.

## Live MIDI input

Select an explicit OS input-port ID, piano row 0–3 and either all channels or a
display channel 1–16. Open only with closed audio and idle sample preparation,
in Piano roll mode. Opening creates an empty piano instrument with the selected
project tempo/static mixer and starts its output transport. Project notes,
automation and rehearsal loops are not scheduled by the monitor. The editable
document is unchanged. The monitor output is 8–192 kHz mono/stereo; desktop
defaults to 48 kHz stereo. Live voices use the existing sine/envelope and fixed
16-voice pool. Unsupported pitches outside 24–84 are counted and rejected.

Match note-on/off by channel and pitch; velocity-zero note-on means note-off.
Repeated note-on releases the previous live voice before retriggering. Other
messages, including sustain, all-notes-off controls, programs and SysEx, are
ignored and counted; they do not change the instrument. Close the monitor/audio
to stop all sound. Voice rejection and late-input counters are observable.

The [midir callback contract](https://docs.rs/midir/0.11.2/midir/struct.MidiInput.html)
provides message timestamps in microseconds from a fixed origin per connection.
Anchor the first timestamp to a local monotonic instant. An audio-callback
clock publishes a frame/instant pair using a bounded seqlock read (four attempts).
Map subsequent timestamp deltas to device frames with a one-millisecond scheduling
lead, preserve input order and transfer Copy events through a 512-event SPSC ring.
The renderer applies at the target sample, or the earliest available sample if
late, counting lateness. It consumes at most 128 input events per whole callback,
including native scratch chunks. No UI timer schedules notes.

This is software timestamp alignment, not calibrated external-device latency
compensation. Deterministic manual fixtures supply exact frame timestamps and
verify PCM/tick equality across blocks 1/127/256/4096. Native clock accuracy and
audible latency require physical measurements with an identified MIDI device.

Overflow or backwards source timestamps latch an input failure: stop accepting
events, clear pending input, release live voices and reject an active take.
The control owner checks port presence every 500 ms when its OS call returns;
absence/discovery failure disconnects the input and requests the same release.
This does not claim a hard deadline for a blocked OS/driver discovery operation.
Close/reopen is explicit; events are not replayed on reconnection. MIDI connection
and output stream teardown occur on the owner, with queue storage retained until
callback closures have returned.

## MIDI take lifecycle

One pending take at a time, into the monitor's selected row. Start creates an
opaque command/take ID and preserves a baseline project. An accepted start is a
queued request; state is observed separately. It restarts the empty monitor
transport and uses the current piano length (1–64 bars), with 0–4 visual count-in
bars. Count-in is displayed in ticks/beats; no audible metronome is implemented.
Notes before recording begins are not captured. The performance clock advances
from rendered frames and the fixed session tempo, with the piano's 48-bit BPM
scaling and nearest-integer conversion to 96 ticks per quarter. There is no tempo
map: tempo edits are blocked while a take is active or its start is pending.
Pause/Stop during recording reject the take; use **Finish take** for early success.

The recorder reserves up to 64 note slots and matches releases by channel/pitch.
Same-key note-on before release or capacity overflow rejects the entire take;
there is no silent truncation. The finite end/explicit finish closes held notes,
counts these closures and preserves the full project duration/trailing silence.
Durations round to at least one tick within the song horizon. Empty/count-in-only
takes fail. A 2048-entry fixed held-key table, 64-note array and eight Copy status
snapshots are allocated before processing, not during it.

After finishing, close audio before acceptance. Accept requires the exact pending
decimal take ID, a ready/error-free snapshot, idle sample preparation and a project
equal to the baseline. Reject stale receipts, changed projects and repeated apply.
Reopening monitoring cannot replace an unreviewed take. An unobserved pending arm
cannot be discarded; first observe it or close audio to reject it safely.
While the pending ID differs from the observed take ID, the panel shows a waiting
state and hides the previous preview; discard stays disabled while MIDI is open.

Quantization is an explicit acceptance option: off or 6/12/24/48/96 ticks, rounding
endpoints to nearest with ties upward, retaining at least one tick. If this creates
same-pitch overlaps or an invalid boundary, reject without changing the project.
Only the selected piano row is replaced atomically. Other rows, duration, title,
path, mixer, assets, automation and loops remain selected as before. Mark dirty;
save is explicit. JSON v6, MIDI SMF export and one-pass WAV use the existing paths.
Discard clears the pending take without editing the piano.

## Finite WAV capture

Select an explicit input-device ID, an existing destination directory and a new
WAV path. Support 8–192 kHz, mono/stereo, at most 10 seconds and 1048576 frames;
native input must support the exact selected rate/channels and f32/i16/u16 format.
The panel proposes a supported format on device selection, including stereo-only
devices. No resampling, downmix, input monitoring or automatic latency compensation
is implemented. Output playback and input capture are independent streams.

Reject existing destinations before opening an input. Resolve/build a compatible
stream, then create the destination exclusively (`create_new`) to protect against
a destination race. The callback converts finite samples to f32 and pushes into a
32768-sample SPSC ring, tracks peak/loss and stops at the exact finite boundary.
No file writes, formatting, locks or allocation occur in the callback. A worker
drains up to 4096 samples per iteration, writes through a 64 KiB buffer, finalizes
float32 WAV and calls `sync_all`. It reports completed frames as decimal strings.

[CPAL input timestamps](https://docs.rs/cpal/0.18.2/cpal/struct.InputStreamTimestamp.html)
give capture/callback instants; their nonnegative difference is exposed as an
observed delay when available. It is not a roundtrip/acoustic latency measurement.
The writer times out if the requested frames fail to arrive within the planned
duration plus two seconds. Stream error, queue overflow, nonfinite/unaligned input,
file or finalization errors reject the take; close handles and attempt removal of
the new partial output. A removal failure is reported with the affected path;
it is never presented as successful cancellation or an overwrite retry.

**Finish** stops input and finalizes complete frames already captured; zero frames
fail. **Cancel** stops and removes an unfinished new output. If finalization already
completed, a later cancel does not delete that successful WAV. The panel
reports successful cancellation without an error alert; a worker or cleanup error
remains a failed capture even if cancellation was requested. Application drop
closes MIDI/output before cancelling/joining the capture writer. Input callbacks
return producer ownership before ring storage is freed on the worker/owner.

Capture alone does not change the project. **Prepare captured WAV** requires closed
output, a ready capture and a valid slot 0–15. It uses the existing sample-preparation
worker, preserves other asset selections, validates rate/channel/bank limits, and
selects the captured path in that slot. Save explicitly to copy portable assets.
Existing assets must match the capture rate; preparation failures use the existing
sample-loading contract. This adds no audio regions to the arrangement timeline.

## Surfaces and verification

Application use cases are in `daw-app::recording`, adapters in
`daw-audio::{performance,capture}`, and rendering in the existing piano kernel.
Desktop has generated camelCase DTOs, main-window-only IPC and strict requests;
take IDs/counters/frame counts use strings to preserve u64 precision. MIDI channel
selection is 1–16 in desktop requests and zero-based internally. CLI requires
explicit input IDs; help and enumeration never start recording.

See the [walkthrough](../howToRunThis/19-entradas-y-grabacion.md),
[report and physical limits](../progress/etapas-19-21-entradas-grabacion.md) and
[reproducible manual fixture](../crates/daw-cli/examples/recording_fixture.rs).
