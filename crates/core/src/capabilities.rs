//! Capability evidence from local module/config reports, not a MAC-address whitelist.
use crate::model::{ColorMode, Command, Pilot, Result};
use serde_json::Value;
#[derive(Debug, Clone, Default)]
pub struct Capabilities {
    pub module: String,
    pub rgb: bool,
    pub temperature: bool,
    pub kelvin_min: u16,
    pub kelvin_max: u16,
}
impl Capabilities {
    pub fn detect(module: &str, model: &Value, pilot: &Pilot) -> Self {
        let kind = module.split('_').nth(1).unwrap_or("");
        let rgb = kind.contains("RGB")
            || module.is_empty() && (pilot.r.is_some() && pilot.g.is_some() && pilot.b.is_some());
        let range: Vec<u16> = model["cctRange"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_u64().and_then(|n| u16::try_from(n).ok()))
            .filter(|v| (1000..=10000).contains(v))
            .collect();
        let temperature = rgb || kind.contains("TW") || !range.is_empty() || pilot.temp.is_some();
        Self {
            module: module.into(),
            rgb,
            temperature,
            kelvin_min: range.iter().min().copied().unwrap_or(2700),
            kelvin_max: range.iter().max().copied().unwrap_or(6500),
        }
    }
    pub fn validate(&self, cmd: &Command) -> Result<()> {
        match cmd.color {
            Some(ColorMode::Rgb(_)) if !self.rgb => {
                Err("This light does not report RGB support".into())
            }
            Some(ColorMode::Temperature(v))
                if !self.temperature || v < self.kelvin_min || v > self.kelvin_max =>
            {
                Err("Temperature is outside this light's supported range".into())
            }
            _ => Ok(()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn reported_profiles_select_controls_and_ranges() {
        let p = Pilot::default();
        let white = Capabilities::detect(
            "ESP21_SHTW_01",
            &json!({"cctRange":[2700,2700,6500,6500]}),
            &p,
        );
        assert!(!white.rgb);
        assert!(white.temperature);
        assert_eq!((white.kelvin_min, white.kelvin_max), (2700, 6500));
        assert!(
            white
                .validate(&Command {
                    color: Some(ColorMode::Rgb([1, 2, 3])),
                    ..Default::default()
                })
                .is_err()
        );
        let rgb = Capabilities::detect(
            "ESP24_SHRGBC_01",
            &json!({"cctRange":[2200,2700,6500,6500]}),
            &p,
        );
        assert!(rgb.rgb && rgb.temperature);
        assert_eq!(rgb.kelvin_min, 2200);
    }
    #[test]
    fn unknown_modules_do_not_advertise_unreported_rgb() {
        let caps = Capabilities::detect("", &Value::Null, &Pilot::default());
        assert!(!caps.rgb);
        assert!(!caps.temperature);
    }
}
