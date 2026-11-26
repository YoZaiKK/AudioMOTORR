//! Independent event pool, analytic source PCM and full-scan curves; no engine scheduling/evaluation in the oracle.
use super::{navigation_fixture as f, sequencer_bench::Result};
use daw_engine::{EngineCommand, NavigationSnapshot};
use std::{hint::black_box, time::Instant};
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct Counts {
    pub attempted: u64,
    pub started: u64,
    pub full: u64,
    pub wraps: u64,
    pub phase: u128,
}
#[derive(Clone, Copy)]
struct Event {
    tick: u32,
    on: bool,
    row: usize,
    id: usize,
}
#[derive(Clone, Copy)]
struct Voice {
    row: usize,
    id: usize,
    on: u64,
    off: Option<u64>,
}
pub(super) fn curve(lane: usize, phase: u128, den: u128) -> f64 {
    let ticks = [0_u32, 48, 192, 384];
    let v = |i: usize| {
        let x = ((i * 5 + lane * 3 + 4) % 17) as f64 / 16.0;
        if lane.is_multiple_of(2) {
            x
        } else {
            2.0 * x - 1.0
        }
    };
    for i in 0..3 {
        if phase < u128::from(ticks[i + 1]) * den {
            if i % 2 == 1 {
                return v(i);
            }
            let fraction = (phase.saturating_sub(u128::from(ticks[i]) * den)) as f64
                / (u128::from(ticks[i + 1] - ticks[i]) * den) as f64;
            return v(i) * (1.0 - fraction) + v(i + 1) * fraction;
        }
    }
    v(3)
}
pub(super) fn reference(
    source: f::Source,
    range: f::Range,
    rate: u32,
    channels: u16,
    bpm: u64,
    frames: usize,
    seek_entry: bool,
) -> (Vec<f32>, Counts) {
    let (start, end) = range.ticks();
    let den = u128::from(rate) * 240;
    let step = u128::from(bpm) * 96;
    let mut events = Vec::new();
    for row in 0..4 {
        for id in 0..16 {
            if source == f::Source::Piano || f::arrangement_hit(row, id) {
                events.push(Event {
                    tick: (id * 24) as u32,
                    on: true,
                    row,
                    id,
                });
                if source == f::Source::Piano {
                    events.push(Event {
                        tick: (id * 24) as u32 + f::length(id),
                        on: false,
                        row,
                        id,
                    });
                }
            }
        }
    }
    events.sort_unstable_by_key(|e| (e.tick, e.on, e.row, e.id));
    let mut next = 0;
    let mut voices = [None::<Voice>; 16];
    let mut counts = Counts::default();
    let mut pcm = vec![0.0; frames * channels as usize];
    let mut entry = if seek_entry { 0 } else { u64::MAX };
    let fade = u64::from(rate.div_ceil(200))
        .min(((u128::from(end - start) * den / step) / 2).max(1) as u64);
    for frame in 0..frames {
        while let Some(e) = events.get(next) {
            if u128::from(e.tick) * den > counts.phase {
                break;
            }
            next += 1;
            if e.on {
                counts.attempted += 1;
                if let Some(slot) = voices.iter_mut().find(|v| v.is_none()) {
                    *slot = Some(Voice {
                        row: e.row,
                        id: e.id,
                        on: frame as u64,
                        off: None,
                    });
                    counts.started += 1;
                } else {
                    counts.full += 1;
                }
            } else {
                for v in voices.iter_mut().flatten() {
                    if (v.row, v.id) == (e.row, e.id) {
                        v.off = Some(frame as u64);
                    }
                }
            }
        }
        let mut sums = [[0.0_f32; 2]; 4];
        for slot in &mut voices {
            if let Some(v) = slot {
                let age = frame as u64 - v.on;
                let mut finished = false;
                match source {
                    f::Source::Piano => {
                        let attack = ((age + 1) as f64 / f64::from(rate.div_ceil(200))).min(1.0);
                        let envelope = if let Some(off) = v.off {
                            let release = u64::from(rate.div_ceil(200));
                            finished = frame as u64 - off + 1 >= release;
                            ((off - v.on) as f64 / release as f64).min(1.0)
                                * (release - (frame as u64 - off)) as f64
                                / release as f64
                        } else {
                            attack
                        };
                        let hz =
                            440.0 * 2.0_f64.powf((f64::from(f::pitch(v.row, v.id)) - 69.0) / 12.0);
                        let sample = ((std::f64::consts::TAU * hz * age as f64 / f64::from(rate))
                            .sin()
                            * f64::from(f::velocity(v.id))
                            / 127.0
                            * envelope) as f32;
                        for side in 0..2 {
                            sums[v.row][side] += sample;
                        }
                    }
                    f::Source::Arrangement => {
                        for side in 0..2 {
                            sums[v.row][side] += f::asset_value(rate, v.row, age as usize, side);
                        }
                        finished = age as usize + 1 >= f::asset_frames(rate, v.row);
                    }
                }
                if finished {
                    *slot = None;
                }
            }
        }
        let entering = (entry.saturating_add(1) as f64 / fade as f64).min(1.0);
        let leaving =
            ((u128::from(end) * den - counts.phase).div_ceil(step) as f64 / fade as f64).min(1.0);
        let boundary = entering.min(leaving) as f32;
        let master =
            (((frame + 1) as f64 / f64::from(rate.div_ceil(200))).min(1.0)) as f32 * boundary;
        for side in 0..channels as usize {
            let mut sum = 0.0;
            for (row, samples) in sums.iter().enumerate() {
                let gain = if row == 3 { 0.0 } else { f::GAINS[row] as f32 }
                    * curve(row * 2, counts.phase, den) as f32;
                let pan = curve(row * 2 + 1, counts.phase, den);
                let balance = if channels == 1 {
                    1.0
                } else if side == 0 {
                    (1.0 - pan.max(0.0)) as f32
                } else {
                    (1.0 + pan.min(0.0)) as f32
                };
                sum += samples[side] * gain * balance / 16.0;
            }
            pcm[frame * channels as usize + side] = sum * master;
        }
        entry = entry.saturating_add(1);
        counts.phase += step;
        if counts.phase >= u128::from(end) * den {
            let over = counts.phase - u128::from(end) * den;
            let span = u128::from(end - start) * den;
            counts.wraps += (1 + over / span) as u64;
            counts.phase = u128::from(start) * den + over % span;
            entry = 0;
            voices.fill(None);
            next = events.partition_point(|e| e.tick < start);
        }
    }
    (pcm, counts)
}
pub(super) fn verify_position(n: NavigationSnapshot, counts: Counts, rate: u32) -> Result<()> {
    let phase = u128::from(n.whole_ticks) * n.phase_denominator + n.phase_numerator;
    if n.wraps != counts.wraps
        || phase != counts.phase * (1_u128 << 46)
        || n.phase_denominator != u128::from(rate) * 60 * (1_u128 << 48)
    {
        return Err(format!("Navigation rational reference mismatch: {n:?}, {counts:?}").into());
    }
    Ok(())
}
fn case(
    source: f::Source,
    range: f::Range,
    rate: u32,
    channels: u16,
    bpm: u64,
    block: usize,
    frames: usize,
) -> Result<()> {
    let (expected, counts) = reference(source, range, rate, channels, bpm, frames, false);
    let mut engine = f::engine(source, range, rate, channels, bpm)?;
    let mut scratch = vec![0.0; block * channels as usize];
    for _ in 0..64 {
        engine.render_interleaved(&mut scratch)?;
    }
    let mut times = vec![0_u64; frames.div_ceil(block)];
    let mut failed = false;
    let mut max_load = 0.0_f64;
    engine.apply_command(EngineCommand::Play);
    let m = allocation_counter::measure(|| {
        for (i, time) in times.iter_mut().enumerate() {
            let from = i * scratch.len();
            let len = scratch.len().min(expected.len() - from);
            let out = &mut scratch[..len];
            let start = Instant::now();
            failed |= engine.render_interleaved(black_box(out)).is_err();
            *time = start.elapsed().as_nanos() as u64;
            max_load =
                max_load.max(*time as f64 / (len as f64 / channels as f64 / rate as f64 * 1e9));
            for (a, b) in out.iter().zip(&expected[from..from + len]) {
                failed |= !a.is_finite() || (*a - *b).abs() > 5e-7;
            }
            black_box(engine.snapshot());
        }
    });
    let s = engine.snapshot();
    let n = s.navigation.ok_or("Missing navigation snapshot")?;
    verify_position(n, counts, rate)?;
    let (attempted, started, full) = if let Some(p) = s.piano_roll {
        (p.attempted, p.started, p.pool_full)
    } else {
        let c = engine.arrangement_snapshot().unwrap().counters;
        (c.attempted, c.started, c.pool_full)
    };
    if failed
        || (attempted, started, full) != (counts.attempted, counts.started, counts.full)
        || (
            m.count_total,
            m.count_current,
            m.bytes_total,
            m.bytes_current,
        ) != (0, 0, 0, 0)
    {
        return Err(format!("Navigation PCM/events/memory mismatch: pcm={failed}, observed={attempted}/{started}/{full}, reference={counts:?}, memory={m:?}").into());
    }
    let auto = s.automation.unwrap();
    if u128::from(auto.whole_ticks) * auto.phase_denominator + auto.phase_numerator
        != u128::from(n.whole_ticks) * n.phase_denominator + n.phase_numerator
    {
        return Err("Looped automation clock differs".into());
    }
    let frees = if source == f::Source::Piano { 2 } else { 5 };
    let owner = allocation_counter::measure(|| drop(engine));
    if owner.count_total != 0
        || owner.count_current != -frees
        || owner.bytes_total != 0
        || owner.bytes_current >= 0
    {
        return Err(format!("Navigation owner cleanup mismatch {owner:?}").into());
    }
    times.sort_unstable();
    println!(
        "navigation-bench OK: source={source:?}, range={range:?}, rate={rate}, channels={channels}, bpm={}, block={block}, frames={frames}, wraps={}, attempted={attempted}, started={started}, full={full}, allocations=0, frees=0, bytes=0, owner_frees={frees}, p50_ns={}, p99_ns={}, max_ns={}, max_load={max_load}",
        bpm as f64 / 4.0,
        n.wraps,
        times[times.len() / 2],
        times[(times.len() - 1) * 99 / 100],
        times[times.len() - 1]
    );
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let o = f::Options::parse(args, false)?;
    for source in o
        .source
        .map_or(vec![f::Source::Piano, f::Source::Arrangement], |s| vec![s])
    {
        for range in o.range.map_or(
            vec![f::Range::Beat, f::Range::Offset, f::Range::Short],
            |r| vec![r],
        ) {
            for bpm in o.bpm.map_or(vec![382, 509, 1200], |b| vec![b]) {
                for block in o.block.map_or(vec![1, 127, 256, 4096], |b| vec![b]) {
                    case(
                        source,
                        range,
                        o.rate,
                        o.channels,
                        bpm,
                        block,
                        o.rate as usize * o.seconds as usize,
                    )?;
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
    fn independent_navigation_pcm_event_phase_reference_covers_sources_ranges_and_partitions() {
        for source in [f::Source::Piano, f::Source::Arrangement] {
            for range in [f::Range::Beat, f::Range::Offset, f::Range::Short] {
                for channels in [1, 2] {
                    for block in [1, 127, 4096] {
                        case(source, range, 8000, channels, 509, block, 8000).unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn navigation_options_are_strict_before_any_io() {
        for a in [
            vec!["--range", "bad"],
            vec!["--source", "x"],
            vec!["--seconds", "0"],
            vec!["--block-size", "0"],
            vec!["--range", "beat", "--range", "short"],
        ] {
            assert!(
                f::Options::parse(&a.into_iter().map(String::from).collect::<Vec<_>>(), false)
                    .is_err()
            );
        }
        assert!(f::Options::parse(&[], true).is_err());
    }
}
