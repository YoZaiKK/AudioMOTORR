# Project persistence, navigation and audio export — through stage 17.4

Projects are UTF-8 JSON with `format: "audiomotorr-project"`. The reader accepts
versions 1 through 6; saving always writes version 6. All store a canonical
decimal-string project ID, title, BPM,
fixed 4×16 step/row-slot pattern, four gain/pan/mute channels, 16 slot routes
and 16 optional asset references. Unknown versions/fields, malformed dimensions,
invalid values and documents above 1 MiB fail before replacing the selected
project. V1 is migrated explicitly in memory; unknown versions are rejected.

## Version 7 WAV regions

Projects that use WAV regions save as v7. The required `audio_regions` array
adds up to eight WAV placements per arrangement track, using the same portable
assets as clips. Each placement has a bar window and a source frame range.
Projects without WAV regions save as v6. The reader accepts v1 through v7.
[WAV region contract](wav-regions.md).

## Version 6 navigation fields

V6 requires `loop_settings: {enabled, start_tick, end_tick}`. Integer ticks use
96 ticks per quarter. The nonempty half-open range is bounded to 4096 bars;
an enabled range must fit the selected finite piano song/arrangement. V1–v5
migrate to disabled defaults. Positions, wrap counts and seek results remain
runtime telemetry. Full-song export ignores audition loops. See the
[navigation contract](navigation-contract.md) for command/clock semantics.

## Version 5 automation fields

V5 requires `automation: {enabled, lanes}`: exactly 8 arrays of 32 nullable
`{tick, value, curve}` points. Even lanes are volume trim 0–1, odd lanes pan -1–1;
curves are `linear` or `hold`. Times are unique per lane and bounded to 4096 bars
at 96 ticks per quarter. V1–v4 migrate to empty disabled automation. Old schemas
reject the new field. Current explicit saving writes v6. See the
[automation contract](automation-contract.md) for evaluation and export semantics.

## Version 4 piano fields

V4 requires `piano_roll: {bars: 1..64, rows: [4 arrays of 64 optional notes]}`.
Each note is `{pitch: 24..84, velocity: 1..127, start: ticks, length: ticks}`;
96 ticks form a quarter note, length is positive and the exclusive end must fit
the song. The explicit `pianoRoll` mode selects a built-in sine instrument.
V1/v2/v3 migration creates an empty four-bar piano roll and preserves original
settings/mode; old schemas reject the new fields/mode. V4 introduced these fields; current explicit saving writes v6.
No runtime clock/voices are persisted. See the [piano contract](piano-roll-contract.md)
for validation, instrument and export rules. V4 retains all v3 fields below.

## Version 3 arrangement fields

V3 requires `arrangement: {rows: [[32 optional regions]; 4]}` in addition to all
v2 fields. A region is `{clip_slot: 0..15, start_bar: 0..4095, length_bars: 1..4096}`.
Its exclusive end cannot exceed 4096; references resolve in the same launcher row
and same-row regions cannot overlap. Stable array identities survive edits and
serialization. Every object rejects unknown/duplicate fields. Playback mode also
accepts `arrangement`. V1/v2 migration supplies an empty arrangement and preserves
the original mode/settings. V2 rejects arrangement mode/fields. Arrangement
editing participates in dirty tracking; deleting referenced clips fails. Current
saving writes v4, retaining these v3 fields.
See the [arrangement desktop/export contract](arrangement-desktop.md).

## Version 2 launcher fields (also present in v3/v4)

All four new fields are required, in addition to the legacy fields above:

| Field           | Required value                                              |
| --------------- | ----------------------------------------------------------- |
| `playback_mode` | `"pattern"` or `"launcher"`; independent of live transport. |
| `quantization`  | `"step"`, `"beat"` or `"bar"`.                              |
| `initial_scene` | Integer 0–15, the default launcher export scene.            |
| `launcher`      | Fixed clip and scene arrays described below.                |

`launcher.clips` has four rows of 16 optional entries. An empty slot is JSON
null; a populated clip is `{"sample_slot": 0, "steps": [16 booleans]}`.
`launcher.scenes` has 16 entries of four actions each: `{"action":"keep"}`,
`{"action":"stop"}`, or `{"action":"launch","slot":0}`. Launch references
the corresponding row's clip slot, not a sample slot or mixer channel. All
references must resolve to populated clips. Unknown fields are rejected in every
object, including Keep/Stop actions; duplicates and malformed dimensions fail.
All clips are installed into a candidate before validating its scene graph;
the selected project is replaced only after the entire file/assets validate.

`daw-domain::Project` owns the launcher, mode, quantization and initial scene.
Defaults are pattern mode, Bar, scene 0 and an empty launcher. These fields
participate in cloning/equality/dirty tracking and do not change a live engine.
The legacy pattern remains separately editable and stored in v2/v3/v4.

## Version 1 migration

V1 ID/title/BPM/pattern/mix/routes/assets retain their original validation and
exact numeric values. Migration copies the four pattern rows into clip slot 0
and configures scene 0 to launch them, with pattern mode, Bar quantization and
initial scene 0. Other clip slots are empty and other scenes Keep. The copy is
a snapshot, not a live binding to later pattern edits.

Opening does not rewrite the v1 file or start audio. A later explicit save writes
v4 without dropping clip, arrangement or piano data. Older readers reject newer schemas; changing a version
tag to 1 does not produce a supported down-save. Rust callers use `decode_project`
or `read_project` for all supported versions; `ProjectDocument` is the strict v6 wire
model. `read_project_with_version` additionally reports the original file version,
used by CLI `project-check` rather than labelling a migrated input as the latest version.

## Portable assets and atomic I/O

Saved references use portable forward-slash paths relative to the project file,
with no absolute path, drive prefix, empty/dot/parent component or backslash.
Saving snapshots referenced samples into a newly created adjacent asset folder,
then commits the JSON. This makes Save As and relocation independent of original
source paths. Earlier asset folders are retained, since other saved documents
may reference them. Missing/unreadable/oversized inputs fail clearly. File I/O
and serialization run on the control side, never in audio processing.

New destinations are exclusive. Replacing an existing document requires an
explicit overwrite request; temporary same-directory JSON and a final filesystem
commit preserve the previous document on errors before commit. New document
creation uses an exclusive link of the completed temporary file. Unsupported
filesystem operations are reported; they do not fall back to truncating a file.

Opening requires closed audio and no active/ready preparation. It validates the
whole document and referenced file metadata before changing selection. Opening
does not decode, open audio or Play. Preparing saved assets is a separate action.
Saving/exporting snapshots selected document state, independently of queued or
applied playback state. A newly accepted file selection becomes document intent;
loading/cancelling/decoder errors do not manufacture an installed bank.

The file contains no PCM, command IDs, preparation IDs, meters, musical position,
active voices, runtime master gain or device choice. Dirty status compares the
selected document with its last saved or opened snapshot. For a new project,
the baseline is the initial empty document. Project title and asset references
are document fields. Transport remains transient.

## Pattern and scene export

Beat export constructs an independent `AudioEngine` from decoded saved
or selected assets and document mixer/BPM. Pattern mode uses the existing
sequencer and selected pattern. Launcher mode uses the clip engine and saved
initial scene; `BeatRender::from_scene`/`open_scene` or CLI `--scene 0..15` choose
a scene explicitly, overriding document mode. The scene starts from silence
at musical zero: Keep and Stop leave a row inactive, Launch selects an owned
clip snapshot. There is no performance history or queued/live scene capture.
Configured launch quantization is retained, but cannot delay initial export
selection because it happens while the independent engine is stopped.
It does not use live
`render_manual` or copy DSP into CLI. One bar is four quarter notes, with an exact
frame duration derived from the engine's validated BPM representation. Bars are
bounded 1–4096 and blocks 1–4096, mono/stereo output. Missing assets used by an
enabled export row fail before creating output; unselected clips are not treated
as enabled rows. Every referenced asset still follows the existing validation/
decoding policy. Pool-full uses the live engine's newest
occurrence rejection policy and is reported in export counters.

`cut` ends after the requested musical frames. `finish` disables future pattern
notes, or submits Stop for all clip rows at their next unprocessed Step boundary,
then renders the remaining one-shot voices to natural
completion, without a Stop envelope or another loop's step 0. The engine's 5 ms
master attack and unity target are used. Export reports musical/tail/total frames
and note counters; output is float32 WAV, exclusive destination, RIFF size checked
before opening, bounded scratch storage, errors propagated and partial output
identified if writing/finalization fails. Pending/coincident musical boundaries
at the first tail frame cannot emit another note, even at subframe step rates.

Desktop provides existing title/path, save/open, preparation and beat export
actions through scoped generated IPC. Browser mode stays native-free. CLI gains
document inspection and `export-beat`. Acceptance covers relocation/round-trip,
versions/invalid files/missing assets/write failures without losing selection,
live versus independent export, exact durations/tails and partition equivalence.
Its save/open path preserves all v3 fields. [Launcher document/
session coordination](launcher-application.md) and editor/DTO exposure are implemented.
The [arrangement editor](arrangement-desktop.md) adds complete-song export with its
own exclusive-end and natural-tail rules. Visible pattern controls require selected Pattern mode
and operate on the retained legacy pattern. The CLI can already export saved
scenes independently. No live session, hardware or audio callback participates
in file I/O or export. See the [13.3.b report](../progress/etapa-13-proyectos-escenas.md).
