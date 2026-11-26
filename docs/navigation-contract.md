# Musical navigation — stages 17.1–17.4

Navigation applies to finite piano-roll songs and arrangements. Pattern and
launcher sessions retain their continuous/launch-driven clocks. Source audition
and signal modes have no song cursor. A seek never starts playback.

## Editable loop and observed position

A project stores a disabled-by-default loop with integer start/end ticks at
96 ticks per quarter. The range is half-open, nonempty, bounded to the existing
4096-bar horizon and, when enabled for a finite song, contained in that song.
Loop edits require closed audio. A fresh session starts at zero, may play the
lead-in before loop start, and wraps at loop end. Stop returns to zero; Pause
freezes position. Reopening does not restore runtime cursor or playback intent.

Seek is a queued command for settled Stopped/Paused finite sessions. Its target
is within the song, including the exclusive end. Validation occurs again at the
processing owner: concurrent transport changes may reject an accepted request.
The snapshot reports the command ID and result separately from queue acceptance.
Device/transport elapsed-frame counters are not song positions. Seek discards
voices and prior pending musical events, retains lifetime counters, and moves
all finite-source and automation clocks together. Notes or sample tails that
started before the target are not chased. Events exactly at target remain due.

## Repetition, timing and ownership

Looping evaluates source events inside the range and excludes its end. At a wrap
voices are discarded and cursors/automation reset to the start plus exact
fractional overshoot. No rounded per-loop frame interval accumulates drift.
Tempo edits preserve the current rational phase. At unrealistically low sample
rates, multiple traversals between samples count as wraps without inventing
additional output frames. Finite clocks resume from the wrapped position.

A bounded fade around loop boundaries/seek entry complements existing master
ramps. It is applied inside mixing, so meters reflect actual output. Loop state,
cursor resets and render use fixed owned storage, without processing allocation,
destruction, sorting, filesystem access or UI timers. Whole-buffer overflow
preflight preserves the existing atomic-error contract across callback chunks.
Disabled looping preserves existing PCM; seeking intentionally changes source
state. A completed song may be repositioned while stopped/paused.

## Application, persistence and UI

JSON v6 adds required loop settings; v1–v5 migrate to disabled looping. Unknown
fields/versions, invalid ranges and duplicate fields fail before replacing the
project. Runtime positions, wrap counts and command outcomes are not persisted.
Editing a finite song cannot leave an enabled loop outside its new duration.
Full-song WAV export ignores audition looping and still finishes once; live
cursor/playback is independent. This prevents an enabled loop creating an
unbounded export or silently changing export duration.

The desktop exposes loop markers in pulses and a seek control enabled only for
settled Stopped/Paused finite sessions. Queue receipt and observed application
remain distinct. Position and wrap count come from snapshots, not extrapolated
browser timers. Browser mode disables native operations. Verification covers
independent event/PCM timing, partitions, tempo/pause/stop, wrapped automation,
strict migrations and actual desktop save/open/export workflows.

Dedicated release diagnostics, the identified physical matrix and extracted
portable delivery are described in the [protocol](navigation-diagnostics.md) and
[stage 17.5 report](../progress/etapa-17.5-navegacion.md).
