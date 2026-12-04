use crate::project_file::ProjectResult;
use daw_domain::{Arrangement, AudioRegion, ClipLauncher, ClipRegion};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RegionDocument {
    pub clip_slot: u8,
    pub start_bar: u16,
    pub length_bars: u16,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AudioRegionDocument {
    pub sample_slot: u8,
    pub start_bar: u16,
    pub length_bars: u16,
    pub source_start: u32,
    pub frame_count: u32,
    pub sample_rate: u32,
}

impl From<AudioRegion> for AudioRegionDocument {
    fn from(r: AudioRegion) -> Self {
        Self {
            sample_slot: r.sample_slot,
            start_bar: r.start_bar,
            length_bars: r.length_bars,
            source_start: r.source_start,
            frame_count: r.frame_count,
            sample_rate: r.sample_rate,
        }
    }
}

impl From<AudioRegionDocument> for AudioRegion {
    fn from(r: AudioRegionDocument) -> Self {
        Self {
            sample_slot: r.sample_slot,
            start_bar: r.start_bar,
            length_bars: r.length_bars,
            source_start: r.source_start,
            frame_count: r.frame_count,
            sample_rate: r.sample_rate,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ArrangementDocument {
    pub rows: [[Option<RegionDocument>; 32]; 4],
}
impl ArrangementDocument {
    pub fn from_arrangement(value: &Arrangement) -> Self {
        Self {
            rows: std::array::from_fn(|row| {
                std::array::from_fn(|slot| {
                    value.region(row, slot).unwrap().map(|r| RegionDocument {
                        clip_slot: r.clip_slot() as u8,
                        start_bar: r.start_bar() as u16,
                        length_bars: r.length_bars() as u16,
                    })
                })
            }),
        }
    }
    pub fn into_arrangement(self, launcher: &ClipLauncher) -> ProjectResult<Arrangement> {
        let mut result = Arrangement::default();
        for (row, regions) in self.rows.into_iter().enumerate() {
            for (slot, region) in regions.into_iter().enumerate() {
                if let Some(r) = region {
                    result.set_region(
                        row,
                        slot,
                        ClipRegion::new(
                            r.clip_slot as usize,
                            r.start_bar as usize,
                            r.length_bars as usize,
                        )?,
                        launcher,
                    )?;
                }
            }
        }
        Ok(result)
    }
}
