//! Dedicated automation oracle. No engine evaluator is used to construct expected coefficients.
use super::{
    piano_bench,
    sequencer_bench::{Result, Workload},
};
use daw_app::{Automation, AutomationPoint, Curve};
use daw_engine::{AudioEngine, EngineCommand, EngineConfig, MixerChannel, MixerSettings, Tempo};
use std::{hint::black_box, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Curves {
    Linear,
    Hold,
    Dense,
}
impl Curves {
    fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "linear" => Self::Linear,
            "hold" => Self::Hold,
            "dense" => Self::Dense,
            _ => return Err("Curves must be linear|hold|dense".into()),
        })
    }
}
// Chronological fixtures, deliberately installed at reversed identities.
pub(super) fn points(curves: Curves, lane: usize) -> Vec<(u32, f64, Curve)> {
    let count = if curves == Curves::Dense { 32 } else { 3 };
    (0..count)
        .map(|i| {
            let tick = if count == 32 {
                i as u32 * 12
            } else {
                [12, 288, 480][i]
            };
            let fraction = ((i * 5 + lane * 3 + 4) % 17) as f64 / 16.0;
            let value = if lane.is_multiple_of(2) {
                fraction
            } else {
                fraction * 2.0 - 1.0
            };
            let curve = if curves == Curves::Hold || (curves == Curves::Dense && i % 2 == 1) {
                Curve::Hold
            } else {
                Curve::Linear
            };
            (tick, value, curve)
        })
        .collect()
}
pub(super) fn document(curves: Curves) -> Result<Automation> {
    let mut a = Automation::default();
    a.set_enabled(true);
    for lane in 0..8 {
        for (i, (tick, value, curve)) in points(curves, lane).into_iter().enumerate() {
            a.set_point(lane, 31 - i, AutomationPoint::new(tick, value, curve)?)?;
        }
    }
    Ok(a)
}
// Full independent scan rather than the engine's monotonic cursors. Called outside render/timing.
pub(super) fn value(points: &[(u32, f64, Curve)], phase: u128, denominator: u128) -> f64 {
    let mut left = points[0];
    for &right in points.iter().skip(1) {
        if phase < u128::from(right.0) * denominator {
            if phase <= u128::from(left.0) * denominator || left.2 == Curve::Hold {
                return left.1;
            }
            let t = (phase - u128::from(left.0) * denominator) as f64
                / (u128::from(right.0 - left.0) * denominator) as f64;
            return left.1 * (1.0 - t) + right.1 * t;
        }
        left = right;
    }
    left.1
}
pub(super) fn mix() -> MixerSettings {
    let mut m = piano_bench::mix();
    m.set_channel(
        3,
        MixerChannel::new(piano_bench::GAINS[3], piano_bench::PANS[3], true).unwrap(),
    )
    .unwrap();
    m
}
pub(super) struct Options {
    pub piano: piano_bench::Options,
    pub curves: Option<Curves>,
}
impl Options {
    pub fn parse(args: &[String], native: bool) -> Result<Self> {
        let mut remaining = Vec::new();
        let mut curves = None;
        let mut pairs = args.chunks_exact(2);
        for pair in &mut pairs {
            if pair[0] == "--curves" {
                if curves.is_some() {
                    return Err("Duplicate automation curves option".into());
                }
                curves = Some(Curves::parse(&pair[1])?);
            } else {
                remaining.extend_from_slice(pair);
            }
        }
        if !pairs.remainder().is_empty() {
            return Err("Missing automation option value".into());
        }
        let piano = piano_bench::Options::parse(&remaining, native)?;
        Ok(Self { piano, curves })
    }
}
pub(super) fn case(
    rate: u32,
    channels: u16,
    bpm: u64,
    workload: Workload,
    block: usize,
    curves: Curves,
) -> Result<()> {
    let lanes: Vec<_> = (0..8).map(|lane| points(curves, lane)).collect();
    let denominator = u128::from(rate) * 240;
    let (expected, counts) =
        piano_bench::reference_with_mix(rate, channels, bpm, workload, |frame, row| {
            let phase = (u128::from(frame) * u128::from(bpm) * 96).min(384 * denominator);
            let trim = value(&lanes[2 * row], phase, denominator) as f32;
            let pan = value(&lanes[2 * row + 1], phase, denominator);
            (
                if row == 3 {
                    0.0
                } else {
                    piano_bench::GAINS[row] as f32 * trim
                },
                pan,
            )
        });
    let frames = expected.len() / channels as usize;
    let mut engine = AudioEngine::with_piano_roll(
        EngineConfig::new(rate, channels)?,
        Tempo::new(bpm as f64 / 4.0)?,
        mix(),
        piano_bench::document(workload)?,
    )?
    .with_automation(document(curves)?)?;
    let mut scratch = vec![0.0; block * channels as usize];
    for _ in 0..64 {
        engine.render_interleaved(&mut scratch)?;
    }
    let mut times = vec![0_u64; frames.div_ceil(block)];
    let mut failed = false;
    let mut max_load = 0.0_f64;
    engine.apply_command(EngineCommand::Play);
    let activity = allocation_counter::measure(|| {
        for (i, time) in times.iter_mut().enumerate() {
            let from = i * block * channels as usize;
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
            let s = engine.snapshot();
            let a = s.automation.unwrap();
            let p = s.piano_roll.unwrap();
            failed |= u64::from(a.whole_ticks) != p.whole_ticks
                || a.phase_numerator != p.phase_numerator
                || a.phase_denominator != p.phase_denominator;
            black_box(s);
        }
    });
    let s = engine.snapshot();
    let a = s.automation.ok_or("Missing automation")?;
    let p = s.piano_roll.unwrap();
    for row in 0..4 {
        failed |= (a.volume[row].unwrap() - value(&lanes[row * 2], 384, 1)).abs() > 1e-12;
        failed |= (a.pan[row].unwrap() - value(&lanes[row * 2 + 1], 384, 1)).abs() > 1e-12;
    }
    if failed
        || activity.count_total != 0
        || activity.count_current != 0
        || activity.bytes_total != 0
        || activity.bytes_current != 0
        || !a.completed
        || a.end_tick != 384
        || a.whole_ticks != 384
        || a.phase_numerator != 0
        || !p.completed
        || p.active_voices != 0
        || (p.attempted, p.started, p.pool_full)
            != (counts.attempted, counts.started, counts.pool_full)
    {
        return Err(format!("Automation oracle/phase/memory mismatch: {activity:?}, {a:?}, {p:?}, pcm_failed={failed}").into());
    }
    let owner = allocation_counter::measure(|| drop(engine));
    if owner.count_total != 0
        || owner.count_current != -2
        || owner.bytes_total != 0
        || owner.bytes_current >= 0
    {
        return Err("Automation owner cleanup mismatch".into());
    }
    times.sort_unstable();
    println!(
        "automation-bench OK: rate={rate}, channels={channels}, bpm={}, pattern={workload:?}, curves={curves:?}, points={}, block={block}, frames={frames}, allocations=0, frees=0, bytes=0, owner_frees=2, p50_ns={}, p99_ns={}, max_ns={}, max_load={max_load}",
        bpm as f64 / 4.0,
        if curves == Curves::Dense { 256 } else { 24 },
        times[times.len() / 2],
        times[(times.len() - 1) * 99 / 100],
        times[times.len() - 1]
    );
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let o = Options::parse(args, false)?;
    for curves in o
        .curves
        .map_or(vec![Curves::Linear, Curves::Hold, Curves::Dense], |v| {
            vec![v]
        })
    {
        for bpm in o.piano.bpm.map_or(vec![382, 509, 1200], |v| vec![v]) {
            for block in o.piano.block.map_or(vec![1, 127, 256, 4096], |v| vec![v]) {
                case(
                    o.piano.rate,
                    o.piano.channels,
                    bpm,
                    o.piano.workload.unwrap_or(Workload::Dense),
                    block,
                    curves,
                )?;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_automation_oracle_covers_all_curves_notes_layouts_and_partitions() {
        for channels in [1, 2] {
            for curves in [Curves::Linear, Curves::Hold, Curves::Dense] {
                for workload in [Workload::Empty, Workload::Beat, Workload::Dense] {
                    for block in [1, 127, 4096] {
                        case(8000, channels, 509, workload, block, curves).unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn options_are_strict_and_native_requires_explicit_device() {
        for args in [
            vec!["--curves", "other"],
            vec!["--curves", "linear", "--curves", "hold"],
            vec!["--curves"],
            vec!["--channels", "3"],
            vec!["--block-size", "0"],
            vec!["--device", ""],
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
