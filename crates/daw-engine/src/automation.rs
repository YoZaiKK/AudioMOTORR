use crate::Tempo;
use daw_domain::{AUTOMATION_MAX_TICKS, Automation, AutomationPoint, Curve};
const SCALE: u128 = 1 << 48;
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutomationSnapshot {
    pub whole_ticks: u32,
    pub phase_numerator: u128,
    pub phase_denominator: u128,
    pub end_tick: u32,
    pub completed: bool,
    pub volume: [Option<f64>; 4],
    pub pan: [Option<f64>; 4],
}
pub(super) struct AutomationPlayer {
    lanes: [[Option<AutomationPoint>; 32]; 8],
    phase: u128,
    denominator: u128,
    end_tick: u32,
    values: [Option<f64>; 8],
    cursors: [usize; 8],
}
impl AutomationPlayer {
    pub fn new(document: Automation, rate: u32, end: Option<u32>) -> Self {
        let mut lanes =
            std::array::from_fn(|lane| std::array::from_fn(|id| document.point(lane, id).unwrap()));
        for lane in &mut lanes {
            lane.sort_unstable_by_key(|p| p.map_or(u32::MAX, |p| p.tick()));
        }
        let mut player = Self {
            lanes,
            phase: 0,
            denominator: u128::from(rate) * 60 * SCALE,
            end_tick: end
                .unwrap_or(AUTOMATION_MAX_TICKS)
                .min(AUTOMATION_MAX_TICKS),
            values: [None; 8],
            cursors: [0; 8],
        };
        player.evaluate();
        player
    }
    pub fn reset(&mut self) {
        self.phase = 0;
        self.cursors = [0; 8];
        self.evaluate();
    }
    pub fn seek(&mut self, phase: u128) {
        self.phase = phase.min(u128::from(self.end_tick) * self.denominator);
        self.cursors = [0; 8];
        self.evaluate();
    }
    pub fn evaluate(&mut self) -> [Option<f64>; 8] {
        self.values = std::array::from_fn(|index| {
            let lane = &self.lanes[index];
            let first = lane[0]?;
            if self.phase <= u128::from(first.tick()) * self.denominator {
                return Some(first.value());
            }
            let cursor = &mut self.cursors[index];
            while let Some(right) = lane.get(*cursor + 1).copied().flatten() {
                if self.phase < u128::from(right.tick()) * self.denominator {
                    break;
                }
                *cursor += 1;
            }
            let left = lane[*cursor].unwrap();
            Some(
                if let Some(right) = lane.get(*cursor + 1).copied().flatten() {
                    if left.curve() == Curve::Hold {
                        left.value()
                    } else {
                        let offset = self.phase - u128::from(left.tick()) * self.denominator;
                        let distance = u128::from(right.tick() - left.tick()) * self.denominator;
                        left.value()
                            + (right.value() - left.value()) * (offset as f64 / distance as f64)
                    }
                } else {
                    left.value()
                },
            )
        });
        self.values
    }
    pub fn advance(&mut self, tempo: Tempo) {
        self.phase = (self.phase + (tempo.bpm() * SCALE as f64) as u128 * 96)
            .min(u128::from(self.end_tick) * self.denominator);
    }
    pub fn snapshot(&self) -> AutomationSnapshot {
        AutomationSnapshot {
            whole_ticks: (self.phase / self.denominator) as u32,
            phase_numerator: self.phase % self.denominator,
            phase_denominator: self.denominator,
            end_tick: self.end_tick,
            completed: self.phase == u128::from(self.end_tick) * self.denominator,
            volume: std::array::from_fn(|i| self.values[2 * i]),
            pan: std::array::from_fn(|i| self.values[2 * i + 1]),
        }
    }
}
