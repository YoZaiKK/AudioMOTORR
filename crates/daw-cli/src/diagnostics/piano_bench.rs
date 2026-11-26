use super::sequencer_bench::{Result, Workload, numerator};
use daw_app::{PianoNote, PianoRoll};
use daw_engine::{AudioEngine, EngineCommand, EngineConfig, MixerChannel, MixerSettings, Tempo};
use std::{hint::black_box, time::Instant};
pub(super) const GAINS: [f64; 4] = [0.5, 0.75, 0.25, 1.0];
pub(super) const PANS: [f64; 4] = [-1.0, 0.5, 1.0, 0.0];
#[derive(Clone, Copy)]
pub(super) struct Note {
    pub row: usize,
    pub id: usize,
    pub pitch: u8,
    pub velocity: u8,
    pub start: u32,
    pub length: u32,
}
pub(super) fn notes(workload: Workload) -> Vec<Note> {
    let count = match workload {
        Workload::Empty => 0,
        Workload::Beat => 8,
        Workload::Dense => 64,
    };
    (0..4)
        .flat_map(|row| {
            (0..count).map(move |id| {
                let start = if workload == Workload::Dense {
                    (id / 8) * 48
                } else {
                    id * 48
                };
                Note {
                    row,
                    id,
                    pitch: 48 + (row * 5 + id % 12) as u8,
                    velocity: if workload == Workload::Dense {
                        96 + (id % 31) as u8
                    } else {
                        100
                    },
                    start: start as u32,
                    length: if workload == Workload::Dense {
                        96.min(384 - start)
                    } else {
                        48
                    } as u32,
                }
            })
        })
        .collect()
}
pub(super) fn document(workload: Workload) -> Result<PianoRoll> {
    let mut p = PianoRoll::default();
    p.set_bars(1)?;
    for n in notes(workload) {
        p.set_note(
            n.row,
            n.id,
            PianoNote::new(n.pitch, n.velocity, n.start, n.length)?,
        )?;
    }
    Ok(p)
}
pub(super) fn mix() -> MixerSettings {
    let mut m = MixerSettings::default();
    for row in 0..4 {
        m.set_channel(
            row,
            MixerChannel::new(GAINS[row], PANS[row], false).unwrap(),
        )
        .unwrap();
    }
    m
}
#[derive(Clone, Copy)]
struct Voice {
    note: Note,
    on: u64,
    off: Option<u64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Counts {
    pub attempted: u64,
    pub started: u64,
    pub pool_full: u64,
}
/// Analytic sine, independent rational frame conversion and separate bounded pool.
pub(super) fn reference(
    rate: u32,
    channels: u16,
    bpm: u64,
    workload: Workload,
) -> (Vec<f32>, Counts) {
    reference_with_mix(rate, channels, bpm, workload, |_, row| {
        (GAINS[row] as f32, PANS[row])
    })
}
/// Separate voice/envelope oracle; callers provide independent per-frame mixer coefficients.
pub(super) fn reference_with_mix(
    rate: u32,
    channels: u16,
    bpm: u64,
    workload: Workload,
    mut coefficients: impl FnMut(u64, usize) -> (f32, f64),
) -> (Vec<f32>, Counts) {
    let at = |tick: u32| (u64::from(tick) * u64::from(rate) * 240).div_ceil(bpm * 96);
    let musical = at(384);
    let release = u64::from(rate.div_ceil(200));
    let frames = musical + release;
    let mut events: Vec<_> = notes(workload)
        .into_iter()
        .flat_map(|n| [(n.start, true, n), (n.start + n.length, false, n)])
        .collect();
    events.sort_unstable_by_key(|(tick, on, n)| (*tick, *on, n.row, n.id));
    let mut voices = [None::<Voice>; 16];
    let mut next = 0;
    let mut counts = Counts::default();
    let mut pcm = vec![0.0; frames as usize * channels as usize];
    for frame in 0..frames {
        while let Some(&(tick, on, n)) = events.get(next) {
            if at(tick) > frame {
                break;
            }
            next += 1;
            if on {
                counts.attempted += 1;
                if let Some(slot) = voices.iter_mut().find(|v| v.is_none()) {
                    *slot = Some(Voice {
                        note: n,
                        on: frame,
                        off: None,
                    });
                    counts.started += 1;
                } else {
                    counts.pool_full += 1;
                }
            } else {
                for v in voices.iter_mut().flatten() {
                    if v.note.row == n.row && v.note.id == n.id {
                        v.off = Some(frame);
                    }
                }
            }
        }
        let mut sums = [[0.0_f32; 2]; 4];
        for slot in &mut voices {
            if let Some(v) = slot {
                let age = frame - v.on;
                let attack = ((age + 1) as f64 / release as f64).min(1.0);
                let env = v.off.map_or(attack, |off| {
                    ((off - v.on) as f64 / release as f64).min(1.0)
                        * (release - (frame - off)) as f64
                        / release as f64
                });
                let frequency = 440.0 * 2.0_f64.powf((f64::from(v.note.pitch) - 69.0) / 12.0);
                let sample = ((std::f64::consts::TAU * frequency * age as f64 / f64::from(rate))
                    .sin()
                    * f64::from(v.note.velocity)
                    / 127.0
                    * env) as f32;
                for side in 0..2 {
                    sums[v.note.row][side] += sample;
                }
                if v.off.is_some_and(|off| frame - off + 1 >= release) {
                    *slot = None;
                }
            }
        }
        let master = (((frame + 1) as f64 / release as f64).min(1.0)) as f32;
        for side in 0..channels as usize {
            let mut sum = 0.0;
            for (row, channel) in sums.iter().enumerate() {
                let (gain, pan) = coefficients(frame, row);
                let balance = if channels == 1 {
                    1.0
                } else if side == 0 {
                    1.0 - pan.max(0.0)
                } else {
                    1.0 + pan.min(0.0)
                } as f32;
                sum += ((channel[side] * gain) * balance) / 16.0;
            }
            pcm[frame as usize * channels as usize + side] = sum * master;
        }
    }
    (pcm, counts)
}
pub(super) struct Options {
    pub rate: u32,
    pub channels: u16,
    pub bpm: Option<u64>,
    pub workload: Option<Workload>,
    pub block: Option<usize>,
    pub device: Option<String>,
}
impl Options {
    pub fn parse(args: &[String], native: bool) -> Result<Self> {
        let mut o = Self {
            rate: 48000,
            channels: 2,
            bpm: None,
            workload: None,
            block: None,
            device: None,
        };
        let mut seen = std::collections::HashSet::new();
        let mut pairs = args.chunks_exact(2);
        for pair in &mut pairs {
            if !seen.insert(&pair[0]) {
                return Err("Duplicate piano option".into());
            }
            match pair[0].as_str() {
                "--channels" => o.channels = pair[1].parse()?,
                "--sample-rate" if native => o.rate = pair[1].parse()?,
                "--block-size" if !native => o.block = Some(pair[1].parse()?),
                "--pattern" => o.workload = Some(Workload::parse(&pair[1])?),
                "--bpm" => o.bpm = Some(numerator(&pair[1])?),
                "--device" if native => o.device = Some(pair[1].clone()),
                _ => return Err("Unknown piano diagnostic option".into()),
            }
        }
        if !pairs.remainder().is_empty()
            || ![1, 2].contains(&o.channels)
            || !(8000..=192000).contains(&o.rate)
            || o.block.is_some_and(|b| !(1..=4096).contains(&b))
            || (native && o.device.as_ref().is_none_or(|s| s.is_empty()))
        {
            return Err("Invalid piano options; native requires explicit --device".into());
        }
        Ok(o)
    }
}
pub(super) fn case(
    rate: u32,
    channels: u16,
    bpm: u64,
    workload: Workload,
    block: usize,
) -> Result<()> {
    let (expected, counts) = reference(rate, channels, bpm, workload);
    let frames = expected.len() / channels as usize;
    let mut engine = AudioEngine::with_piano_roll(
        EngineConfig::new(rate, channels)?,
        Tempo::new(bpm as f64 / 4.0)?,
        mix(),
        document(workload)?,
    )?;
    let mut scratch = vec![0.0; block * channels as usize];
    for _ in 0..64 {
        engine.render_interleaved(&mut scratch)?;
    }
    let mut times = vec![0_u64; frames.div_ceil(block)];
    let mut failed = false;
    let mut max_load = 0.0_f64;
    engine.apply_command(EngineCommand::Play);
    let activity = allocation_counter::measure(|| {
        for (index, time) in times.iter_mut().enumerate() {
            let from = index * block * channels as usize;
            let length = (expected.len() - from).min(scratch.len());
            let target = &mut scratch[..length];
            let start = Instant::now();
            failed |= engine.render_interleaved(black_box(target)).is_err();
            *time = start.elapsed().as_nanos() as u64;
            max_load =
                max_load.max(*time as f64 / (length as f64 / channels as f64 / rate as f64 * 1e9));
            for (a, b) in target.iter().zip(&expected[from..from + length]) {
                failed |= !a.is_finite() || (*a - *b).abs() > 5e-7;
            }
            black_box(engine.snapshot());
        }
    });
    let p = engine
        .snapshot()
        .piano_roll
        .ok_or("Missing piano snapshot")?;
    if failed
        || activity.count_total != 0
        || activity.count_current != 0
        || activity.bytes_total != 0
        || activity.bytes_current != 0
        || !p.completed
        || p.active_voices != 0
        || p.whole_ticks != 384
        || p.phase_numerator != 0
        || (p.attempted, p.started, p.pool_full)
            != (counts.attempted, counts.started, counts.pool_full)
    {
        return Err(
            format!("Piano oracle/memory mismatch: {activity:?}, {p:?}, {counts:?}").into(),
        );
    }
    let drop_info = allocation_counter::measure(|| drop(engine));
    if drop_info.count_total != 0 || drop_info.count_current != -1 {
        return Err("Piano owner cleanup mismatch".into());
    }
    times.sort_unstable();
    println!(
        "piano-bench OK: rate={rate}, channels={channels}, bpm={}, pattern={workload:?}, block={block}, frames={frames}, attempted={}, started={}, pool_full={}, allocations=0, frees=0, bytes=0, owner_frees=1, p50_ns={}, p99_ns={}, max_ns={}, max_load={max_load}",
        bpm as f64 / 4.0,
        p.attempted,
        p.started,
        p.pool_full,
        times[times.len() / 2],
        times[(times.len() - 1) * 99 / 100],
        times[times.len() - 1]
    );
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let o = Options::parse(args, false)?;
    for channels in [o.channels] {
        for bpm in o.bpm.map_or(vec![382, 509, 1200], |v| vec![v]) {
            for workload in o.workload.map_or(
                vec![Workload::Empty, Workload::Beat, Workload::Dense],
                |w| vec![w],
            ) {
                for block in o.block.map_or(vec![1, 127, 256, 4096], |b| vec![b]) {
                    case(o.rate, channels, bpm, workload, block)?;
                }
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_piano_reference_covers_workloads_channels_and_partitions() {
        for channels in [1, 2] {
            for workload in [Workload::Empty, Workload::Beat, Workload::Dense] {
                for block in [1, 127, 4096] {
                    case(8000, channels, 509, workload, block).unwrap();
                }
            }
        }
    }
    #[test]
    fn strict_options_reject_duplicates_ranges_and_implicit_device() {
        for args in [
            vec!["--device", ""],
            vec!["--channels", "3"],
            vec!["--device", "x", "--channels", "1", "--channels", "2"],
        ] {
            assert!(
                Options::parse(
                    &args.into_iter().map(String::from).collect::<Vec<_>>(),
                    true
                )
                .is_err()
            );
        }
    }
}
