//! SigmaOS thermal-manager — thermal management and fan control.
//!
//! Manages thermal zones, fan curves, temperature monitoring, and
//! cooling device control.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThermalError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Zone not found: {0}")]
    ZoneNotFound(String),
    #[error("Fan not found: {0}")]
    FanNotFound(String),
}

/// Cooling device type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CoolingDevice {
    Fan,
    Pump,
    LiquidCooler,
}

/// Fan speed mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FanMode {
    Auto,
    Fixed(u32),
    Max,
}

/// Fan configuration point on a curve.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanCurvePoint {
    pub temperature: i32,
    pub speed_percent: u32,
}

/// Fan curve configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FanCurve {
    pub points: Vec<FanCurvePoint>,
}

/// Thermal zone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalZone {
    /// Zone ID.
    pub id: String,
    /// Zone name.
    pub name: String,
    /// Current temperature (Celsius).
    pub temperature: i32,
    /// Critical temperature.
    pub critical_temp: i32,
    /// Passive cooling temp.
    pub passive_temp: i32,
    /// Active cooling temp.
    pub active_temp: i32,
    /// Fans in this zone.
    pub fans: Vec<String>,
}

/// Fan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fan {
    /// Fan ID.
    pub id: String,
    /// Fan name.
    pub name: String,
    /// Current mode.
    pub mode: FanMode,
    /// Current speed (RPM).
    pub speed_rpm: u32,
    /// Fan curve.
    pub curve: Option<FanCurve>,
    /// Cooling device type.
    pub device_type: CoolingDevice,
}

/// Thermal manager state.
pub struct ThermalManager {
    /// Thermal zones.
    pub zones: HashMap<String, ThermalZone>,
    /// Fans.
    pub fans: HashMap<String, Fan>,
    /// State file path.
    pub state_path: PathBuf,
}

impl ThermalManager {
    pub fn new(state_path: PathBuf) -> Result<Self, ThermalError> {
        let mut zones = HashMap::new();
        let mut fans = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                zones: Vec<ThermalZone>,
                fans: Vec<Fan>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for z in p.zones {
                    zones.insert(z.id.clone(), z);
                }
                for f in p.fans {
                    fans.insert(f.id.clone(), f);
                }
            }
        }

        Ok(Self {
            zones,
            fans,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), ThermalError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            zones: Vec<&'a ThermalZone>,
            fans: Vec<&'a Fan>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            zones: self.zones.values().collect(),
            fans: self.fans.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_zone(&mut self, zone: ThermalZone) {
        self.zones.insert(zone.id.clone(), zone);
    }

    pub fn add_fan(&mut self, fan: Fan) {
        self.fans.insert(fan.id.clone(), fan);
    }

    pub fn get_zone(&self, id: &str) -> Option<&ThermalZone> {
        self.zones.get(id)
    }

    pub fn get_fan(&self, id: &str) -> Option<&Fan> {
        self.fans.get(id)
    }

    pub fn set_fan_mode(&mut self, id: &str, mode: FanMode) -> Result<(), ThermalError> {
        let fan = self
            .fans
            .get_mut(id)
            .ok_or_else(|| ThermalError::FanNotFound(id.to_string()))?;
        fan.mode = mode;
        Ok(())
    }

    pub fn set_fan_curve(&mut self, id: &str, curve: FanCurve) -> Result<(), ThermalError> {
        let fan = self
            .fans
            .get_mut(id)
            .ok_or_else(|| ThermalError::FanNotFound(id.to_string()))?;
        fan.curve = Some(curve);
        Ok(())
    }

    pub fn update_temperature(&mut self, zone_id: &str, temp: i32) -> Result<(), ThermalError> {
        let zone = self
            .zones
            .get_mut(zone_id)
            .ok_or_else(|| ThermalError::ZoneNotFound(zone_id.to_string()))?;
        zone.temperature = temp;
        Ok(())
    }

    pub fn zones_above_temp(&self, temp: i32) -> Vec<&ThermalZone> {
        self.zones
            .values()
            .filter(|z| z.temperature > temp)
            .collect()
    }

    pub fn zones_at_critical(&self) -> Vec<&ThermalZone> {
        self.zones
            .values()
            .filter(|z| z.temperature >= z.critical_temp)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("thermal.json");
        let mgr = ThermalManager::new(path).unwrap();
        assert_eq!(mgr.zones.len(), 0);
    }

    #[test]
    fn test_add_zone() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("thermal.json");
        let mut mgr = ThermalManager::new(path).unwrap();
        let zone = ThermalZone {
            id: "cpu".to_string(),
            name: "CPU".to_string(),
            temperature: 45,
            critical_temp: 90,
            passive_temp: 60,
            active_temp: 70,
            fans: vec![],
        };
        mgr.add_zone(zone);
        assert_eq!(mgr.zones.len(), 1);
    }

    #[test]
    fn test_add_fan() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("thermal.json");
        let mut mgr = ThermalManager::new(path).unwrap();
        let fan = Fan {
            id: "cpu-fan".to_string(),
            name: "CPU Fan".to_string(),
            mode: FanMode::Auto,
            speed_rpm: 1200,
            curve: None,
            device_type: CoolingDevice::Fan,
        };
        mgr.add_fan(fan);
        assert_eq!(mgr.fans.len(), 1);
    }

    #[test]
    fn test_set_fan_mode() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("thermal.json");
        let mut mgr = ThermalManager::new(path).unwrap();
        let fan = Fan {
            id: "cpu-fan".to_string(),
            name: "CPU Fan".to_string(),
            mode: FanMode::Auto,
            speed_rpm: 1200,
            curve: None,
            device_type: CoolingDevice::Fan,
        };
        mgr.add_fan(fan);
        mgr.set_fan_mode("cpu-fan", FanMode::Max).unwrap();
        assert_eq!(mgr.get_fan("cpu-fan").unwrap().mode, FanMode::Max);
    }

    #[test]
    fn test_critical_zones() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("thermal.json");
        let mut mgr = ThermalManager::new(path).unwrap();
        let zone = ThermalZone {
            id: "cpu".to_string(),
            name: "CPU".to_string(),
            temperature: 95,
            critical_temp: 90,
            passive_temp: 60,
            active_temp: 70,
            fans: vec![],
        };
        mgr.add_zone(zone);
        assert_eq!(mgr.zones_at_critical().len(), 1);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("thermal.json");
        let mut mgr = ThermalManager::new(path.clone()).unwrap();
        mgr.add_zone(ThermalZone {
            id: "cpu".to_string(),
            name: "CPU".to_string(),
            temperature: 45,
            critical_temp: 90,
            passive_temp: 60,
            active_temp: 70,
            fans: vec![],
        });
        mgr.save().unwrap();
        let loaded = ThermalManager::new(path).unwrap();
        assert_eq!(loaded.zones.len(), 1);
    }
}
