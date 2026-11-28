# Piano composition to Standard MIDI File

Export is implemented by `daw-app::midi::export`, shared by Application, CLI
and desktop IPC. It runs on the control thread, outside audio rendering, with
no new dependencies or project-schema changes. Input projects retain JSON v6.
The [MIDI Association's overview](https://midi.org/standard-midi-files) describes
SMF as a timed event format. This implementation exports the bounded piano
composition, rather than rendering sound.

## Contents and limits

Require Piano roll playback mode. Write SMF type 1, 96 ticks per quarter note,
five tracks: a conductor with constant tempo and 4/4 meter at tick zero, followed
by `Piano 1` through `Piano 4` on channels 1 through 4. Every track ends at the
full song duration, including leading/trailing silence and empty rows. Export
the complete 1–64 bar song regardless of the live cursor, rehearsal loop or mute.
The existing limits allow 64 notes per row, 256 total, pitch 24–84 and velocity
1–127. All representable exports are smaller than 4 KiB.

Encode note-on/off pairs with explicit statuses. At the same tick, emit note-offs
before note-ons, then order by source slot identity. Consecutive equal-pitch notes
are legal, as are chords and equal pitches on different channels. Overlapping
equal pitches on one row are blocked before creating a file: MIDI cannot identify
which active note a later release addresses unambiguously. Notes are never
silently truncated, merged or moved to other channels.

Tempo is an integer number of microseconds per quarter note, calculated as
`round(60_000_000 / bpm)`. Preview exposes source/encoded BPM and the integer
tempo. A difference requires explicit `allowTempoRounding` acknowledgement;
the source project's BPM stays unchanged. Reimport uses the encoded tempo.
For 127.25 BPM, export writes 471513 microseconds per quarter note.

Mixer settings, routes, mute, gain, pan, automation, samples, instrument/synthesis
settings, rehearsal loops, project identity and stable note-slot identities are
not encoded. Import assigns new note slots using its existing canonical order.
Use project JSON to preserve the complete editing session and WAV for its sound.

## Empty tracks and reimport

Each piano track begins with the standard `FF 20 01 cc` channel-prefix metadata
before its track name. The [Mido metadata reference](https://mido.readthedocs.io/en/stable/meta_message_types.html)
also documents channel-prefix, track-name, tempo and end-of-track events.
Our import policy now recognizes a silent SMF1 track after the conductor when it
has exactly one initial prefix (0–15), a positive end tick and no channel/SysEx
events. This is an application policy for preserving explicitly identified empty
rows, not a requirement that every MIDI editor display empty tracks.

Select all four exported parts in source order to preserve row positions,
including empty rows. Other note-free tracks remain unselectable; malformed
prefixes are rejected. Existing import rules still apply: explicit selection,
closed audio, atomic replacement, loop/automation reset and mixer preservation.
See the [import contract](midi-import-contract.md).

## Desktop and CLI

`midi_export_preview` returns counts, duration, source/encoded tempo, rounding
and blocking issues. `midi_export` accepts only `{path, allowTempoRounding}` in
its `request`; unknown fields/type mismatches are rejected. Generated camelCase
DTOs and permissions expose both commands only to the main window.

The panel requires a current review, a nonblank path, no blocking issues and
rounding acknowledgement when needed. Editing/replacing the document invalidates
the displayed review and old success. Backend export always revalidates the
current document; preview is advisory rather than a frozen snapshot/receipt.
IPC failure appears through the session error handling, with no invented success.

CLI commands are device-free:

```powershell
cargo run -p daw-cli --locked -- midi-export-preview --project docs/examples/midi-export.json
cargo run -p daw-cli --locked -- export-midi --project docs/examples/midi-export.json --output target/piano.mid --allow-tempo-rounding
```

CLI reports use snake_case JSON, desktop DTOs camelCase. CLI decodes/validates
project JSON without opening WAV assets, including unrelated missing assets.
Duplicate/unknown flags, missing values and extra output flags on preview fail.

## File and session behavior

Validate/encode completely, then create the destination exclusively. Never
overwrite an existing file, including the source project. Flush bytes with
`sync_all`; on write/sync failure close the handle and attempt removal of the
new partial file. Cleanup is best effort; the error reports unsuccessful export.
Destination directories must already exist. A failed preview or rejected
composition creates no output. No write retries or automatic replay occur.

Successful and failed exports preserve the project, path, saved/dirty baseline,
loop markers, automation, cached import preview and active transport. Export
does not initialize audio, seek, stop, play or enqueue engine commands. It can
run while audio is active. Tests exercise this with deterministic manual audio;
native timing/acoustic performance is outside this file-exchange increment.
