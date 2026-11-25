# Arrangement desktop and integrated workflow — 14.3.b–d

The selected project now owns its arrangement and explicit `arrangement` playback
mode. JSON v3 persists it; versions 1/2 migrate to an empty arrangement with their
original modes preserved. [Project format](project-format.md) defines strict graphs,
relative assets, atomic saves and migration. The Rust engine and
[session contract](arrangement-service.md) retain audio ownership.

## Editor and commands

The four-track timeline displays fixed region identities and clip content, with
one-based bar labels. Document start bars remain zero-based. Select a region and
change its start/length to move/resize it, or choose a free identity to add one.
Delete removes only that region. The form supports all 32 identities per track
and up to 4096 bars; timeline ticks are bounded and the viewport scrolls without
creating thousands of step elements.

The UI prevents overlaps, missing source clips and invalid ranges. The server
independently validates each request. `arrangement_edit` is a scoped ACL command
with strict tagged Set/Remove inputs and bounded integer fields. It returns the
complete current project document. Editing requires closed audio; errors preserve
document and selection. Deleting a source clip referenced by any region is rejected
even when another playback mode is selected. Remove its region references first.

`initialize_project_sampler` dispatches the stored mode to the existing stopped
arrangement initializer, using current source content/tempo/mixer. Preparing WAVs,
initializing a device and Play remain separate explicit operations. No UI timer
programs musical events. Browser previews disable native controls.

## Observed position

`ServiceSnapshotDto.arrangement` exposes exact phase, current region identities,
completion, counters and last note outcome. All u64/u128 clocks/counters are
decimal strings; numeric UI coordinates are derived only from the bounded musical
position. The shared sequence observer discards late/duplicate snapshots, and
the panel accepts arrangement state only from Ready sessions. Close/error clears
the playhead. Completion is observed from the motor; silence/elapsed time do not
confirm it. Active region styles reflect applied identities, independently of
the region currently selected for editing.

## Save/open and export

Save copies WAV assets alongside the v3 JSON. Opening validates the whole graph
before replacing selection; the original file is not rewritten on migration.
Neither operation restores transport or runtime voices. Region edits participate
in dirty tracking and survive Save As/relocation.

In arrangement mode export uses the complete document length. The repeat-bars
input is disabled; its API sentinel remains one. Other values are rejected by
the renderer, never silently ignored. Pattern and explicit scene export retain
their repeat-bar options, including the CLI `--scene` override.

Cut emits frames `[0, ceil(exclusive musical end))`. Finish additionally consumes
the due final boundary and any earlier notes quantized to that same frame, then
emits exactly the remaining natural sample tails. Silent completion adds no
extra empty frame. No new region notes are scheduled after completion. This
policy is checked at 1/7/800 Hz against an independent note/PCM reference and
across block partitions. Export uses an independent engine; it cannot change the
live service, installed content, selected document or observations.

See the [Spanish walkthrough](../howToRunThis/13-arreglos.md) and
[implementation/verification report](../progress/etapas-14-proyecto-editor-diagnosticos.md).
