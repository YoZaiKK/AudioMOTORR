# MIDI file import — stages 18.1–18.4

Import **Standard MIDI Files 0 and 1** into the existing sine piano roll. The
[MIDI Association's SMF documentation](https://midi.org/standard-midi-files) and
[format overview](https://midi.org/about-midi-part-4midi-files) distinguish MIDI
events from recorded sound and describe type 0/1 tracks. The application subset
and conversion policy below are deliberate product limits, not a claim to play
all MIDI performances or emulate General MIDI instruments.

## Input and bounds

Control-thread parser, shared by CLI and desktop; no MIDI/device I/O in render.
At most 1 MiB, 64 tracks, 65536 events (including metadata/end markers) and 8192
completed notes. Chunk sizes and four-byte VLQs are checked before slicing.
Accept an MThd header of at least six bytes, its declared MTrk chunks and PPQN
1..32767. Require one track for format 0; reject format 2, SMPTE timing, missing
end-of-track, trailing data and invalid/truncated channel/meta/SysEx messages.
Unknown chunk types are rejected in this first subset.

Parse channel messages, one-byte program/channel-pressure payloads, note-off and
note-on velocity zero, and running status. Meta/SysEx clears running status.
Match notes by **track/channel/pitch**; reject unmatched releases, unclosed notes
and overlapping note-ons for the same key because their intended pairing is
ambiguous. Distinct pitches/channels can overlap. Note identities are assigned
after sorting by start, pitch, end and velocity.

Tempo defaults to 120 BPM and meter to 4/4. Use a constant tempo set at tick zero
in any track, within 20..300 BPM. Identical tempo repetitions are accepted;
conflicting/variable tempo or any non-4/4 meter produces a blocking preview issue.
This iteration does not flatten a tempo map or change note durations to hide it.

## Preview, selection and timing

Every note-containing track/channel pair becomes a selectable part with stable
zero-based part ID, track index, display channel 1..16, sanitized name, note
count, timeline duration, timing adjustments, notes and issues. Silent SMF1 tracks
after the conductor can also become selectable empty parts when they have exactly
one initial channel prefix, positive duration and no channel/SysEx events; this
preserves empty rows from [piano MIDI export](midi-export-contract.md). Other
note-free tracks still contribute tempo/meter and discarded-message information. Display-only
track names are decoded with UTF-8 replacement, control characters removed and
limited to 80 characters.

Choose **1..4 unique part IDs**. Selection order maps to piano rows 0..3. Each
selected part must fit 64 notes, pitch 24..84 and 64 bars of 4/4. No truncation,
transposition or merging hides overflow. Parts with incompatible pitch/count/
duration remain visible but blocked; compatible parts can be chosen separately.
Malformed file structure or ambiguous note pairing rejects the whole file.

Convert absolute start/end positions independently to 96 ticks per quarter,
nearest integer with halves rounded upward. Duration is converted end minus
start; zero duration after conversion blocks that part. Preserve leading silence
and each selected part's track end-of-track position, including trailing silence.
Round the maximum selected end up to a full bar, at least one bar. The adjustment
counter (`roundedNotes`) includes nonintegral note endpoints and the track end.

Count discarded controller/program/pressure/pitch-bend/SysEx messages across the
whole file, including note-free tracks: they may affect the selected channels.
They do not drive the synth, sustain pedal, mixer or automation. Require explicit
`allowLossy` acknowledgement if any such message exists or selected timing needs
rounding. Descriptive/other metadata are counted separately and do not require
this acknowledgement. Blocking tempo/meter/part issues cannot be overridden.

## Atomic application and persistence

Analyze without changing the project or opening audio. Cache the parsed preview
under an opaque decimal receipt; apply uses **the analyzed content**, not a fresh
read of a possibly changed file. Another analysis, a failed analysis or successful
application invalidates the old receipt. Desktop sends receipts as strings to
preserve precision. No automatic reapplication on a lost reply.

Applying requires closed audio and idle sample preparation. Build and validate a
candidate project, then replace piano, tempo and playback mode together. Reset
loop settings and automation to disabled defaults. Preserve title/path, samples,
clips, arrangement, pattern and mixer. Existing mixer/mute settings still affect
the imported piano. Mark the document dirty; do not save or initialize/play audio.
Any rejection leaves the project/path/saved baseline unchanged.

Save imported notes with the existing **JSON v6** schema. The resulting song has
no dependency on the source MIDI and can be relocated, edited, played and exported
as a complete one-pass WAV with the existing instrument. No schema migration or
MIDI runtime dependency is introduced.

## CLI and desktop

```powershell
node scripts/midi-fixtures.mjs target/midi-assets
cargo run -p daw-cli -- midi-preview --input target/midi-assets/four-parts.mid
cargo run -p daw-cli -- import-midi --input target/midi-assets/four-parts.mid --output target/imported.json --parts 0,1,2,3
cargo run -p daw-cli -- export-beat --project target/imported.json --output target/imported.wav
```

`midi-preview` prints JSON including zero-based part IDs. `import-midi` requires
explicit selection and a **new** destination; optional `--allow-lossy` acknowledges
the documented losses. Duplicate/unknown/missing options fail. Desktop provides
path entry, analyze, part selection, note previews, acknowledgement and explicit
replacement. Browser mode disables native file operations. Applying while audio
or preparation is active is blocked in both UI and backend.

Original fixtures cover four parts, running status/rounding, changing tempo and
truncation. Headless/app/CLI, IPC, frontend, release, actual WebView2 and extracted
portable checks are recorded in the stage report. MIDI recording, hardware ports,
SMF export, variable tempo/meter playback and plugin instruments remain future work.
