//! Finite timeline benchmark with a separate sample/event/voice reference.
use super::sequencer_bench::{Result, Workload, boundary, numerator};
use daw_app::{Arrangement, Clip, ClipLauncher, ClipRegion};
use daw_engine::{
    AudioEngine, EngineCommand, EngineConfig, MixerChannel, MixerSettings, SampleBank,
    SampleBuffer, SamplerTriggerError, SequencerCounters, Tempo,
};
use std::{hint::black_box, time::Instant};

pub(super) const LENGTHS: [usize; 4] = [12000, 18000, 6000, 24000];
const ROUTES: [usize; 4] = [2, 0, 3, 1];
const GAINS: [f32; 4] = [0.5, 0.75, 0.25, 1.0];
const PANS: [f32; 4] = [-1.0, 0.5, 1.0, 0.0];
pub(super) fn placements(bars: u64) -> [(usize, usize, usize, u64, u64); 7] {
    [
        (0, 31, 0, 0, 1),
        (0, 0, 0, 1, 1),
        (0, 17, 0, bars - 1, 1),
        (1, 7, 0, 0, bars),
        (2, 9, 0, 1, bars - 2),
        (3, 30, 0, 0, 1),
        (3, 1, 15, bars - 1, 1),
    ]
}
pub(super) fn launcher(workload: Workload) -> ClipLauncher {
    let mut launcher = ClipLauncher::default();
    for row in 0..4 {
        for slot in [0, 15] {
            let mut clip = Clip::new(if row == 3 && slot == 15 { 15 } else { row }).unwrap();
            for step in 0..16 {
                clip.set_step(step, workload.enabled(row, step)).unwrap();
            }
            launcher.set_clip(row, slot, clip).unwrap();
        }
    }
    launcher
}
pub(super) fn document(launcher: &ClipLauncher, bars: u64) -> Result<Arrangement> {
    let mut document = Arrangement::default();
    for (row, id, clip, start, len) in placements(bars) {
        document.set_region(
            row,
            id,
            ClipRegion::new(clip, start as usize, len as usize)?,
            launcher,
        )?;
    }
    Ok(document)
}
fn sample(slot: usize, age: usize, side: usize) -> f32 {
    let side = if slot.is_multiple_of(2) { 0 } else { side };
    ((age * 7 + slot * 3 + side * 5) % 29) as f32 / 32.0 - 0.4375
}
fn engine(
    rate: u32,
    channels: u16,
    bpm: u64,
    bars: u64,
    workload: Workload,
) -> Result<AudioEngine> {
    let mut slots = [const { None }; 16];
    let mut mix = MixerSettings::default();
    for slot in 0_usize..4 {
        let sides = if slot.is_multiple_of(2) { 1 } else { channels };
        slots[slot] = Some(SampleBuffer::new(
            EngineConfig::new(rate, sides)?,
            (0..LENGTHS[slot])
                .flat_map(|age| (0..sides as usize).map(move |side| sample(slot, age, side)))
                .collect(),
        )?);
        mix.set_route(slot, ROUTES[slot])?;
        mix.set_channel(
            slot,
            MixerChannel::new(f64::from(GAINS[slot]), f64::from(PANS[slot]), slot == 3)?,
        )?;
    }
    let clips = launcher(workload);
    let arrangement = document(&clips, bars)?.resolve(&clips)?;
    Ok(AudioEngine::with_arranged_sampler(
        SampleBank::new(EngineConfig::new(rate, channels)?, slots)?,
        Tempo::new(bpm as f64 / 4.0)?,
        mix,
        arrangement,
    ))
}
type LastEvent = (
    u64,
    usize,
    usize,
    usize,
    usize,
    u64,
    std::result::Result<usize, SamplerTriggerError>,
);
struct Reference {
    pcm: Vec<f32>,
    counters: SequencerCounters,
    last: Option<LastEvent>,
}
fn reference(
    rate: u32,
    channels: u16,
    bpm: u64,
    bars: u64,
    workload: Workload,
    frames: usize,
) -> Reference {
    let mut pcm = Vec::with_capacity(frames * channels as usize);
    let mut voices = [None; 16];
    let mut ordinal = 0;
    let mut counters = SequencerCounters::default();
    let mut last = None;
    for frame in 0..frames {
        while ordinal <= bars * 16 && boundary(ordinal, bpm, rate) <= frame as u64 {
            counters.boundaries += 1;
            if ordinal < bars * 16 {
                for row in 0..4 {
                    if let Some((_, id, clip, _, _)) =
                        placements(bars).into_iter().find(|(r, _, _, start, len)| {
                            *r == row && (*start * 16..(*start + *len) * 16).contains(&ordinal)
                        })
                    {
                        if !workload.enabled(row, (ordinal % 16) as usize) {
                            continue;
                        }
                        let slot = if row == 3 && clip == 15 { 15 } else { row };
                        counters.attempted += 1;
                        let outcome = if slot == 15 {
                            counters.missing_asset += 1;
                            Err(SamplerTriggerError::MissingAsset)
                        } else if let Some(index) = voices.iter().position(Option::is_none) {
                            voices[index] = Some((slot, 0));
                            counters.started += 1;
                            Ok(index)
                        } else {
                            counters.pool_full += 1;
                            Err(SamplerTriggerError::PoolFull)
                        };
                        last = Some((ordinal, row, id, clip, slot, frame as u64, outcome));
                    }
                }
            }
            ordinal += 1;
        }
        let mut sums = [[0.0_f32; 2]; 4];
        for voice in &mut voices {
            if let Some((slot, age)) = voice {
                for side in 0..channels as usize {
                    sums[ROUTES[*slot]][side] += sample(*slot, *age, side);
                }
                *age += 1;
                if *age == LENGTHS[*slot] {
                    *voice = None;
                }
            }
        }
        for side in 0..channels as usize {
            let mut value = 0.0;
            for channel in 0..4 {
                let gain = if channel == 3 { 0.0 } else { GAINS[channel] };
                let pan = if channels == 1 {
                    1.0
                } else if side == 0 {
                    1.0 - PANS[channel].max(0.0)
                } else {
                    1.0 + PANS[channel].min(0.0)
                };
                value += ((sums[channel][side] * gain) * pan) / 16.0;
            }
            pcm.push(
                value * (((frame + 1) as f64 / f64::from(rate.div_ceil(200))).min(1.0) as f32),
            );
        }
    }
    Reference {
        pcm,
        counters,
        last,
    }
}
fn case(
    rate: u32,
    channels: u16,
    bpm: u64,
    bars: u64,
    workload: Workload,
    block: usize,
) -> Result<()> {
    let total = boundary(bars * 16, bpm, rate) as usize + *LENGTHS.iter().max().unwrap();
    let expected = reference(rate, channels, bpm, bars, workload, total);
    let mut engine = engine(rate, channels, bpm, bars, workload)?;
    let mut scratch = vec![0.0; block * channels as usize];
    let mut times = vec![0_u64; total.div_ceil(block)];
    for _ in 0..64 {
        engine.render_interleaved(&mut scratch)?;
    }
    let device_offset = engine.snapshot().device_frames;
    engine.apply_command(EngineCommand::Play);
    let mut failed = false;
    let mut offset = 0;
    let info = allocation_counter::measure(|| {
        for elapsed in &mut times {
            let frames = block.min(total - offset);
            let output = &mut scratch[..frames * channels as usize];
            let start = Instant::now();
            failed |= engine.render_interleaved(black_box(output)).is_err();
            *elapsed = start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
            failed |= output
                .iter()
                .zip(&expected.pcm[offset * channels as usize..])
                .any(|(a, b)| !a.is_finite() || (a - b).abs() > 1e-7);
            offset += frames;
        }
        black_box(engine.arrangement_snapshot());
    });
    let state = engine.arrangement_snapshot().unwrap();
    let last = state.last_event.map(|e| {
        (
            e.boundary.loop_index * 16 + e.boundary.step as u64,
            e.row,
            e.region_slot as usize,
            e.clip_slot as usize,
            e.sample_slot,
            e.device_frame - device_offset,
            e.outcome,
        )
    });
    if failed
        || (
            info.count_total,
            info.bytes_total,
            info.count_current,
            info.bytes_current,
        ) != (0, 0, 0, 0)
        || state.counters != expected.counters
        || last != expected.last
        || !state.completed
        || state.whole_steps != bars * 16
        || state.phase_numerator != 0
        || state.musical_frames != boundary(bars * 16, bpm, rate)
        || engine.sampler().unwrap().snapshot().active_voices() != 0
    {
        return Err(format!("Arrangement oracle/memory mismatch: {state:?}, {info:?}").into());
    }
    let freed = allocation_counter::measure(|| drop(engine));
    let bytes = (LENGTHS[0] + LENGTHS[2] + (LENGTHS[1] + LENGTHS[3]) * channels as usize) * 4;
    if (freed.count_total, freed.count_current, freed.bytes_current) != (0, -4, -(bytes as i64)) {
        return Err("Arrangement owner PCM reclamation mismatch".into());
    }
    times.sort_unstable();
    let maximum = *times.last().unwrap();
    let budget = block as f64 / f64::from(rate) * 1e9;
    println!(
        "arrangement-bench: rate={rate}, channels={channels}, block={block}, workload={workload:?}, bpm={}, bars={bars}, frames={total}, callbacks={}, attempted={}, started={}, missing={}, pool_full={}, p50_ns={}, p99_ns={}, max_ns={maximum}, max_load={}, allocations=0, frees=0, owner_pcm_frees=4, owner_pcm_bytes={bytes}",
        bpm as f64 / 4.0,
        times.len(),
        state.counters.attempted,
        state.counters.started,
        state.counters.missing_asset,
        state.counters.pool_full,
        times[times.len() / 2],
        times[(times.len() - 1) * 99 / 100],
        maximum as f64 / budget
    );
    Ok(())
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let (mut blocks, mut workloads, mut bpms) = (
        vec![1, 127, 256, 4096],
        vec![Workload::Empty, Workload::Beat, Workload::Dense],
        vec![382, 509, 1200],
    );
    let (mut channels, mut bars) = (2, 4);
    let mut seen = std::collections::HashSet::new();
    let mut pairs = args.chunks_exact(2);
    for pair in &mut pairs {
        if !seen.insert(&pair[0]) {
            return Err("Duplicate arrangement benchmark option".into());
        }
        match pair[0].as_str() {
            "--block-size" => blocks = vec![pair[1].parse()?],
            "--pattern" => workloads = vec![Workload::parse(&pair[1])?],
            "--bpm" => bpms = vec![numerator(&pair[1])?],
            "--channels" => channels = pair[1].parse()?,
            "--bars" => bars = pair[1].parse()?,
            _ => return Err("Unknown arrangement benchmark option".into()),
        }
    }
    if !pairs.remainder().is_empty()
        || blocks.iter().any(|b| !(1..=4096).contains(b))
        || ![1, 2].contains(&channels)
        || !(4..=8).contains(&bars)
    {
        return Err("Arrangement bench requires block 1..4096, mono/stereo and bars 4..8".into());
    }
    for block in blocks {
        for workload in &workloads {
            for bpm in &bpms {
                case(48000, channels, *bpm, bars, *workload, block)?;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrangement_oracle_pcm_events_completion_and_memory_cover_low_rates_and_partitions() {
        for rate in [1, 800] {
            for channels in [1, 2] {
                for workload in [Workload::Empty, Workload::Beat, Workload::Dense] {
                    for block in [1, 127, 4096] {
                        case(rate, channels, 1200, 4, workload, block).unwrap();
                    }
                }
            }
        }
    }
}
