// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Fire code basis (`PARAMETRIC_MEP.md` §3.1): the sprinkler code a model is designed to, as a
//! model setting, and the code packs that hold each code's values.
//!
//! - **Packs** are runtime JSON (`schemas/fire/packs/*.json`, `riviera.fire-codes-1`, MIT
//!   schema), correctable without recompiling like the other rule packs
//!   ([`crate::standards_data`]). Each holds its standard, editions, optional layer over a base
//!   pack, the countries it applies in, codes that adopt it (aliases), and its hazard classes in
//!   its own terms: for each, a coverage model (maximum area per head, spacing and wall distance;
//!   a radius; or the head's listing) and its hydraulic design. Every row carries its clause,
//!   source and confidence ([V] verified in an authority's restatement, [S] secondary sources
//!   agree, [U] unconfirmed or disputed; values come from research note 24 and await expert
//!   review, E-144).
//! - **Project packs** (`fire_code.import_pack`) are kept with the model and replace a shipped
//!   pack of the same id, for an authority having jurisdiction's own values.
//! - **The basis** (`fire_code.set_basis`) is one pack, an edition and a model-wide default
//!   hazard class. There is no silent default: sprinkler grids and their checks do not run on an
//!   unset basis, and the error offers the packs that match the model's location.
//! - **Hazard classes per space** (`fire_code.set_hazard`): a room or MEP space may set its own,
//!   in the basis's terms. Changing the basis never maps classes: a space whose class the new
//!   code does not have is flagged on the suggestions banner, with the new code's classes as
//!   remedies.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::element::Element;
use crate::error::{Error, Result};
use crate::id::{ElementId, ElementRef};
use crate::store::Store;
use crate::txn::Transaction;

pub const FORMAT: &str = "riviera.fire-codes-1";
/// The pack schema (MIT).
pub const SCHEMA: &str = include_str!("../../../schemas/fire/riviera.fire-codes-1.schema.json");
pub const BASIS_KEY: &str = "rxd:fire_code_basis";
pub const PACKS_KEY: &str = "rxd:fire_code_packs";
pub const HAZARD_KEY: &str = "rxd:fire_hazard";

const SHIPPED: &[(&str, &str)] = &[
    ("nfpa13", include_str!("../../../schemas/fire/packs/nfpa13.json")),
    ("nfpa13r", include_str!("../../../schemas/fire/packs/nfpa13r.json")),
    ("nfpa13d", include_str!("../../../schemas/fire/packs/nfpa13d.json")),
    ("en12845", include_str!("../../../schemas/fire/packs/en12845.json")),
    ("en12845_lpc", include_str!("../../../schemas/fire/packs/en12845_lpc.json")),
    ("bs9251", include_str!("../../../schemas/fire/packs/bs9251.json")),
    ("as2118_1", include_str!("../../../schemas/fire/packs/as2118_1.json")),
    ("is15105", include_str!("../../../schemas/fire/packs/is15105.json")),
    ("gb50084", include_str!("../../../schemas/fire/packs/gb50084.json")),
    ("jp_fsa", include_str!("../../../schemas/fire/packs/jp_fsa.json")),
];

fn bad(code: &'static str, msg: impl Into<String>) -> Error {
    Error::new(code, msg)
}

/// How sure a value is (research note 24's marks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Confidence {
    /// Verified in an authority's restatement.
    V,
    /// Secondary sources agree.
    S,
    /// Unconfirmed or disputed.
    U,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    /// Maximum area per head, spacing and wall distance (most codes).
    AreaSpacing,
    /// Every point within a radius of a head (Japan).
    Radius,
    /// The head's listing: its type's coverage area (residential heads).
    Listing,
}

/// A hazard class's coverage rules for standard heads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub model: Model,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_area: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_spacing: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_wall: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_wall: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_spacing: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    pub clause: String,
    pub source: String,
    pub confidence: Confidence,
}

/// A hazard class's hydraulic design.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hydraulic {
    /// mm/min (L/min·m²).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<f64>,
    /// Area of operation, m².
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<f64>,
    /// Bar, at any head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_pressure: Option<f64>,
    /// Minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_heads: Option<u32>,
    /// L/min a head.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_flow: Option<f64>,
    pub clause: String,
    pub source: String,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hazard {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub examples: String,
    pub coverage: Coverage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hydraulic: Option<Hydraulic>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Alias {
    pub id: String,
    pub title: String,
    pub jurisdiction: Vec<String>,
}

/// One code basis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub format: String,
    pub id: String,
    pub title: String,
    pub standard: String,
    pub editions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    pub jurisdiction: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<Alias>,
    /// Empty in a layer that keeps its base's classes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hazards: Vec<Hazard>,
}

impl Pack {
    pub fn hazard(&self, id: &str) -> Option<&Hazard> {
        self.hazards.iter().find(|h| h.id == id)
    }
}

/// Validates a pack's text.
pub fn parse(v: &Value) -> Result<Pack> {
    let p: Pack = serde_json::from_value(v.clone()).map_err(|e| bad("fire_code.bad_pack", e.to_string()))?;
    if p.format != FORMAT {
        return Err(bad("fire_code.bad_pack", format!("the format is {FORMAT}, not {}", p.format)));
    }
    if p.id.is_empty() || !p.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err(bad("fire_code.bad_pack", format!("the id {:?} is lowercase letters, digits and _", p.id)));
    }
    if p.editions.is_empty() {
        return Err(bad("fire_code.bad_pack", format!("{}: give at least one edition", p.id)));
    }
    if p.hazards.is_empty() && p.base.is_none() {
        return Err(bad("fire_code.bad_pack", format!("{}: give its hazard classes, or a base pack whose classes it keeps", p.id)));
    }
    for h in &p.hazards {
        let c = &h.coverage;
        let positive = [c.max_area, c.max_spacing, c.max_wall, c.min_wall, c.min_spacing, c.radius].into_iter().flatten().all(|v| v.is_finite() && v > 0.0);
        if !positive {
            return Err(bad("fire_code.bad_pack", format!("{} {}: limits are above zero", p.id, h.id)));
        }
        let complete = match c.model {
            Model::AreaSpacing => c.max_area.is_some() || c.max_spacing.is_some(),
            Model::Radius => c.radius.is_some(),
            Model::Listing => true,
        };
        if !complete {
            return Err(bad("fire_code.bad_pack", format!("{} {}: an area-and-spacing class needs a maximum area or spacing; a radius class its radius", p.id, h.id)));
        }
    }
    Ok(p)
}

/// The packs that ship with Riviera (runtime files when an installed `rules/fire/` tree exists).
pub fn shipped() -> &'static [Pack] {
    static P: OnceLock<Vec<Pack>> = OnceLock::new();
    P.get_or_init(|| crate::standards_data::shipped_packs("fire", SHIPPED, parse).expect("shipped fire code packs are valid"))
}

fn project(store: &Store) -> Option<&Element> {
    store.iter().find(|e| e.class == "IfcProject")
}

fn project_packs(store: &Store) -> Vec<Pack> {
    project(store).and_then(|p| p.param(PACKS_KEY)).and_then(Value::as_array).map(|a| a.iter().filter_map(|v| parse(v).ok()).collect()).unwrap_or_default()
}

/// Every pack the model can use: the shipped ones, each replaced by a project pack of the same
/// id, then the project's own; layers given their base's classes.
pub fn packs(store: &Store) -> Vec<Pack> {
    let own = project_packs(store);
    let mut out: Vec<Pack> = shipped().iter().map(|p| own.iter().find(|o| o.id == p.id).unwrap_or(p).clone()).collect();
    out.extend(own.into_iter().filter(|o| !shipped().iter().any(|p| p.id == o.id)));
    let bases: BTreeMap<String, Vec<Hazard>> = out.iter().map(|p| (p.id.clone(), p.hazards.clone())).collect();
    for p in &mut out {
        if p.hazards.is_empty()
            && let Some(b) = p.base.as_ref().and_then(|b| bases.get(b))
        {
            p.hazards = b.clone();
        }
    }
    out
}

/// The pack `id` names, directly or as a code that adopts it.
pub fn find(store: &Store, id: &str) -> Option<Pack> {
    let all = packs(store);
    all.iter().find(|p| p.id == id).or_else(|| all.iter().find(|p| p.aliases.iter().any(|a| a.id == id))).cloned()
}

/// The countries the model is in, as far as it says: its building code's, and its weather
/// station's.
pub fn countries(store: &Store) -> Vec<String> {
    use crate::codes::Code;
    let mut out = Vec::new();
    let c = match crate::codes::settings(store).code {
        Code::Ibc | Code::Irc => Some("US"),
        Code::UkAdk => Some("GB"),
        Code::NbcCanada => Some("CA"),
        Code::NccAustralia => Some("AU"),
        Code::Din18065 => Some("DE"),
        Code::Custom => None,
    };
    out.extend(c.map(str::to_owned));
    if let Some(s) = crate::location::get(store).weather.station
        && s.country.len() == 2
    {
        let cc = s.country.to_uppercase();
        if !out.contains(&cc) {
            out.push(cc);
        }
    }
    out
}

fn applies(p: &Pack, countries: &[String]) -> bool {
    let eu = ["AT", "BE", "CH", "CZ", "DE", "DK", "ES", "FI", "FR", "IE", "IT", "NL", "NO", "PL", "PT", "SE"];
    countries.iter().any(|c| p.jurisdiction.contains(c) || p.aliases.iter().any(|a| a.jurisdiction.contains(c)) || (p.jurisdiction.iter().any(|j| j == "EU") && eu.contains(&c.as_str())))
}

/// The model's basis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Basis {
    pub pack: String,
    /// Its edition (the pack's newest when none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    /// The hazard class of spaces that set none.
    pub default_hazard: String,
}

pub fn basis(store: &Store) -> Option<Basis> {
    project(store).and_then(|p| p.param(BASIS_KEY)).and_then(|v| serde_json::from_value(v.clone()).ok())
}

/// A space's own hazard class.
pub fn space_hazard(e: &Element) -> Option<String> {
    e.param(HAZARD_KEY).and_then(Value::as_str).map(str::to_owned)
}

/// The basis's pack and a hazard class: `hazard`, else the space's, else the default. Errors
/// when no basis is set (listing the packs that match the model's location) or the class is not
/// the basis's.
pub fn resolve(store: &Store, hazard: Option<&str>, space: Option<ElementId>) -> Result<(Pack, Hazard)> {
    let Some(b) = basis(store) else {
        let cs = countries(store);
        let matching: Vec<String> = packs(store).iter().filter(|p| applies(p, &cs)).map(|p| format!("{} ({})", p.standard, p.id)).collect();
        let offer = if matching.is_empty() { "choose one of fire_code.packs".to_owned() } else { format!("for this model's location: {}", matching.join(", ")) };
        return Err(bad("fire_code.no_basis", format!("choose the model's fire code basis first (fire_code.set_basis); {offer}")));
    };
    let pack = find(store, &b.pack).ok_or_else(|| bad("fire_code.no_pack", format!("the basis's pack {} is not available", b.pack)))?;
    let own = space.and_then(|s| store.get(s)).and_then(space_hazard);
    let id = hazard.map(str::to_owned).or(own).unwrap_or(b.default_hazard.clone());
    let h = pack.hazard(&id).cloned().ok_or_else(|| bad("fire_code.no_hazard", format!("{} has no hazard class {id}; its classes: {}", pack.standard, pack.hazards.iter().map(|h| h.id.as_str()).collect::<Vec<_>>().join(", "))))?;
    Ok((pack, h))
}

// ---- Commands ----

#[derive(Debug, Serialize, JsonSchema)]
pub struct PackInfo {
    pub id: String,
    pub title: String,
    pub standard: String,
    pub editions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    pub jurisdiction: Vec<String>,
    /// Codes that adopt it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<Alias>,
    /// Its hazard classes: id and name.
    pub hazards: Vec<[String; 2]>,
    /// It applies where the model is.
    pub suggested: bool,
    /// Kept with the model.
    pub project: bool,
}

/// `fire_code.packs`.
pub(crate) fn list(store: &Store, _: Option<Value>) -> Result<Vec<PackInfo>> {
    let cs = countries(store);
    let own: Vec<String> = project_packs(store).into_iter().map(|p| p.id).collect();
    Ok(packs(store)
        .into_iter()
        .map(|p| PackInfo {
            suggested: applies(&p, &cs),
            project: own.contains(&p.id),
            hazards: p.hazards.iter().map(|h| [h.id.clone(), h.name.clone()]).collect(),
            id: p.id,
            title: p.title,
            standard: p.standard,
            editions: p.editions,
            layer: p.layer,
            jurisdiction: p.jurisdiction,
            aliases: p.aliases,
        })
        .collect())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackParams {
    /// A pack's id, or a code that adopts one.
    pub id: String,
}

/// `fire_code.pack`.
pub(crate) fn pack(store: &Store, p: PackParams) -> Result<Pack> {
    find(store, &p.id).ok_or_else(|| bad("fire_code.no_pack", format!("no fire code pack {}", p.id)))
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct BasisReport {
    /// None: not chosen yet.
    pub basis: Option<Basis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    /// The packs that apply where the model is.
    pub suggested: Vec<String>,
}

/// `fire_code.basis`.
pub(crate) fn get_basis(store: &Store, _: Option<Value>) -> Result<BasisReport> {
    let b = basis(store);
    let p = b.as_ref().and_then(|b| find(store, &b.pack));
    let cs = countries(store);
    Ok(BasisReport {
        title: p.as_ref().map(|p| p.title.clone()),
        edition: b.as_ref().and_then(|b| b.edition.clone()).or_else(|| p.as_ref().and_then(|p| p.editions.first().cloned())),
        basis: b,
        suggested: packs(store).into_iter().filter(|p| applies(p, &cs)).map(|p| p.id).collect(),
    })
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetBasisParams {
    /// A pack's id, or a code that adopts one (stored as the pack it resolves to).
    pub pack: String,
    pub edition: Option<String>,
    /// The hazard class of spaces that set none, in the pack's terms.
    pub default_hazard: String,
}

fn project_id(store: &Store) -> Result<ElementId> {
    project(store).map(|e| e.id()).ok_or_else(|| bad("project.missing", "the model has no project"))
}

/// `fire_code.set_basis`.
pub(crate) fn set_basis(txn: &mut Transaction<'_>, p: SetBasisParams) -> Result<BasisReport> {
    let store = txn.store().clone();
    let pack = find(&store, &p.pack).ok_or_else(|| bad("fire_code.no_pack", format!("no fire code pack {}", p.pack)))?;
    if let Some(e) = &p.edition
        && !pack.editions.contains(e)
    {
        return Err(bad("fire_code.no_edition", format!("{} has editions {}", pack.standard, pack.editions.join(", "))));
    }
    if pack.hazard(&p.default_hazard).is_none() {
        return Err(bad("fire_code.no_hazard", format!("{} has no hazard class {}; its classes: {}", pack.standard, p.default_hazard, pack.hazards.iter().map(|h| h.id.as_str()).collect::<Vec<_>>().join(", "))));
    }
    let b = Basis { pack: pack.id.clone(), edition: p.edition, default_hazard: p.default_hazard };
    let v = serde_json::to_value(&b).expect("serialises");
    txn.modify(project_id(&store)?, |e| {
        e.params.insert(BASIS_KEY.into(), v);
    })?;
    get_basis(txn.store(), None)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetHazardParams {
    /// Rooms or MEP spaces.
    pub space_ids: Vec<ElementRef>,
    /// A class of the basis; null: the model's default.
    pub hazard: Option<String>,
}

/// `fire_code.set_hazard`.
pub(crate) fn set_hazard(txn: &mut Transaction<'_>, p: SetHazardParams) -> Result<()> {
    let store = txn.store().clone();
    if let Some(h) = &p.hazard {
        let b = basis(&store).ok_or_else(|| bad("fire_code.no_basis", "choose the model's fire code basis first (fire_code.set_basis)"))?;
        let pack = find(&store, &b.pack).ok_or_else(|| bad("fire_code.no_pack", "the basis's pack is not available"))?;
        if pack.hazard(h).is_none() {
            return Err(bad("fire_code.no_hazard", format!("{} has no hazard class {h}", pack.standard)));
        }
    }
    for r in &p.space_ids {
        let id = store.resolve(r).ok_or_else(|| bad("element.not_found", format!("no element {r:?}")))?;
        let e = store.get(id).expect("resolved");
        if e.class != "IfcSpace" {
            return Err(bad("fire_code.not_space", format!("element {id} is not a room or space")));
        }
        let v = p.hazard.clone();
        txn.modify(id, |e| match &v {
            Some(h) => {
                e.params.insert(HAZARD_KEY.into(), Value::from(h.clone()));
            }
            None => {
                e.params.remove(HAZARD_KEY);
            }
        })?;
    }
    Ok(())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportParams {
    /// A `riviera.fire-codes-1` JSON file.
    #[schemars(extend("x-riviera-file" = "read"))]
    pub path: String,
}

/// `fire_code.import_pack`: keeps a pack with the model, replacing one of the same id.
pub(crate) fn import_pack(txn: &mut Transaction<'_>, p: ImportParams) -> Result<String> {
    let text = std::fs::read_to_string(&p.path).map_err(|e| bad("fire_code.read", format!("{}: {e}", p.path)))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| bad("fire_code.bad_pack", format!("{}: {e}", p.path)))?;
    let pack = parse(&v)?;
    let store = txn.store().clone();
    let mut own: Vec<Value> = project(&store).and_then(|e| e.param(PACKS_KEY)).and_then(Value::as_array).cloned().unwrap_or_default();
    own.retain(|o| o.get("id").and_then(Value::as_str) != Some(pack.id.as_str()));
    own.push(v);
    txn.modify(project_id(&store)?, |e| {
        e.params.insert(PACKS_KEY.into(), Value::Array(own));
    })?;
    Ok(pack.id)
}

/// `fire_code.remove_pack`: drops a pack kept with the model (a shipped one of the same id
/// returns).
pub(crate) fn remove_pack(txn: &mut Transaction<'_>, p: PackParams) -> Result<()> {
    let store = txn.store().clone();
    let mut own: Vec<Value> = project(&store).and_then(|e| e.param(PACKS_KEY)).and_then(Value::as_array).cloned().unwrap_or_default();
    let n = own.len();
    own.retain(|o| o.get("id").and_then(Value::as_str) != Some(p.id.as_str()));
    if own.len() == n {
        return Err(bad("fire_code.no_pack", format!("the model keeps no pack {}", p.id)));
    }
    txn.modify(project_id(&store)?, |e| {
        if own.is_empty() {
            e.params.remove(PACKS_KEY);
        } else {
            e.params.insert(PACKS_KEY.into(), Value::Array(own));
        }
    })
}

// ---- Suggestions ----

/// Spaces whose hazard class the basis does not have (after a change of basis): a model error,
/// the basis's classes as remedies.
pub fn suggestions(store: &Store) -> Vec<crate::suggestions::Suggestion> {
    use crate::suggestions::{Remedy, Severity, Suggestion};
    let Some(b) = basis(store) else { return Vec::new() };
    let Some(pack) = find(store, &b.pack) else { return Vec::new() };
    store
        .iter()
        .filter_map(|e| {
            let h = space_hazard(e)?;
            if pack.hazard(&h).is_some() {
                return None;
            }
            let name = e.name.clone().unwrap_or_else(|| format!("Space {}", e.id().0));
            Some(Suggestion {
                id: format!("fire.hazard:{}", e.guid()),
                severity: Severity::ModelError,
                title: format!("{name}: hazard class {h} is not in {}", pack.standard),
                detail: format!("{name} is set to hazard class {h}, which {} ({}) does not have. Classes are never mapped between codes: choose one of its classes.", pack.standard, pack.title),
                element_ids: vec![e.id()],
                magnitude: 1.0,
                remedies: pack.hazards.iter().map(|z| Remedy { id: format!("hazard:{}", z.id), label: z.name.clone(), effect: if z.examples.is_empty() { format!("Use {}'s {}.", pack.standard, z.name) } else { format!("For example: {}.", z.examples) } }).collect(),
                dismissed: false,
            })
        })
        .collect()
}

pub(crate) fn apply_remedy(txn: &mut Transaction<'_>, s: &crate::suggestions::Suggestion, remedy: &str) -> Result<String> {
    let h = remedy.strip_prefix("hazard:").ok_or_else(|| bad("suggestion.no_remedy", format!("bad remedy {remedy}")))?;
    let id = *s.element_ids.first().ok_or_else(|| bad("suggestion.no_remedy", "no space"))?;
    set_hazard(txn, SetHazardParams { space_ids: vec![ElementRef::Id(id)], hazard: Some(h.to_owned()) })?;
    Ok(format!("hazard class set to {h}"))
}
