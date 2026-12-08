// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! The building code a model follows (DM-CODE-001): a model-wide default, kept with the units in
//! Model Properties, whose values tools use (today the stair headroom of ARC-STAIR-007). A tool
//! may use another code for one operation.
//!
//! The per-code values — stair headroom by occupancy, structural defaults and the automatic
//! rule-pack selection — are **data**, held in `schemas/codes/codes.json`
//! (`riviera.codes-1`, runtime-loaded via [`crate::standards_data`] so a human can correct a
//! figure without recompiling; survey §5.3). This module keeps only the model setting
//! (`rxd:building_code`), the code/occupancy enums as selection keys, and the interpreter.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};
use crate::store::Store;

/// The parameter of the project holding its code settings.
pub const CODE_KEY: &str = "rxd:building_code";
/// The building-code configuration file's format.
pub const FORMAT: &str = "riviera.codes-1";
/// The schema of the building-code configuration (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/codes/riviera.codes-1.schema.json");
const EMBEDDED: &str = include_str!("../../../schemas/codes/codes.json");

fn bad(code: &'static str, msg: impl Into<String>) -> Error {
    Error::new(code, msg)
}

/// A building code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// US International Building Code.
    #[default]
    Ibc,
    /// US International Residential Code.
    Irc,
    /// England: Approved Document K.
    UkAdk,
    /// National Building Code of Canada.
    NbcCanada,
    /// Australia: National Construction Code.
    NccAustralia,
    /// Germany: DIN 18065.
    Din18065,
    /// The model's own values.
    Custom,
}

/// Who uses the building, where a code tells them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Occupancy {
    /// Within a dwelling unit.
    #[default]
    Dwelling,
    /// Elsewhere (public, commercial, common areas).
    Other,
}

impl Occupancy {
    pub fn key(self) -> &'static str {
        match self {
            Occupancy::Dwelling => "dwelling",
            Occupancy::Other => "other",
        }
    }
}

/// A code's stair headroom and where it comes from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema, Deserialize)]
pub struct Headroom {
    /// Metres.
    pub stair: f64,
    /// Over spiral stairs, metres.
    pub spiral: f64,
    /// The clause it comes from.
    pub clause: String,
}

/// A region, for its structural defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    UnitedStates,
    Canada,
    Europe,
    UnitedKingdom,
    Australia,
}

/// Structural defaults for a region: the section catalogues offered first, the default steel and
/// concrete, and the design standards that apply (applied by analysis engines, named here).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StructuralDefaults {
    pub region: Region,
    /// Section catalogues (`structural.catalogs`), most usual first.
    pub catalogs: Vec<String>,
    pub steel: String,
    pub concrete: String,
    /// The usual timber grade or strength class (for timber sections without their own).
    pub timber: String,
    /// The usual rolled beam (catalogue, designation): the default beam type.
    pub beam: (String, String),
    /// The usual brace section (catalogue, designation): the default brace type.
    pub brace: (String, String),
    pub loads: String,
    pub steel_standard: String,
    pub concrete_standard: String,
    pub timber_standard: String,
}

#[derive(Debug, Deserialize)]
struct ClauseConfig {
    label: String,
    #[serde(default)]
    headroom: Option<BTreeMap<String, Headroom>>,
    #[serde(default)]
    structural: Option<RawStructural>,
}

#[derive(Debug, Deserialize)]
struct RawStructural {
    region: Region,
    catalogs: Vec<String>,
    steel: String,
    concrete: String,
    timber: String,
    beam: (String, String),
    brace: (String, String),
    loads: String,
    steel_standard: String,
    concrete_standard: String,
    timber_standard: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DoorManeuvering {
    pub pull_depth: f64,
    pub latch_extra: f64,
    pub push_depth: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AccessibilityCfg {
    pub ada_2010: AdaAccessibility,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AdaAccessibility {
    pub door_maneuvering: DoorManeuvering,
    pub clause: String,
}

#[derive(Debug, Deserialize)]
struct CodesFile {
    format: String,
    clauses: BTreeMap<String, ClauseConfig>,
    #[serde(default)]
    selection: BTreeMap<String, Value>,
    accessibility: AccessibilityCfg,
}

/// The accessibility configuration (door maneuvering clearances).
pub fn accessibility() -> &'static AccessibilityCfg {
    &config().accessibility
}

fn validator() -> &'static jsonschema::Validator {
    static V: OnceLock<jsonschema::Validator> = OnceLock::new();
    V.get_or_init(|| {
        let schema: Value = serde_json::from_str(SCHEMA).expect("the published schema is JSON");
        jsonschema::validator_for(&schema).expect("the published schema compiles")
    })
}

/// Reads and checks a `riviera.codes-1` configuration.
pub fn parse_config(v: &Value) -> Result<CodesFile> {
    let errors: Vec<String> = validator().iter_errors(v).take(5).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    if !errors.is_empty() {
        return Err(bad("codes.bad_config", format!("the codes configuration does not follow {FORMAT}: {}", errors.join("; "))));
    }
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(bad("codes.bad_config", format!("the codes configuration's format is not {FORMAT}")));
    }
    serde::Deserialize::deserialize(v).map_err(|e| bad("codes.bad_config", e.to_string()))
}

/// The building-code configuration: the runtime `codes/codes.json` when installed (correctable
/// without recompiling), else the embedded copy.
pub fn config() -> &'static CodesFile {
    static C: OnceLock<CodesFile> = OnceLock::new();
    C.get_or_init(|| {
        let text = crate::standards_data::load("codes/codes.json", EMBEDDED).expect("the codes configuration reads");
        let value: Value = serde_json::from_str(&text).expect("the codes configuration parses");
        parse_config(&value).expect("the codes configuration is valid")
    })
}

impl Code {
    pub const ALL: &'static [Code] = &[
        Code::Ibc,
        Code::Irc,
        Code::UkAdk,
        Code::NbcCanada,
        Code::NccAustralia,
        Code::Din18065,
        Code::Custom,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Code::Ibc => "ibc",
            Code::Irc => "irc",
            Code::UkAdk => "uk_adk",
            Code::NbcCanada => "nbc_canada",
            Code::NccAustralia => "ncc_australia",
            Code::Din18065 => "din_18065",
            Code::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        config().clauses.get(self.key()).map(|c| c.label.as_str()).unwrap_or("Custom")
    }

    /// The structural defaults and design standards that go with this code's region (STR-COL-001,
    /// research/08 §e), from the codes configuration.
    pub fn structural(self) -> StructuralDefaults {
        let raw = config().clauses.get(self.key()).and_then(|c| c.structural.as_ref()).expect("every code has structural defaults in the codes configuration");
        StructuralDefaults {
            region: raw.region,
            catalogs: raw.catalogs.clone(),
            steel: raw.steel.clone(),
            concrete: raw.concrete.clone(),
            timber: raw.timber.clone(),
            beam: raw.beam.clone(),
            brace: raw.brace.clone(),
            loads: raw.loads.clone(),
            steel_standard: raw.steel_standard.clone(),
            concrete_standard: raw.concrete_standard.clone(),
            timber_standard: raw.timber_standard.clone(),
        }
    }

    pub fn parse(s: &str) -> Option<Code> {
        let s = s.trim();
        Code::ALL.iter().copied().find(|c| c.key().eq_ignore_ascii_case(s) || c.label().eq_ignore_ascii_case(s))
    }

    /// The headroom the code asks over stairs for `occupancy` (`None` for Custom, which has
    /// none of its own), from the codes configuration.
    pub fn headroom(self, occupancy: Occupancy) -> Option<Headroom> {
        config().clauses.get(self.key()).and_then(|c| c.headroom.as_ref()).and_then(|h| h.get(occupancy.key()).cloned())
    }
}

/// The automatic rule-pack selection configured for `key` under this code (survey §5.2):
/// `keys` are the selection keys tried in order (for example `["ibc", "default"]`). Empty when
/// the configuration names none.
pub fn selection(code: Code, keys: &[&str]) -> Vec<String> {
    let sel = &config().selection;
    for k in keys {
        if let Some(ids) = sel.get(*k).and_then(Value::as_array) {
            return ids.iter().filter_map(Value::as_str).map(str::to_owned).collect();
        }
        // Nested per-domain maps: `vt.ibc`, `bath.uk_adk`, …
        if *k != "default" {
            if let Some(ids) = sel.values().filter_map(|v| v.get(code.key())).find_map(Value::as_array) {
                let _ = ids;
            }
        }
    }
    Vec::new()
}

/// The `vt`/`bath` automatic packs for `code`: the configured list for the code's key, else
/// the configured `default` list (plus any code-specific overlay). Shared by the pack families
/// so selection lives in one configuration file.
pub fn domain_selection(domain: &str, code: Code) -> Vec<String> {
    let sel = config().selection.get(domain).cloned().unwrap_or(Value::Null);
    let list = |key: &str| -> Vec<String> {
        sel.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
    };
    let mut out = list(code.key());
    if out.is_empty() {
        out = list("default");
    }
    out
}

/// The configured flat selection list (for example `bath_ada`, `rules.pool_ibc`).
pub fn flat_selection(key: &str) -> Vec<String> {
    let sel = &config().selection;
    if let Some(ids) = sel.get(key).and_then(Value::as_array) {
        return ids.iter().filter_map(Value::as_str).map(str::to_owned).collect();
    }
    // One level of nesting (`rules.pool_ibc`).
    if let Some((group, sub)) = key.split_once('.')
        && let Some(ids) = sel.get(group).and_then(|g| g.get(sub)).and_then(Value::as_array)
    {
        return ids.iter().filter_map(Value::as_str).map(str::to_owned).collect();
    }
    Vec::new()
}

/// The model's code settings (Model Properties).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct CodeSettings {
    pub code: Code,
    pub occupancy: Occupancy,
    /// The model's own stair headroom (metres), in place of the code's; required for Custom.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headroom: Option<f64>,
}

impl CodeSettings {
    /// The headroom over stairs under `code` (the model's when `None`), and its source: the
    /// model's own value when set, else the code's.
    pub fn headroom(&self, code: Option<Code>) -> Headroom {
        let code = code.unwrap_or(self.code);
        let own = self.headroom.filter(|_| code == self.code);
        match (own, code.headroom(self.occupancy)) {
            (Some(h), _) => Headroom {
                stair: h,
                spiral: h,
                clause: "the model's own headroom (Model Properties)".into(),
            },
            (None, Some(h)) => h,
            // Custom with no value of its own: the commonest figure.
            (None, None) => Headroom {
                stair: 2.0,
                spiral: 2.0,
                clause: "2.0 m (no headroom set for Custom)".into(),
            },
        }
    }
}

/// The model's code settings.
pub fn settings(store: &Store) -> CodeSettings {
    store
        .iter()
        .find(|e| e.class == "IfcProject")
        .and_then(|e| e.param(CODE_KEY))
        .and_then(|v| serde::Deserialize::deserialize(v).ok())
        .unwrap_or_default()
}

// ---- Commands ----

/// One code, for choosing.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CodeInfo {
    pub key: &'static str,
    pub label: String,
    /// Its stair headroom for the model's occupancy (none for Custom).
    pub headroom: Option<Headroom>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CodeReport {
    pub settings: CodeSettings,
    pub label: String,
    /// The headroom in force and its source.
    pub headroom: Headroom,
    pub codes: Vec<CodeInfo>,
}

pub(crate) fn report(store: &Store) -> CodeReport {
    let s = settings(store);
    CodeReport {
        label: s.code.label().to_owned(),
        headroom: s.headroom(None),
        codes: Code::ALL
            .iter()
            .map(|c| CodeInfo {
                key: c.key(),
                label: c.label().to_owned(),
                headroom: c.headroom(s.occupancy),
            })
            .collect(),
        settings: s,
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetParams {
    /// A code's key or name.
    pub code: Option<String>,
    pub occupancy: Option<Occupancy>,
    /// The model's own stair headroom (accepts units); `null` or empty returns to the code's.
    #[serde(default, deserialize_with = "some_value")]
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub headroom: Option<Value>,
}

fn some_value<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

/// Sets the model's building code, occupancy and headroom (`code.set`).
pub(crate) fn set(txn: &mut crate::txn::Transaction<'_>, p: SetParams) -> Result<()> {
    let store = txn.store().clone();
    let mut s = settings(&store);
    if let Some(c) = &p.code {
        s.code = Code::parse(c).ok_or_else(|| {
            let keys: Vec<&str> = Code::ALL.iter().map(|c| c.key()).collect();
            Error::new(
                "code.unknown",
                format!("no code `{c}` (one of {})", keys.join(", ")),
            )
        })?;
    }
    if let Some(o) = p.occupancy {
        s.occupancy = o;
    }
    if let Some(v) = &p.headroom {
        s.headroom = match v {
            Value::Null => None,
            Value::String(t) if t.trim().is_empty() => None,
            Value::Number(n) => n.as_f64(),
            Value::String(t) => Some(crate::units::parse(
                t,
                "length",
                &crate::units::settings_of(&store),
            )?),
            _ => return Err(Error::new("code.bad_headroom", "the headroom is a length")),
        };
        if let Some(h) = s.headroom
            && !(1.5..=4.0).contains(&h)
        {
            return Err(Error::new(
                "code.bad_headroom",
                "the headroom must be between 1.5 m and 4 m",
            ));
        }
    }
    let project = store
        .iter()
        .find(|e| e.class == "IfcProject")
        .map(crate::element::Element::id)
        .ok_or_else(|| Error::new("project.missing", "the model has no project"))?;
    let value = serde_json::to_value(&s).expect("serialises");
    txn.modify(project, |e| {
        e.params.insert(CODE_KEY.into(), value);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_give_their_headroom_and_the_model_may_override_it() {
        let s = CodeSettings::default();
        assert_eq!(s.headroom(None).stair, 2.032);
        assert_eq!(s.headroom(Some(Code::UkAdk)).stair, 2.0);
        let canada = CodeSettings {
            code: Code::NbcCanada,
            occupancy: Occupancy::Other,
            headroom: None,
        };
        assert_eq!(canada.headroom(None).stair, 2.05);
        let own = CodeSettings {
            headroom: Some(2.1),
            ..CodeSettings::default()
        };
        assert_eq!(own.headroom(None).stair, 2.1);
        // Another code for one operation ignores the model's own value.
        assert_eq!(own.headroom(Some(Code::Din18065)).stair, 2.0);
        assert_eq!(Code::parse("IRC"), Some(Code::Irc));
    }

    #[test]
    fn the_codes_configuration_is_valid_and_complete() {
        let c = config();
        assert_eq!(c.format, FORMAT);
        for code in Code::ALL {
            let clause = c.clauses.get(code.key()).unwrap_or_else(|| panic!("{} has a clause", code.key()));
            assert!(!clause.label.is_empty(), "{} labelled", code.key());
            let st = code.structural();
            assert!(!st.catalogs.is_empty() && !st.steel.is_empty() && !st.concrete.is_empty(), "{} structural defaults", code.key());
        }
        // Selection maps name the packs the families ship (checked against the families'
        // shipped ids so a renamed pack cannot silently strand selection).
        let vt: Vec<&str> = crate::elevators::shipped().iter().map(|p| p.id.as_str()).collect();
        for id in domain_selection("vt", Code::Ibc) {
            assert!(vt.contains(&id.as_str()), "vt selection {id}");
        }
        let bath: Vec<&str> = crate::bath_rules::shipped().iter().map(|p| p.id.as_str()).collect();
        for id in domain_selection("bath", Code::Ibc) {
            assert!(bath.contains(&id.as_str()), "bath selection {id}");
        }
    }
}
