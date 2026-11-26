# Channel automation — stages 16.1–16.3

Automation is an explicitly enabled project document, independent of notes,
clips, scenes and regions. It applies to mixed music sessions: pattern,
launcher, arrangement, piano roll and explicit mixed-sampler initialization.
Silence/sine and raw sample audition keep their source policies. Disabled or
empty automation leaves the existing PCM path unchanged.

## Model and parameter rules

Eight fixed lanes target four mixer channels: lane `2*channel` is volume trim
0–1; lane `2*channel+1` is absolute pan -1–1. Each lane has 32 optional points
with stable identities, integer ticks, finite f64 value and outgoing segment
curve `linear` or `hold`. Resolution is 96 ticks per quarter note; maximum
position is 4096 bars × 384 ticks. Equal ticks in a lane are rejected, including
when values match. Cross-lane coincidences are valid. Set/remove validate before
mutation; storage identity is independent of chronological ordering.

Volume trim multiplies the manual channel gain and its mute ramp. Mute remains
dominant. Active pan automation replaces that channel's manual pan; the manual
selection remains stored for use without that lane. Mono ignores pan as before.
No master, mute, route, tempo, pitch, plugin or arbitrary parameter automation
is introduced. A lane with no points uses the existing manual setting.

Before the first point its value is held. After the last point its value is
held. Between points, the left point determines linear interpolation or a hold
until the right point. Hold intentionally permits discontinuous changes;
linear curves interpolate for every output frame. No extra smoothing is added
to the authored curves. Manual gain/pan/mute/master ramp behavior is preserved.

## Engine, clock and ownership

The control owner installs an immutable copy, sorts fixed point arrays and
allocates the player before processing. Monotonic per-lane cursors evaluate
segments without sorting, allocations, destruction, I/O, locking or UI callbacks
in render. Curve values use the exact rational musical position, not UI timers.
The clock integrates `BPM * 2^48 * 96` over `sample_rate * 60 * 2^48`.

Play advances from the current position. Pause/Stop requests freeze curve phase
immediately during the existing master release; settled Pause retains it, and
settled Stop resets phase/cursors. Tempo edits preserve exact phase. Finite
arrangement/piano modes clamp automation at their exclusive song end and hold
terminal values during release tails. Pattern/launcher and manual mixed sessions
use an absolute timeline from Play rather than repeating curves on each pattern
or clip loop; their automation clock stops at the 4096-bar horizon. Export caps
automation at the requested finite render duration, including pattern/scene
exports. Curves beyond a shorter song remain saved and are not evaluated past
that song's end. An empty arrangement ends at zero.

All music initializers capture the latest document through control requests.
No curve arrays or owning boxes enter the realtime command FIFO. The backend
validates the same prepared output configuration through the immutable source
wrapper; failures/timeouts do not fabricate installation or retry. Closing and
reopening creates independent clocks/cursors. Editing requires closed audio.

`engine.automation` is nullable telemetry: next musical position as integer tick
plus exact fractional numerator/denominator, horizon/completion and last applied
volume/pan coefficients. Empty parameter lanes are null. u128 phases are decimal
strings across IPC. The original mixer settings remain selected base values;
the automation snapshot describes their applied modulation separately.

## Files, export and desktop

JSON v5 adds required `automation: {enabled, lanes}`: exactly 8 arrays of 32
nullable `{tick, value, curve}` points. Unknown/duplicate fields, malformed arrays,
nonfinite/out-of-range values and duplicate times fail atomically. Reading v1–v4
retains their modes/notes/graphs/settings and supplies empty disabled automation.
Old versions reject the added field; only explicit saving writes v5. Float
round-trip precision and the existing 1 MiB limit apply. No playhead/cursor or
applied coefficients are persisted.

WAV export installs the same automation player in an independent engine before
Play. It does not mutate or read the live processing state. Float32/exclusive
destinations, cut/finish rules and portable assets keep their existing policies.

The desktop editor selects channel/parameter/point, position in quarter-note
pulses, value and curve; it supports create/move/change/delete and explicit
activation. A graph renders actual stored points and observed progress. Duplicate
times and invalid values are rejected in both UI and application. Browser and
live editing are disabled. Scoped `automation_edit` IPC is typed and registered
with the main-window ACL. Current coefficients come only from engine snapshots.

See the [four-delivery report](../progress/etapas-15.5-16.3.md) and
[walkthrough](../howToRunThis/15-automatizacion.md). Dedicated [automation diagnostics](automation-diagnostics.md) and
[local physical/GUI/package acceptance](../progress/etapa-16.4-automatizacion.md)
are verified in 16.4; formal closure awaits explicit listening and exact-revision
hosted CI. Piano measurements remain separate.

## Navigation integration — stage 17

Finite piano/arrangement seeks and audition loops reposition automation to the
same exact rational tick, resetting cursors without processing allocation.
Pause freezes it; Stop resets to zero. Full-song export ignores live audition
loops and still evaluates automation over one complete pass. See the
[navigation contract](navigation-contract.md).
