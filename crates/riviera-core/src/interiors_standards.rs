// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Interior rule-table standards (survey §5.5): pool electrics/bonding and commercial-kitchen
//! (foodservice) tables.
//!
//! The specific values — NEC/IEC distances and heights, hood duties and check thresholds — are
//! data in `schemas/interiors/interiors.json` (`riviera.interiors-1`, runtime-loaded via
//! [`crate::standards_data`] so a human can correct a figure without recompiling). This module
//! is the typed interpreter; the bonding/kitchen engines keep their behaviour unchanged.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// The interiors standards file's format.
pub const FORMAT: &str = "riviera.interiors-1";
/// The schema of the interiors standards (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/interiors/riviera.interiors-1.schema.json");
const EMBEDDED: &str = include_str!("../../../schemas/interiors/interiors.json");

fn bad(msg: impl Into<String>) -> Error {
    Error::new("interiors.bad_config", msg)
}

/// NEC Article 680 pool-electrical distances/heights and like numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Nec {
    pub reach_ft: f64,
    pub bond_horizontal_ft: f64,
    pub bond_height_ft: f64,
    pub receptacle_min_ft: f64,
    pub receptacle_gfci_ft: f64,
    pub switch_min_ft: f64,
    pub disconnect_min_ft: f64,
    pub luminaire_within_ft: f64,
    pub luminaire_height_outdoor_ft: f64,
    pub luminaire_height_indoor_ft: f64,
    pub luminaire_gfci_ft: f64,
    pub luminaire_gfci_height_ft: f64,
    pub underwater_lens_in: f64,
    pub underwater_voltage_limit: f64,
    pub perimeter_surface_ft: f64,
    pub ring_mid_in: f64,
    pub grid_spacing_ft: f64,
    pub ties: usize,
    pub water_contact_mm2: f64,
    /// How far above/below the deck/water the device scan reaches (m).
    pub height_scan: f64,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

/// IEC 60364-7-702 zone distances/heights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Iec {
    pub reach: f64,
    pub zone1_distance: f64,
    pub zone2_distance: f64,
    pub zone_height: f64,
    pub zone0_epsilon: f64,
    pub bond_height: f64,
    pub selv_zone0_v: f64,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

/// Commercial-kitchen (foodservice) constants and tables.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Foodservice {
    /// Hood overhang past the cooking surface on open sides (m).
    pub overhang: f64,
    /// The highest a canopy's lip may be over the cooking surface (m).
    pub lip_max: f64,
    /// A canopy's height (m) and sheet thickness (m).
    pub canopy: f64,
    pub sheet: f64,
    /// A fryer's distance from an adjacent appliance's open flames (m).
    pub fryer_gap: f64,
    /// Wall-canopy exhaust per linear foot by duty class (cfm/ft).
    pub duty_cfm: BTreeMap<String, f64>,
    /// Makeup air as a share of exhaust for a listed hood.
    pub makeup_listed: f64,
    /// Grease-duct collar velocity (fpm).
    pub collar_fpm: f64,
    /// Default lip height over the floor (m).
    pub lip_default: f64,
    /// Baffle thickness between a fryer and open flames (m).
    pub baffle_width: f64,
    /// Check thresholds.
    pub hand_sink_default: f64,
    pub aisle_default: f64,
    pub extinguisher_ft: f64,
    pub floor_sink_ft: f64,
    /// Workstation roles that want a hand sink within reach.
    pub hand_sink_roles: Vec<String>,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct File {
    #[allow(dead_code)]
    pub format: String,
    pub nec: Nec,
    pub iec: Iec,
    pub foodservice: Foodservice,
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

/// Reads and checks a `riviera.interiors-1` standards file.
pub(crate) fn parse_config(v: &Value) -> Result<File> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad(format!("the interiors standards do not follow {FORMAT}: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(bad(format!("the interiors standards' format is not {FORMAT}")));
    }
    serde::Deserialize::deserialize(v).map_err(|e| bad(e.to_string()))
}

/// The interiors standards: the runtime `interiors/interiors.json` when installed (correctable
/// without recompiling), else the embedded copy.
pub(crate) fn config() -> &'static File {
    static C: OnceLock<File> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("interiors/interiors.json", EMBEDDED).expect("the interiors standards read");
        let value: Value = serde_json::from_str(&text).expect("the interiors standards parse");
        parse_config(&value).expect("the interiors standards are valid")
    })
}

/// The NEC 680 standards.
pub fn nec() -> &'static Nec {
    &config().nec
}

/// The IEC 60364-7-702 standards.
pub fn iec() -> &'static Iec {
    &config().iec
}

/// The foodservice standards.
pub fn foodservice() -> &'static Foodservice {
    &config().foodservice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interiors_standards_match_the_former_constants() {
        assert_eq!(nec().receptacle_min_ft, 6.0);
        assert_eq!(iec().zone1_distance, 2.0);
        assert_eq!(iec().zone_height, 2.5);
        let fs = foodservice();
        assert_eq!(fs.duty_cfm["extra_heavy"], 550.0);
        assert_eq!(fs.hand_sink_roles.len(), 8);
    }
}
