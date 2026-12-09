// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Component catalogues as configuration (survey §5.4): the generic furnishings and bathroom
//! component catalogues.
//!
//! The items — names, categories, IFC types, colours, dimensions (as shape-builder arguments
//! or cuboid/prism op lists), connectors and type parameters — are data in
//! `schemas/catalogues/{furnishings,bath-components}.json` (`riviera.catalogues-1`,
//! runtime-loaded via [`crate::standards_data`] so a human can correct a size or a connector
//! without recompiling). The shape *builders* (`table`, `bed`, `machine`, …) and the
//! connector constructors stay compiled (C): the JSON names a builder and supplies its
//! arguments, exactly as the former Rust closures did.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// The furnishings catalogue file's format.
pub const FURNISHINGS_FORMAT: &str = "riviera.furnishings-1";
/// The bathroom-components catalogue file's format.
pub const BATH_FORMAT: &str = "riviera.bath-components-1";
/// The schema of the catalogue files (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/catalogues/riviera.catalogues-1.schema.json");
const FURNISHINGS_EMBEDDED: &str = include_str!("../../../schemas/catalogues/furnishings.json");
const BATH_EMBEDDED: &str = include_str!("../../../schemas/catalogues/bath-components.json");
const BATH_LAYOUTS_EMBEDDED: &str = include_str!("../../../schemas/catalogues/bath-layouts.json");
const STARTERS_EMBEDDED: &str = include_str!("../../../schemas/catalogues/starters.json");
/// The starter-catalogue file's format.
pub const STARTERS_FORMAT: &str = "riviera.starters-1";
/// The schema of the starter catalogue (MIT).
pub const STARTERS_SCHEMA: &str = include_str!("../../../schemas/catalogues/riviera.starters-1.schema.json");
/// The bathroom-layouts file's format.
pub const BATH_LAYOUTS_FORMAT: &str = "riviera.bath-layouts-1";

fn bad(msg: impl Into<String>) -> Error {
    Error::new("catalogue.bad_config", msg)
}

/// One shape operation: a cuboid, or a prism over a rounded rectangle or a bowl outline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum ShapeOp {
    Cuboid { cuboid: [[f64; 2]; 3] },
    PrismRounded { prism_rounded: RoundedSpec, z: [f64; 2] },
    PrismBowl { prism_bowl: BowlSpec, z: [f64; 2] },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RoundedSpec {
    pub centre: [f64; 2],
    pub w: f64,
    pub d: f64,
    pub r: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BowlSpec {
    pub back: f64,
    pub w: f64,
    pub depth: f64,
}

/// A shape: a named builder with numeric/bool arguments, an op list, or a builder plus
/// chained ops (`then`), or the `legs` wrapper over a base op list. Arguments are JSON
/// numbers/bools in builder-signature order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ShapeSpec {
    pub builder: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<ShapeOp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ops: Vec<ShapeOp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub base_ops: Vec<ShapeOp>,
}

/// One connector, by kind (the constructor stays compiled; the numbers are data).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConnectorSpec {
    Power {
        va: f64,
        voltage: f64,
        z: f64,
        back: f64,
    },
    Gas {
        d: f64,
        back: f64,
    },
    ThreePhase {
        kw: f64,
        back: f64,
    },
    Water {
        name: String,
        classification: String,
        x: f64,
        back: f64,
        z: f64,
        d: f64,
        fu: f64,
    },
    Waste {
        x: f64,
        y: f64,
        z: f64,
        d: f64,
        fu: f64,
    },
    Pipe {
        name: String,
        origin: [f64; 3],
        direction: [f64; 3],
        classification: String,
        d: f64,
        fu: f64,
    },
    /// A bath's own connectors (`bath_connectors(l, w)`), computed by the compiled builder.
    BathConnectors {
        args: [f64; 2],
    },
    /// A shower's own connectors (`shower_connectors(w)`), computed by the compiled builder.
    ShowerConnectors {
        args: [f64; 1],
    },
    PowerNamed {
        name: String,
        origin: [f64; 3],
        direction: [f64; 3],
        voltage: f64,
        phases: u32,
        va: f64,
    },
}

/// A furnishing item's foodservice payload (`rxd:foodservice`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FoodserviceInfo {
    pub role: String,
    #[serde(default)]
    pub duty: Option<String>,
    pub flame: bool,
    pub grease: bool,
    pub surface: f64,
    pub indirect: bool,
}

/// A light fixture's `Pset_LightFixtureTypeCommon` values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FixtureInfo {
    pub mounting: String,
    pub placing: String,
    pub watts: f64,
}

/// One furnishing catalogue item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FurnishingItem {
    /// `interiors`, `gym`, `retail`, `pools` or `foodservice`.
    pub library: String,
    pub folder: String,
    pub name: String,
    /// The mesh-object category key (snake_case, as serialised).
    pub category: String,
    pub predefined: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub uniclass: Option<String>,
    pub color: [f32; 4],
    pub description: String,
    /// Source IDs in SOURCE_REGISTER.md (space-separated; empty for judgement sizes).
    pub source: String,
    pub shape: ShapeSpec,
    #[serde(default)]
    pub connectors: Vec<ConnectorSpec>,
    #[serde(default)]
    pub params: Option<FurnishingParams>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum FurnishingParams {
    Foodservice { foodservice: FoodserviceInfo },
    Fixture { fixture: FixtureInfo },
}

/// One bathroom component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BathComponent {
    pub name: String,
    pub category: String,
    pub predefined: String,
    #[serde(default)]
    pub element_type: Option<String>,
    pub color: [f32; 4],
    pub shape: ShapeSpec,
    #[serde(default)]
    pub connectors: Vec<ConnectorSpec>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct FurnishingsFile {
    #[allow(dead_code)]
    pub format: String,
    pub items: Vec<FurnishingItem>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct BathFile {
    #[allow(dead_code)]
    pub format: String,
    pub items: Vec<BathComponent>,
    #[serde(default)]
    pub spa_props: BTreeMap<String, SpaProp>,
    #[serde(default)]
    pub special_params: BTreeMap<String, BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SpaProp {
    pub weight_kg: f64,
    pub seats: u32,
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

fn starters_validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(STARTERS_SCHEMA).expect("the published starters schema is JSON");
        jsonschema::validator_for(&schema).expect("the published starters schema compiles")
    })
}

fn check_format(v: &Value, format: &str) -> Result<()> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad(format!("the catalogue does not follow riviera.catalogues-1: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(format) {
        return Err(bad(format!("the catalogue's format is not {format}")));
    }
    Ok(())
}

/// The furnishings catalogue: the runtime `catalogues/furnishings.json` when installed
/// (correctable without recompiling), else the embedded copy.
pub fn furnishings() -> &'static [FurnishingItem] {
    static C: OnceLock<Vec<FurnishingItem>> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("catalogues/furnishings.json", FURNISHINGS_EMBEDDED).expect("the furnishings catalogue reads");
        let value: Value = serde_json::from_str(&text).expect("the furnishings catalogue parses");
        check_format(&value, FURNISHINGS_FORMAT).expect("the furnishings catalogue is valid");
        let f: FurnishingsFile = serde::Deserialize::deserialize(&value).expect("the furnishings catalogue deserialises");
        f.items
    })
}

fn bath_file() -> &'static BathFile {
    static C: OnceLock<BathFile> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("catalogues/bath-components.json", BATH_EMBEDDED).expect("the bathroom catalogue reads");
        let value: Value = serde_json::from_str(&text).expect("the bathroom catalogue parses");
        check_format(&value, BATH_FORMAT).expect("the bathroom catalogue is valid");
        serde::Deserialize::deserialize(&value).expect("the bathroom catalogue deserialises")
    })
}

/// The bathroom components catalogue.
pub fn bath_components() -> &'static [BathComponent] {
    &bath_file().items
}

/// A hot tub's filled weight (kg) and seats, by component name.
pub fn spa_prop(name: &str) -> Option<&'static SpaProp> {
    bath_file().spa_props.get(name)
}

/// A component's special type parameters (IP code, bath type, sauna-heater distances),
/// by component name.
pub fn special_params(name: &str) -> Option<&'static BTreeMap<String, Value>> {
    bath_file().special_params.get(name)
}

/// A shape-builder argument as f64 (panics on a wrong-typed catalogue entry: the file is
/// validated at load against the builder registry in the catalogue modules).
pub fn arg_f64(args: &[Value], i: usize, what: &str) -> f64 {
    args.get(i).and_then(Value::as_f64).unwrap_or_else(|| panic!("catalogue: {what} argument {i} is missing or not a number"))
}

pub fn arg_bool(args: &[Value], i: usize, what: &str) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or_else(|| panic!("catalogue: {what} argument {i} is missing or not a boolean"))
}

pub fn arg_usize(args: &[Value], i: usize, what: &str) -> usize {
    arg_f64(args, i, what) as usize
}

/// One bathroom layout template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BathTemplate {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub end: Option<String>,
    pub run: Vec<String>,
    pub grab_bars: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LockerRoomCfg {
    pub locker: [f64; 2],
    pub bench: [f64; 2],
    pub accessible_bench: [f64; 2],
    pub gang_pitch: f64,
    pub drying_zone: f64,
    pub default_aisle: f64,
    pub accessible_share: f64,
    pub accessible_bench_clearance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SaunaVents {
    pub inlet_from_wall: f64,
    pub inlet_height: f64,
    pub outlet_below_ceiling: f64,
    pub low_outlet_height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SaunaCfg {
    pub module: f64,
    pub upper_depth: f64,
    pub lower_depth: f64,
    pub walkway: f64,
    pub accessible_depth: f64,
    pub bench_top_min: f64,
    pub bench_top_max: f64,
    pub accessible_top: f64,
    pub lower_drop: f64,
    pub lower_min: f64,
    pub single_max: f64,
    pub lower_top: f64,
    pub vents: SaunaVents,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SteamRoomCfg {
    pub module: f64,
    pub accessible_depth: f64,
    pub bench_depth: f64,
    pub walkway: f64,
    pub min_ceiling_low: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SteamLayer {
    pub function: String,
    pub material: String,
    pub thickness: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SteamWallCfg {
    pub width: f64,
    pub layers: Vec<SteamLayer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CompartmentSize {
    pub width: f64,
    pub depth: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CompartmentSet {
    pub standard: CompartmentSize,
    pub ambulatory: CompartmentSize,
    pub accessible: AccessibleSize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AccessibleSize {
    pub width: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_depth: Option<f64>,
}

/// The toilet-core standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ToiletCore {
    pub partition_thickness: f64,
    pub partition_raise: f64,
    pub panel_height: f64,
    pub screen_out: f64,
    pub screen_height: f64,
    pub pitch: f64,
    pub side: f64,
    pub wc_offset_accessible: f64,
    pub door_widths: BTreeMap<String, f64>,
    pub compartments: BTreeMap<String, CompartmentSet>,
    #[serde(default)]
    pub clauses: BTreeMap<String, String>,
}

/// An interior-layout template piece placement expression (JSON value tree).
pub type SizeExpr = serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AlongSpec {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<SizeExpr>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OutSpec {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<SizeExpr>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InteriorPiece {
    pub item: String,
    pub along: AlongSpec,
    pub out: OutSpec,
    pub facing: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InteriorTemplate {
    pub id: String,
    pub title: String,
    pub pieces: Vec<InteriorPiece>,
}

/// The bathroom-layout standards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct BathLayouts {
    pub templates: Vec<BathTemplate>,
    pub locker_room: LockerRoomCfg,
    pub sauna: SaunaCfg,
    pub steam_room: SteamRoomCfg,
    pub steam_wall: SteamWallCfg,
    pub toilet_core: ToiletCore,
    #[serde(default)]
    pub interior_templates: Vec<InteriorTemplate>,
    #[serde(default)]
    pub interior_gap: f64,
    #[serde(default)]
    pub interior_reach: f64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct BathLayoutsFile {
    #[allow(dead_code)]
    pub format: String,
    pub bath_layouts: BathLayouts,
}

/// The bathroom-layout standards: the runtime `catalogues/bath-layouts.json` when installed
/// (correctable without recompiling), else the embedded copy.
pub fn bath_layouts() -> &'static BathLayouts {
    static C: OnceLock<BathLayouts> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("catalogues/bath-layouts.json", BATH_LAYOUTS_EMBEDDED).expect("the bathroom-layout standards read");
        let value: Value = serde_json::from_str(&text).expect("the bathroom-layout standards parse");
        check_format(&value, BATH_LAYOUTS_FORMAT).expect("the bathroom-layout standards are valid");
        let f: BathLayoutsFile = serde::Deserialize::deserialize(&value).expect("the bathroom-layout standards deserialise");
        f.bath_layouts
    })
}


/// One starter door/window type (values as formerly built).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StarterInsert {
    pub name: String,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub sill: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel: Option<String>,
    #[serde(default)]
    pub automatic: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_profile: Option<String>,
}

/// One starter layered type: layers as [function, material, thickness] triples.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StarterLayered {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<[Value; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thickness: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StarterRamp {
    pub name: String,
    pub max_slope: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StarterStair {
    pub name: String,
    pub max_riser: f64,
    pub min_tread: f64,
    pub min_width: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StarterRailing {
    pub name: String,
    pub height: f64,
    pub baluster: f64,
    pub baluster_spacing: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StairDefaults {
    pub max_riser: f64,
    pub min_tread: f64,
    pub min_width: f64,
    pub structural_depth: f64,
    pub landing_thickness: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RailingDefaults {
    pub height: f64,
    pub top_rail: [f64; 2],
    pub bottom_rail: [f64; 2],
    pub bottom_rail_height: f64,
    pub baluster: f64,
    pub baluster_spacing: f64,
    pub post: f64,
    pub post_space: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct InsertDefaults {
    pub width: f64,
    pub height: f64,
    pub frame_width: f64,
    pub panel_thickness: f64,
    pub frame_depth: f64,
    pub default_sill: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TypeDefaults {
    pub stair: StairDefaults,
    pub railing: RailingDefaults,
    pub door: InsertDefaults,
    pub window: InsertDefaults,
}

/// The starter type catalogue.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Starters {
    pub doors: Vec<StarterInsert>,
    pub windows: Vec<StarterInsert>,
    pub roofs: Vec<StarterLayered>,
    pub floors: Vec<StarterLayered>,
    pub ceilings: Vec<StarterLayered>,
    pub walls: Vec<StarterLayered>,
    pub ramps: Vec<StarterRamp>,
    #[serde(rename = "stairs_starter")]
    pub stairs: Vec<StarterStair>,
    #[serde(rename = "railings_starter")]
    pub railings: Vec<StarterRailing>,
    pub type_defaults: TypeDefaults,
}

#[derive(Debug, Deserialize)]
pub(crate) struct StartersFile {
    #[allow(dead_code)]
    pub format: String,
    #[serde(flatten)]
    pub starters: Starters,
}

/// The starter catalogue: the runtime `catalogues/starters.json` when installed (correctable
/// without recompiling), else the embedded copy.
pub fn starters() -> &'static Starters {
    static C: OnceLock<Starters> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("catalogues/starters.json", STARTERS_EMBEDDED).expect("the starter catalogue reads");
        let value: Value = serde_json::from_str(&text).expect("the starter catalogue parses");
        let errors: Vec<String> = starters_validator().iter_errors(&value).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
        if !errors.is_empty() {
            panic!("the starter catalogue does not follow {STARTERS_FORMAT}: {}", errors.join("; "));
        }
        if value.get("format").and_then(Value::as_str) != Some(STARTERS_FORMAT) {
            panic!("the starter catalogue's format is not {STARTERS_FORMAT}");
        }
        let f: StartersFile = serde::Deserialize::deserialize(&value).expect("the starter catalogue deserialises");
        f.starters
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogues_match_the_former_counts() {
        assert_eq!(furnishings().len(), 113);
        assert_eq!(bath_components().len(), 48);
        assert_eq!(spa_prop("Hot tub, 2.0 × 2.0 m").map(|s| s.weight_kg), Some(1800.0));
        assert!(furnishings().iter().any(|i| i.name == "Bed, queen 60 × 80 in"));
        assert!(bath_components().iter().any(|c| c.name == "WC, close-coupled"));
    }
}
