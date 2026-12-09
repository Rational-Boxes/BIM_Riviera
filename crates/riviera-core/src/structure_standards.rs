// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Structure defaults and seeds as configuration (survey §5.6): column slenderness limits,
//! rebar bend/hook/cover defaults, the steel-fabrication connection-type library, connection
//! fallback grades and presize tables, automation applicability ranges, default foundation
//! types and analytical-settings seeds.
//!
//! The specific values are data in `schemas/structure/structure-seeds.json`
//! (`riviera.structure-seeds-1`, runtime-loaded via [`crate::standards_data`] so a human can
//! correct a figure without recompiling). Generators, solvers and check algorithms stay
//! compiled; this module is the typed interpreter over the file.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// The structure-seeds file's format.
pub const FORMAT: &str = "riviera.structure-seeds-1";
/// The schema of the structure seeds (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/structure/riviera.structure-seeds-1.schema.json");
const EMBEDDED: &str = include_str!("../../../schemas/structure/structure-seeds.json");

fn bad(msg: impl Into<String>) -> Error {
    Error::new("structure.bad_config", msg)
}

/// One slenderness-limit row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SlendernessRow {
    pub materials: Vec<String>,
    /// Region keys (`united_states`, …) or `"*"` for every region.
    pub regions: Vec<String>,
    pub limit: f64,
    pub note: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub requires_rectangular: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SlendernessNotes {
    pub concrete_other: String,
    pub timber_other: String,
    pub default: String,
}

/// Rebar bend-band tables: `[up_to_bar_number_or_mm, multiplier]` rows, first match wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UsBends {
    pub hook_bands: Vec<[f64; 2]>,
    pub stirrup_bands: Vec<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MetricBends {
    pub threshold_mm: f64,
    pub multiplier_le: f64,
    pub multiplier_gt: f64,
}

/// One hook type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HookRow {
    pub id: String,
    pub name: String,
    pub angle: f64,
    pub multiplier: f64,
    #[serde(default)]
    pub minimum: f64,
}

/// One default cover type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CoverRow {
    pub id: String,
    pub name: String,
    pub offset: f64,
}

/// The rebar defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RebarCfg {
    pub us_bends: UsBends,
    pub metric_bends: MetricBends,
    pub hooks: BTreeMap<String, Vec<HookRow>>,
    pub covers: BTreeMap<String, Vec<CoverRow>>,
}

/// One steel-fabrication parameter default (metric and US, metres).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FabParam {
    pub key: String,
    pub label: String,
    pub kind: String,
    pub tab: String,
    pub metric: f64,
    pub us: f64,
}

/// One steel-fabrication connection type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FabType {
    pub id: String,
    pub name: String,
    pub group: String,
    pub inputs: Vec<String>,
    pub description: String,
    pub params: Vec<FabParam>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[allow(clippy::struct_field_names)]
pub struct SteelGrade {
    pub material: String,
    #[allow(non_snake_case)]
    pub fy_MPa: f64,
    #[allow(non_snake_case)]
    pub fu_MPa: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoltGrade {
    pub grade: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[allow(non_snake_case)]
    pub fub_ksi: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[allow(non_snake_case)]
    pub fnv_ksi: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[allow(non_snake_case)]
    pub fub_MPa: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fnv_factor: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PresizeTables {
    pub bolt_diameter: SizeSeries,
    pub plate_thickness: SizeSeries,
    pub weld_size: SizeSeries,
    pub count_cap: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SizeSeries {
    pub us_in: Vec<f64>,
    pub metric_m: Vec<f64>,
}

/// The connection-check fallback strengths/grades (read before any Lua provider runs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoltProportions {
    pub generic_inch: BoltProportionRow,
    pub generic_metric: BoltProportionRow,
    pub head_height_factor: f64,
    pub anchor_nut_extra: f64,
    pub shear_stud_length: f64,
    pub anchor_length: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BoltProportionRow {
    pub nut: f64,
    pub washer: f64,
    pub thread: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_in: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step_m: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ConnectionFallbacks {
    pub plate_steel: BTreeMap<String, SteelGrade>,
    pub member_steel: BTreeMap<String, SteelGrade>,
    pub bolts: BTreeMap<String, BoltGrade>,
    pub hole_clearance: HoleClearance,
    pub weld_fexx_ksi: f64,
    pub mpa_per_ksi: f64,
    pub presize_tables: PresizeTables,
    pub bolt_proportions: BoltProportions,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HoleClearance {
    pub us_in: f64,
    pub metric_m: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FoundationDefault {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diameter: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PileCapCfg {
    pub spacing_diameters: f64,
    pub depth_diameters: f64,
    pub min_depth: f64,
    pub rows: u32,
    pub columns: u32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FoundationDefaults {
    pub footing: BTreeMap<String, FoundationDefault>,
    pub wall_foundation: BTreeMap<String, FoundationDefault>,
    pub slab: BTreeMap<String, FoundationDefault>,
    pub pile: BTreeMap<String, FoundationDefault>,
    pub pile_cap: PileCapCfg,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsSeed {
    pub support_distance: f64,
    pub analytical_distance: f64,
    pub node_merge_distance: f64,
    pub alignment_distance: f64,
    pub join_tolerance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MaterialFallbacks {
    pub shear_divisor: f64,
    pub steel_density: f64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct File {
    #[allow(dead_code)]
    format: String,
    pub slenderness: Vec<SlendernessRow>,
    pub notes: SlendernessNotes,
    pub rebar: RebarCfg,
    pub steel_fab: Vec<FabType>,
    pub connection_fallbacks: ConnectionFallbacks,
    pub automation_ranges: BTreeMap<String, [f64; 2]>,
    pub foundation_defaults: FoundationDefaults,
    pub settings_seed: SettingsSeed,
    pub material_fallbacks: MaterialFallbacks,
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

/// Reads and checks a `riviera.structure-seeds-1` file.
pub(crate) fn parse_config(v: &Value) -> Result<File> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad(format!("the structure seeds do not follow {FORMAT}: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(bad(format!("the structure seeds' format is not {FORMAT}")));
    }
    serde::Deserialize::deserialize(v).map_err(|e| bad(e.to_string()))
}

/// The structure seeds: the runtime `structure/structure-seeds.json` when installed
/// (correctable without recompiling), else the embedded copy.
pub(crate) fn config() -> &'static File {
    static C: OnceLock<File> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("structure/structure-seeds.json", EMBEDDED).expect("the structure seeds read");
        let value: Value = serde_json::from_str(&text).expect("the structure seeds parse");
        parse_config(&value).expect("the structure seeds are valid")
    })
}

/// The slenderness-limit rows (first match wins: material, region, rectangular-only).
pub fn slenderness() -> &'static [SlendernessRow] {
    &config().slenderness
}

/// The slenderness advisory notes for the no-limit cases.
pub fn notes() -> &'static SlendernessNotes {
    &config().notes
}

/// The rebar defaults.
pub fn rebar() -> &'static RebarCfg {
    &config().rebar
}

/// The steel-fabrication library (built-in connection types).
pub fn steel_fab() -> &'static [FabType] {
    &config().steel_fab
}

/// The connection-check fallbacks.
pub fn connection_fallbacks() -> &'static ConnectionFallbacks {
    &config().connection_fallbacks
}

/// A connection type's beam-depth applicability range (m), where it has one.
pub fn automation_range(type_id: &str) -> Option<[f64; 2]> {
    config().automation_ranges.get(type_id).copied()
}

/// The default foundation types.
pub fn foundation_defaults() -> &'static FoundationDefaults {
    &config().foundation_defaults
}

/// The analytical-settings seed tolerances.
pub fn settings_seed() -> &'static SettingsSeed {
    &config().settings_seed
}

/// Material fallbacks (shear modulus divisor, steel density).
pub fn material_fallbacks() -> &'static MaterialFallbacks {
    &config().material_fallbacks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_structure_seeds_match_the_former_constants() {
        assert_eq!(slenderness().len(), 3);
        assert_eq!(rebar().us_bends.hook_bands[0], [8.0, 6.0]);
        assert_eq!(steel_fab().len(), 4);
        assert_eq!(steel_fab()[0].params[0].key, "plate_thickness");
        assert_eq!(connection_fallbacks().presize_tables.count_cap, 12.0);
        assert_eq!(foundation_defaults().pile["us"].diameter, Some(0.4572));
        assert_eq!(settings_seed().support_distance, 0.3);
    }
}
