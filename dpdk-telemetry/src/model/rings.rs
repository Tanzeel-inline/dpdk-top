//! Rings data structures.

use serde::Deserialize;

/// Rings info from /ring/info.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct RingInfo {
    #[serde(default)]
    pub name: String,
    #[serde(rename = "size", default)]
    pub size: u64,
    #[serde(rename = "capacity", default)]
    pub capacity: u64,
    #[serde(rename = "used_count", default)]
    pub used_count: u64,
    #[serde(default)]
    pub flags: u32,
}

#[derive(Clone, Debug, Default)]
pub struct RingState {
    pub name: String,
    pub size: u64,
    pub capacity: u64,
    pub used_count: u64,
    pub utilization_pct: f64,
}

impl RingState {
    pub fn from_info(info: &RingInfo) -> Self {
        let utilization_pct = if info.capacity > 0 {
            (info.used_count as f64 / info.capacity as f64) * 100.0
        } else {
            0.0
        };
        Self {
            name: info.name.clone(),
            size: info.size,
            capacity: info.capacity,
            used_count: info.used_count,
            utilization_pct,
        }
    }
}
