// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Modular units (spec Ch 3 §3.13.4, ARC-GRP-004): a unit designed once and repeated to fill a
//! building, every copy following its type, merging with the building's walls and floors and
//! connecting to the services that serve them all.
//!
//! - A **unit type** (`rxd:unit_types` on the project) is a group type (ARC-GRP-001) with a
//!   **bay**: a box `width` along its corridor face and `depth` back from it. Its frame's origin
//!   is the middle of the corridor face, its x axis along the face and its y axis into the unit.
//! - A **unit array** (`IfcGroup`, `recipe.unit_array`) places copies bay to bay along a path on
//!   each of its levels, on one or both sides of a corridor, skipping exclusions along the path,
//!   alternately mirrored, numbered by floor, with variant types every n-th copy. Each copy is a
//!   group instance, its level references moved to the copy's level, marked `rxd:unit_copy`.
//!   Changing the array remakes its copies.
//! - **Merging:** a copy's wall that lies on a wall it does not own (the building's façade or
//!   corridor wall, or a neighbouring copy's demising wall) is not built; its doors and windows
//!   are hosted on that wall instead, cutting their openings there. Walls on the corridor and
//!   façade faces that find nothing to merge with are listed. A slab beyond the façade face (a
//!   balcony) is joined to the floor it meets.
//! - **Services:** `unit.connect` runs a branch from every open duct and pipe connector of the
//!   copies into the nearest level main of the same system on the copy's level
//!   (`mep.connect_into`), joining the main's system, and sums the flows each main serves.
//!
//! Editing a copy in the group editor and finishing edits the type: every copy is remade (and
//! merged again). The path comes from the shared duplication base (`duplication.rs`): a straight
//! corridor line, or a drawn polyline, arc or spline, a wall's or grid's line, or a host's edges
//! (`follow`). Handing follows each bay's slot along the path, with per-copy overrides
//! (`unit.set_handing`), and every placement reports how the free stretches fit. Placing an
//! array again keeps each bay's copy and its members' GlobalIds (remade in place), and an array
//! following an element is placed again when it changes (`follow_hosts`). Not built yet: the
//! template's own views, grids and volume fills, connection points placed by hand, sizing the
//! mains from the sums, zones.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::element::{Element, NewElement};
use crate::error::{Error, Result};
use crate::groups::{self, GroupType};
use crate::id::{ElementId, ElementRef, GlobalId};
use crate::store::Store;
use crate::txn::Transaction;
use crate::duplication::{self, FitReport, PathArg, PathSpec};
use crate::walls::RECIPE_KEY;

pub const TYPES_KEY: &str = "rxd:unit_types";
pub const ARRAY_RECIPE: &str = "recipe.unit_array";
/// On a copy (its group instance): the array, number and how it was placed.
pub const COPY_KEY: &str = "rxd:unit_copy";
/// On a branch `unit.connect` drew: the array's GlobalId.
pub const BRANCH_KEY: &str = "rxd:unit_branch";

fn bad(code: &'static str, msg: impl Into<String>) -> Error {
    Error::new(code, msg)
}

/// A unit type: its group type and bay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UnitType {
    pub id: String,
    pub name: String,
    /// The group type holding its template.
    pub group_type: String,
    pub width: f64,
    pub depth: f64,
}

fn project(store: &Store) -> Option<&Element> {
    store.iter().find(|e| e.class == "IfcProject")
}

pub fn types(store: &Store) -> Vec<UnitType> {
    project(store).and_then(|p| p.param(TYPES_KEY)).and_then(|v| serde::Deserialize::deserialize(v).ok()).unwrap_or_default()
}

fn unit_type(store: &Store, r: &str) -> Result<UnitType> {
    types(store).into_iter().find(|t| t.id == r || t.name == r).ok_or_else(|| bad("unit.no_type", format!("no unit type {r}")))
}

fn write_types(txn: &mut Transaction<'_>, list: &[UnitType]) -> Result<()> {
    let p = project(txn.store()).map(Element::id).ok_or_else(|| bad("project.missing", "the model has no project"))?;
    let v = serde_json::to_value(list).expect("serialises");
    txn.modify(p, |e| {
        e.params.insert(TYPES_KEY.into(), v);
    })
}

fn find(store: &Store, guid: &str) -> Option<ElementId> {
    store.find_by_guid(&GlobalId::parse(guid)?)
}

fn resolve(store: &Store, r: &ElementRef) -> Result<ElementId> {
    store.resolve(r).ok_or_else(|| bad("element.not_found", format!("no element {r:?}")))
}

// ---- Unit types ----

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTypeParams {
    /// The unit's elements: rooms, walls, floors, furniture, terminals (doors and windows of its
    /// walls come with them).
    pub element_ids: Vec<ElementRef>,
    pub name: String,
    /// The bay's corner on the corridor face where its x axis starts.
    pub origin: [f64; 2],
    /// The x axis's direction: along the corridor face (radians or "90°"); the unit lies to its
    /// left.
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub rotation: f64,
    /// Along the corridor face and back from it.
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub width: f64,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub depth: f64,
    /// Keep the elements it was made from as they are (default false: they become the type and
    /// are taken away).
    #[serde(default)]
    pub keep: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CreatedType {
    pub type_id: String,
    pub group_type: String,
    /// What it took, by class.
    pub members: BTreeMap<String, usize>,
}

/// `unit.create_type`: a unit type from elements and its bay.
pub(crate) fn create_type(txn: &mut Transaction<'_>, p: CreateTypeParams) -> Result<CreatedType> {
    let name = p.name.trim().to_owned();
    let mut list = types(txn.store());
    if name.is_empty() || list.iter().any(|t| t.name == name) {
        return Err(bad("unit.name", "a unit type needs a name of its own"));
    }
    if !(p.width > 0.0 && p.depth > 0.0) {
        return Err(bad("unit.bay", "a unit's bay needs a width and a depth"));
    }
    // A group type of the elements, its frame the middle of the bay's corridor face.
    let ids: Vec<ElementRef> = p.element_ids.clone();
    let made = groups::create(txn, groups::CreateParams { element_ids: ids, name: format!("{name} (unit)") })?;
    let (s, c) = p.rotation.sin_cos();
    let origin = [p.origin[0] + c * p.width / 2.0, p.origin[1] + s * p.width / 2.0, 0.0];
    let store = txn.store().clone();
    let mut gtypes = groups::types(&store);
    let mut members = BTreeMap::new();
    for t in gtypes.iter_mut().filter(|t| t.id == made.group_type_id) {
        t.origin = origin;
        t.rotation = p.rotation;
        for m in &t.template {
            *members.entry(m.class.clone()).or_insert(0) += 1;
        }
    }
    groups::write_types(txn, &gtypes)?;
    // The instance it was made from: kept, or taken away with its members.
    let inst = made.instance_id;
    if p.keep {
        groups::ungroup(txn, groups::InstancesParams { instance_ids: vec![ElementRef::Id(inst)] })?;
    } else {
        let g = groups::recipe(txn.store().get(inst).expect("made")).expect("a group");
        groups::delete_members(txn, &g)?;
        txn.delete(inst)?;
    }
    let id = GlobalId::new().to_string();
    list.push(UnitType { id: id.clone(), name, group_type: made.group_type_id.clone(), width: p.width, depth: p.depth });
    write_types(txn, &list)?;
    Ok(CreatedType { type_id: id, group_type: made.group_type_id, members })
}

// ---- Arrays ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Sides {
    #[default]
    Left,
    Right,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Handing {
    /// Every other copy mirrored, so neighbours share their walls and services (default).
    #[default]
    Alternate,
    None,
}

/// Every `every`-th copy on each level, from the `first` (1-based), takes `unit_type` instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub unit_type: String,
    pub every: u32,
    #[serde(default = "one")]
    pub first: u32,
}

fn one() -> u32 {
    1
}

/// Numbers: `prefix`, then the floor (counting from 1 at the lowest level at or above zero, so
/// basements do not shift the numbers) times `per_level`,
/// plus `start` and the copy's place on its level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Numbering {
    #[serde(default)]
    pub prefix: String,
    #[serde(default = "hundred")]
    pub per_level: u32,
    #[serde(default = "one")]
    pub start: u32,
}

fn hundred() -> u32 {
    100
}

impl Default for Numbering {
    fn default() -> Self {
        Numbering { prefix: String::new(), per_level: 100, start: 1 }
    }
}

/// A unit array's recipe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ArrayRecipe {
    pub kind: String,
    pub unit_type: String,
    /// The corridor's centre line, start to end (a straight corridor; with `follow`, the
    /// followed path's ends when it was last placed).
    pub path: [[f64; 2]; 2],
    /// A path the bays follow instead of the straight `path`: drawn (polyline, arc, spline), a
    /// wall's or grid's location line followed as it changes, or a host's edges
    /// (`DUPLICATION_ENGINE.md` §1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow: Option<PathSpec>,
    /// Levels (GlobalIds).
    pub levels: Vec<String>,
    #[serde(default)]
    pub sides: Sides,
    /// The corridor's width: the bays start half of it to each side of the path.
    #[serde(default)]
    pub corridor: f64,
    /// The pitch between bays (default the bay's width).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f64>,
    /// At most this many a side on each level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// Where the first bay starts along the path.
    #[serde(default)]
    pub start: f64,
    /// Stretches along the path no bay may reach into (cores, stairs, plant rooms).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclusions: Vec<[f64; 2]>,
    #[serde(default)]
    pub handing: Handing,
    /// Copies forced mirrored or not, overriding their place's parity (`unit.set_handing`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hand_overrides: Vec<HandOverride>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    #[serde(default)]
    pub numbering: Numbering,
}

/// A copy's handing set by hand: the copy at `slot` on `side` of `level` (`PARAMETRIC_MODULES.md`
/// §3.1). Slots count bays along the path at the pitch from `start`, exclusions included, so an
/// override stays with its bay when others are skipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HandOverride {
    pub level: String,
    pub side: Sides,
    pub slot: u32,
    pub mirrored: bool,
}

pub fn array_recipe(e: &Element) -> Option<ArrayRecipe> {
    let v = e.param(RECIPE_KEY)?;
    (v.get("kind")?.as_str()? == ARRAY_RECIPE).then(|| serde::Deserialize::deserialize(v).ok())?
}

/// A copy as placed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CopyInfo {
    pub array: String,
    pub number: String,
    pub level: String,
    pub unit_type: String,
    pub side: Sides,
    pub mirrored: bool,
    /// Its bay's slot along the path (exclusions counted).
    #[serde(default)]
    pub slot: u32,
    /// Its walls built into others (by member key), and the faces that found nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merged: Vec<u32>,
    /// Doors, windows and wall-hung fixtures moved into the wall a merged wall lay on: their key
    /// to the merged wall's key.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rehosted: BTreeMap<u32, u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmerged: Vec<String>,
}

pub fn copy_info(e: &Element) -> Option<CopyInfo> {
    serde_json::from_value(e.param(COPY_KEY)?.clone()).ok()
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArrayParams {
    pub unit_type: String,
    /// The corridor's centre line, start to end …
    pub path: Option<[[f64; 2]; 2]>,
    /// … or a path to follow: drawn `points` (`shape` polyline, arc or spline), a wall or grid
    /// `element` (followed as it changes), or a host's edges.
    pub follow: Option<PathArg>,
    pub levels: Vec<ElementRef>,
    pub sides: Option<Sides>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub corridor: Option<f64>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub pitch: Option<f64>,
    pub count: Option<u32>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub start: Option<f64>,
    #[serde(default)]
    pub exclusions: Vec<[f64; 2]>,
    pub handing: Option<Handing>,
    #[serde(default)]
    pub variants: Vec<Variant>,
    pub numbering: Option<Numbering>,
    pub name: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ArrayReport {
    pub array_id: ElementId,
    pub copies: usize,
    /// Copies on each level, by level name.
    pub per_level: BTreeMap<String, usize>,
    /// Copies of each unit type.
    pub per_type: BTreeMap<String, usize>,
    /// Faces of copies that found nothing to merge with: "201: façade".
    pub unmerged: Vec<String>,
    /// How each free stretch of the path (between exclusions) divides into bays, with fit
    /// suggestions where it does not divide evenly (`DUPLICATION_ENGINE.md` §2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fits: Vec<StretchFit>,
    /// Identities kept, new and lost.
    pub identity: Identity,
}

/// What happened to the copies' identities when the array was placed again
/// (`PARAMETRIC_MODULES.md` §3.0).
#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct Identity {
    /// Copies kept in their bays, moved and remade in place with their GlobalIds.
    pub kept: usize,
    /// Their members that kept their GlobalIds.
    pub members_kept: usize,
    /// Copies in bays that were not there before: new GlobalIds.
    pub new: usize,
    /// Copies whose bays are gone: deleted.
    pub removed: usize,
}

/// A free stretch along the path and how it fits.
#[derive(Debug, Serialize, JsonSchema)]
pub struct StretchFit {
    pub from: f64,
    pub to: f64,
    pub fit: FitReport,
}

fn level_guid(store: &Store, r: &ElementRef) -> Result<String> {
    let id = resolve(store, r)?;
    let e = store.get(id).expect("resolved");
    if e.class != "IfcBuildingStorey" {
        return Err(bad("unit.level", format!("element {id} is not a level")));
    }
    Ok(e.guid().to_string())
}

/// `unit.array`: copies of a unit type along a corridor on each level.
pub(crate) fn array(txn: &mut Transaction<'_>, p: ArrayParams) -> Result<ArrayReport> {
    let store = txn.store().clone();
    let t = unit_type(&store, &p.unit_type)?;
    let levels = p.levels.iter().map(|l| level_guid(&store, l)).collect::<Result<Vec<_>>>()?;
    let (path, follow) = path_args(&store, p.path, p.follow.as_ref())?;
    let rec = ArrayRecipe {
        kind: ARRAY_RECIPE.into(),
        unit_type: t.id.clone(),
        path,
        follow,
        levels,
        sides: p.sides.unwrap_or_default(),
        corridor: p.corridor.unwrap_or(0.0),
        pitch: p.pitch,
        count: p.count,
        start: p.start.unwrap_or(0.0),
        exclusions: p.exclusions,
        handing: p.handing.unwrap_or_default(),
        hand_overrides: Vec::new(),
        variants: p.variants,
        numbering: p.numbering.unwrap_or_default(),
    };
    validate(&store, &rec)?;
    let name = p.name.unwrap_or_else(|| format!("{} array", t.name));
    let id = txn.create(NewElement::new("IfcGroup").name(name.as_str()).param("@ObjectType", "UnitArray").param(RECIPE_KEY, serde_json::to_value(&rec).expect("serialises")))?;
    place_copies(txn, id, &rec)
}

/// The straight path, or the path to follow, from the command's arguments.
fn path_args(store: &Store, path: Option<[[f64; 2]; 2]>, follow: Option<&PathArg>) -> Result<([[f64; 2]; 2], Option<PathSpec>)> {
    match (path, follow) {
        (Some(p), None) => Ok((p, None)),
        (None, Some(f)) => {
            let spec = duplication::path_spec(store, f)?;
            let g = duplication::path_geometry(store, &spec)?;
            let ends = [g.points[0], *g.points.last().expect("points")];
            Ok((ends, Some(spec)))
        }
        _ => Err(bad("unit.path", "give the corridor as `path` (two points) or `follow` (a path to follow), one of them")),
    }
}

/// The array's path as it is now.
fn path_geometry(store: &Store, rec: &ArrayRecipe) -> Result<duplication::PathGeometry> {
    match &rec.follow {
        Some(spec) => duplication::path_geometry(store, spec),
        None => Ok(duplication::PathGeometry { points: rec.path.to_vec(), corner: vec![true, true], closed: false, host_top: None }),
    }
}

fn path_length(store: &Store, rec: &ArrayRecipe) -> Result<f64> {
    Ok(duplication::Run::new(&path_geometry(store, rec)?).total)
}

fn validate(store: &Store, rec: &ArrayRecipe) -> Result<()> {
    let t = unit_type(store, &rec.unit_type)?;
    if path_length(store, rec)? < t.width {
        return Err(bad("unit.path", format!("the path is shorter than one {:.2} m bay", t.width)));
    }
    if rec.levels.is_empty() {
        return Err(bad("unit.levels", "choose the levels to fill"));
    }
    if rec.pitch.is_some_and(|p| p < t.width - 1e-9) || rec.corridor < 0.0 {
        return Err(bad("unit.pitch", format!("the pitch must be at least the bay's {:.2} m, and the corridor zero or more", t.width)));
    }
    for v in &rec.variants {
        let vt = unit_type(store, &v.unit_type)?;
        if v.every == 0 || (vt.width - t.width).abs() > 1e-6 {
            return Err(bad("unit.variant", format!("a variant needs `every` of 1 or more and the same bay width as {}", t.name)));
        }
    }
    Ok(())
}

/// The bays along a path of `length`: their starts and slots (their place at the pitch from
/// `start`, exclusions counted).
fn bays(rec: &ArrayRecipe, width: f64, length: f64) -> Vec<(f64, u32)> {
    let pitch = rec.pitch.unwrap_or(width);
    let mut out = Vec::new();
    let mut t = rec.start;
    while t + width <= length + 1e-9 {
        if let Some(x) = rec.exclusions.iter().find(|[lo, hi]| t < *hi - 1e-9 && t + width > *lo + 1e-9) {
            // Past the exclusion, on the pitch.
            let skip = ((x[1] - t) / pitch).ceil().max(1.0);
            t += skip * pitch;
            continue;
        }
        if rec.count.is_some_and(|c| out.len() >= c as usize) {
            break;
        }
        out.push((t, ((t - rec.start) / pitch).round().max(0.0) as u32));
        t += pitch;
    }
    out
}

/// The free stretches of a path of `length` (from `start`, between exclusions) and how each
/// fits whole bays.
fn fits(rec: &ArrayRecipe, width: f64, length: f64, precision: f64) -> Vec<StretchFit> {
    let pitch = rec.pitch.unwrap_or(width);
    let mut cuts: Vec<[f64; 2]> = rec.exclusions.iter().map(|[a, b]| [a.min(*b), a.max(*b)]).collect();
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out = Vec::new();
    let mut from = rec.start.max(0.0);
    for [lo, hi] in cuts.into_iter().chain(std::iter::once([length, length])) {
        let to = lo.min(length);
        if to > from + 1e-9 {
            out.push(StretchFit { from, to, fit: duplication::fit(to - from, width, pitch, precision) });
        }
        from = from.max(hi);
    }
    out
}

/// Places an array's copies (its old ones and their branches gone first).
fn place_copies(txn: &mut Transaction<'_>, array_id: ElementId, rec: &ArrayRecipe) -> Result<ArrayReport> {
    let store = txn.store().clone();
    let guid = store.get(array_id).expect("exists").guid().to_string();
    // The copies there now, by bay: each bay's copy is moved and remade in place, keeping its
    // identity (`PARAMETRIC_MODULES.md` §3.0); bays that are gone lose theirs.
    remove_branches(txn, &guid)?;
    let mut old: BTreeMap<String, ElementId> = BTreeMap::new();
    let mut extra: Vec<ElementId> = Vec::new();
    for e in store.iter() {
        if let Some(c) = copy_info(e).filter(|c| c.array == guid) {
            match old.entry(bay_key(&c.level, c.side, c.slot)) {
                std::collections::btree_map::Entry::Vacant(v) => {
                    v.insert(e.id());
                }
                std::collections::btree_map::Entry::Occupied(_) => extra.push(e.id()),
            }
        }
    }
    let t = unit_type(&store, &rec.unit_type)?;
    let mut placed: Vec<(ElementId, String)> = Vec::new();
    let all_levels = crate::levels::list(&store);
    let geometry = path_geometry(&store, rec)?;
    let run = duplication::Run::new(&geometry);
    let starts = bays(rec, t.width, run.total);
    let sides: &[Sides] = match rec.sides {
        Sides::Both => &[Sides::Left, Sides::Right],
        Sides::Left => &[Sides::Left],
        Sides::Right => &[Sides::Right],
    };
    let precision = duplication::settings(&store).precision;
    let mut report = ArrayReport { array_id, copies: 0, per_level: BTreeMap::new(), per_type: BTreeMap::new(), unmerged: Vec::new(), fits: fits(rec, t.width, run.total, precision), identity: Identity::default() };
    for level in &rec.levels {
        let Some(at) = all_levels.iter().position(|x| &x.guid == level) else { continue };
        let level_name = all_levels[at].name.clone();
        // Floors count up from the lowest level at or above zero (the ground floor is 1);
        // anything below it is 0.
        let ground = all_levels.iter().position(|x| x.elevation >= -1e-6).unwrap_or(0) as i64;
        let floor = (at as i64 - ground + 1).max(0) as u32;
        let mut seq = 0u32;
        for side in sides {
            for (s, slot) in starts.iter() {
                seq += 1;
                // Variants by the copy's place on its level.
                let ty = rec.variants.iter().find(|v| seq >= v.first && (seq - v.first) % v.every == 0).map(|v| unit_type(&store, &v.unit_type)).transpose()?.unwrap_or_else(|| t.clone());
                let gt = groups::group_type(&store, &ty.group_type)?;
                let (mid, u) = run.at(s + t.width / 2.0);
                let left = [-u[1], u[0]];
                let angle = u[1].atan2(u[0]);
                let (origin, rotation) = match side {
                    Sides::Left => ([mid[0] + left[0] * rec.corridor / 2.0, mid[1] + left[1] * rec.corridor / 2.0], angle),
                    _ => ([mid[0] - left[0] * rec.corridor / 2.0, mid[1] - left[1] * rec.corridor / 2.0], angle + std::f64::consts::PI),
                };
                let overrides: Vec<duplication::HandOverride> = rec.hand_overrides.iter().filter(|o| &o.level == level && o.side == *side).map(|o| duplication::HandOverride { slot: o.slot, mirrored: o.mirrored }).collect();
                let handing = match rec.handing {
                    Handing::Alternate => duplication::Handing::Alternate,
                    Handing::None => duplication::Handing::None,
                };
                let mirrored = duplication::mirrored(handing, *slot, &overrides);
                let number = format!("{}{}", rec.numbering.prefix, floor * rec.numbering.per_level + rec.numbering.start + seq - 1);
                // The template's levels to this one.
                let template_levels = template_levels(&gt);
                let levels: BTreeMap<String, String> = template_levels.into_iter().filter(|g| g != level).map(|g| (g, level.clone())).collect();
                let info = CopyInfo { array: guid.clone(), number: number.clone(), level: level.clone(), unit_type: ty.id.clone(), side: *side, mirrored, slot: *slot, merged: Vec::new(), rehosted: BTreeMap::new(), unmerged: Vec::new() };
                let at = [origin[0], origin[1], gt.origin[2]];
                let copy = match old.remove(&bay_key(level, *side, *slot)) {
                    Some(id) => {
                        let kept = groups::replace_instance(txn, id, &gt, at, rotation, mirrored, levels)?;
                        report.identity.kept += 1;
                        report.identity.members_kept += kept;
                        id
                    }
                    None => {
                        report.identity.new += 1;
                        groups::place_with(txn, &gt, at, rotation, mirrored, levels)?
                    }
                };
                txn.modify(copy, |e| {
                    e.name = Some(format!("{} {number}", ty.name));
                    e.params.insert(COPY_KEY.into(), serde_json::to_value(&info).expect("serialises"));
                })?;
                number_rooms(txn, copy, &number)?;
                placed.push((copy, number.clone()));
                report.copies += 1;
                *report.per_level.entry(level_name.clone()).or_insert(0) += 1;
                *report.per_type.entry(ty.name.clone()).or_insert(0) += 1;
            }
        }
    }
    // Bays that are no longer there.
    for id in old.into_values().chain(extra) {
        delete_copy(txn, id)?;
        report.identity.removed += 1;
    }
    // Merged once every copy is in its place, so none merges into a wall that then moves; each
    // into the copies before it, as they were placed.
    let mut later: std::collections::BTreeSet<String> = placed.iter().filter_map(|(c, _)| txn.store().get(*c)).map(|e| e.guid().to_string()).collect();
    for (copy, number) in placed {
        if let Some(e) = txn.store().get(copy) {
            later.remove(e.guid().as_str());
        }
        let info = merge_with(txn, copy, &later)?;
        report.unmerged.extend(info.unmerged.iter().map(|f| format!("{number}: {f}")));
    }
    Ok(report)
}

/// Unit arrays that follow an element (a wall, grid line or host) changed in this edit are placed
/// again where it is now: called inside every editing transaction before it commits
/// (`PARAMETRIC_MODULES.md` §3, host changes re-evaluate the array). Their copies keep their
/// identities and their handing overrides stay with their bays; a path that has become too short
/// for a bay leaves the copies where they were, with a warning.
pub(crate) fn follow_hosts(txn: &mut Transaction<'_>) -> Result<()> {
    let store = txn.store().clone();
    let arrays: Vec<(ElementId, ArrayRecipe, String)> = store
        .iter()
        .filter_map(|e| {
            let r = array_recipe(e)?;
            let followed = match &r.follow {
                Some(PathSpec::Element { element } | PathSpec::HostEdges { element, .. }) => element.clone(),
                _ => return None,
            };
            Some((e.id(), r, followed))
        })
        .collect();
    if arrays.is_empty() || groups::editing(&store).is_some() {
        return Ok(());
    }
    let changes = txn.pending_changes();
    let changed: std::collections::BTreeSet<String> = changes.modified.iter().filter_map(|id| store.get(*id)).map(|e| e.guid().to_string()).collect();
    for (id, mut rec, followed) in arrays {
        if !changed.contains(&followed) || changes.modified.contains(&id) || changes.added.contains(&id) {
            continue;
        }
        let fits = unit_type(&store, &rec.unit_type).ok().zip(path_geometry(&store, &rec).ok()).filter(|(t, g)| duplication::Run::new(g).total >= t.width);
        let Some((_, g)) = fits else {
            txn.warn(crate::txn::Warning {
                id: "unit.path".into(),
                message: "a unit array's followed path is now shorter than one bay; its copies were left where they were".into(),
                element_ids: vec![id],
            });
            continue;
        };
        rec.path = [g.points[0], *g.points.last().expect("points")];
        let v = serde_json::to_value(&rec).expect("serialises");
        txn.modify(id, |e| {
            e.params.insert(RECIPE_KEY.into(), v);
        })?;
        place_copies(txn, id, &rec)?;
    }
    Ok(())
}

/// A copy's bay: its level, side and slot.
fn bay_key(level: &str, side: Sides, slot: u32) -> String {
    format!("{level}/{side:?}/{slot}")
}

/// The levels a group type's members refer to.
fn template_levels(t: &GroupType) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in &t.template {
        for key in ["base_level", "level", "level_id", "reference_level", "top_level"] {
            let v = m.params.get(RECIPE_KEY).and_then(|r| r.get(key)).and_then(Value::as_str);
            if let Some(g) = v
                && GlobalId::parse(g).is_some()
                && !out.iter().any(|x| x == g)
            {
                out.push(g.to_owned());
            }
        }
        if let Some(g) = m.params.get("@level").and_then(Value::as_str)
            && !out.iter().any(|x| x == g)
        {
            out.push(g.to_owned());
        }
    }
    out
}

/// A copy's rooms take its number (a second room gets "A", "B", …).
fn number_rooms(txn: &mut Transaction<'_>, copy: ElementId, number: &str) -> Result<()> {
    let store = txn.store().clone();
    let rooms: Vec<ElementId> = members(&store, copy).into_iter().filter(|id| store.get(*id).is_some_and(|e| crate::rooms::room_recipe(e).is_some())).collect();
    groups::internally(txn, |txn| {
        for (k, r) in rooms.iter().enumerate() {
            let n = if k == 0 { number.to_owned() } else { format!("{number}{}", (b'A' + (k as u8 - 1).min(25)) as char) };
            txn.modify(*r, |e| e.name = Some(n))?;
        }
        Ok(())
    })
}

/// A copy's members as they are now.
pub fn members(store: &Store, copy: ElementId) -> Vec<ElementId> {
    store.get(copy).and_then(groups::recipe).map(|g| g.members.iter().filter_map(|m| find(store, &m.guid)).collect()).unwrap_or_default()
}

/// Takes an array's service branches away (`unit.connect` draws them again).
fn remove_branches(txn: &mut Transaction<'_>, array: &str) -> Result<()> {
    let store = txn.store().clone();
    for e in store.iter() {
        if e.param(BRANCH_KEY).and_then(Value::as_str) == Some(array) && txn.store().get(e.id()).is_some() {
            txn.delete(e.id())?;
        }
    }
    Ok(())
}

/// Takes a copy away with its members.
fn delete_copy(txn: &mut Transaction<'_>, id: ElementId) -> Result<()> {
    if let Some(g) = txn.store().get(id).and_then(groups::recipe) {
        groups::delete_members(txn, &g)?;
    }
    txn.delete(id)
}

// ---- Merging ----

/// A wall's centre line, base and width.
fn wall(store: &Store, id: ElementId) -> Option<crate::walls::WallGeometry> {
    let e = store.get(id)?;
    crate::walls::wall_recipe(e)?;
    crate::walls::regenerate(store, e).ok()
}

/// Whether wall `a` lies on wall `b`: parallel, overlapping in plan and height, along most of
/// `a`'s length.
fn lies_on(a: &crate::walls::WallGeometry, b: &crate::walls::WallGeometry) -> bool {
    let (da, db) = (a.direction(), b.direction());
    if (da[0] * db[1] - da[1] * db[0]).abs() > 0.02 {
        return false;
    }
    if (a.base_z - b.base_z).abs() > 0.05 && (a.base_z >= b.base_z + b.height || b.base_z >= a.base_z + a.height) {
        return false;
    }
    let n = b.normal();
    let off = (a.start[0] - b.start[0]) * n[0] + (a.start[1] - b.start[1]) * n[1];
    if off.abs() > (a.width + b.width) / 2.0 + 0.01 {
        return false;
    }
    let along = |p: [f64; 2]| (p[0] - b.start[0]) * db[0] + (p[1] - b.start[1]) * db[1];
    let (s, e) = (along(a.start), along(a.end));
    let (lo, hi) = (s.min(e).max(0.0), s.max(e).min(b.length()));
    hi - lo >= 0.5 * a.length() - 1e-6
}

/// The face of the bay a point of a copy is on, in the copy's frame.
fn face(origin: [f64; 2], rotation: f64, depth: f64, p: [f64; 2], slack: f64) -> Option<&'static str> {
    let (s, c) = rotation.sin_cos();
    let ly = -(p[0] - origin[0]) * s + (p[1] - origin[1]) * c;
    if ly.abs() <= slack {
        Some("corridor")
    } else if (ly - depth).abs() <= slack {
        Some("façade")
    } else {
        None
    }
}

/// Merges a copy with what it meets; its copy info back.
pub(crate) fn merge(txn: &mut Transaction<'_>, copy: ElementId) -> Result<CopyInfo> {
    merge_with(txn, copy, &std::collections::BTreeSet::new())
}

/// Merges a copy, leaving out the walls of the copies in `later` (by GlobalId): copies placed
/// after it, which merge into it in their turn, so a wall two copies share stays the earlier
/// copy's.
fn merge_with(txn: &mut Transaction<'_>, copy: ElementId, later: &std::collections::BTreeSet<String>) -> Result<CopyInfo> {
    let store = txn.store().clone();
    let e = store.get(copy).ok_or_else(|| bad("unit.no_copy", "no such copy"))?;
    let mut info = copy_info(e).ok_or_else(|| bad("unit.no_copy", format!("element {copy} is not a unit copy")))?;
    let g = groups::recipe(e).expect("a group");
    let depth = unit_type(&store, &info.unit_type).map_or(0.0, |t| t.depth);
    let mine: Vec<(u32, ElementId)> = g.members.iter().filter_map(|m| Some((m.key, find(&store, &m.guid)?))).collect();
    let mine_ids: Vec<ElementId> = mine.iter().map(|(_, id)| *id).collect();
    // Walls on the copy's level only (a merge needs the same level).
    let others: Vec<(ElementId, crate::walls::WallGeometry)> = store
        .iter()
        .filter(|o| !mine_ids.contains(&o.id()) && crate::walls::wall_recipe(o).is_some_and(|r| r.base_level == info.level))
        .filter(|o| groups::instance_of(o).is_none_or(|g| !later.contains(&g)))
        .filter_map(|o| Some((o.id(), wall(&store, o.id())?)))
        .collect();
    let (origin, rotation) = ([g.origin[0], g.origin[1]], g.rotation);
    info.merged.clear();
    info.rehosted.clear();
    info.unmerged.clear();
    groups::internally(txn, |txn| {
        for (key, id) in &mine {
            let Some(a) = wall(&store, *id) else { continue };
            let mid = [(a.start[0] + a.end[0]) / 2.0, (a.start[1] + a.end[1]) / 2.0];
            let Some((host, b)) = others.iter().find(|(o, b)| txn.store().get(*o).is_some() && lies_on(&a, b)) else {
                if let Some(f) = face(origin, rotation, depth, mid, a.width / 2.0 + 0.05) {
                    info.unmerged.push(format!("{f} wall"));
                }
                continue;
            };
            // Its doors and windows into the wall it lies on, then it goes.
            let host_guid = store.get(*host).expect("exists").guid().to_string();
            let own_guid = store.get(*id).expect("exists").guid().to_string();
            for i in crate::inserts::hosted_by(txn.store(), &own_guid) {
                rehost(txn, i, &a, &host_guid, b)?;
                if let Some((k, _)) = mine.iter().find(|(_, x)| *x == i) {
                    info.rehosted.insert(*k, *key);
                }
            }
            // Fixtures on its faces (a bathroom's on its side wall) onto the same face of the other.
            for i in crate::mesh_objects::on_face_of(txn.store(), &own_guid) {
                crate::mesh_objects::rehost_face(txn, i, &host_guid)?;
                if let Some((k, _)) = mine.iter().find(|(_, x)| *x == i) {
                    info.rehosted.insert(*k, *key);
                }
            }
            txn.delete(*id)?;
            info.merged.push(*key);
        }
        // Balconies: slabs beyond the façade face, joined to the floor they meet.
        for (_, id) in &mine {
            let Some(s) = txn.store().get(*id) else { continue };
            if s.class != "IfcSlab" {
                continue;
            }
            let Some(outline) = slab_outline(txn.store(), *id) else { continue };
            let (sn, cs) = rotation.sin_cos();
            let ly = |p: &[f64; 2]| -(p[0] - origin[0]) * sn + (p[1] - origin[1]) * cs;
            if outline.iter().map(ly).fold(f64::MAX, f64::min) < depth - 0.05 {
                continue;
            }
            let level = s.param(RECIPE_KEY).and_then(|r| r.get("level")).and_then(Value::as_str).map(str::to_owned);
            let floor = txn.store().iter().filter(|o| o.class == "IfcSlab" && !mine_ids.contains(&o.id())).filter(|o| level.is_none() || o.param(RECIPE_KEY).and_then(|r| r.get("level")).and_then(Value::as_str) == level.as_deref()).find_map(|o| {
                let other = slab_outline(txn.store(), o.id())?;
                touches(&outline, &other).then(|| o.guid().to_string())
            });
            match floor {
                Some(f) => txn.modify(*id, |e| {
                    e.params.insert("rxd:joined_to".into(), Value::from(f));
                })?,
                None => info.unmerged.push("balcony".into()),
            }
        }
        // Neighbours' fixtures merged onto a wall of this copy that was made again.
        crate::mesh_objects::reattach_orphans(txn)
    })?;
    let v = serde_json::to_value(&info).expect("serialises");
    txn.modify(copy, |e| {
        e.params.insert(COPY_KEY.into(), v);
    })?;
    Ok(info)
}

/// Moves a door or window from wall `a` into wall `b` (GlobalId `host`), where it is.
fn rehost(txn: &mut Transaction<'_>, insert: ElementId, a: &crate::walls::WallGeometry, host: &str, b: &crate::walls::WallGeometry) -> Result<()> {
    let Some(mut r) = txn.store().get(insert).and_then(crate::inserts::insert_recipe) else { return Ok(()) };
    let (da, db) = (a.direction(), b.direction());
    let p = [a.start[0] + da[0] * r.along, a.start[1] + da[1] * r.along];
    r.host = host.to_owned();
    r.along = (p[0] - b.start[0]) * db[0] + (p[1] - b.start[1]) * db[1];
    r.sill += a.base_z - b.base_z;
    let (na, nb) = (a.normal(), b.normal());
    if na[0] * nb[0] + na[1] * nb[1] < 0.0 {
        r.flip_facing = !r.flip_facing;
        r.flip_hand = !r.flip_hand;
    }
    let v = serde_json::to_value(&r).expect("serialises");
    txn.modify(insert, |e| {
        e.params.insert(RECIPE_KEY.into(), v);
    })
}

/// Undoes a copy's merges before its members become the template (`group.finish`): its merged
/// walls are made again from the template, and its doors and windows go back into them.
pub(crate) fn unmerge(txn: &mut Transaction<'_>, copy: ElementId) -> Result<()> {
    let store = txn.store().clone();
    let Some(e) = store.get(copy) else { return Ok(()) };
    let (Some(mut info), Some(mut g)) = (copy_info(e), groups::recipe(e)) else { return Ok(()) };
    if info.merged.is_empty() {
        return Ok(());
    }
    let t = groups::group_type(&store, &g.group_type)?;
    let guid = e.guid().to_string();
    let made = groups::make_members(txn, &t, &info.merged, g.origin, g.rotation, &guid, &g.members, g.mirrored, &g.levels)?;
    groups::internally(txn, |txn| {
        for m in &made {
            let Some(wid) = find(txn.store(), &m.guid) else { continue };
            let Some(wa) = wall(txn.store(), wid) else { continue };
            for (ins, _) in info.rehosted.iter().filter(|(_, w)| **w == m.key) {
                let Some(iid) = g.members.iter().find(|x| x.key == *ins).and_then(|x| find(txn.store(), &x.guid)) else { continue };
                if txn.store().get(iid).and_then(crate::mesh_objects::mesh_object_recipe).is_some() {
                    crate::mesh_objects::rehost_face(txn, iid, &m.guid)?;
                    continue;
                }
                let Some(host) = txn.store().get(iid).and_then(crate::inserts::insert_recipe).and_then(|r| find(txn.store(), &r.host)) else { continue };
                let Some(wb) = wall(txn.store(), host) else { continue };
                rehost(txn, iid, &wb, &m.guid, &wa)?;
            }
        }
        Ok(())
    })?;
    for m in made {
        match g.members.iter_mut().find(|x| x.key == m.key) {
            Some(x) => x.guid = m.guid,
            None => g.members.push(m),
        }
    }
    info.merged.clear();
    info.rehosted.clear();
    let (gv, iv) = (serde_json::to_value(&g).expect("serialises"), serde_json::to_value(&info).expect("serialises"));
    txn.modify(copy, |e| {
        e.params.insert(RECIPE_KEY.into(), gv);
        e.params.insert(COPY_KEY.into(), iv);
    })
}

/// A floor's outer outlines in plan, as one list of points (enough for a box).
fn slab_outline(store: &Store, id: ElementId) -> Option<Vec<[f64; 2]>> {
    let g = crate::floors::regenerate(store, store.get(id)?).ok()?;
    let pts: Vec<[f64; 2]> = g.profiles.iter().flat_map(|p| p.outer.iter().copied()).collect();
    (!pts.is_empty()).then_some(pts)
}

/// Whether two plan boxes touch or overlap, or are no further apart than a façade wall is thick
/// (0.35 m): a balcony starts at the wall's outer face, the floor at its line.
fn touches(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    let bx = |r: &[[f64; 2]]| r.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, p| [m[0].min(p[0]), m[1].min(p[1]), m[2].max(p[0]), m[3].max(p[1])]);
    let (p, q) = (bx(a), bx(b));
    const GAP: f64 = 0.35;
    p[0] <= q[2] + GAP && q[0] <= p[2] + GAP && p[1] <= q[3] + GAP && q[1] <= p[3] + GAP
}

// ---- Changing and listing ----

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetArrayParams {
    pub array_id: ElementRef,
    /// A new straight corridor line …
    pub path: Option<[[f64; 2]; 2]>,
    /// … or a new path to follow.
    pub follow: Option<PathArg>,
    pub levels: Option<Vec<ElementRef>>,
    pub sides: Option<Sides>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub corridor: Option<f64>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub pitch: Option<f64>,
    pub count: Option<u32>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub start: Option<f64>,
    pub exclusions: Option<Vec<[f64; 2]>>,
    pub handing: Option<Handing>,
    pub variants: Option<Vec<Variant>>,
    pub numbering: Option<Numbering>,
    pub unit_type: Option<String>,
}

/// `unit.set_array`: changes an array; its copies are made again.
pub(crate) fn set_array(txn: &mut Transaction<'_>, p: SetArrayParams) -> Result<ArrayReport> {
    let store = txn.store().clone();
    let id = resolve(&store, &p.array_id)?;
    let mut rec = store.get(id).and_then(array_recipe).ok_or_else(|| bad("unit.not_array", format!("element {id} is not a unit array")))?;
    if p.path.is_some() || p.follow.is_some() {
        (rec.path, rec.follow) = path_args(&store, p.path, p.follow.as_ref())?;
    }
    if let Some(v) = p.levels {
        rec.levels = v.iter().map(|l| level_guid(&store, l)).collect::<Result<_>>()?;
    }
    if let Some(t) = p.unit_type {
        rec.unit_type = unit_type(&store, &t)?.id;
    }
    rec.sides = p.sides.unwrap_or(rec.sides);
    rec.corridor = p.corridor.unwrap_or(rec.corridor);
    rec.pitch = p.pitch.or(rec.pitch);
    rec.count = p.count.or(rec.count);
    rec.start = p.start.unwrap_or(rec.start);
    rec.exclusions = p.exclusions.unwrap_or(rec.exclusions);
    rec.handing = p.handing.unwrap_or(rec.handing);
    rec.variants = p.variants.unwrap_or(rec.variants);
    rec.numbering = p.numbering.unwrap_or(rec.numbering);
    validate(&store, &rec)?;
    let v = serde_json::to_value(&rec).expect("serialises");
    txn.modify(id, |e| {
        e.params.insert(RECIPE_KEY.into(), v);
    })?;
    place_copies(txn, id, &rec)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetHandingParams {
    /// A copy, or one of its members.
    pub element_id: ElementRef,
    /// Force it mirrored (`true`) or not (`false`); omitted or null, its place's parity again.
    pub mirrored: Option<bool>,
}

/// The copy a copy or one of its members belongs to.
fn copy_of(store: &Store, r: &ElementRef) -> Result<(ElementId, CopyInfo)> {
    let id = resolve(store, r)?;
    let e = store.get(id).expect("resolved");
    if let Some(c) = copy_info(e) {
        return Ok((id, c));
    }
    groups::instance_of(e)
        .and_then(|g| find(store, &g))
        .and_then(|g| Some((g, copy_info(store.get(g)?)?)))
        .ok_or_else(|| bad("unit.no_copy", format!("element {id} is not a unit copy or one of its members")))
}

/// `unit.set_handing`: forces one copy mirrored or not, overriding its place's parity without
/// disturbing the others' (`PARAMETRIC_MODULES.md` §3.1); null puts it back to its parity. The
/// override is kept with the copy's bay when the array changes.
pub(crate) fn set_handing(txn: &mut Transaction<'_>, p: SetHandingParams) -> Result<ArrayReport> {
    let store = txn.store().clone();
    let (_, c) = copy_of(&store, &p.element_id)?;
    let id = find(&store, &c.array).ok_or_else(|| bad("unit.not_array", "the copy's array no longer exists"))?;
    crate::modify::check_unpinned(&store, id)?;
    let mut rec = store.get(id).and_then(array_recipe).ok_or_else(|| bad("unit.not_array", "the copy's array no longer exists"))?;
    rec.hand_overrides.retain(|o| !(o.level == c.level && o.side == c.side && o.slot == c.slot));
    if let Some(m) = p.mirrored {
        rec.hand_overrides.push(HandOverride { level: c.level.clone(), side: c.side, slot: c.slot, mirrored: m });
    }
    let v = serde_json::to_value(&rec).expect("serialises");
    txn.modify(id, |e| {
        e.params.insert(RECIPE_KEY.into(), v);
    })?;
    place_copies(txn, id, &rec)
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListParams {
    pub array_id: Option<ElementRef>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Listed {
    pub copy: ElementId,
    pub number: String,
    pub level: String,
    pub unit_type: String,
    pub side: Sides,
    pub mirrored: bool,
    /// Its open duct and pipe connectors left (none once connected).
    pub open_connectors: usize,
    pub merged: usize,
    pub unmerged: Vec<String>,
}

/// `unit.list`: copies, by array.
pub(crate) fn list(store: &Store, p: Option<ListParams>) -> Result<Vec<Listed>> {
    let only = match p.and_then(|p| p.array_id) {
        Some(r) => Some(store.get(resolve(store, &r)?).expect("resolved").guid().to_string()),
        None => None,
    };
    let names: BTreeMap<String, String> = types(store).into_iter().map(|t| (t.id, t.name)).collect();
    let levels: BTreeMap<String, String> = crate::levels::list(store).into_iter().map(|l| (l.guid, l.name)).collect();
    let open = crate::mep::open_ports(store, &[crate::mep::Domain::Duct, crate::mep::Domain::Pipe]);
    let mut out: Vec<Listed> = store
        .iter()
        .filter_map(|e| Some((e, copy_info(e)?)))
        .filter(|(_, c)| only.as_ref().is_none_or(|a| &c.array == a))
        .map(|(e, c)| {
            let m = members(store, e.id());
            Listed {
                copy: e.id(),
                number: c.number.clone(),
                level: levels.get(&c.level).cloned().unwrap_or_default(),
                unit_type: names.get(&c.unit_type).cloned().unwrap_or_default(),
                side: c.side,
                mirrored: c.mirrored,
                open_connectors: open.iter().filter(|p| m.contains(&p.element)).count(),
                merged: c.merged.len(),
                unmerged: c.unmerged.clone(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.number.cmp(&b.number));
    Ok(out)
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct TypeListed {
    pub id: String,
    pub name: String,
    pub width: f64,
    pub depth: f64,
    pub members: usize,
    pub copies: usize,
}

/// `unit.types`.
pub(crate) fn list_types(store: &Store, _: Option<ListParams>) -> Result<Vec<TypeListed>> {
    let g = groups::types(store);
    Ok(types(store)
        .into_iter()
        .map(|t| TypeListed {
            members: g.iter().find(|x| x.id == t.group_type).map_or(0, |x| x.template.len()),
            copies: store.iter().filter(|e| copy_info(e).is_some_and(|c| c.unit_type == t.id)).count(),
            id: t.id,
            name: t.name,
            width: t.width,
            depth: t.depth,
        })
        .collect())
}

// ---- Editing in isolation ----

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditParams {
    /// A copy, one of its members, or a unit array (its first copy) …
    pub element_id: Option<ElementRef>,
    /// … or a unit type, by key or name (its first copy).
    pub unit_type: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Editing {
    /// The copy opened in the group editor.
    pub copy: ElementId,
    pub number: String,
    pub unit_type: String,
    /// The copies that follow it when the edit finishes, this one included.
    pub copies: usize,
    /// Its members as they are now, the walls it had merged into the building's made again.
    pub members: Vec<ElementId>,
}

/// The copy `unit.edit` opens: the one given, a member's, or the first (not mirrored, then
/// lowest number) of an array or a type.
fn copy_to_edit(store: &Store, p: &EditParams) -> Result<ElementId> {
    let first = |pick: &dyn Fn(&CopyInfo) -> bool| {
        let mut c: Vec<(bool, String, ElementId)> = store.iter().filter_map(|e| Some((e, copy_info(e)?))).filter(|(_, c)| pick(c)).map(|(e, c)| (c.mirrored, c.number, e.id())).collect();
        c.sort();
        c.first().map(|x| x.2).ok_or_else(|| bad("unit.no_copy", "it has no copies to edit"))
    };
    if let Some(r) = &p.element_id {
        let id = resolve(store, r)?;
        let e = store.get(id).expect("resolved");
        if copy_info(e).is_some() {
            return Ok(id);
        }
        if array_recipe(e).is_some() {
            let guid = e.guid().to_string();
            return first(&|c| c.array == guid);
        }
        if let Some(g) = groups::instance_of(e).and_then(|g| find(store, &g)).filter(|g| store.get(*g).and_then(copy_info).is_some()) {
            return Ok(g);
        }
        return Err(bad("unit.no_copy", format!("element {id} is not a unit copy, one of its members or a unit array")));
    }
    let Some(t) = &p.unit_type else {
        return Err(bad("unit.no_copy", "choose a copy, a unit array or a unit type to edit"));
    };
    let t = unit_type(store, t)?;
    first(&|c| c.unit_type == t.id)
}

/// `unit.edit`: opens a copy in the group editor to edit its type in isolation; the walls it
/// merged into the building's are made again so the whole unit is there. Finish (`group.finish`)
/// remakes every copy from it, merged again; Cancel puts it back as it was.
pub(crate) fn edit(txn: &mut Transaction<'_>, p: EditParams) -> Result<Editing> {
    let copy = copy_to_edit(txn.store(), &p)?;
    groups::edit(txn, groups::InstanceParams { instance_id: ElementRef::Id(copy) })?;
    unmerge(txn, copy)?;
    let store = txn.store();
    let info = copy_info(store.get(copy).expect("found")).expect("a copy");
    Ok(Editing {
        copy,
        number: info.number,
        unit_type: unit_type(store, &info.unit_type).map(|t| t.name).unwrap_or_default(),
        copies: store.iter().filter(|e| copy_info(e).is_some_and(|c| c.unit_type == info.unit_type)).count(),
        members: members(store, copy),
    })
}

// ---- Services ----

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConnectParams {
    /// An array, or copies.
    pub array_id: Option<ElementRef>,
    #[serde(default)]
    pub copy_ids: Vec<ElementRef>,
    /// The mains to connect to: straight level ducts and pipes.
    pub spines: Vec<ElementRef>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Unconnected {
    pub number: String,
    pub element: ElementId,
    pub connector: String,
    pub reason: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SpineLoad {
    pub spine: ElementId,
    /// Branches into it and the flow they carry (m³/s for air and water, as the connectors).
    pub branches: usize,
    pub flow: f64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Connected {
    pub branches: usize,
    pub unconnected: Vec<Unconnected>,
    pub spines: Vec<SpineLoad>,
}

/// `unit.connect`: a branch from every open duct and pipe connector of the copies into the
/// nearest main of its system on its level.
pub(crate) fn connect(txn: &mut Transaction<'_>, p: ConnectParams) -> Result<Connected> {
    let store = txn.store().clone();
    let mut copies: Vec<ElementId> = p.copy_ids.iter().map(|r| resolve(&store, r)).collect::<Result<_>>()?;
    let mut array_guid = None;
    if let Some(a) = &p.array_id {
        let id = resolve(&store, a)?;
        let e = store.get(id).expect("resolved");
        array_recipe(e).ok_or_else(|| bad("unit.not_array", format!("element {id} is not a unit array")))?;
        let g = e.guid().to_string();
        copies.extend(store.iter().filter(|c| copy_info(c).is_some_and(|i| i.array == g)).map(Element::id));
        array_guid = Some(g);
    }
    let spines: Vec<(ElementId, crate::mep_runs::SegmentRecipe)> = p
        .spines
        .iter()
        .map(|r| {
            let id = resolve(&store, r)?;
            let s = store.get(id).and_then(crate::mep_runs::segment_recipe).ok_or_else(|| bad("unit.spine", format!("element {id} is not a duct or pipe")))?;
            Ok((id, s))
        })
        .collect::<Result<_>>()?;
    if spines.is_empty() {
        return Err(bad("unit.spine", "choose the mains to connect to"));
    }
    let mut out = Connected { branches: 0, unconnected: Vec::new(), spines: spines.iter().map(|(id, _)| SpineLoad { spine: *id, branches: 0, flow: 0.0 }).collect() };
    // Each branch splits its main at the tee: the main's pieces, by spine.
    let mut pieces: Vec<(ElementId, usize)> = spines.iter().enumerate().map(|(k, (id, _))| (*id, k)).collect();
    for copy in copies {
        let Some(info) = txn.store().get(copy).and_then(copy_info) else { continue };
        let tag = array_guid.clone().unwrap_or_else(|| info.array.clone());
        for m in members(txn.store(), copy) {
            // Segments of the unit itself are not terminals.
            if txn.store().get(m).and_then(crate::mep_runs::segment_recipe).is_some() {
                continue;
            }
            let ports: Vec<crate::mep::Port> = {
                let s = txn.store();
                let partners = crate::mep::partners(s);
                s.get(m).map(|e| crate::mep::ports(s, e)).unwrap_or_default().into_iter().filter(|p| matches!(p.connector.domain, crate::mep::Domain::Duct | crate::mep::Domain::Pipe) && !partners.contains_key(&(m, p.index))).collect()
            };
            for port in ports {
                let class = port.connector.classification;
                // The pieces of mains of its system on its level, nearest first.
                let mut near: Vec<(f64, ElementId, usize)> = pieces
                    .iter()
                    .filter_map(|(id, k)| {
                        let s = txn.store().get(*id).and_then(crate::mep_runs::segment_recipe)?;
                        if s.domain != port.connector.domain || s.level != info.level {
                            return None;
                        }
                        if let (Some(a), Some(b)) = (class, s.classification)
                            && a != b
                            && !matches!(b, crate::mep::Classification::Global)
                        {
                            return None;
                        }
                        Some((distance_to(port.position, s.start, s.end), *id, *k))
                    })
                    .collect();
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                if near.is_empty() {
                    out.unconnected.push(Unconnected { number: info.number.clone(), element: m, connector: port.connector.name.clone(), reason: "no main of its system on its level".into() });
                    continue;
                }
                let mut why = String::new();
                let mut done = false;
                for (_, target, k) in near {
                    match crate::mep_equipment::connect_into(txn, crate::mep_equipment::ConnectIntoParams { element_id: ElementRef::Id(m), connector_index: port.index, target_id: ElementRef::Id(target) }) {
                        Ok(run) => {
                            let (a, b) = (spines[k].1.start, spines[k].1.end);
                            for id in &run.segments {
                                let Some(s) = txn.store().get(*id).and_then(crate::mep_runs::segment_recipe) else { continue };
                                if distance_to_line(s.start, a, b) < 1e-3 && distance_to_line(s.end, a, b) < 1e-3 {
                                    pieces.push((*id, k));
                                } else {
                                    txn.modify(*id, |e| {
                                        e.params.insert(BRANCH_KEY.into(), Value::from(tag.as_str()));
                                    })?;
                                }
                            }
                            out.branches += 1;
                            out.spines[k].branches += 1;
                            out.spines[k].flow += port.connector.flow;
                            done = true;
                            break;
                        }
                        Err(e) => why = e.message.clone(),
                    }
                }
                if !done {
                    out.unconnected.push(Unconnected { number: info.number.clone(), element: m, connector: port.connector.name.clone(), reason: why });
                }
            }
        }
    }
    Ok(out)
}

/// The distance from a point to the infinite line through `a` and `b`.
fn distance_to_line(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l2 = ab.iter().map(|v| v * v).sum::<f64>().max(1e-12);
    let t = ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / l2;
    let q = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

fn distance_to(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l2 = ab.iter().map(|v| v * v).sum::<f64>().max(1e-12);
    let t = (((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1] + (p[2] - a[2]) * ab[2]) / l2).clamp(0.0, 1.0);
    let q = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

// ---- Suggestions (`SUGGESTIONS_UI.md`) ----

/// The unit arrays' items to review: stretches of a path that do not divide into whole bays
/// (fit warnings, with remedies), and arrays whose followed path has become shorter than a bay
/// (an overrun: a model error beyond the model's tolerance, else a warning).
pub fn suggestions(store: &Store) -> Vec<crate::suggestions::Suggestion> {
    use crate::suggestions::{Remedy, Severity, Suggestion};
    let settings = duplication::settings(store);
    let mut out = Vec::new();
    for e in store.iter() {
        let Some(rec) = array_recipe(e) else { continue };
        let Ok(t) = unit_type(store, &rec.unit_type) else { continue };
        let Ok(length) = path_length(store, &rec) else { continue };
        let guid = e.guid().to_string();
        let name = e.name.clone().unwrap_or_else(|| "Unit array".into());
        let mut ids = vec![e.id()];
        ids.extend(store.iter().filter(|c| copy_info(c).is_some_and(|c| c.array == guid)).map(|c| c.id()));
        if length + 1e-9 < t.width {
            let excess = t.width - length;
            let severity = match duplication::overrun(excess, settings.tolerance) {
                Some(duplication::Severity::ModelError) => Severity::ModelError,
                _ => Severity::FitWarning,
            };
            out.push(Suggestion {
                id: format!("unit.overrun:{guid}"),
                severity,
                title: format!("{name}: its path is {:.3} m shorter than a bay", excess),
                detail: format!("The path {name} follows is now {length:.3} m long, shorter than one {:.3} m bay of {}, so its copies were left where they were. Tolerance {:.3} m.", t.width, t.name, settings.tolerance),
                element_ids: ids,
                magnitude: excess,
                remedies: vec![Remedy { id: "detach".into(), label: "Detach from the path".into(), effect: "The array stops following its element and keeps a straight line between the path's last ends; its copies stay where they are.".into() }],
                dismissed: false,
            });
            continue;
        }
        if rec.count.is_some() {
            continue;
        }
        let stretches = fits(&rec, t.width, length, settings.precision);
        let single = stretches.len() == 1;
        for (k, s) in stretches.iter().enumerate() {
            let f = &s.fit;
            // What is left within the model's tolerance fits (a pitch rounded to the precision
            // leaves a few millimetres).
            if f.even || f.whole == 0 || f.remainder <= settings.tolerance + 1e-9 {
                continue;
            }
            let mut remedies = Vec::new();
            for o in &f.options {
                match o {
                    duplication::FitOption::AdjustPitch { count, pitch, leftover } => remedies.push(Remedy {
                        id: format!("pitch:{pitch}"),
                        label: format!("Adjust the pitch to {pitch:.3} m"),
                        effect: format!("{count} bays fill {:.3}–{:.3} m with {leftover:.3} m left; the pitch applies to the whole array.", s.from, s.to),
                    }),
                    duplication::FitOption::Margins { start, .. } if k == 0 => remedies.push(Remedy {
                        id: format!("start:{}", duplication::round_down(rec.start + start, settings.precision)),
                        label: format!("Centre the bays (first at {:.3} m)", duplication::round_down(rec.start + start, settings.precision)),
                        effect: format!("The {:.3} m left over is split, {start:.3} m at each end of the stretch.", f.remainder),
                    }),
                    duplication::FitOption::AdjustCount { count, leftover } if single && *count < f.whole => remedies.push(Remedy {
                        id: format!("count:{count}"),
                        label: format!("Limit to {count} a side"),
                        effect: format!("{count} bays a side and level, {leftover:.3} m left over."),
                    }),
                    _ => {}
                }
            }
            out.push(Suggestion {
                id: format!("unit.fit:{guid}:{k}"),
                severity: Severity::FitWarning,
                title: format!("{name}: {:.3} m left over", f.remainder),
                detail: format!("From {:.3} m to {:.3} m along the path, {} bays of {:.3} m at a {:.3} m pitch leave {:.3} m over.", s.from, s.to, f.whole, f.size, f.pitch, f.remainder),
                element_ids: ids.clone(),
                magnitude: f.remainder,
                remedies,
                dismissed: false,
            });
        }
    }
    out
}

/// Applies one of a unit array item's remedies; says what it did.
pub(crate) fn apply_remedy(txn: &mut Transaction<'_>, s: &crate::suggestions::Suggestion, remedy: &str) -> Result<String> {
    let guid = s.id.split(':').nth(1).unwrap_or_default();
    let store = txn.store().clone();
    let id = find(&store, guid).ok_or_else(|| bad("unit.not_array", "the array no longer exists"))?;
    crate::modify::check_unpinned(&store, id)?;
    let mut rec = store.get(id).and_then(array_recipe).ok_or_else(|| bad("unit.not_array", "the array no longer exists"))?;
    let (what, value) = remedy.split_once(':').unwrap_or((remedy, ""));
    let num = || value.parse::<f64>().map_err(|_| bad("suggestion.no_remedy", format!("bad remedy {remedy}")));
    let done = match what {
        "pitch" => {
            rec.pitch = Some(num()?);
            format!("pitch set to {value} m")
        }
        "start" => {
            rec.start = num()?;
            format!("first bay at {value} m")
        }
        "count" => {
            rec.count = Some(num()? as u32);
            format!("at most {value} a side")
        }
        "detach" => {
            rec.follow = None;
            let v = serde_json::to_value(&rec).expect("serialises");
            txn.modify(id, |e| {
                e.params.insert(RECIPE_KEY.into(), v);
            })?;
            return Ok("detached from its path".into());
        }
        _ => return Err(bad("suggestion.no_remedy", format!("bad remedy {remedy}"))),
    };
    validate(&store, &rec)?;
    let v = serde_json::to_value(&rec).expect("serialises");
    txn.modify(id, |e| {
        e.params.insert(RECIPE_KEY.into(), v);
    })?;
    place_copies(txn, id, &rec)?;
    Ok(done)
}
