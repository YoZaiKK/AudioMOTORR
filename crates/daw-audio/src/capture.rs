//! Finite input takes. The callback only converts samples into a bounded ring;
//! a dedicated owner writes/finalizes the exclusively created float32 WAV.
use crate::{AudioError, Backend, ErrorCode, Result};
use rtrb::{Consumer, Producer, RingBuffer};
use std::{
    fs::OpenOptions,
    io::{BufWriter, Write},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
pub const CAPTURE_RING_SAMPLES: usize = 32768;
pub const MAX_CAPTURE_FRAMES: u64 = 1_048_576;
#[derive(Debug, Clone)]
pub struct CaptureOptions {
    pub backend: Backend,
    pub device_id: Option<String>,
    pub path: PathBuf,
    pub sample_rate: u32,
    pub channels: u16,
    pub max_frames: u64,
}
impl CaptureOptions {
    pub fn validate(&self) -> Result<()> {
        if !(8000..=192000).contains(&self.sample_rate)
            || ![1, 2].contains(&self.channels)
            || self.max_frames == 0
            || self.max_frames > MAX_CAPTURE_FRAMES
            || self.max_frames > u64::from(self.sample_rate) * 10
            || self.path.as_os_str().is_empty()
        {
            return Err(invalid(
                "Capture requires a new WAV path, 8000..192000 Hz, mono/stereo and 1 frame through min(10 seconds, 1048576 frames)",
            ));
        }
        if self.backend == Backend::Native
            && self.device_id.as_ref().is_none_or(|d| d.trim().is_empty())
        {
            return Err(invalid("Select an explicit audio input device"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureState {
    Idle,
    Recording,
    Ready,
    Cancelled,
    Failed,
}
#[derive(Debug, Clone)]
pub struct CaptureStatus {
    pub state: CaptureState,
    pub path: Option<String>,
    pub device_id: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
    pub max_frames: u64,
    pub frames: u64,
    pub peak: f32,
    pub dropped_samples: u64,
    pub capture_latency_us: Option<u64>,
    pub error: Option<String>,
}
impl Default for CaptureStatus {
    fn default() -> Self {
        Self {
            state: CaptureState::Idle,
            path: None,
            device_id: None,
            sample_rate: 0,
            channels: 0,
            max_frames: 0,
            frames: 0,
            peak: 0.0,
            dropped_samples: 0,
            capture_latency_us: None,
            error: None,
        }
    }
}
fn invalid(s: impl Into<String>) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, s)
}
fn io_error(e: impl std::fmt::Display) -> AudioError {
    AudioError::new(ErrorCode::StreamError, e.to_string())
}
struct Shared {
    command: AtomicU8,
    failure: AtomicU8,
    done: AtomicBool,
    frames: AtomicU64,
    peak: AtomicU32,
    dropped: AtomicU64,
    latency: AtomicU64,
    latency_known: AtomicBool,
}
/// Same nonblocking producer used by native input and deterministic fixtures.
pub struct CaptureFeeder {
    producer: Producer<f32>,
    shared: Arc<Shared>,
    remaining: u64,
    channels: usize,
}
impl CaptureFeeder {
    pub fn push(&mut self, data: &[f32]) {
        self.feed(data.iter().copied(), data.len());
    }
    fn feed(&mut self, data: impl Iterator<Item = f32>, len: usize) {
        if self.remaining == 0
            || self.shared.command.load(Ordering::Acquire) != 0
            || self.shared.failure.load(Ordering::Acquire) != 0
        {
            return;
        }
        if !len.is_multiple_of(self.channels) {
            self.shared.failure.store(3, Ordering::Release);
            return;
        }
        let count = (len as u64).min(self.remaining) as usize;
        let mut peak = 0.0_f32;
        for (index, sample) in data.take(count).enumerate() {
            if !sample.is_finite() {
                self.shared.failure.store(3, Ordering::Release);
                return;
            }
            peak = peak.max(sample.abs());
            if self.producer.push(sample).is_err() {
                self.shared
                    .dropped
                    .fetch_add((count - index) as u64, Ordering::Relaxed);
                self.shared.failure.store(2, Ordering::Release);
                return;
            }
        }
        self.remaining -= count as u64;
        self.shared
            .peak
            .fetch_max(peak.to_bits(), Ordering::Relaxed);
        if self.remaining == 0 {
            self.shared.done.store(true, Ordering::Release);
        }
    }
}
struct Active {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<Result<()>>>,
    status: CaptureStatus,
}
#[derive(Default)]
pub struct AudioCapture {
    active: Option<Active>,
}
impl AudioCapture {
    pub fn status(&mut self) -> CaptureStatus {
        let Some(active) = &mut self.active else {
            return CaptureStatus::default();
        };
        active.status.frames = active.shared.frames.load(Ordering::Acquire);
        active.status.peak = f32::from_bits(active.shared.peak.load(Ordering::Relaxed));
        active.status.dropped_samples = active.shared.dropped.load(Ordering::Relaxed);
        active.status.capture_latency_us = active
            .shared
            .latency_known
            .load(Ordering::Acquire)
            .then(|| active.shared.latency.load(Ordering::Relaxed));
        if active.thread.as_ref().is_some_and(|t| t.is_finished()) {
            let result = active
                .thread
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(io_error("Capture worker panicked")));
            match result {
                Ok(()) => active.status.state = CaptureState::Ready,
                Err(e) => {
                    active.status.state = if active.shared.command.load(Ordering::Acquire) == 2
                        && e.code == ErrorCode::InvalidArgument
                    {
                        CaptureState::Cancelled
                    } else {
                        CaptureState::Failed
                    };
                    active.status.error = if active.status.state == CaptureState::Cancelled {
                        None
                    } else {
                        Some(e.message)
                    };
                }
            }
        }
        active.status.frames = active.shared.frames.load(Ordering::Acquire);
        active.status.clone()
    }
    pub fn start_native(&mut self, options: CaptureOptions) -> Result<CaptureStatus> {
        if options.backend != Backend::Native {
            return Err(invalid("Native capture requires a native input"));
        }
        self.start(options)?;
        Ok(self.status())
    }
    pub fn start_manual(&mut self, options: CaptureOptions) -> Result<CaptureFeeder> {
        if options.backend != Backend::Manual {
            return Err(invalid("Manual capture requires the manual backend"));
        }
        self.start(options)?
            .ok_or_else(|| invalid("Manual capture producer missing"))
    }
    fn start(&mut self, options: CaptureOptions) -> Result<Option<CaptureFeeder>> {
        options.validate()?;
        if self.status().state == CaptureState::Recording {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Finish or cancel the active audio take first",
            ));
        }
        self.active = None;
        let shared = Arc::new(Shared {
            command: AtomicU8::new(0),
            failure: AtomicU8::new(0),
            done: AtomicBool::new(false),
            frames: AtomicU64::new(0),
            peak: AtomicU32::new(0),
            dropped: AtomicU64::new(0),
            latency: AtomicU64::new(0),
            latency_known: AtomicBool::new(false),
        });
        let (producer, consumer) = RingBuffer::new(CAPTURE_RING_SAMPLES);
        let feeder = CaptureFeeder {
            producer,
            shared: shared.clone(),
            remaining: options.max_frames * u64::from(options.channels),
            channels: usize::from(options.channels),
        };
        let (manual, native) = if options.backend == Backend::Manual {
            (Some(feeder), None)
        } else {
            (None, Some(feeder))
        };
        let status = CaptureStatus {
            state: CaptureState::Recording,
            path: Some(options.path.display().to_string()),
            device_id: options.device_id.clone(),
            sample_rate: options.sample_rate,
            channels: options.channels,
            max_frames: options.max_frames,
            ..Default::default()
        };
        let worker_shared = shared.clone();
        let (started_tx, started_rx) = mpsc::sync_channel(1);
        let thread = thread::Builder::new()
            .name("daw-input-writer".into())
            .spawn(move || {
                let result = write_capture(options, consumer, native, worker_shared, &started_tx);
                if let Err(e) = &result {
                    let _ = started_tx.try_send(Err(e.clone()));
                }
                result
            })
            .map_err(io_error)?;
        self.active = Some(Active {
            shared,
            thread: Some(thread),
            status,
        });
        match started_rx.recv_timeout(Duration::from_secs(10)) {
            Ok(Ok(())) => Ok(manual),
            Ok(Err(error)) => {
                let _ = self.status();
                Err(error)
            }
            Err(_) => {
                self.cancel();
                Err(io_error("Timed out opening audio input"))
            }
        }
    }
    pub fn finish(&mut self) -> Result<CaptureStatus> {
        if self.status().state != CaptureState::Recording {
            return Err(invalid("No audio take is recording"));
        }
        self.active
            .as_ref()
            .unwrap()
            .shared
            .command
            .store(1, Ordering::Release);
        Ok(self.status())
    }
    pub fn cancel(&mut self) -> CaptureStatus {
        if let Some(active) = &self.active
            && active.thread.is_some()
        {
            active.shared.command.store(2, Ordering::Release);
        }
        self.status()
    }
}
impl Drop for AudioCapture {
    fn drop(&mut self) {
        if let Some(active) = &mut self.active {
            active.shared.command.store(2, Ordering::Release);
            if let Some(t) = active.thread.take() {
                let _ = t.join();
            }
        }
    }
}

fn write_capture(
    options: CaptureOptions,
    mut consumer: Consumer<f32>,
    feeder: Option<CaptureFeeder>,
    shared: Arc<Shared>,
    started: &mpsc::SyncSender<Result<()>>,
) -> Result<()> {
    if options.path.try_exists().map_err(io_error)? {
        return Err(invalid(
            "Cannot create WAV (existing files are not overwritten)",
        ));
    }
    // Resolve/build input first, without creating an output on device/config failure.
    #[cfg(feature = "native-audio")]
    let stream = if let Some(feeder) = feeder {
        Some(native_stream(&options, feeder)?)
    } else {
        None
    };
    #[cfg(not(feature = "native-audio"))]
    if feeder.is_some() {
        return Err(AudioError::new(
            ErrorCode::NativeAudioDisabled,
            "Build with native-audio to record an input device",
        ));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&options.path)
        .map_err(|e| {
            invalid(format!(
                "Cannot create WAV (existing files are not overwritten): {e}"
            ))
        })?;
    let result = (|| {
        let mut buffered = BufWriter::with_capacity(65536, &mut file);
        let mut writer = hound::WavWriter::new(
            &mut buffered,
            hound::WavSpec {
                channels: options.channels,
                sample_rate: options.sample_rate,
                bits_per_sample: 32,
                sample_format: hound::SampleFormat::Float,
            },
        )
        .map_err(io_error)?;
        #[cfg(feature = "native-audio")]
        if let Some(stream) = &stream {
            use cpal::traits::StreamTrait;
            stream.play().map_err(io_error)?;
        }
        let _ = started.try_send(Ok(()));
        let deadline = Instant::now()
            + Duration::from_secs_f64(
                options.max_frames as f64 / f64::from(options.sample_rate) + 2.0,
            );
        let mut samples = 0_u64;
        loop {
            let command = shared.command.load(Ordering::Acquire);
            if command == 2 {
                return Err(invalid("Audio take cancelled"));
            }
            match shared.failure.load(Ordering::Acquire) {
                0 => (),
                1 => return Err(io_error("Input device stream failed")),
                2 => return Err(io_error("Audio input ring overflow; take rejected")),
                _ => {
                    return Err(io_error(
                        "Input contains nonfinite samples or unaligned frames",
                    ));
                }
            }
            let mut drained = 0;
            for _ in 0..4096 {
                let Ok(sample) = consumer.pop() else {
                    break;
                };
                writer.write_sample(sample).map_err(io_error)?;
                samples += 1;
                drained += 1;
            }
            shared
                .frames
                .store(samples / u64::from(options.channels), Ordering::Release);
            if (command == 1 || shared.done.load(Ordering::Acquire)) && consumer.is_empty() {
                break;
            }
            if Instant::now() >= deadline {
                return Err(io_error(
                    "Input did not deliver the requested frames before timeout",
                ));
            }
            if drained == 0 {
                thread::sleep(Duration::from_millis(2));
            }
        }
        if samples == 0 || !samples.is_multiple_of(u64::from(options.channels)) {
            return Err(invalid("Audio take has no complete frames"));
        }
        writer.finalize().map_err(io_error)?;
        buffered.flush().map_err(io_error)?;
        drop(buffered);
        file.sync_all().map_err(io_error)?;
        Ok(())
    })();
    let _ = shared
        .command
        .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire);
    #[cfg(feature = "native-audio")]
    drop(stream);
    drop(file);
    cleanup_partial(&options.path, result, |path| std::fs::remove_file(path))
}

fn cleanup_partial(
    path: &std::path::Path,
    result: Result<()>,
    remove: impl FnOnce(&std::path::Path) -> std::io::Result<()>,
) -> Result<()> {
    let Err(error) = result else {
        return Ok(());
    };
    match remove(path) {
        Ok(()) => Err(error),
        Err(cleanup) if cleanup.kind() == std::io::ErrorKind::NotFound => Err(error),
        Err(cleanup) => Err(io_error(format!(
            "{}; cannot remove incomplete capture {}: {cleanup}",
            error.message,
            path.display()
        ))),
    }
}

pub fn input_devices() -> Result<Vec<crate::OutputDevice>> {
    #[cfg(feature = "native-audio")]
    {
        use cpal::traits::{DeviceTrait, HostTrait};
        let host = cpal::default_host();
        let default = host.default_input_device().and_then(|d| d.id().ok());
        host.input_devices()
            .map_err(io_error)?
            .map(|device| {
                let id = device.id().map_err(io_error)?;
                Ok(crate::OutputDevice {
                    id: id.to_string(),
                    name: device.to_string(),
                    is_default: default.as_ref() == Some(&id),
                    configs: device
                        .supported_input_configs()
                        .map_err(io_error)?
                        .map(|c| crate::OutputConfig {
                            channels: c.channels(),
                            min_sample_rate: c.min_sample_rate(),
                            max_sample_rate: c.max_sample_rate(),
                            sample_format: c.sample_format().to_string(),
                        })
                        .collect(),
                })
            })
            .collect()
    }
    #[cfg(not(feature = "native-audio"))]
    {
        Err(AudioError::new(
            ErrorCode::NativeAudioDisabled,
            "Build with native-audio to enumerate input devices",
        ))
    }
}
#[cfg(feature = "native-audio")]
fn native_stream(options: &CaptureOptions, feeder: CaptureFeeder) -> Result<cpal::Stream> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let device = host
        .input_devices()
        .map_err(io_error)?
        .find(|d| {
            d.id()
                .is_ok_and(|id| Some(id.to_string()) == options.device_id)
        })
        .ok_or_else(|| AudioError::new(ErrorCode::DeviceAbsent, "Audio input device is absent"))?;
    let supported = device
        .supported_input_configs()
        .map_err(io_error)?
        .filter(|c| {
            c.channels() == options.channels
                && c.min_sample_rate() <= options.sample_rate
                && c.max_sample_rate() >= options.sample_rate
        })
        .find(|c| {
            matches!(
                c.sample_format(),
                cpal::SampleFormat::F32 | cpal::SampleFormat::I16 | cpal::SampleFormat::U16
            )
        })
        .ok_or_else(|| {
            invalid("Input does not support the selected rate/channels and f32/i16/u16 format")
        })?
        .with_sample_rate(options.sample_rate);
    let format = supported.sample_format();
    let config = supported.config();
    match format {
        cpal::SampleFormat::F32 => build_input::<f32>(&device, &config, feeder),
        cpal::SampleFormat::I16 => build_input::<i16>(&device, &config, feeder),
        cpal::SampleFormat::U16 => build_input::<u16>(&device, &config, feeder),
        _ => unreachable!(),
    }
}
#[cfg(feature = "native-audio")]
fn build_input<T: cpal::SizedSample>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut feeder: CaptureFeeder,
) -> Result<cpal::Stream>
where
    f32: cpal::FromSample<T>,
{
    use cpal::traits::DeviceTrait;
    let error = feeder.shared.clone();
    device
        .build_input_stream(
            *config,
            move |data: &[T], info: &cpal::InputCallbackInfo| {
                if let Some(delay) = info
                    .timestamp()
                    .callback
                    .checked_duration_since(info.timestamp().capture)
                {
                    feeder.shared.latency.store(
                        delay.as_micros().min(u128::from(u64::MAX)) as u64,
                        Ordering::Relaxed,
                    );
                    feeder.shared.latency_known.store(true, Ordering::Release);
                }
                feeder.feed(data.iter().map(|&s| s.to_sample::<f32>()), data.len());
            },
            move |_| {
                error.failure.store(1, Ordering::Release);
            },
            None,
        )
        .map_err(io_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fn options() -> CaptureOptions {
        CaptureOptions {
            backend: Backend::Manual,
            device_id: None,
            path: std::env::temp_dir().join(format!(
                "motorr-capture-unit-{}-{}.wav",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )),
            sample_rate: 8000,
            channels: 1,
            max_frames: 8000,
        }
    }
    fn settle(capture: &mut AudioCapture) -> CaptureStatus {
        let end = Instant::now() + Duration::from_secs(3);
        loop {
            let s = capture.status();
            if s.state != CaptureState::Recording {
                return s;
            }
            assert!(Instant::now() < end);
            thread::sleep(Duration::from_millis(2));
        }
    }
    #[test]
    fn partial_cleanup_preserves_original_errors_and_reports_failed_removal() {
        let path = std::path::Path::new("unfinished take.wav");
        for kind in [None, Some(std::io::ErrorKind::NotFound)] {
            let error = cleanup_partial(path, Err(invalid("Audio take cancelled")), |_| {
                kind.map_or(Ok(()), |kind| Err(std::io::Error::from(kind)))
            })
            .unwrap_err();
            assert_eq!(error.code, ErrorCode::InvalidArgument);
            assert_eq!(error.message, "Audio take cancelled");
        }
        let error = cleanup_partial(path, Err(invalid("Audio take cancelled")), |_| {
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        })
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::StreamError);
        assert!(error.message.contains("Audio take cancelled"));
        assert!(
            error
                .message
                .contains("cannot remove incomplete capture unfinished take.wav")
        );
        cleanup_partial(path, Ok(()), |_| panic!("completed WAV must survive")).unwrap();
    }
    #[test]
    fn cancellation_reports_cleanup_failure_instead_of_success() {
        let mut capture = AudioCapture::default();
        let path = options().path;
        let _input = capture
            .start_manual(CaptureOptions {
                path: path.clone(),
                ..options()
            })
            .unwrap();
        capture.cancel();
        let cancelled = settle(&mut capture);
        assert_eq!(cancelled.state, CaptureState::Cancelled);
        assert!(cancelled.error.is_none());
        assert!(!path.exists());
        // Model the worker's cleanup error without OS permissions or a physical input.
        let active = capture.active.as_mut().unwrap();
        active.status.state = CaptureState::Recording;
        active.thread = Some(thread::spawn(|| {
            Err(io_error("cannot remove incomplete capture"))
        }));
        let failed = settle(&mut capture);
        assert_eq!(failed.state, CaptureState::Failed);
        assert!(
            failed
                .error
                .unwrap()
                .contains("cannot remove incomplete capture")
        );
    }
    #[test]
    fn input_queue_overflow_and_stream_failure_remove_the_new_partial_wav() {
        for overflow in [false, true] {
            let options = options();
            let path = options.path.clone();
            let mut capture = AudioCapture::default();
            let mut feeder = capture.start_manual(options).unwrap();
            let (producer, _retained_consumer) = RingBuffer::new(8);
            let _original = std::mem::replace(&mut feeder.producer, producer);
            if overflow {
                feeder.push(&[0.5; 16]);
            } else {
                feeder.shared.failure.store(1, Ordering::Release);
            }
            let s = settle(&mut capture);
            assert_eq!(s.state, CaptureState::Failed);
            assert!(!path.exists());
            assert_eq!(s.dropped_samples, if overflow { 8 } else { 0 });
        }
    }
    #[cfg(feature = "rt-diagnostics")]
    #[test]
    fn capture_producer_allocates_and_frees_nothing_even_on_full_queue() {
        let options = options();
        let path = options.path.clone();
        let mut capture = AudioCapture::default();
        let mut feeder = capture.start_manual(options).unwrap();
        let (producer, _consumer) = RingBuffer::new(8);
        let _original = std::mem::replace(&mut feeder.producer, producer);
        let measured = allocation_counter::measure(|| feeder.push(&[0.25; 16]));
        assert_eq!(
            (
                measured.count_total,
                measured.bytes_total,
                measured.count_current,
                measured.bytes_current
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(settle(&mut capture).state, CaptureState::Failed);
        assert!(!path.exists());
    }
}
