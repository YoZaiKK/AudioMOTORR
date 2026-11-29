# Implemented architecture

Stages 19–21 add input adapters and take workflows without changing the v6
document schema. `daw-audio::performance` transfers timestamped MIDI events into
the existing realtime piano; its fixed recorder publishes bounded take snapshots.
`daw-audio::capture` moves input PCM through an SPSC ring to a buffered WAV writer
thread. `daw-app::recording` applies reviewed takes atomically and prepares captured
assets explicitly. Native MIDI is an optional pinned midir dependency; hound is
used by the capture worker, never rendering. See the [recording contract](recording-contract.md).

Stage 11 now adds exact-phase engine sequencing, bounded sequenced sessions,
application-selected patterns and a [desktop grid](sequencer-desktop.md) with
generated DTOs, scoped IPC and observed position. Pattern selection, queue
acceptance and applied state stay separate; React never schedules musical events.
[Acceptance 11.3.d](sequencer-integration-acceptance.md) connects real WAV
preparation to independent PCM/event references and application/service observations.
[Diagnostics 11.4.a](sequencer-diagnostics.md) add explicit sequenced CLI paths,
offline render timing/reference checks and a native runner using existing APIs.
The dated foundation description below retains earlier delivery context.
Stage 12 adds document asset references, bounded versioned JSON I/O with portable
asset copies and a separate beat renderer/exporter in daw-app. The desktop/CLI
call these control-side APIs; the live engine and audio callback ownership remain
unchanged. See [project format and export](project-format.md).

This describes the foundation, offline export, native audition, and initial
sampler resources, raw voice kernel, WAV preparation, AudioEngine sessions and desktop controls as of
2026-11-11. Stage 10.2 also adds validated document mixer settings and an opt-in
four-channel engine path with captured voice routes, ramps and per-render peaks;
10.3.a connects that path to manual/native sessions, bounded controls and
complete-callback peaks. 10.3.b adds selected/accepted/applied application
coordination and prepared-bank installation. [Desktop integration 10.3.c](mixer-desktop.md)
exposes selected settings, receipts, applied state and actual levels through
generated DTOs, scoped IPC and four channel strips.
[Acceptance 10.3.d](mixer-integration-acceptance.md) adds decoded four-channel
references and fixes late startup selection queries and offline receipt wording.
[Diagnostics 10.4.a](mixer-diagnostics.md) add explicit mixed CLI paths over the
existing engine/application APIs; audio ownership and desktop IPC do not change.
See the [application contract](mixer-application.md). See the [mixer contract](mixer-contract.md) and [service contract](mixer-service.md).
Desktop defaults to silence and offers explicit sine and WAV sampler controls;
ordinary smoke remains silent and export-wav writes signal. Future music
features belong to the [roadmap](roadmap.md). The normative processing and queue
rules are in the [realtime contract](realtime-contract.md); the rationale is in
[ADR 0001](adr/0001-core-and-desktop-boundaries.md).

The [offline oscillator contract](offline-oscillator.md) describes the optional
sine module inside the engine, independent application offline coordination,
and CLI sine WAV I/O. hound 3.5.1 is also pinned in daw-app for shared beat WAV
export in stage 12, always outside processing. The live service and desktop can
explicitly initialize the same oscillator with gain ramps; see
[native audition](native-audition.md). The export branch runs before Application::new,
so exporting creates no audio service thread.

## Package dependencies

Arrows mean “depends on.” Dashed edges require `native-audio`.

```mermaid
flowchart TD
    React[React panels and useDawSession] --> Client[Central desktop-client and generated DTOs]
    Client -->|Tauri invoke and listen| Desktop[src-tauri: composition, IPC, publisher]
    Desktop --> App[daw-app: Application]
    CLI[daw-cli: smoke and native commands] --> App
    CLI --> Engine[daw-engine: rendering and transport]
    CLI --> Hound[hound: WAV encoding and decoding]
    App --> Hound
    App --> Audio[daw-audio: service and backends]
    App --> Engine
    App --> Domain[daw-domain: editable Project and validated types]
    Audio --> Engine
    Engine --> Domain
    Audio --> RTRB[rtrb: bounded SPSC queues]
    Audio -.-> CPAL[CPAL: native output]
```

`daw-domain` and `daw-engine` have no external dependencies. The engine receives
caller-owned interleaved `f32` buffers; it knows nothing about devices, JSON,
Tauri, or React. `daw-audio` owns scheduling and device lifetime, not project
editing. Its manual backend drives the same realtime processor explicitly, with
no timer and no audio device. CPAL is optional in audio, application, and CLI;
desktop explicitly enables it. See the [platform/build matrix](development.md).

Stages 9.1–9.2 add immutable SampleBuffer resources, an owning 16-slot SampleBank,
and a fixed Sampler kernel. Voices hold only Copy indices/cursors/gain; completion
and clear retain PCM in the bank. Raw rendering is device-free and independent
of AudioEngine transport, the service, and desktop. Construction/destruction stay
outside processing. Allocation/deallocation tests reuse daw-audio's optional
diagnostic dependency; engine/domain still have no external dependencies. See the
[sampler contract](sampler-contract.md) for implemented versus future integration.

Stage 9.3.b adds daw-app::sample_loading, a synchronous standard-library adapter
for bounded WAV preflight/decoding to a single SampleBuffer. It owns its reader,
checks cancellation, and does not instantiate Application or audio. No decoder
dependency or engine filesystem access is introduced. Stage 9.3.c adds the
BankPreparationCoordinator: ordered loading into an entirely new SampleBank,
checked aggregate payload/buffer budgets and one permit shared by coordinator
clones. PreparedBank retains the permit until discarded or moved into a
caller-owned bank holder; no stream/service installation occurs. The active
bank is borrowed for PCM accounting and preserved throughout preparation.
No sampler command or UI source is added. See the [loading contract](sample-loading-contract.md).
Stage 9.3.d extends the existing private adapter seams to synchronize bank
construction in tests, verifying the final cancellation check and cleanup
ownership across preparation/receiving threads. These seams add no public
instrumentation API and no hook in audio processing.
Stage 9.3.e tests filesystem WAV → prepared bank → raw Sampler using independent
integer sample oracles. All source files are removed before playback, demonstrating
the existing resource ownership boundary. The
[acceptance matrix](sample-loading-acceptance.md) maps coverage and limitations;
no production, dependency, service or UI change is introduced by these fixtures.
Preparation is closed locally by the [9.3.f audit](../progress/cierre-preparacion-9.3.md).
PreparedBank::install transfers ownership to a caller's bank holder; it does not
install a session into the audio service. 9.4.a now adds AudioEngine::with_sampler:
owning bank, 1/16 headroom, shared 5 ms master envelope and transport. Direct
trigger_sample returns Copy typed success/rejection, and sampler() offers read-only
resource/voice inspection. EngineCommand/EngineSnapshot and IPC DTOs do not change.
9.4.b connects manual/CPAL sessions and a shared Copy FIFO for controls/triggers.
Rust ServiceSnapshot.sampler observes exact-ID results and cumulative counts.
A teardown-only return mailbox moves the owning processor from a destroyed CPAL
closure to its stream owner after close; audio processing never touches that
mailbox. Full-callback preflight precedes native chunking. See
[session ownership and observations](sampler-service.md). [9.4.c](sampler-desktop.md)
adds Application preparation/session use cases, DTOs/IPC and explicit UI controls.
One preparation worker performs I/O outside the Application mutex/controller/RT.
Audio must be closed before preparing or installing a bank. Cancellation and
application destruction reclaim/join worker ownership outside processing; blocked
OS I/O is not interruptible. [9.5.b](../progress/etapa-9-medicion-nativa.md) now
records Realtek/WASAPI processing measurements; human listening confirmation and
other native platforms remain pending.

`daw-app::Application` owns the editable project and audio service and coordinates
their use cases. The CLI uses this application for offline smoke and device/native
diagnostics, plus engine configuration types. Desktop invokes the application through twenty
registered commands; it does not implement another engine. A single virtual
Cargo workspace, root lockfile, and target directory serve all six packages.

## Three distinct states

Offline export uses `daw-app::offline::OfflineRender`, independent of the live
Application/document. It constructs its own engine and bounded scratch buffer,
renders complete blocks, then delivers samples to the CLI writer after render
returns. File creation, encoding, seeking, and finalization stay in CLI.

| State             | Owner                                       | Meaning                                                                                                        |
| ----------------- | ------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Editable document | `Application::project`                      | Validated project ID, title, and tempo; independent of playback.                                               |
| Playback state    | `AudioEngine` inside the realtime processor | Configuration, applied tempo, transport, device frames, and transport frames.                                  |
| Observed state    | Audio controller, then desktop/UI           | A delayed snapshot with service state, sequence, callback count, last applied ID, output selection, and error. |

A tempo request validates BPM, enters the bounded command queue, and only then
changes the document. The engine changes tempo at a later callback boundary. If
shutdown discards pending commands, the document retains the accepted tempo and
supplies it on restart. A successful invoke acknowledges acceptance; React uses
observed snapshots to show applied transport and tempo. Local input text and a
pending command ID are not playback confirmation.

## Control and observation flow

```mermaid
sequenceDiagram
    participant UI as React / useDawSession
    participant IPC as Tauri IPC worker
    participant App as Application
    participant Control as Audio owner thread
    participant RT as Native callback / manual processor
    participant Pub as Desktop snapshot publisher
    UI->>IPC: transport command via desktop-client
    IPC->>App: spawn_blocking, serialized application access
    App->>Control: bounded control request
    Control->>RT: push Copy command into SPSC FIFO
    Control-->>App: CommandAccepted with ID
    App-->>IPC: accepted result
    IPC-->>UI: decimal-string command ID
    RT->>RT: apply up to 32 commands at callback start
    RT->>RT: render buffer / convert native samples
    RT-->>Control: bounded Copy snapshot FIFO
    Pub->>App: query observed snapshot outside callback
    App->>Control: snapshot request
    Control-->>Pub: latest drained observation via Application
    Pub-->>UI: engine-snapshot event, at least 67 ms apart
```

Native voice frequency and gain are playback state, outside the editable document.
The engine owns per-frame ramps; the service selects the signal before starting
the stream. Requested transport and actual transport differ while releasing.
Optional allocator/timing diagnostics run only under rt-diagnostics; default
desktop has no measurement instrumentation. Larger control responses box snapshots
outside the callback while realtime SPSC payloads remain Copy.

The event can arrive before the invoke reply; the hook reconciles the accepted
ID against its latest observation. Listeners are registered before initial state
queries. The hook rejects older/equal sequences using `BigInt`, cleans up listeners
under StrictMode, and disposes subscriptions whose async registration finishes
after unmount. Browser mode disables native operations. Opening audio requires
an explicit click; mounting React never opens a stream.

## Desktop boundary and resource closure

Serde DTOs define the camelCase wire format; ts-rs generates TypeScript. Large
integer counters and IDs are decimal strings. `desktop-client.ts` centralizes
invoke/listen. Domain hooks coordinate use cases; panels display their state.
The [realtime contract](realtime-contract.md) defines acknowledgements and errors.

`DesktopState` holds `Mutex<Option<Application>>` outside the callback. IPC work
runs on blocking workers. The publisher uses `try_lock` to skip busy application
access, queries observed state, emits only changed sequences to `main`, and waits
at least 67 ms after each iteration. This is a UI update limit, not an audio clock.
Generated application ACL permissions and event listen/unlisten are granted only
to the local `main` window. Production CSP remains explicit, with no remote
capability or plugin enabled.

On main-window destruction or application exit, desktop stops and joins the
publisher, marks state closing, takes and drops the application. Dropping its
audio service sends an exit request and joins the owner thread, which destroys
the stream and queues. Remaining handles report `ServiceClosed`. Explicit audio
shutdown leaves the application/document alive for reinitialization; exiting
drops them. Native driver calls may block, so this is orderly ownership rather
than a hard upper bound on shutdown time.

See [development and verification](development.md) for mock-runtime tests versus
actual WebView2/hardware evidence and [the final requirements audit](../progress/cierre-etapa-6.md).
