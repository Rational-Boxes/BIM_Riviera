// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Retail, checkout, self-checkout, gym and seating standards (survey §5.5).
//!
//! The specific values — gondola sizes, ADA Table 227.2 bands, gym equipment heights/margins,
//! seating factors — are data in `schemas/retail/retail.json` (`riviera.retail-1`,
//! runtime-loaded via [`crate::standards_data`] so a human can correct a figure without
//! recompiling). This module is the typed interpreter; the layout/check engines are unchanged.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// The retail standards file's format.
pub const FORMAT: &str = "riviera.retail-1";
/// The schema of the retail standards (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/retail/riviera.retail-1.schema.json");
const EMBEDDED: &str = include_str!("../../../schemas/retail/retail.json");

fn bad(msg: impl Into<String>) -> Error {
    Error::new("retail.bad_config", msg)
}

/// The gondola/run and store-check constants (lengths in metres unless `_in`/`_ft2`/`_ft`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Retail {
    pub upright: f64,
    pub allowance: f64,
    pub base: f64,
    pub section_widths_in: Vec<f64>,
    pub section_default_in: f64,
    pub deck_default_in: f64,
    pub deck_range_in: [f64; 2],
    pub height_default_island_in: f64,
    pub height_default_wall_in: f64,
    pub height_range_in: [f64; 2],
    pub shelf_step_in: f64,
    pub shelf_drop: f64,
    pub shelf_inset_in: f64,
    pub shelf_thickness: f64,
    pub half_upright_in: f64,
    pub sales_factor_ft2: f64,
    pub stock_factor_ft2: f64,
    pub clearance_in: f64,
    pub clearance_esfr_in: f64,
    pub high_piled_ft: f64,
    pub rack_anchor_ft: f64,
    pub gondola_anchor_in: f64,
    pub head_reach: f64,
    pub madix: Madix,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Madix {
    pub leveller_spacings: f64,
    pub deck_allowance_in: f64,
}

/// ADA Table 227.2's bands and the checkout constants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Checkouts {
    pub small_store_ft2: f64,
    pub pitch_default_in: f64,
    pub pair_gap: f64,
    pub table227: Table227,
    pub clause: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Table227 {
    /// `[from, to, required]` inclusive bands.
    pub bands: Vec<[u32; 3]>,
    pub per_additional: u32,
    pub per: u32,
    pub base: u32,
    pub base_from: u32,
}

/// Self-checkout pod defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Sco {
    pub default_units: u32,
    pub courtyard_default_ft: f64,
    pub queue_default: f64,
    pub pitch_over_unit_ft: f64,
    pub clause: String,
}

/// One gym equipment kind: clear height over it its use needs (none: its own height + 0.1 m),
/// whether it is exercise equipment under ADA §236.1, and its layout margins (sides, back, front).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GymKind {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    pub ada: bool,
    pub margins: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The gym standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Gym {
    pub kinds: Vec<GymKind>,
    pub aisle_in: f64,
    pub default_margins: [f64; 3],
    pub check: GymCheckCfg,
    pub studio: GymStudio,
    pub mirror: GymMirror,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GymCheckCfg {
    pub ada_space_in: [f64; 2],
    pub density_m2_per_piece: f64,
    pub occupant_ft2: f64,
    pub mirror_from: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GymStudio {
    pub cycle_per: f64,
    pub mat_ft2: f64,
    pub hiit_ft2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GymMirror {
    pub bottom_default: f64,
    pub top_default: f64,
}

/// The seating-layout standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Seating {
    pub factors: SeatingFactors,
    pub egress_per_occupant: EgressPerOccupant,
    /// `[from, to, exits]` inclusive bands (the last band's `to` is ignored beyond it).
    pub exits_bands: Vec<[u32; 3]>,
    pub clause: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SeatingFactors {
    pub theatre_ft2: f64,
    pub reception_ft2: f64,
    pub tables_ft2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EgressPerOccupant {
    pub sprinklered_in: f64,
    pub unsprinklered_in: f64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct File {
    #[allow(dead_code)]
    pub format: String,
    pub retail: Retail,
    pub checkouts: Checkouts,
    pub sco: Sco,
    pub gym: Gym,
    pub seating: Seating,
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

/// Reads and checks a `riviera.retail-1` standards file.
pub(crate) fn parse_config(v: &Value) -> Result<File> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad(format!("the retail standards do not follow {FORMAT}: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(bad(format!("the retail standards' format is not {FORMAT}")));
    }
    serde::Deserialize::deserialize(v).map_err(|e| bad(e.to_string()))
}

/// The retail standards: the runtime `retail/retail.json` when installed (correctable without
/// recompiling), else the embedded copy.
pub(crate) fn config() -> &'static File {
    static C: OnceLock<File> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("retail/retail.json", EMBEDDED).expect("the retail standards read");
        let value: Value = serde_json::from_str(&text).expect("the retail standards parse");
        parse_config(&value).expect("the retail standards are valid")
    })
}

/// The retail/gondola standards.
pub fn retail() -> &'static Retail {
    &config().retail
}

/// The checkout standards (ADA Table 227.2).
pub fn checkouts() -> &'static Checkouts {
    &config().checkouts
}

/// The self-checkout pod standards.
pub fn sco() -> &'static Sco {
    &config().sco
}

/// The gym standards.
pub fn gym() -> &'static Gym {
    &config().gym
}

/// One gym kind by name.
pub fn gym_kind(name: &str) -> Option<&'static GymKind> {
    config().gym.kinds.iter().find(|k| k.name == name)
}

/// The seating standards.
pub fn seating() -> &'static Seating {
    &config().seating
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_retail_standards_match_the_former_constants() {
        assert_eq!(retail().sales_factor_ft2, 60.0);
        assert_eq!(checkouts().table227.bands[0], [1, 4, 1]);
        assert_eq!(gym().kinds.len(), 14);
        assert_eq!(gym_kind("Treadmill").unwrap().height, Some(2.5));
        assert_eq!(seating().factors.reception_ft2, 5.0);
        assert_eq!(sco().default_units, 4);
    }
}
