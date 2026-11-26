use daw_domain::{Automation, AutomationError, AutomationPoint, Curve};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CurveDocument {
    Linear,
    Hold,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AutomationPointDocument {
    pub tick: u32,
    pub value: f64,
    pub curve: CurveDocument,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AutomationDocument {
    pub enabled: bool,
    pub lanes: [[Option<AutomationPointDocument>; 32]; 8],
}
impl AutomationDocument {
    pub fn from_automation(a: &Automation) -> Self {
        Self {
            enabled: a.enabled(),
            lanes: std::array::from_fn(|l| {
                std::array::from_fn(|id| {
                    a.point(l, id).unwrap().map(|p| AutomationPointDocument {
                        tick: p.tick(),
                        value: p.value(),
                        curve: match p.curve() {
                            Curve::Linear => CurveDocument::Linear,
                            Curve::Hold => CurveDocument::Hold,
                        },
                    })
                })
            }),
        }
    }
    pub fn into_automation(self) -> Result<Automation, AutomationError> {
        let mut a = Automation::default();
        for (lane, points) in self.lanes.into_iter().enumerate() {
            for (id, p) in points.into_iter().enumerate() {
                if let Some(p) = p {
                    a.set_point(
                        lane,
                        id,
                        AutomationPoint::new(
                            p.tick,
                            p.value,
                            match p.curve {
                                CurveDocument::Linear => Curve::Linear,
                                CurveDocument::Hold => Curve::Hold,
                            },
                        )?,
                    )?;
                }
            }
        }
        a.set_enabled(self.enabled);
        Ok(a)
    }
}
