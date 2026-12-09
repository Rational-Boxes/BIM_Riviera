// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Station and guideway device standards (survey §5.1): inclined elevators, evacuation-elevator
//! lobbies, fare lines, APMs, funiculars and ropeways.
//!
//! The specific values — car-size tables, drive limits, lobby loads, gate capacities, guideway
//! envelopes and design clearances — are data in `schemas/station/station.json`
//! (`riviera.station-1`, runtime-loaded via [`crate::standards_data`] so a human can correct a
//! figure without recompiling). This module is the typed interpreter over that file; the device
//! modules keep their geometry, creation and stored-data behaviour unchanged.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// The station standards file's format.
pub const FORMAT: &str = "riviera.station-1";
/// The schema of the station standards (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/station/riviera.station-1.schema.json");
const EMBEDDED: &str = include_str!("../../../schemas/station/station.json");

fn bad(msg: impl Into<String>) -> Error {
    Error::new("station.bad_config", msg)
}

/// One inclined-elevator car size, as published (feet/inches/lb in the file).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InclinedCar {
    pub car_ft: [f64; 2],
    pub frame_in: [f64; 2],
    pub door_in: f64,
    #[serde(default)]
    pub capacity_lb: Option<[f64; 2]>,
}

/// One inclined-elevator drive's limits, as published (feet/lb in the file; `max_travel_ft`
/// omitted/null is unlimited).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InclinedDrive {
    #[serde(default, deserialize_with = "null_or_f64")]
    pub max_travel_ft: Option<f64>,
    pub max_load_lb: f64,
}

fn null_or_f64<'de, D>(d: D) -> std::result::Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<f64>::deserialize(d)
}

/// The inclined-elevator standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Inclined {
    pub max_angle_deg: f64,
    pub landing_depth: f64,
    pub landing_headroom: f64,
    pub rail_drop: f64,
    pub track_width_small_car: f64,
    pub track_width_default: f64,
    pub speed_default: f64,
    pub track_width_range: [f64; 2],
    pub speed_range_max: f64,
    pub wall_heights: BTreeMap<String, f64>,
    pub accessible: Accessible,
    pub cars: BTreeMap<String, InclinedCar>,
    pub drives: BTreeMap<String, InclinedDrive>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Accessible {
    pub min_car: f64,
    pub min_door: f64,
}

/// The evacuation-elevator lobby standards (IBC 3008.6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LiftLobbies {
    pub area_per_person: f64,
    pub wheelchair_space: [f64; 2],
    pub share: f64,
    pub per_wheelchair: f64,
    pub default_load_factor: f64,
    pub stair_reach: f64,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

/// One fare-gate kind's aisle and evacuation capacity (SCDF Table 2.2.3i).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct GateKindRow {
    pub aisle: f64,
    /// Fixed persons/minute, where the kind has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<f64>,
    /// Persons/minute per metre of aisle, where the kind is width-rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity_per_metre: Option<f64>,
}

/// The fare-line standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FareLines {
    pub cabinet: [f64; 3],
    pub max_gates: u32,
    pub default_wide: u32,
    pub kinds: BTreeMap<String, GateKindRow>,
    #[serde(default)]
    pub source: String,
}

/// The APM planning standards (advisory, ACRP Report 37).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Apm {
    pub track_separation: f64,
    pub envelope_width: f64,
    pub envelope_height: f64,
    pub deck_depth: f64,
    pub floor_height: f64,
    pub walkway_width: f64,
    pub min_radius: f64,
    pub absolute_min_radius: f64,
    pub max_grade: f64,
    pub station_grade: f64,
    pub car: [f64; 3],
    pub min_headway: f64,
    #[serde(default)]
    pub source: String,
}

/// The funicular standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Funiculars {
    pub switch_length: f64,
    pub passing_clearance: f64,
    pub acceleration: f64,
    pub defaults: FunicularDefaults,
    pub validation: FunicularValidation,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FunicularDefaults {
    pub gauge: f64,
    pub car_length: f64,
    pub car_width_over_gauge: f64,
    pub car_height: f64,
    pub car_capacity: u32,
    pub speed: f64,
    pub dwell: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FunicularValidation {
    pub gauge_range: [f64; 2],
    pub speed_max: f64,
}

/// The ropeway standards (RM2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Ropeways {
    pub defaults: RopewayDefaults,
    pub station_height: f64,
    pub sag_share: f64,
    pub cabin_drop: f64,
    pub clearance: f64,
    pub short_span_clearance: f64,
    pub short_span: f64,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RopewayDefaults {
    pub gauge: f64,
    pub cabin_capacity: u32,
    pub speed: f64,
    pub headway: f64,
    pub tower_height: f64,
    pub tower_spacing: f64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct File {
    #[allow(dead_code)]
    pub format: String,
    pub inclined_elevator: Inclined,
    pub lift_lobbies: LiftLobbies,
    pub fare_lines: FareLines,
    pub apm: Apm,
    pub funiculars: Funiculars,
    pub ropeways: Ropeways,
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

/// Reads and checks a `riviera.station-1` standards file.
pub(crate) fn parse_config(v: &Value) -> Result<File> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad(format!("the station standards do not follow {FORMAT}: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(bad(format!("the station standards' format is not {FORMAT}")));
    }
    serde::Deserialize::deserialize(v).map_err(|e| bad(e.to_string()))
}

/// The station standards: the runtime `station/station.json` when installed (correctable
/// without recompiling), else the embedded copy.
pub(crate) fn config() -> &'static File {
    static C: OnceLock<File> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("station/station.json", EMBEDDED).expect("the station standards read");
        let value: Value = serde_json::from_str(&text).expect("the station standards parse");
        parse_config(&value).expect("the station standards are valid")
    })
}

/// The inclined-elevator standards.
pub fn inclined() -> &'static Inclined {
    &config().inclined_elevator
}

/// The lift-lobby standards.
pub fn lift_lobbies() -> &'static LiftLobbies {
    &config().lift_lobbies
}

/// The fare-line standards.
pub fn fare_lines() -> &'static FareLines {
    &config().fare_lines
}

/// The APM standards.
pub fn apm() -> &'static Apm {
    &config().apm
}

/// The funicular standards.
pub fn funiculars() -> &'static Funiculars {
    &config().funiculars
}

/// The ropeway standards.
pub fn ropeways() -> &'static Ropeways {
    &config().ropeways
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_station_standards_are_complete_and_match_the_former_constants() {
        let inc = inclined();
        assert_eq!(inc.max_angle_deg, 70.0);
        assert_eq!(inc.cars.len(), 8);
        assert_eq!(inc.cars["ada"].car_ft, [5.0, 5.0]);
        assert_eq!(inc.drives["wd"].max_load_lb, 2000.0);
        assert_eq!(inc.drives["clx"].max_travel_ft, None);
        let lob = lift_lobbies();
        assert_eq!(lob.share, 0.25);
        assert_eq!(lob.area_per_person, 0.2787);
        let fare = fare_lines();
        assert_eq!(fare.kinds["wide"].capacity_per_metre, Some(80.0));
        assert_eq!(apm().track_separation, 4.75);
        assert_eq!(funiculars().defaults.gauge, 1.0);
        assert_eq!(ropeways().clearance, 4.0);
    }
}
