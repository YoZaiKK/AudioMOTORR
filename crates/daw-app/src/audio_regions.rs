use crate::project_file::{ProjectResult, resolved_assets};
use crate::sample_loading::{inspect_wav, load_wav_file};
use crate::{Application, AudioError, AudioRegion, AudioServiceState, ErrorCode, Result};
use daw_domain::Project;
use daw_engine::SampleBank;
use std::{path::Path, sync::atomic::AtomicBool};

fn invalid(error: impl std::fmt::Display) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, error.to_string())
}

fn validate_source(region: AudioRegion, rate: u32, frames: usize) -> ProjectResult<()> {
    if region.sample_rate != rate || (region.source_start + region.frame_count) as usize > frames {
        return Err(format!(
            "WAV region in sample slot {} has a rate mismatch or a trim outside the file",
            region.sample_slot + 1
        )
        .into());
    }
    Ok(())
}

pub(crate) fn validate_wav_regions(
    project: &Project,
    slot: usize,
    path: &Path,
) -> ProjectResult<()> {
    let mut regions = project
        .arrangement()
        .audio_regions()
        .iter()
        .flatten()
        .flatten()
        .filter(|region| usize::from(region.sample_slot) == slot);
    if let Some(first) = regions.next() {
        let (config, frames) = inspect_wav(path)?;
        for region in std::iter::once(first).chain(regions) {
            validate_source(*region, config.sample_rate(), frames)?;
        }
    }
    Ok(())
}

pub(crate) fn validate_wav_bank(
    arrangement: &daw_domain::ResolvedArrangement,
    bank: &SampleBank,
) -> ProjectResult<()> {
    for &region in arrangement.audio_regions().iter().flatten().flatten() {
        let sample = bank
            .get(usize::from(region.sample_slot))
            .ok_or("WAV region is missing from the prepared sample bank")?;
        validate_source(region, sample.config().sample_rate(), sample.frames())?;
    }
    Ok(())
}

impl Application {
    fn ensure_wav_edit(&mut self) -> Result<()> {
        self.sample_preparation();
        self.samples.ensure_idle()?;
        if self.get_engine_snapshot()?.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before editing WAV regions",
            ));
        }
        Ok(())
    }

    pub fn import_wav_region(
        &mut self,
        row: usize,
        slot: usize,
        path: &Path,
        start_bar: u16,
    ) -> Result<()> {
        self.ensure_wav_edit()?;
        let mut next = self.project.clone();
        let mut arrangement = *next.arrangement();
        if arrangement
            .audio_regions()
            .get(row)
            .and_then(|row| row.get(slot))
            != Some(&None)
        {
            return Err(invalid("Choose an empty WAV region slot"));
        }
        if path.as_os_str().is_empty() {
            return Err(invalid("Select a WAV path"));
        }
        let path = std::path::absolute(path).map_err(invalid)?;
        let asset = resolved_assets(&next, self.project_path.as_deref())
            .map_err(invalid)?
            .into_iter()
            .find(|file| file.path == path)
            .map(|file| file.slot)
            .or_else(|| next.assets().iter().position(Option::is_none))
            .ok_or_else(|| invalid("The 16 sample slots are full"))?;
        let (config, _) = inspect_wav(&path).map_err(invalid)?;
        if arrangement
            .audio_regions()
            .iter()
            .flatten()
            .flatten()
            .any(|r| r.sample_rate != config.sample_rate())
        {
            return Err(invalid(
                "All WAV regions in the arrangement must share a sample rate",
            ));
        }
        let frames = load_wav_file(&path, config, &AtomicBool::new(false))
            .map_err(invalid)?
            .frames();
        let length = ((frames as f64 * next.tempo().bpm())
            / (240.0 * f64::from(config.sample_rate())))
        .ceil() as u16;
        let region = AudioRegion {
            sample_slot: asset as u8,
            start_bar,
            length_bars: length,
            source_start: 0,
            frame_count: frames as u32,
            sample_rate: config.sample_rate(),
        };
        arrangement
            .set_audio_region(row, slot, Some(region))
            .map_err(invalid)?;
        if next.assets()[asset].is_none() {
            next.set_asset(
                asset,
                Some(
                    path.to_str()
                        .ok_or_else(|| invalid("WAV path must be UTF-8"))?
                        .to_owned(),
                ),
            )
            .map_err(invalid)?;
        }
        next.set_arrangement(arrangement).map_err(invalid)?;
        Self::validate_project_navigation(&next)?;
        self.project = next;
        Ok(())
    }

    pub fn edit_wav_region(
        &mut self,
        row: usize,
        slot: usize,
        replacement: Option<(u16, u16, u32, u32)>,
    ) -> Result<()> {
        self.ensure_wav_edit()?;
        let mut arrangement = self.get_arrangement();
        let current = arrangement
            .audio_regions()
            .get(row)
            .and_then(|row| row.get(slot))
            .copied()
            .flatten()
            .ok_or_else(|| invalid("Select a WAV region"))?;
        let region =
            replacement.map(
                |(start_bar, length_bars, source_start, frame_count)| AudioRegion {
                    start_bar,
                    length_bars,
                    source_start,
                    frame_count,
                    ..current
                },
            );
        arrangement
            .set_audio_region(row, slot, region)
            .map_err(invalid)?;
        if let Some(region) = region {
            let asset = resolved_assets(&self.project, self.project_path.as_deref())
                .map_err(invalid)?
                .into_iter()
                .find(|file| file.slot == usize::from(region.sample_slot))
                .ok_or_else(|| invalid("Missing WAV asset"))?;
            let (config, frames) = inspect_wav(&asset.path).map_err(invalid)?;
            validate_source(region, config.sample_rate(), frames).map_err(invalid)?;
        }
        self.set_arrangement(arrangement)?;
        Ok(())
    }
}
