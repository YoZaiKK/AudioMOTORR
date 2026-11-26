use std::fmt;
pub const AUTOMATION_LANES: usize = 8;
pub const AUTOMATION_POINTS: usize = 32;
pub const AUTOMATION_MAX_TICKS: u32 = 4096 * 384;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curve {
    Linear,
    Hold,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutomationPoint {
    tick: u32,
    value: f64,
    curve: Curve,
}
impl AutomationPoint {
    pub fn new(tick: u32, value: f64, curve: Curve) -> Result<Self, AutomationError> {
        if tick > AUTOMATION_MAX_TICKS || !value.is_finite() || !(-1.0..=1.0).contains(&value) {
            return Err(AutomationError);
        }
        Ok(Self { tick, value, curve })
    }
    pub const fn tick(self) -> u32 {
        self.tick
    }
    pub const fn value(self) -> f64 {
        self.value
    }
    pub const fn curve(self) -> Curve {
        self.curve
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutomationError;
impl fmt::Display for AutomationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "invalid automation lane/identity, duplicate tick, tick range or parameter value",
        )
    }
}
impl std::error::Error for AutomationError {}
/// Lane 2*channel is volume trim [0,1]; lane 2*channel+1 is absolute pan [-1,1].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Automation {
    enabled: bool,
    lanes: [[Option<AutomationPoint>; AUTOMATION_POINTS]; AUTOMATION_LANES],
}
impl Default for Automation {
    fn default() -> Self {
        Self {
            enabled: false,
            lanes: [[None; AUTOMATION_POINTS]; AUTOMATION_LANES],
        }
    }
}
impl Automation {
    pub const fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    pub fn point(
        &self,
        lane: usize,
        id: usize,
    ) -> Result<Option<AutomationPoint>, AutomationError> {
        self.lanes
            .get(lane)
            .and_then(|r| r.get(id))
            .copied()
            .ok_or(AutomationError)
    }
    pub fn set_point(
        &mut self,
        lane: usize,
        id: usize,
        point: AutomationPoint,
    ) -> Result<(), AutomationError> {
        let points = self.lanes.get_mut(lane).ok_or(AutomationError)?;
        if id >= AUTOMATION_POINTS
            || (lane.is_multiple_of(2) && point.value < 0.0)
            || points
                .iter()
                .enumerate()
                .any(|(i, p)| i != id && p.is_some_and(|p| p.tick == point.tick))
        {
            return Err(AutomationError);
        }
        points[id] = Some(point);
        Ok(())
    }
    pub fn remove_point(&mut self, lane: usize, id: usize) -> Result<(), AutomationError> {
        *self
            .lanes
            .get_mut(lane)
            .and_then(|r| r.get_mut(id))
            .ok_or(AutomationError)? = None;
        Ok(())
    }
    pub fn has_points(&self) -> bool {
        self.lanes.iter().flatten().any(Option::is_some)
    }
}
