// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Egress and traffic standards (survey §5.1): NFPA 130 platform-clearing constants, lift times,
//! escalator egress counting, path-of-travel defaults/headroom and atrium thresholds/coefficients.
//!
//! The specific values are data in `schemas/egress/egress.json` (`riviera.egress-1`,
//! runtime-loaded via [`crate::standards_data`] so a human can correct a figure without
//! recompiling). This module is the typed interpreter; the routing, queueing and smoke engines
//! keep their behaviour unchanged (the atrium smoke *method* is Phase 5 Lua territory — here only
//! its coefficients and the IBC 404 thresholds move).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// The egress standards file's format.
pub const FORMAT: &str = "riviera.egress-1";
/// The schema of the egress standards (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/egress/riviera.egress-1.schema.json");
const EMBEDDED: &str = include_str!("../../../schemas/egress/egress.json");

fn bad(msg: impl Into<String>) -> Error {
    Error::new("egress.bad_config", msg)
}

/// Lift wait/door/acceleration defaults (seconds, m/s²) and passenger transfer time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LiftTimes {
    pub wait: f64,
    pub doors: f64,
    pub acceleration: f64,
    pub passenger_time: f64,
}

/// NFPA 130 platform-clearing constants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Platform {
    pub stair_capacity_per_mm: f64,
    pub walk_speed_m_min: f64,
    pub stair_up_speed_m_min: f64,
    pub stair_down_speed_m_min: f64,
    pub platform_limit_min: f64,
    pub safety_limit_min: f64,
    pub standing_run_off: f64,
    pub dense_area: f64,
    pub outlying_area: f64,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

/// Escalator counting constants (TfL evacuation rate, transit unit flow).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TrafficConst {
    pub evacuation_rate_per_metre: f64,
    pub unit_flow_per_min: f64,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

/// One egress mode's policy: how much of the escalators' capacity counts, and its clause text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EgressModePolicy {
    /// `0.0` counts nothing (IBC); `half_required` counts at most half the required capacity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escalators_counted: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escalators_limit: Option<String>,
    pub rule: String,
}

/// Path-of-travel defaults and the wall-opening headroom.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PathOfTravel {
    pub defaults: PathDefaults,
    pub headroom_above_zone_bottom: f64,
    pub clause: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PathDefaults {
    pub zone_bottom: f64,
    pub zone_top: f64,
    pub walking_speed: f64,
    pub clearance: f64,
    pub stair_speed: f64,
}

/// Atrium guard/geometry defaults, IBC 404 thresholds and NFPA 92B smoke coefficients/defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Atrium {
    pub guard_height: f64,
    pub guard_back: f64,
    pub baluster_spacing: f64,
    pub shaft_base_offset: f64,
    pub roof_overhang_default: f64,
    pub slope_default_deg: f64,
    pub barrel_rise_divisor: f64,
    pub side_wall_inset: f64,
    pub corner_short: f64,
    pub side_wall_height_over_top: f64,
    pub min_void_area: f64,
    pub min_void_corners: usize,
    pub thresholds: AtriumThresholds,
    pub smoke_defaults: SmokeDefaults,
    pub smoke_coefficients: SmokeCoefficients,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AtriumThresholds {
    pub smoke_control_storeys: usize,
    pub separation_storeys: usize,
    pub ceiling_sprinkler_height_ft: f64,
    pub exit_access_travel_ft: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SmokeDefaults {
    pub fire_kw: f64,
    pub convective_fraction: f64,
    pub clearance_ft: f64,
    pub ambient_c: f64,
}

/// The NFPA 92B (1991) steady-plume coefficients — formula *selection* stays compiled here for
/// now (Phase 5 moves the method to a Lua provider); the numbers are data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SmokeCoefficients {
    pub flame_height_k: f64,
    pub flame_height_exp: f64,
    pub mass_above_k: f64,
    pub mass_above_exp: f64,
    pub mass_above_lin: f64,
    pub mass_below_k: f64,
    pub mass_below_exp: f64,
    pub cp: f64,
    pub rho_k: f64,
    pub fill_ah2_min: f64,
    pub fill_ah2_max: f64,
    pub fill_zh_min: f64,
    pub fill_zh_max: f64,
    pub fill_exp_k: f64,
    pub fill_exp_div: f64,
    pub layer_depth_share: f64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct File {
    #[allow(dead_code)]
    pub format: String,
    pub lift_times: LiftTimes,
    pub platform: Platform,
    pub traffic: TrafficConst,
    pub egress_modes: BTreeMap<String, EgressModePolicy>,
    pub path_of_travel: PathOfTravel,
    pub atrium: Atrium,
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

/// Reads and checks a `riviera.egress-1` standards file.
pub(crate) fn parse_config(v: &Value) -> Result<File> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad(format!("the egress standards do not follow {FORMAT}: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(bad(format!("the egress standards' format is not {FORMAT}")));
    }
    serde::Deserialize::deserialize(v).map_err(|e| bad(e.to_string()))
}

/// The egress standards: the runtime `egress/egress.json` when installed (correctable without
/// recompiling), else the embedded copy.
pub(crate) fn config() -> &'static File {
    static C: OnceLock<File> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("egress/egress.json", EMBEDDED).expect("the egress standards read");
        let value: Value = serde_json::from_str(&text).expect("the egress standards parse");
        parse_config(&value).expect("the egress standards are valid")
    })
}

/// The lift-time defaults.
pub fn lift_times() -> &'static LiftTimes {
    &config().lift_times
}

/// The NFPA 130 platform constants.
pub fn platform() -> &'static Platform {
    &config().platform
}

/// The traffic counting constants.
pub fn traffic() -> &'static TrafficConst {
    &config().traffic
}

/// One egress mode's policy (`ibc`, `nfpa130`, `scdf`), for the compiled mode enum.
pub fn mode_policy(mode: &str) -> &'static EgressModePolicy {
    config().egress_modes.get(mode).expect("every egress mode has a policy in the egress configuration")
}

/// The path-of-travel defaults and headroom.
pub fn path_of_travel() -> &'static PathOfTravel {
    &config().path_of_travel
}

/// The atrium standards.
pub fn atrium() -> &'static Atrium {
    &config().atrium
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_egress_standards_match_the_former_constants() {
        assert_eq!(lift_times().wait, 60.0);
        assert_eq!(platform().stair_capacity_per_mm, 0.0555);
        assert_eq!(platform().platform_limit_min, 4.0);
        assert_eq!(traffic().evacuation_rate_per_metre, 120.0);
        assert_eq!(path_of_travel().headroom_above_zone_bottom, 1.8);
        assert_eq!(atrium().thresholds.smoke_control_storeys, 2);
        assert_eq!(atrium().smoke_defaults.fire_kw, 5000.0);
        assert_eq!(mode_policy("ibc").escalators_counted, Some(0.0));
    }
}
