use crate::{
    realtime::{Command, ControlQueues, Realtime, RealtimeCommand},
    *,
};
use daw_engine::{
    ClipLaunchRequest, EngineCommand, EngineConfig, Gain, MixerChannel, MixerSettings,
    MixerSnapshot, Pattern, SAMPLE_BANK_SLOTS, SampleBank, SequencerSnapshot, Tempo,
};
use std::{
    sync::{
        atomic::Ordering,
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
#[path = "service_performance.rs"]
mod performance_control;

const REQUEST_CAPACITY: usize = 32;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const CONTROL_POLL: Duration = Duration::from_millis(5);

type InitialState = (
    daw_engine::EngineSnapshot,
    Option<SamplerTelemetry>,
    Option<MixerSnapshot>,
    Option<SequencerSnapshot>,
    Option<LauncherTelemetry>,
    Option<ArrangementSnapshot>,
);

enum Operation {
    PerformanceOpen(Box<crate::performance::PerformanceOpen>),
    PerformanceStatus,
    MidiPorts,
    PerformanceEvent(crate::performance::LiveMidiEvent),
    PerformanceControl(crate::performance::PerformanceControl),
    Looped(Box<Operation>, daw_engine::LoopSettings),
    Seek(u32),
    Automated(Box<Operation>, Box<daw_engine::Automation>),
    ManualPianoRoll(
        EngineConfig,
        Tempo,
        MixerSettings,
        Box<daw_engine::PianoRoll>,
    ),
    NativePianoRoll(
        Option<String>,
        EngineConfig,
        Tempo,
        MixerSettings,
        Box<daw_engine::PianoRoll>,
    ),
    ManualArrangedSampler(
        Box<SampleBank>,
        Tempo,
        MixerSettings,
        Box<ResolvedArrangement>,
    ),
    NativeArrangedSampler(
        Option<String>,
        Box<SampleBank>,
        Tempo,
        MixerSettings,
        Box<ResolvedArrangement>,
    ),
    ManualClipLauncher(Box<SampleBank>, Tempo, MixerSettings),
    NativeClipLauncher(Option<String>, Box<SampleBank>, Tempo, MixerSettings),
    ClipLaunch(ClipLaunchRequest),
    Devices,
    Manual(EngineConfig, Tempo, Option<f64>),
    Native(Option<String>, Tempo, Option<f64>),
    ManualSampler(Box<SampleBank>, Tempo),
    NativeSampler(Option<String>, Box<SampleBank>, Tempo),
    ManualMixedSampler(Box<SampleBank>, Tempo, MixerSettings),
    NativeMixedSampler(Option<String>, Box<SampleBank>, Tempo, MixerSettings),
    ManualSequencedSampler(Box<SampleBank>, Tempo, MixerSettings, Pattern),
    NativeSequencedSampler(
        Option<String>,
        Box<SampleBank>,
        Tempo,
        MixerSettings,
        Pattern,
    ),
    Shutdown,
    Snapshot,
    Command(EngineCommand),
    Trigger(usize, Gain),
    MixerChannel(usize, MixerChannel),
    MixerRoute(usize, usize),
    Pattern(Pattern),
    PatternStep(usize, usize, bool),
    PatternRowSlot(usize, usize),
    Render(usize),
    Exit,
}
enum Response {
    Performance(Box<crate::performance::PerformanceStatus>),
    #[cfg(feature = "native-midi")]
    MidiPorts(Vec<crate::performance::MidiPort>),
    #[cfg(feature = "native-audio")]
    Devices(Vec<OutputDevice>),
    Snapshot(Box<ServiceSnapshot>),
    Accepted(CommandAccepted),
    Render(RenderReport),
    Done,
}
struct Request {
    operation: Operation,
    deadline: Instant,
    reply: SyncSender<Result<Response>>,
}

/// Cloneable handle for concurrent callers. No callback accesses this channel.
#[derive(Clone)]
pub struct AudioHandle {
    loop_settings: Option<daw_engine::LoopSettings>,
    automation: Option<std::sync::Arc<daw_engine::Automation>>,
    tx: SyncSender<Request>,
}

/// Owns the control thread. Drop terminates it even if cloned handles remain.
pub struct AudioService {
    handle: AudioHandle,
    thread: Option<JoinHandle<()>>,
}

impl AudioService {
    pub fn new() -> Result<Self> {
        let (tx, rx) = mpsc::sync_channel(REQUEST_CAPACITY);
        let thread = thread::Builder::new()
            .name("daw-audio-control".into())
            .spawn(move || Controller::new().run(rx))
            .map_err(|e| AudioError::new(ErrorCode::ServiceClosed, e.to_string()))?;
        Ok(Self {
            handle: AudioHandle {
                loop_settings: None,
                tx,
                automation: None,
            },
            thread: Some(thread),
        })
    }
    pub fn handle(&self) -> AudioHandle {
        self.handle.clone()
    }
}

impl Drop for AudioService {
    fn drop(&mut self) {
        let (reply, _) = mpsc::sync_channel(1);
        let _ = self.handle.tx.send(Request {
            operation: Operation::Exit,
            deadline: Instant::now(),
            reply,
        });
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl AudioHandle {
    pub fn performance_open(
        &self,
        options: crate::performance::PerformanceOpen,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::PerformanceOpen(Box::new(options)))
    }
    pub fn performance_status(&self) -> Result<crate::performance::PerformanceStatus> {
        match self.request(Operation::PerformanceStatus)? {
            Response::Performance(s) => Ok(*s),
            _ => Err(protocol_error()),
        }
    }
    pub fn midi_ports(&self) -> Result<Vec<crate::performance::MidiPort>> {
        match self.request(Operation::MidiPorts)? {
            #[cfg(feature = "native-midi")]
            Response::MidiPorts(p) => Ok(p),
            _ => Err(protocol_error()),
        }
    }
    /// Manual backend seam: schedule a timestamped event on the same input queue.
    pub fn performance_event(&self, event: crate::performance::LiveMidiEvent) -> Result<()> {
        match self.request(Operation::PerformanceEvent(event))? {
            Response::Done => Ok(()),
            _ => Err(protocol_error()),
        }
    }
    pub fn record_performance(&self, bars: u16, count_in_bars: u8) -> Result<CommandAccepted> {
        match self.request(Operation::PerformanceControl(
            crate::performance::PerformanceControl::Record {
                bars,
                count_in_bars,
            },
        ))? {
            Response::Accepted(r) => Ok(r),
            _ => Err(protocol_error()),
        }
    }
    pub fn finish_performance(&self) -> Result<CommandAccepted> {
        match self.request(Operation::PerformanceControl(
            crate::performance::PerformanceControl::Finish,
        ))? {
            Response::Accepted(r) => Ok(r),
            _ => Err(protocol_error()),
        }
    }
    pub fn with_loop_settings(mut self, settings: daw_engine::LoopSettings) -> Self {
        self.loop_settings = Some(settings);
        self
    }
    pub fn seek(&self, tick: u32) -> Result<CommandAccepted> {
        match self.request(Operation::Seek(tick))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    pub fn with_automation(mut self, document: daw_engine::Automation) -> Self {
        self.automation = if document.enabled() && document.has_points() {
            Some(std::sync::Arc::new(document))
        } else {
            None
        };
        self
    }

    pub fn initialize_manual_piano_roll(
        &self,
        config: EngineConfig,
        tempo: Tempo,
        settings: MixerSettings,
        notes: daw_engine::PianoRoll,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::ManualPianoRoll(
            config,
            tempo,
            settings,
            Box::new(notes),
        ))
    }
    pub fn initialize_native_piano_roll(
        &self,
        device: Option<String>,
        config: EngineConfig,
        tempo: Tempo,
        settings: MixerSettings,
        notes: daw_engine::PianoRoll,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::NativePianoRoll(
            device,
            config,
            tempo,
            settings,
            Box::new(notes),
        ))
    }

    /// Installs fixed owned content on the control thread, stopped at zero.
    pub fn initialize_manual_arranged_sampler(
        &self,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
        arrangement: ResolvedArrangement,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::ManualArrangedSampler(
            Box::new(bank),
            tempo,
            settings,
            Box::new(arrangement),
        ))
    }

    pub fn initialize_native_arranged_sampler(
        &self,
        device_id: Option<String>,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
        arrangement: ResolvedArrangement,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::NativeArrangedSampler(
            device_id,
            Box::new(bank),
            tempo,
            settings,
            Box::new(arrangement),
        ))
    }

    /// Starts an empty, stopped launcher session; no implicit scene or Play.
    pub fn initialize_manual_clip_launcher(
        &self,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::ManualClipLauncher(
            Box::new(bank),
            tempo,
            settings,
        ))
    }

    pub fn initialize_native_clip_launcher(
        &self,
        device_id: Option<String>,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::NativeClipLauncher(
            device_id,
            Box::new(bank),
            tempo,
            settings,
        ))
    }

    /// Enqueue one owned Copy request. Acceptance is not processing or a transition.
    pub fn request_clip_launch(&self, request: ClipLaunchRequest) -> Result<CommandAccepted> {
        match self.request(Operation::ClipLaunch(request))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }

    fn request(&self, operation: Operation) -> Result<Response> {
        let (reply, rx) = mpsc::sync_channel(1);
        let deadline = Instant::now() + REQUEST_TIMEOUT;
        self.tx
            .try_send(Request {
                operation,
                deadline,
                reply,
            })
            .map_err(|e| match e {
                TrySendError::Full(_) => AudioError::new(
                    ErrorCode::Busy,
                    "Control request queue is full; retry later",
                ),
                TrySendError::Disconnected(_) => {
                    AudioError::new(ErrorCode::ServiceClosed, "Audio control thread is closed")
                }
            })?;
        rx.recv_timeout(REQUEST_TIMEOUT).map_err(|e| match e {
            mpsc::RecvTimeoutError::Timeout => AudioError::new(
                ErrorCode::Timeout,
                "Control request timed out; query state before retrying",
            ),
            mpsc::RecvTimeoutError::Disconnected => AudioError::new(
                ErrorCode::ServiceClosed,
                "Audio control thread disconnected",
            ),
        })?
    }

    pub fn list_output_devices(&self) -> Result<Vec<OutputDevice>> {
        match self.request(Operation::Devices)? {
            #[cfg(feature = "native-audio")]
            Response::Devices(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    pub fn initialize_manual(&self, config: EngineConfig, tempo: Tempo) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::Manual(config, tempo, None))
    }
    pub fn initialize_manual_sine(
        &self,
        config: EngineConfig,
        tempo: Tempo,
        frequency_hz: f64,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::Manual(config, tempo, Some(frequency_hz)))
    }
    /// Opens the default output, or an ID from list_output_devices. No automatic fallback.
    pub fn initialize_native(
        &self,
        device_id: Option<String>,
        tempo: Tempo,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::Native(device_id, tempo, None))
    }
    pub fn initialize_native_sine(
        &self,
        device_id: Option<String>,
        tempo: Tempo,
        frequency_hz: f64,
    ) -> Result<ServiceSnapshot> {
        if !frequency_hz.is_finite() || frequency_hz <= 0.0 {
            return Err(AudioError::new(
                ErrorCode::InvalidArgument,
                "Frequency must be finite and positive",
            ));
        }
        self.snapshot_response(Operation::Native(device_id, tempo, Some(frequency_hz)))
    }
    pub fn shutdown(&self) -> Result<()> {
        match self.request(Operation::Shutdown)? {
            Response::Done => Ok(()),
            _ => Err(protocol_error()),
        }
    }
    /// Moves an already prepared bank to the control owner. No file I/O occurs here.
    pub fn initialize_manual_sampler(
        &self,
        bank: SampleBank,
        tempo: Tempo,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::ManualSampler(Box::new(bank), tempo))
    }
    /// Selects a supported device configuration matching the bank exactly; no resampling.
    pub fn initialize_native_sampler(
        &self,
        device_id: Option<String>,
        bank: SampleBank,
        tempo: Tempo,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::NativeSampler(device_id, Box::new(bank), tempo))
    }
    /// Transfers an owning bank and validated document settings outside processing.
    pub fn initialize_manual_mixed_sampler(
        &self,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::ManualMixedSampler(
            Box::new(bank),
            tempo,
            settings,
        ))
    }
    pub fn initialize_native_mixed_sampler(
        &self,
        device_id: Option<String>,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::NativeMixedSampler(
            device_id,
            Box::new(bank),
            tempo,
            settings,
        ))
    }
    /// Explicit sequence session, initially stopped; transfers PCM outside processing.
    pub fn initialize_manual_sequenced_sampler(
        &self,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
        pattern: Pattern,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::ManualSequencedSampler(
            Box::new(bank),
            tempo,
            settings,
            pattern,
        ))
    }

    pub fn initialize_native_sequenced_sampler(
        &self,
        device_id: Option<String>,
        bank: SampleBank,
        tempo: Tempo,
        settings: MixerSettings,
        pattern: Pattern,
    ) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::NativeSequencedSampler(
            device_id,
            Box::new(bank),
            tempo,
            settings,
            pattern,
        ))
    }

    /// Enqueues one atomic Copy replacement. Acceptance does not imply application.
    pub fn set_pattern(&self, pattern: Pattern) -> Result<CommandAccepted> {
        match self.request(Operation::Pattern(pattern))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    pub fn set_pattern_step(
        &self,
        row: usize,
        step: usize,
        enabled: bool,
    ) -> Result<CommandAccepted> {
        match self.request(Operation::PatternStep(row, step, enabled))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    pub fn set_pattern_row_slot(&self, row: usize, slot: usize) -> Result<CommandAccepted> {
        match self.request(Operation::PatternRowSlot(row, slot))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }

    /// Queue acceptance is distinct from observed applied settings/ramp values.
    pub fn set_mixer_channel(
        &self,
        channel: usize,
        settings: MixerChannel,
    ) -> Result<CommandAccepted> {
        match self.request(Operation::MixerChannel(channel, settings))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    pub fn set_mixer_route(&self, slot: usize, channel: usize) -> Result<CommandAccepted> {
        match self.request(Operation::MixerRoute(slot, channel))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    /// Acceptance means enqueued, not started. Observe the exact trigger ID in sampler telemetry.
    pub fn trigger_sample(&self, slot: usize, gain: Gain) -> Result<CommandAccepted> {
        match self.request(Operation::Trigger(slot, gain))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    pub fn snapshot(&self) -> Result<ServiceSnapshot> {
        self.snapshot_response(Operation::Snapshot)
    }
    fn snapshot_response(&self, operation: Operation) -> Result<ServiceSnapshot> {
        let finite = matches!(
            operation,
            Operation::ManualPianoRoll(..)
                | Operation::NativePianoRoll(..)
                | Operation::ManualArrangedSampler(..)
                | Operation::NativeArrangedSampler(..)
        );
        let operation = if matches!(
            operation,
            Operation::ManualPianoRoll(..)
                | Operation::NativePianoRoll(..)
                | Operation::ManualArrangedSampler(..)
                | Operation::NativeArrangedSampler(..)
                | Operation::ManualClipLauncher(..)
                | Operation::NativeClipLauncher(..)
                | Operation::ManualMixedSampler(..)
                | Operation::NativeMixedSampler(..)
                | Operation::ManualSequencedSampler(..)
                | Operation::NativeSequencedSampler(..)
        ) {
            if let Some(a) = &self.automation {
                Operation::Automated(Box::new(operation), Box::new(**a))
            } else {
                operation
            }
        } else {
            operation
        };
        let operation = if finite {
            if let Some(s) = self.loop_settings {
                Operation::Looped(Box::new(operation), s)
            } else {
                operation
            }
        } else {
            operation
        };
        match self.request(operation)? {
            Response::Snapshot(value) => Ok(*value),
            _ => Err(protocol_error()),
        }
    }
    pub fn command(&self, command: EngineCommand) -> Result<CommandAccepted> {
        match self.request(Operation::Command(command))? {
            Response::Accepted(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
    /// Exactly one manual callback, with 0..=MANUAL_MAX_FRAMES frames; zero is a no-op.
    pub fn render_manual(&self, frames: usize) -> Result<RenderReport> {
        match self.request(Operation::Render(frames))? {
            Response::Render(value) => Ok(value),
            _ => Err(protocol_error()),
        }
    }
}

fn protocol_error() -> AudioError {
    AudioError::new(ErrorCode::ServiceClosed, "Unexpected control response")
}

enum Running {
    Manual {
        rt: Box<Realtime>,
        scratch: Vec<f32>,
    },
    #[cfg(feature = "native-audio")]
    Native {
        _stream: crate::native::NativeStream,
    },
}

struct Controller {
    performance: crate::performance::PerformanceStatus,
    midi_ingress: Option<crate::performance::MidiIngress>,
    #[cfg(feature = "native-midi")]
    midi_connection: Option<midir::MidiInputConnection<crate::performance::MidiIngress>>,
    midi_last_check: Instant,
    requested_take: Option<u64>,
    running: Option<Running>,
    queues: Option<ControlQueues>,
    snapshot: ServiceSnapshot,
    next_command: u64,
}

impl Controller {
    fn new() -> Self {
        Self {
            performance: Default::default(),
            midi_ingress: None,
            #[cfg(feature = "native-midi")]
            midi_connection: None,
            midi_last_check: Instant::now(),
            requested_take: None,
            running: None,
            queues: None,
            next_command: 0,
            snapshot: ServiceSnapshot {
                sequence: 0,
                state: AudioServiceState::Uninitialized,
                backend: None,
                output: None,
                engine: None,
                callbacks: 0,
                last_applied_command: None,
                error: None,
                diagnostics: None,
                sampler: None,
                mixer: None,
                sequencer: None,
                launcher: None,
                arrangement: None,
            },
        }
    }
    fn changed(&mut self) {
        self.snapshot.sequence = self.snapshot.sequence.saturating_add(1);
    }

    fn run(mut self, rx: Receiver<Request>) {
        loop {
            self.refresh();
            match rx.recv_timeout(CONTROL_POLL) {
                Ok(request) => {
                    if matches!(request.operation, Operation::Exit) {
                        self.stop();
                        break;
                    }
                    let result = if Instant::now() >= request.deadline {
                        Err(AudioError::new(
                            ErrorCode::Timeout,
                            "Request expired before execution",
                        ))
                    } else {
                        self.refresh();
                        self.execute(request.operation)
                    };
                    let _ = request.reply.try_send(result);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => (),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.stop();
                    break;
                }
            }
        }
    }

    fn refresh(&mut self) {
        #[cfg(feature = "native-midi")]
        if self.midi_connection.is_some()
            && self.midi_last_check.elapsed() >= Duration::from_millis(500)
        {
            self.midi_last_check = Instant::now();
            let present = crate::performance::native::ports().is_ok_and(|ports| {
                ports
                    .iter()
                    .any(|p| Some(&p.id) == self.performance.input_id.as_ref())
            });
            if !present {
                if let Some(q) = &self.queues {
                    q.performance.shared.failure.store(2, Ordering::Release);
                }
                self.close_performance();
            }
        }
        let mut updated = false;
        let mut failure = 0;
        if let Some(queues) = &mut self.queues {
            for _ in 0..crate::performance::PERFORMANCE_SNAPSHOT_CAPACITY {
                let Ok(p) = queues.performance.snapshots.pop() else {
                    break;
                };
                self.performance.snapshot = p;
                if self.requested_take == Some(p.take_id)
                    && !matches!(
                        p.state,
                        crate::performance::TakeState::Recording
                            | crate::performance::TakeState::CountIn
                    )
                {
                    self.requested_take = None;
                }
            }
            let shared = &queues.performance.shared;
            self.performance.received = shared.received.load(Ordering::Relaxed);
            self.performance.ignored = shared.ignored.load(Ordering::Relaxed);
            self.performance.invalid = shared.invalid.load(Ordering::Relaxed);
            self.performance.input_failure = shared.failure.load(Ordering::Acquire);
            // Bounded even if callbacks continue publishing while we drain.
            for _ in 0..SNAPSHOT_CAPACITY {
                let Ok(applied) = queues.snapshots.pop() else {
                    break;
                };
                self.snapshot.engine = Some(applied.engine);
                self.snapshot.callbacks = applied.callbacks;
                self.snapshot.last_applied_command = applied.last_applied;
                self.snapshot.diagnostics = applied.diagnostics;
                self.snapshot.sampler = applied.sampler;
                self.snapshot.mixer = applied.mixer;
                self.snapshot.sequencer = applied.sequencer;
                self.snapshot.launcher = applied.launcher;
                self.snapshot.arrangement = applied.arrangement;
                updated = true;
            }
            failure = queues.failure.load(Ordering::Relaxed);
        }
        if failure != 0 {
            self.close_performance();
            self.running = None; // stream is always dropped on this owner thread
            self.queues = None;
            self.snapshot.state = AudioServiceState::Error;
            self.snapshot.mixer = None;
            self.snapshot.sequencer = None;
            self.snapshot.launcher = None;
            self.snapshot.arrangement = None;
            self.snapshot.error = Some(AudioError::new(
                ErrorCode::StreamError,
                if failure == 1 {
                    "Audio stream failed; initialize again to restart"
                } else {
                    "Audio render invariant failed; initialize again to restart"
                },
            ));
            updated = true;
        }
        if updated {
            self.changed();
        }
    }

    fn stop(&mut self) {
        self.close_performance();
        self.snapshot.state = AudioServiceState::ShuttingDown;
        self.changed();
        self.running = None;
        self.queues = None;
        self.snapshot.state = AudioServiceState::Uninitialized;
        self.snapshot.backend = None;
        self.snapshot.output = None;
        self.snapshot.engine = None;
        self.snapshot.callbacks = 0;
        self.snapshot.last_applied_command = None;
        self.snapshot.error = None;
        self.snapshot.diagnostics = None;
        self.snapshot.sampler = None;
        self.snapshot.mixer = None;
        self.snapshot.sequencer = None;
        self.snapshot.launcher = None;
        self.snapshot.arrangement = None;
        self.changed();
    }

    fn can_initialize(&self) -> Result<()> {
        if self.running.is_some() {
            Err(AudioError::new(
                ErrorCode::Busy,
                "Shut down audio before reinitializing",
            ))
        } else {
            Ok(())
        }
    }

    fn ready(
        &mut self,
        initial: InitialState,
        backend: Backend,
        output: Option<OutputSelection>,
        queues: ControlQueues,
        running: Running,
    ) {
        let (engine, sampler, mixer, sequencer, launcher, arrangement) = initial;
        self.snapshot.state = AudioServiceState::Ready;
        self.snapshot.diagnostics = None;
        self.snapshot.sampler = sampler;
        self.snapshot.mixer = mixer;
        self.snapshot.sequencer = sequencer;
        self.snapshot.launcher = launcher;
        self.snapshot.arrangement = arrangement;
        self.snapshot.backend = Some(backend);
        self.snapshot.output = output;
        self.snapshot.engine = Some(engine);
        self.snapshot.callbacks = 0;
        self.snapshot.last_applied_command = None;
        self.snapshot.error = None;
        self.queues = Some(queues);
        self.running = Some(running);
        self.changed();
    }

    fn execute(&mut self, operation: Operation) -> Result<Response> {
        self.execute_with_automation(operation, None, None)
    }
    fn execute_with_automation(
        &mut self,
        operation: Operation,
        automation: Option<daw_engine::Automation>,
        loop_settings: Option<daw_engine::LoopSettings>,
    ) -> Result<Response> {
        match operation {
            Operation::MidiPorts => {
                #[cfg(feature = "native-midi")]
                {
                    Ok(Response::MidiPorts(crate::performance::native::ports()?))
                }
                #[cfg(not(feature = "native-midi"))]
                {
                    Err(AudioError::new(
                        ErrorCode::NativeAudioDisabled,
                        "Build with native-midi to enumerate MIDI ports",
                    ))
                }
            }
            Operation::PerformanceOpen(options) => self.open_performance(*options),
            Operation::PerformanceStatus => {
                Ok(Response::Performance(Box::new(self.performance.clone())))
            }
            Operation::PerformanceEvent(event) => {
                self.require_ready()?;
                self.midi_ingress
                    .as_mut()
                    .ok_or_else(|| {
                        AudioError::new(
                            ErrorCode::InvalidArgument,
                            "Event injection requires a manual MIDI session",
                        )
                    })?
                    .push(event)?;
                Ok(Response::Done)
            }
            Operation::PerformanceControl(control) => {
                self.require_ready()?;
                if !self.performance.connected || self.performance.input_failure != 0 {
                    return Err(AudioError::new(
                        ErrorCode::Busy,
                        "Open healthy MIDI monitoring first",
                    ));
                }
                if let crate::performance::PerformanceControl::Record {
                    bars,
                    count_in_bars,
                } = control
                {
                    if !(1..=64).contains(&bars) || count_in_bars > 4 {
                        return Err(AudioError::new(
                            ErrorCode::InvalidArgument,
                            "Take requires 1..64 bars and 0..4 count-in bars",
                        ));
                    }
                    if self.requested_take.is_some() {
                        return Err(AudioError::new(
                            ErrorCode::Busy,
                            "Finish the active MIDI take first",
                        ));
                    }
                }
                let result = self.enqueue(RealtimeCommand::Performance(control))?;
                if matches!(
                    control,
                    crate::performance::PerformanceControl::Record { .. }
                ) && let Response::Accepted(a) = &result
                {
                    self.requested_take = Some(a.command_id);
                }
                Ok(result)
            }
            Operation::Looped(operation, settings) => {
                self.execute_with_automation(*operation, automation, Some(settings))
            }
            Operation::Seek(tick) => {
                self.require_ready()?;
                let n = self
                    .snapshot
                    .engine
                    .and_then(|e| e.navigation)
                    .ok_or_else(|| {
                        AudioError::new(
                            ErrorCode::InvalidArgument,
                            "Initialize a finite song before seeking",
                        )
                    })?;
                if tick > n.duration_ticks {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Seek target is outside the song",
                    ));
                }
                self.enqueue(RealtimeCommand::Seek(tick))
            }
            Operation::Automated(operation, document) => {
                self.execute_with_automation(*operation, Some(*document), loop_settings)
            }
            Operation::ManualPianoRoll(config, tempo, settings, notes) => {
                self.can_initialize()?;
                self.manual(
                    Source::PianoRoll(config, settings, notes)
                        .automated(automation)
                        .looped(loop_settings)
                        .engine(config, tempo)?,
                )
            }
            Operation::NativePianoRoll(device, config, tempo, settings, notes) => self.native(
                device,
                tempo,
                Source::PianoRoll(config, settings, notes)
                    .automated(automation)
                    .looped(loop_settings),
            ),
            Operation::ManualArrangedSampler(bank, tempo, settings, arrangement) => {
                self.can_initialize()?;
                let config = bank.config();
                self.manual(
                    Source::ArrangedSampler(bank, settings, arrangement)
                        .automated(automation)
                        .looped(loop_settings)
                        .engine(config, tempo)?,
                )
            }
            Operation::NativeArrangedSampler(device_id, bank, tempo, settings, arrangement) => self
                .native(
                    device_id,
                    tempo,
                    Source::ArrangedSampler(bank, settings, arrangement)
                        .automated(automation)
                        .looped(loop_settings),
                ),
            Operation::ManualClipLauncher(bank, tempo, settings) => {
                self.can_initialize()?;
                let config = bank.config();
                self.manual(
                    Source::ClipLauncher(bank, settings)
                        .automated(automation)
                        .engine(config, tempo)?,
                )
            }
            Operation::NativeClipLauncher(device_id, bank, tempo, settings) => self.native(
                device_id,
                tempo,
                Source::ClipLauncher(bank, settings).automated(automation),
            ),
            Operation::ClipLaunch(request) => {
                self.require_ready()?;
                if self.snapshot.launcher.is_none() {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Initialize a clip launcher before launching clips",
                    ));
                }
                self.enqueue(RealtimeCommand::ClipLaunch(request))
            }
            Operation::Devices => {
                #[cfg(feature = "native-audio")]
                {
                    crate::native::devices().map(Response::Devices)
                }
                #[cfg(not(feature = "native-audio"))]
                {
                    Err(AudioError::new(
                        ErrorCode::NativeAudioDisabled,
                        "Build with native-audio to enumerate outputs",
                    ))
                }
            }
            Operation::Manual(config, tempo, frequency) => {
                self.can_initialize()?;
                validate_channels(config)?;
                let engine = engine_for_signal(config, tempo, frequency)?;
                self.manual(engine)
            }
            Operation::ManualSampler(bank, tempo) => {
                self.can_initialize()?;
                let config = bank.config();
                self.manual(Source::Sampler(bank).engine(config, tempo)?)
            }
            Operation::ManualMixedSampler(bank, tempo, settings) => {
                self.can_initialize()?;
                let config = bank.config();
                self.manual(
                    Source::MixedSampler(bank, settings)
                        .automated(automation)
                        .engine(config, tempo)?,
                )
            }
            Operation::ManualSequencedSampler(bank, tempo, settings, pattern) => {
                self.can_initialize()?;
                let config = bank.config();
                self.manual(
                    Source::SequencedSampler(bank, settings, pattern)
                        .automated(automation)
                        .engine(config, tempo)?,
                )
            }
            Operation::Native(device_id, tempo, frequency) => {
                self.native(device_id, tempo, Source::Signal(frequency))
            }
            Operation::NativeSampler(device_id, bank, tempo) => {
                self.native(device_id, tempo, Source::Sampler(bank))
            }
            Operation::NativeMixedSampler(device_id, bank, tempo, settings) => self.native(
                device_id,
                tempo,
                Source::MixedSampler(bank, settings).automated(automation),
            ),
            Operation::NativeSequencedSampler(device_id, bank, tempo, settings, pattern) => self
                .native(
                    device_id,
                    tempo,
                    Source::SequencedSampler(bank, settings, pattern).automated(automation),
                ),
            Operation::Shutdown => {
                self.stop();
                Ok(Response::Done)
            }
            Operation::Snapshot => Ok(Response::Snapshot(Box::new(self.snapshot.clone()))),
            Operation::Command(command) => {
                self.require_ready()?;
                if matches!(command, EngineCommand::SetTempo(_)) && self.requested_take.is_some() {
                    return Err(AudioError::new(
                        ErrorCode::Busy,
                        "Finish the take before changing tempo",
                    ));
                }
                if matches!(command, EngineCommand::SetGain(_))
                    && self
                        .snapshot
                        .engine
                        .is_none_or(|engine| engine.sine_frequency_hz.is_none())
                    && self.snapshot.sampler.is_none()
                {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Gain requires an initialized sine or sampler source",
                    ));
                }
                self.enqueue(command.into())
            }
            Operation::Trigger(slot, gain) => {
                self.require_ready()?;
                let sampler = self.snapshot.sampler.ok_or_else(|| {
                    AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Initialize a sampler source before triggering",
                    )
                })?;
                if slot >= SAMPLE_BANK_SLOTS || sampler.occupied_slots & (1 << slot) == 0 {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Sample slot is invalid or empty",
                    ));
                }
                self.enqueue(RealtimeCommand::Trigger { slot, gain })
            }
            Operation::MixerChannel(channel, settings) => {
                let mut selected = self.mixer_settings()?;
                selected.set_channel(channel, settings).map_err(|error| {
                    AudioError::new(ErrorCode::InvalidArgument, error.to_string())
                })?;
                self.enqueue(RealtimeCommand::MixerChannel { channel, settings })
            }
            Operation::MixerRoute(slot, channel) => {
                let mut selected = self.mixer_settings()?;
                selected.set_route(slot, channel).map_err(|error| {
                    AudioError::new(ErrorCode::InvalidArgument, error.to_string())
                })?;
                self.enqueue(RealtimeCommand::MixerRoute { slot, channel })
            }
            Operation::Pattern(pattern) => {
                self.pattern()?;
                self.enqueue(RealtimeCommand::Pattern(pattern))
            }
            Operation::PatternStep(row, step, enabled) => {
                let mut pattern = self.pattern()?;
                pattern.set_step(row, step, enabled).map_err(|error| {
                    AudioError::new(ErrorCode::InvalidArgument, error.to_string())
                })?;
                self.enqueue(RealtimeCommand::PatternStep { row, step, enabled })
            }
            Operation::PatternRowSlot(row, slot) => {
                let mut pattern = self.pattern()?;
                pattern.set_row_slot(row, slot).map_err(|error| {
                    AudioError::new(ErrorCode::InvalidArgument, error.to_string())
                })?;
                self.enqueue(RealtimeCommand::PatternRowSlot { row, slot })
            }
            Operation::Render(frames) => {
                self.require_ready()?;
                if frames > MANUAL_MAX_FRAMES {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Manual render exceeds 4096 frames per call",
                    ));
                }
                let channels = self
                    .snapshot
                    .engine
                    .ok_or_else(protocol_error)?
                    .config
                    .channels();
                let Some(Running::Manual { rt, scratch }) = &mut self.running else {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Manual rendering requires the manual backend",
                    ));
                };
                let output = &mut scratch[..frames * usize::from(channels)];
                output.fill(f32::NAN);
                if frames != 0 {
                    rt.begin();
                    if rt.validate_output_len(output.len(), output.len()) {
                        rt.render(output);
                    } else {
                        output.fill(0.0);
                    }
                    rt.end();
                }
                let silent = output.iter().all(|&value| value == 0.0);
                self.refresh();
                self.require_ready()?;
                Ok(Response::Render(RenderReport { frames, silent }))
            }
            Operation::Exit => Err(protocol_error()),
        }
    }

    fn manual(&mut self, engine: daw_engine::AudioEngine) -> Result<Response> {
        let initial = engine.snapshot();
        let sampler = SamplerTelemetry::for_engine(&engine);
        let mixer = engine.mixer_snapshot();
        let sequencer = engine.sequencer_snapshot();
        let launcher = LauncherTelemetry::for_engine(&engine);
        let arrangement = engine.arrangement_snapshot();
        let scratch = vec![0.0; MANUAL_MAX_FRAMES * usize::from(initial.config.channels())];
        let (queues, rt) = Realtime::new(engine);
        self.ready(
            (initial, sampler, mixer, sequencer, launcher, arrangement),
            Backend::Manual,
            None,
            queues,
            Running::Manual {
                rt: Box::new(rt),
                scratch,
            },
        );
        Ok(Response::Snapshot(Box::new(self.snapshot.clone())))
    }

    fn native(
        &mut self,
        device_id: Option<String>,
        tempo: Tempo,
        source: Source,
    ) -> Result<Response> {
        self.can_initialize()?;
        #[cfg(feature = "native-audio")]
        {
            match crate::native::open(device_id, tempo, source) {
                Ok(opened) => {
                    self.ready(
                        (
                            opened.engine,
                            opened.sampler,
                            opened.mixer,
                            opened.sequencer,
                            opened.launcher,
                            opened.arrangement,
                        ),
                        Backend::Native,
                        Some(opened.output),
                        opened.queues,
                        Running::Native {
                            _stream: opened.stream,
                        },
                    );
                    self.refresh();
                    if let Some(error) = &self.snapshot.error {
                        return Err(error.clone());
                    }
                    Ok(Response::Snapshot(Box::new(self.snapshot.clone())))
                }
                Err(error) => {
                    self.snapshot.state = AudioServiceState::Error;
                    self.snapshot.backend = Some(Backend::Native);
                    self.snapshot.output = None;
                    self.snapshot.engine = None;
                    self.snapshot.sampler = None;
                    self.snapshot.mixer = None;
                    self.snapshot.sequencer = None;
                    self.snapshot.launcher = None;
                    self.snapshot.arrangement = None;
                    self.snapshot.callbacks = 0;
                    self.snapshot.last_applied_command = None;
                    self.snapshot.diagnostics = None;
                    self.snapshot.error = Some(error.clone());
                    self.changed();
                    Err(error)
                }
            }
        }
        #[cfg(not(feature = "native-audio"))]
        {
            let _ = (device_id, tempo, source);
            Err(AudioError::new(
                ErrorCode::NativeAudioDisabled,
                "Build with native-audio to open a device",
            ))
        }
    }

    fn enqueue(&mut self, command: RealtimeCommand) -> Result<Response> {
        let id = self.next_command.checked_add(1).ok_or_else(|| {
            AudioError::new(
                ErrorCode::Busy,
                "Command IDs exhausted; recreate the service",
            )
        })?;
        let queues = self.queues.as_mut().ok_or_else(protocol_error)?;
        queues.commands.push(Command { id, command }).map_err(|_| {
            AudioError::new(
                ErrorCode::QueueFull,
                "Realtime command queue is full; retry later",
            )
        })?;
        self.next_command = id;
        Ok(Response::Accepted(CommandAccepted { command_id: id }))
    }

    fn pattern(&self) -> Result<Pattern> {
        self.require_ready()?;
        self.snapshot
            .sequencer
            .map(|sequencer| sequencer.pattern)
            .ok_or_else(|| {
                AudioError::new(
                    ErrorCode::InvalidArgument,
                    "Initialize a sequenced sampler before editing its pattern",
                )
            })
    }

    fn mixer_settings(&self) -> Result<MixerSettings> {
        self.require_ready()?;
        self.snapshot
            .mixer
            .map(|mixer| mixer.settings)
            .ok_or_else(|| {
                AudioError::new(
                    ErrorCode::InvalidArgument,
                    "Initialize a mixed sampler before editing mixer settings",
                )
            })
    }

    fn require_ready(&self) -> Result<()> {
        if let Some(error) = &self.snapshot.error {
            return Err(error.clone());
        }
        if self.snapshot.state != AudioServiceState::Ready {
            return Err(AudioError::new(
                ErrorCode::Uninitialized,
                "Initialize audio before using the transport",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "service_mixer_tests.rs"]
mod mixer_tests;

#[cfg(test)]
#[path = "service_sequencer_tests.rs"]
mod sequencer_tests;

#[cfg(test)]
#[path = "service_launcher_tests.rs"]
mod launcher_tests;

#[cfg(test)]
#[path = "service_arrangement_tests.rs"]
mod arrangement_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn sampler_bank() -> SampleBank {
        let config = EngineConfig::new(800, 1).unwrap();
        let mut slots = [const { None }; SAMPLE_BANK_SLOTS];
        slots[0] = Some(daw_engine::SampleBuffer::new(config, vec![0.5; 1000]).unwrap());
        SampleBank::new(config, slots).unwrap()
    }

    #[test]
    fn sampler_stream_failure_discards_pending_commands_and_restarts_cleanly() {
        let mut control = Controller::new();
        control
            .execute(Operation::ManualSampler(
                Box::new(sampler_bank()),
                Tempo::default(),
            ))
            .unwrap();
        control
            .execute(Operation::Command(EngineCommand::Play))
            .unwrap();
        control
            .execute(Operation::Trigger(0, Gain::new(1.0).unwrap()))
            .unwrap();
        control.execute(Operation::Render(1)).unwrap();
        assert_eq!(control.snapshot.sampler.unwrap().started, 1);
        control
            .execute(Operation::Trigger(0, Gain::new(1.0).unwrap()))
            .unwrap();
        control
            .queues
            .as_ref()
            .unwrap()
            .failure
            .store(1, Ordering::Relaxed);
        control.refresh();
        assert!(control.running.is_none());
        assert_eq!(control.snapshot.state, AudioServiceState::Error);
        assert!(matches!(
            control.execute(Operation::Trigger(0, Gain::new(1.0).unwrap())),
            Err(AudioError {
                code: ErrorCode::StreamError,
                ..
            })
        ));
        control
            .execute(Operation::ManualSampler(
                Box::new(sampler_bank()),
                Tempo::default(),
            ))
            .unwrap();
        assert_eq!(control.snapshot.sampler.unwrap().started, 0);
        assert!(control.snapshot.sampler.unwrap().last_trigger.is_none());
        assert_eq!(control.next_command, 3);
        assert_eq!(control.snapshot.engine.unwrap().device_frames, 0);
        control.next_command = u64::MAX;
        assert!(matches!(
            control.execute(Operation::Trigger(0, Gain::new(1.0).unwrap())),
            Err(AudioError {
                code: ErrorCode::Busy,
                ..
            })
        ));
        assert_eq!(
            control.queues.as_ref().unwrap().commands.slots(),
            COMMAND_CAPACITY
        );
    }

    #[cfg(feature = "rt-diagnostics")]
    #[test]
    fn manual_shutdown_frees_pcm_on_control_owner_outside_processing() {
        let on = thread::current().id();
        let worker = thread::spawn(|| {
            let mut control = Controller::new();
            control
                .execute(Operation::ManualSampler(
                    Box::new(sampler_bank()),
                    Tempo::default(),
                ))
                .unwrap();
            control
                .execute(Operation::Command(EngineCommand::Play))
                .unwrap();
            control
                .execute(Operation::Trigger(0, Gain::new(1.0).unwrap()))
                .unwrap();
            control.execute(Operation::Render(1)).unwrap();
            let info = allocation_counter::measure(|| {
                control.execute(Operation::Shutdown).unwrap();
            });
            assert_eq!(info.count_total, 0);
            assert_eq!(info.bytes_total, 0);
            assert!(info.bytes_current <= -4000);
            assert!(control.running.is_none());
            assert!(control.snapshot.sampler.is_none());
            thread::current().id()
        })
        .join()
        .unwrap();
        assert_ne!(on, worker);
    }

    #[test]
    fn stream_failure_rejects_transport_and_allows_fresh_restart() {
        let mut control = Controller::new();
        let config = EngineConfig::new(48_000, 2).unwrap();
        control
            .execute(Operation::Manual(config, Tempo::default(), None))
            .unwrap();
        control
            .execute(Operation::Command(EngineCommand::Play))
            .unwrap();
        control
            .queues
            .as_ref()
            .unwrap()
            .failure
            .store(1, Ordering::Relaxed);
        control.refresh();
        assert_eq!(control.snapshot.state, AudioServiceState::Error);
        assert!(control.running.is_none());
        let Err(error) = control.execute(Operation::Command(EngineCommand::Play)) else {
            panic!("failed stream accepted command")
        };
        assert_eq!(error.code, ErrorCode::StreamError);
        control
            .execute(Operation::Manual(config, Tempo::default(), None))
            .unwrap();
        assert_eq!(control.snapshot.state, AudioServiceState::Ready);
        assert_eq!(control.snapshot.last_applied_command, None);
        assert_eq!(control.snapshot.engine.unwrap().device_frames, 0);
        assert_eq!(control.next_command, 1);
    }

    #[test]
    fn full_external_queue_returns_busy_without_waiting_for_callback() {
        let (tx, _rx) = mpsc::sync_channel(1);
        let (reply, _) = mpsc::sync_channel(1);
        tx.try_send(Request {
            operation: Operation::Snapshot,
            deadline: Instant::now() + REQUEST_TIMEOUT,
            reply,
        })
        .unwrap();
        let handle = AudioHandle {
            loop_settings: None,
            tx,
            automation: None,
        };
        assert_eq!(handle.snapshot().unwrap_err().code, ErrorCode::Busy);
    }

    #[test]
    fn expired_requests_do_not_start_audio() {
        let (tx, rx) = mpsc::sync_channel(2);
        let (reply, result) = mpsc::sync_channel(1);
        tx.send(Request {
            operation: Operation::Manual(
                EngineConfig::new(48_000, 2).unwrap(),
                Tempo::default(),
                None,
            ),
            deadline: Instant::now(),
            reply,
        })
        .unwrap();
        let (reply, _) = mpsc::sync_channel(1);
        tx.send(Request {
            operation: Operation::Exit,
            deadline: Instant::now(),
            reply,
        })
        .unwrap();
        Controller::new().run(rx);
        let Err(error) = result.recv().unwrap() else {
            panic!("expired request executed")
        };
        assert_eq!(error.code, ErrorCode::Timeout);
    }

    #[test]
    fn expired_owned_bank_never_reaches_session_and_is_discarded_by_owner() {
        let (tx, rx) = mpsc::sync_channel(2);
        let (reply, result) = mpsc::sync_channel(1);
        tx.send(Request {
            operation: Operation::ManualSampler(Box::new(sampler_bank()), Tempo::default()),
            deadline: Instant::now(),
            reply,
        })
        .unwrap();
        let (reply, _) = mpsc::sync_channel(1);
        tx.send(Request {
            operation: Operation::Exit,
            deadline: Instant::now(),
            reply,
        })
        .unwrap();
        let owner = thread::spawn(move || {
            #[cfg(feature = "rt-diagnostics")]
            {
                let info = allocation_counter::measure(|| Controller::new().run(rx));
                assert!(info.bytes_current <= -4000);
            }
            #[cfg(not(feature = "rt-diagnostics"))]
            Controller::new().run(rx);
        });
        let Err(error) = result.recv_timeout(REQUEST_TIMEOUT).unwrap() else {
            panic!("expired bank initialized audio")
        };
        assert_eq!(error.code, ErrorCode::Timeout);
        owner.join().unwrap();
    }
}
