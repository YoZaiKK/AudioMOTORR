# Piano roll — stages 15.1–15.4

The piano roll is an explicit independent project playback mode, `pianoRoll`.
It uses a built-in polyphonic sine instrument. It does not pitch-shift WAVs,
send external MIDI, host plugins or silently convert clip/arrangement content.
The existing pattern, launcher, arrangement, sample bank and their playback
policies remain separate. Notes are not yet placed inside launcher clips or
arrangement regions. A song chooses one playback mode at a time.

## Document and editing

`PianoRoll` owns four rows of 64 optional notes with stable array identities,
and a length of 1–64 bars (default four). One bar is four quarter notes;
resolution is 96 ticks per quarter note, 384 per bar. Each note has integer
pitch 24–84 (C1–C6, A4 = 69 = 440 Hz), velocity 1–127, nonnegative start and
positive length in ticks. Its exclusive end must fit the song. Overlapping
notes, including identical pitches, are independent occurrences.

Set/remove and duration edits validate completely before mutation. Shortening
past a note is rejected. Clone/equality include all notes; working document,
installed engine copy and observed playback are distinct. Editing requires
closed audio. It never reinitializes, implicitly Plays or retries an ambiguous
initialization response. Stop does not modify the document.

## Instrument and scheduler

Control-side construction computes every frequency and builds a bounded ordered
event list (at most 512 note-on/off entries). Reject an output where any used
frequency is at or above Nyquist. Sources are generated at the output rate;
there is no sample-rate conversion. Physical initialization requires a supported
exact sample rate/layout; desktop exposes 44100/48000/96000 Hz stereo. Export
also supports mono. No WAV preparation is required or consumed, and held sample
preparation blocks initialization under the existing ownership rules.

The instrument has 16 global voices. A note-on takes the first free voice;
exhaustion rejects the new occurrence, increments its counter and never retries.
Every voice captures its row as mixer channel; sample-slot routing is unused.
Pitch changes frequency by `440 * 2^((pitch-69)/12)`, velocity scales linearly by
`velocity/127`, and sine starts at phase zero. Independent linear attack and
note-off release last `ceil(sample_rate/200)` frames. Release voices continue
occupying the pool. The existing channel gain/pan/mute ramps, 1/16 headroom,
master envelope and meters apply to the generated source.

Tick scheduling integrates the exact validated f64 BPM using integer phase:
increment `BPM * 2^48 * 96`, denominator `sample_rate * 60 * 2^48`. An event is
consumed before its first due output frame (ceil rounding). Equal-tick note-offs
precede note-ons, then row/identity order decides ties. At a low output rate,
events at distinct due ticks retain their chronological order even if they share
a frame. The finite song ends exclusively: no note starts at the duration;
note-offs at its boundary release naturally. Completion freezes the musical
clock and leaves transport Playing, matching the finite arrangement policy.

Pause/Stop use the existing master release. During that release no musical
events are scheduled and tick phase is frozen; already active voices advance
until actual Pause/Stop. Settled Pause freezes voice/envelope state. Play resumes
from that state. Settled Stop clears voices, cursor and completion; subsequent
Play restarts at zero. Counters are cumulative for the session, while musical
position/last playback content reset. Tempo changes preserve exact phase.

Render and whole-callback preflight preserve state on alignment/counter errors.
No allocation, destruction, sorting, filesystem access, locking or document work
runs in processing. The boxed player is created/reclaimed by the control owner;
realtime commands continue using the bounded shared FIFO.

## Persistence, export and desktop

JSON v4 requires `piano_roll: {bars, rows}` with exactly 4 × 64 nullable notes,
each `{pitch, velocity, start, length}`. All objects reject unknown/duplicate
fields. V1/v2/v3 are still read strictly with their original validation/modes;
migration provides an empty four-bar piano song. Old schemas reject piano mode
and piano fields. Only explicit saving writes v4; migration never rewrites a
file merely by opening. Notes participate in dirty tracking and portable copies.
No playback position, voice state or device selection is persisted.

Piano export constructs the same instrument independently of a live session,
without loading unused WAVs. Duration comes from song bars; API `bars` must be
one. Cut emits exactly the musical frames; finish includes existing note release
tails, bounded by the 5 ms envelope, without an extra silent completion frame.
An empty song renders the configured musical silence with no tail. WAV remains
float32/exclusive with RIFF bounds. Explicit CLI `--scene` still overrides mode
and exports that existing sample-based scene.

Typed `piano_edit` and `initialize_piano_roll` IPC have scoped ACL permissions.
The editor selects a row/identity, pitch, velocity, start and length, displays
notes on a scrollable keyboard grid, and selects them with click or keyboard.
UI start/length use quarter-note pulses; accepted values must resolve to whole
ticks. Creation/move/resize/delete and song duration edits go through the server.
Browser controls stay disabled. The playhead and completion are derived solely
from `engine.pianoRoll` snapshots; u64/u128 telemetry uses decimal strings.

The [implementation report](../progress/etapa-15-piano-roll.md) records local
checks and the distinction between these four deliveries and later 15.5 native
diagnostics/listening/hosted-CI closure. Automation remains a later stage.

Stage18 adds [bounded MIDI file import](midi-import-contract.md) into this same
note model and v6 format, with explicit part selection and no MIDI render/device
dependency. Existing voice, pitch and storage limits continue to apply.
