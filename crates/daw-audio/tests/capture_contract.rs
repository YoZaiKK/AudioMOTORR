use daw_audio::{Backend, capture::*};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Files(PathBuf);
impl Files {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "motorr-input-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
fn options(p: PathBuf, channels: u16, frames: u64) -> CaptureOptions {
    CaptureOptions {
        backend: Backend::Manual,
        device_id: None,
        path: p,
        sample_rate: 8000,
        channels,
        max_frames: frames,
    }
}
fn settled(c: &mut AudioCapture) -> CaptureStatus {
    let end = Instant::now() + Duration::from_secs(3);
    loop {
        let s = c.status();
        if s.state != CaptureState::Recording {
            return s;
        }
        assert!(Instant::now() < end, "capture stuck");
        std::thread::sleep(Duration::from_millis(2));
    }
}
#[test]
fn finite_capture_preserves_distinct_channels_exact_duration_and_exclusive_destination() {
    let files = Files::new();
    let path = files.0.join("take with spaces.wav");
    let mut capture = AudioCapture::default();
    let mut input = capture.start_manual(options(path.clone(), 2, 997)).unwrap();
    let samples: Vec<_> = (0..997)
        .flat_map(|i| [i as f32 / 1000.0, -(i as f32) / 2000.0])
        .collect();
    for chunk in samples.chunks(254) {
        input.push(chunk);
    }
    input.push(&[1.0; 200]); // Finite boundary rejects excess without extending the file.
    let s = settled(&mut capture);
    assert_eq!(s.state, CaptureState::Ready);
    assert_eq!(s.frames, 997);
    assert_eq!(s.dropped_samples, 0);
    let mut reader = hound::WavReader::open(&path).unwrap();
    assert_eq!(reader.spec().channels, 2);
    assert_eq!(reader.spec().sample_format, hound::SampleFormat::Float);
    assert_eq!(
        reader
            .samples::<f32>()
            .collect::<std::result::Result<Vec<_>, _>>()
            .unwrap(),
        samples
    );
    let bytes = std::fs::read(&path).unwrap();
    capture.cancel();
    assert_eq!(capture.status().state, CaptureState::Ready);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert!(capture.start_manual(options(path.clone(), 2, 997)).is_err());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
#[test]
fn finish_cancel_invalid_input_and_worker_shutdown_finalize_or_remove_only_new_files() {
    let files = Files::new();
    let mut capture = AudioCapture::default();
    let path = files.0.join("early.wav");
    let mut input = capture
        .start_manual(options(path.clone(), 1, 8000))
        .unwrap();
    input.push(&[0.25; 127]);
    capture.finish().unwrap();
    assert_eq!(settled(&mut capture).frames, 127);
    assert!(path.exists());
    let cancelled = files.0.join("cancelled.wav");
    let mut input = capture
        .start_manual(options(cancelled.clone(), 1, 8000))
        .unwrap();
    input.push(&[0.5; 64]);
    capture.cancel();
    let status = settled(&mut capture);
    assert_eq!(status.state, CaptureState::Cancelled);
    assert!(status.error.is_none());
    assert!(!cancelled.exists());
    for (name, bad) in [("nan.wav", vec![f32::NAN]), ("alignment.wav", vec![0.0])] {
        let path = files.0.join(name);
        let mut input = capture
            .start_manual(options(
                path.clone(),
                if name == "alignment.wav" { 2 } else { 1 },
                8000,
            ))
            .unwrap();
        input.push(&bad);
        assert_eq!(settled(&mut capture).state, CaptureState::Failed);
        assert!(!path.exists());
    }
    let dropped = files.0.join("dropped.wav");
    let input = capture
        .start_manual(options(dropped.clone(), 1, 8000))
        .unwrap();
    drop(capture);
    drop(input);
    assert!(!dropped.exists());
    assert!(path.exists());
}
#[test]
fn configuration_capacity_and_busy_errors_preserve_existing_take() {
    let files = Files::new();
    let mut capture = AudioCapture::default();
    let path = files.0.join("current.wav");
    let _input = capture
        .start_manual(options(path.clone(), 1, 8000))
        .unwrap();
    assert!(
        capture
            .start_manual(options(files.0.join("busy.wav"), 1, 1))
            .is_err()
    );
    for (rate, channels, frames) in [
        (7999, 1, 1),
        (8000, 3, 1),
        (8000, 1, 0),
        (192000, 1, MAX_CAPTURE_FRAMES + 1),
        (8000, 1, 80001),
    ] {
        let mut o = options(files.0.join("invalid.wav"), channels, frames);
        o.sample_rate = rate;
        assert!(capture.start_manual(o).is_err());
    }
    capture.cancel();
    assert_eq!(settled(&mut capture).state, CaptureState::Cancelled);
    assert!(!path.exists());
}
