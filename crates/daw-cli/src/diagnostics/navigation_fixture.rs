use super::sequencer_bench::{Result, numerator};
use daw_app::{
    Arrangement, Automation, AutomationPoint, Clip, ClipLauncher, ClipRegion, Curve, LoopSettings,
    PianoNote, PianoRoll,
};
use daw_engine::{
    AudioEngine, EngineConfig, MixerChannel, MixerSettings, SampleBank, SampleBuffer, Tempo,
};
use std::path::PathBuf;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Piano,
    Arrangement,
}
impl Source {
    fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "piano" => Self::Piano,
            "arrangement" => Self::Arrangement,
            _ => return Err("Source must be piano|arrangement".into()),
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Range {
    Beat,
    Offset,
    Short,
}
impl Range {
    fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "beat" => Self::Beat,
            "offset" => Self::Offset,
            "short" => Self::Short,
            _ => return Err("Range must be beat|offset|short".into()),
        })
    }
    pub fn ticks(self) -> (u32, u32) {
        match self {
            Self::Beat => (0, 96),
            Self::Offset => (13, 157),
            Self::Short => (97, 103),
        }
    }
    pub fn settings(self) -> LoopSettings {
        let (s, e) = self.ticks();
        LoopSettings::new(true, s, e).unwrap()
    }
}
pub(super) struct Options {
    pub source: Option<Source>,
    pub range: Option<Range>,
    pub bpm: Option<u64>,
    pub block: Option<usize>,
    pub rate: u32,
    pub channels: u16,
    pub seconds: u64,
    pub device: Option<String>,
    pub directory: Option<PathBuf>,
}
impl Options {
    pub fn parse(args: &[String], native: bool) -> Result<Self> {
        let mut o = Self {
            source: None,
            range: None,
            bpm: None,
            block: None,
            rate: 48000,
            channels: 2,
            seconds: 2,
            device: None,
            directory: None,
        };
        let mut seen = std::collections::HashSet::new();
        let mut pairs = args.chunks_exact(2);
        for p in &mut pairs {
            if !seen.insert(&p[0]) {
                return Err("Duplicate navigation option".into());
            }
            match p[0].as_str() {
                "--source" => o.source = Some(Source::parse(&p[1])?),
                "--range" => o.range = Some(Range::parse(&p[1])?),
                "--bpm" => o.bpm = Some(numerator(&p[1])?),
                "--channels" => o.channels = p[1].parse()?,
                "--block-size" if !native => o.block = Some(p[1].parse()?),
                "--seconds" if !native => o.seconds = p[1].parse()?,
                "--sample-rate" if native => o.rate = p[1].parse()?,
                "--device" if native => o.device = Some(p[1].clone()),
                "--input-dir" if native => o.directory = Some(PathBuf::from(&p[1])),
                _ => return Err("Unknown navigation diagnostic option".into()),
            }
        }
        if !pairs.remainder().is_empty()
            || ![1, 2].contains(&o.channels)
            || !(8000..=192000).contains(&o.rate)
            || !(1..=4).contains(&o.seconds)
            || o.block.is_some_and(|b| !(1..=4096).contains(&b))
            || native && o.device.as_ref().is_none_or(|s| s.trim().is_empty())
            || native
                && o.source == Some(Source::Arrangement)
                && o.directory
                    .as_ref()
                    .is_none_or(|p| p.as_os_str().is_empty())
        {
            return Err("Invalid navigation options; native requires --device and arrangement requires --input-dir".into());
        }
        Ok(o)
    }
}
pub(super) const GAINS: [f64; 4] = [0.5, 0.75, 0.25, 1.0];
pub(super) fn mixer() -> MixerSettings {
    let mut m = MixerSettings::default();
    for (row, gain) in GAINS.into_iter().enumerate() {
        m.set_channel(row, MixerChannel::new(gain, 0.0, row == 3).unwrap())
            .unwrap();
    }
    m
}
pub(super) fn automation() -> Automation {
    let mut a = Automation::default();
    a.set_enabled(true);
    for lane in 0..8 {
        for (id, tick) in [0, 48, 192, 384].into_iter().enumerate() {
            let fraction = ((id * 5 + lane * 3 + 4) % 17) as f64 / 16.0;
            let v = if lane.is_multiple_of(2) {
                fraction
            } else {
                fraction * 2.0 - 1.0
            };
            a.set_point(
                lane,
                31 - id,
                AutomationPoint::new(
                    tick,
                    v,
                    if id % 2 == 0 {
                        Curve::Linear
                    } else {
                        Curve::Hold
                    },
                )
                .unwrap(),
            )
            .unwrap();
        }
    }
    a
}
pub(super) fn arrangement_hit(row: usize, id: usize) -> bool {
    (row + id).is_multiple_of(2)
}
pub(super) fn pitch(row: usize, id: usize) -> u8 {
    60 + (row * 3 + id % 7) as u8
}
pub(super) fn velocity(id: usize) -> u8 {
    100 + (id % 27) as u8
}
pub(super) fn length(id: usize) -> u32 {
    (24 + (id % 2) * 24).min(384 - id * 24) as u32
}
pub(super) fn piano() -> PianoRoll {
    let mut p = PianoRoll::default();
    p.set_bars(1).unwrap();
    for row in 0..4 {
        for id in 0..16 {
            p.set_note(
                row,
                id,
                PianoNote::new(pitch(row, id), velocity(id), (id * 24) as u32, length(id)).unwrap(),
            )
            .unwrap();
        }
    }
    p
}
pub(super) fn arrangement() -> (ClipLauncher, Arrangement) {
    let mut c = ClipLauncher::default();
    let mut a = Arrangement::default();
    for row in 0..4 {
        let mut clip = Clip::new(row).unwrap();
        for id in 0..16 {
            clip.set_step(id, arrangement_hit(row, id)).unwrap();
        }
        c.set_clip(row, 0, clip).unwrap();
        a.set_region(row, 31, ClipRegion::new(0, 0, 1).unwrap(), &c)
            .unwrap();
    }
    (c, a)
}
pub(super) fn asset_frames(rate: u32, row: usize) -> usize {
    rate as usize / (10 + row * 2)
}
pub(super) fn asset_value(rate: u32, row: usize, age: usize, side: usize) -> f32 {
    let frames = asset_frames(rate, row);
    if age >= frames {
        return 0.0;
    }
    (0.2 * (std::f64::consts::TAU * (101 + row * 37) as f64 * age as f64 / f64::from(rate)).sin()
        * (1.0 - age as f64 / frames as f64)
        * if side == 0 { 1.0 } else { 0.75 }) as f32
}
pub(super) fn engine(
    source: Source,
    range: Range,
    rate: u32,
    channels: u16,
    bpm: u64,
) -> Result<AudioEngine> {
    let config = EngineConfig::new(rate, channels)?;
    let tempo = Tempo::new(bpm as f64 / 4.0)?;
    let e = match source {
        Source::Piano => AudioEngine::with_piano_roll(config, tempo, mixer(), piano())?,
        Source::Arrangement => {
            let slots = std::array::from_fn(|row| {
                if row < 4 {
                    let pcm = (0..asset_frames(rate, row))
                        .flat_map(|age| {
                            (0..channels as usize)
                                .map(move |side| asset_value(rate, row, age, side))
                        })
                        .collect();
                    Some(SampleBuffer::new(config, pcm).unwrap())
                } else {
                    None
                }
            });
            let (c, a) = arrangement();
            AudioEngine::with_arranged_sampler(
                SampleBank::new(config, slots)?,
                tempo,
                mixer(),
                a.resolve(&c)?,
            )
        }
    };
    Ok(e.with_automation(automation())?
        .with_loop_settings(range.settings())?)
}
