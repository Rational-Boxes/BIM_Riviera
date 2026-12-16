// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Sprinkler grids (`PARAMETRIC_MEP.md` §3): a room, MEP space, ceiling or drawn outline
//! filled with sprinkler heads spaced to the model's fire code basis, and confirmed against it.
//!
//! - **Spacing comes from the code.** The basis's hazard class (the grid's own, else its
//!   space's, else the model's default; [`crate::fire_codes`]) gives the limits: for an
//!   area-and-spacing class, the maximum spacing `S`, wall distance `W` and area per head `A`;
//!   for a radius class (Japan) a radius `R`, every point within it of a head; for a
//!   listing class (residential heads) the head type's listed coverage area. Each axis of the
//!   outline's extent (in the grid's direction) gets the fewest heads, evenly spaced with half a
//!   space at each wall, that keep the spacing within `min(S, 2W)`; then heads are added along
//!   the wider spacing until the area (or the radius over the cell's diagonal) is met. A fixed
//!   `pitch` may be given instead: heads at it, centred, with each axis's fit reported
//!   (`DUPLICATION_ENGINE.md` §2). There is no silent default basis: with none set, creation
//!   fails offering the packs for the model's location.
//! - **Heads are real elements** (`IfcFireSuppressionTerminal`), placed by
//!   [`crate::mep_sprinklers::place`] so they hang from their ceiling and follow it, and keep
//!   their identity by cell ([column, row]) when the grid is laid out again: a head whose cell
//!   remains is moved, never remade (unless its type or ceiling changes), so its GlobalId, pipe
//!   connections and properties last.
//! - **Following.** A grid re-lays its heads when its outline changes (its room's walls, its
//!   ceiling's boundary). A change of basis or hazard class does not move heads: it re-checks,
//!   and the banner offers the new layout.
//! - **Confirmation** ([`check`]) runs on the heads as they are: every part of the outline
//!   within a head's coverage (wall distances included), no spacing over the maximum, no area
//!   per head over the maximum, no two heads closer than the minimum. Each failure is a code
//!   violation on the suggestions banner quoting its clause, source and confidence; unconfirmed
//!   values say so (E-144). Obstruction, deflector and hydraulic checks are not made yet.

use std::collections::{BTreeMap, HashMap};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::duplication::{self, FitReport};
use crate::element::{Element, NewElement};
use crate::error::{Error, Result};
use crate::fire_codes::{self, Confidence, Model};
use crate::id::{ElementId, ElementRef, GlobalId};
use crate::mep_sprinklers::{self, Mounting};
use crate::mesh_objects::{self, Category};
use crate::planar_arrays::{self, RegionArg, RegionSpec};
use crate::store::Store;
use crate::txn::Transaction;
use crate::walls::RECIPE_KEY;

pub const RECIPE: &str = "recipe.sprinkler_grid";
pub const OBJECT_TYPE: &str = "SprinklerGrid";
/// On each head: its grid and cell.
pub const HEAD_KEY: &str = "rxd:sprinkler_grid_head";
/// On the grid: what its heads were laid out to (outline signature, basis and class).
pub const STATE_KEY: &str = "rxd:sprinkler_grid_state";
/// The most heads one grid may have.
pub const MAX_HEADS: usize = 5000;

fn bad(code: &'static str, msg: impl Into<String>) -> Error {
    Error::new(code, msg)
}

/// The stored recipe of a sprinkler grid.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SprinklerGridRecipe {
    pub kind: String,
    /// The head type (GlobalId).
    pub head_type: String,
    pub region: RegionSpec,
    /// The level (GlobalId).
    pub level: String,
    /// The direction of the columns, radians from x.
    #[serde(default)]
    pub angle: f64,
    /// The grid's own hazard class (else its space's, else the model's default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hazard: Option<String>,
    /// A fixed spacing [along, across] in place of the code's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<[f64; 2]>,
    /// The heads' offset (as `sprinkler.place`'s); none: the mounting's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<f64>,
    /// Cells left empty by hand, [column, row].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<[u32; 2]>,
}

pub fn recipe(e: &Element) -> Option<SprinklerGridRecipe> {
    let v = e.param(RECIPE_KEY)?;
    (v.get("kind")?.as_str()? == RECIPE).then(|| serde_json::from_value(v.clone()).ok())?
}

/// A head's grid and cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HeadRef {
    pub grid: String,
    pub cell: [u32; 2],
}

pub fn head_of(e: &Element) -> Option<HeadRef> {
    e.param(HEAD_KEY).and_then(|v| serde_json::from_value(v.clone()).ok())
}

/// The grid an element belongs to: itself, or a head's grid while that grid exists (a head
/// whose grid was deleted is an ordinary head).
pub fn grid_of(store: &Store, e: &Element) -> Option<ElementId> {
    if recipe(e).is_some() {
        return Some(e.id());
    }
    let g = by_guid(store, &head_of(e)?.grid)?;
    store.get(g).and_then(recipe).map(|_| g)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct State {
    outline: String,
    basis: String,
}

fn state(e: &Element) -> State {
    e.param(STATE_KEY).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
}

fn by_guid(store: &Store, guid: &str) -> Option<ElementId> {
    GlobalId::parse(guid).and_then(|g| store.find_by_guid(&g))
}

// ---- Outline ----

/// What a grid fills: its outline, holes, the space whose hazard applies and the ceiling its
/// heads hang from.
#[derive(Debug, Clone)]
pub struct Outline {
    pub outer: Vec<[f64; 2]>,
    pub holes: Vec<Vec<[f64; 2]>>,
    pub space: Option<ElementId>,
    pub ceiling: Option<ElementId>,
}

impl Outline {
    pub fn contains(&self, p: [f64; 2]) -> bool {
        planar_arrays::inside(p, &self.outer) && !self.holes.iter().any(|h| planar_arrays::within(p, h))
    }

    /// The outline's plan, to the micrometre, as a short signature.
    fn signature(&self) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |v: f64| {
            for b in ((v * 1e6).round() as i64).to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for ring in std::iter::once(&self.outer).chain(&self.holes) {
            for p in ring {
                eat(p[0]);
                eat(p[1]);
            }
            // Between rings.
            eat(1e9);
        }
        format!("{h:016x}")
    }
}

fn is_ceiling(e: &Element) -> bool {
    crate::floors::slab_recipe(e).is_some_and(|(k, _)| k == crate::floors::SlabKind::Ceiling)
}

/// A point inside the outline (its middle when that is inside).
fn interior(o: &Outline) -> Option<[f64; 2]> {
    let n = o.outer.len() as f64;
    let c = [o.outer.iter().map(|p| p[0]).sum::<f64>() / n, o.outer.iter().map(|p| p[1]).sum::<f64>() / n];
    if o.contains(c) {
        return Some(c);
    }
    let lo = [o.outer.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min), o.outer.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min)];
    let hi = [o.outer.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max), o.outer.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max)];
    (1..20).flat_map(|i| (1..20).map(move |j| [lo[0] + (hi[0] - lo[0]) * i as f64 / 20.0, lo[1] + (hi[1] - lo[1]) * j as f64 / 20.0])).find(|&p| o.contains(p))
}

/// The outline a grid fills now.
pub fn outline(store: &Store, r: &SprinklerGridRecipe) -> Result<Outline> {
    let level = by_guid(store, &r.level).ok_or_else(|| bad("sprinkler.grid_level", "the grid's level no longer exists"))?;
    let mut o = match &r.region {
        RegionSpec::Host { element } => {
            let id = by_guid(store, element).ok_or_else(|| bad("sprinkler.grid_region", "the grid's room, space or ceiling no longer exists"))?;
            let e = store.get(id).expect("found");
            if e.class == "IfcSpace" {
                let g = crate::rooms::room_recipe(e).and_then(|_| crate::rooms::regenerate(store, e).ok()).or_else(|| crate::mep_spaces::geometry(store, e));
                let reg = g.and_then(|g| g.region).ok_or_else(|| bad("sprinkler.grid_region", "the room or space is not enclosed"))?;
                Outline { outer: reg.outer_ring(), holes: reg.hole_rings(), space: Some(id), ceiling: None }
            } else {
                let reg = planar_arrays::region(store, &r.region)?;
                Outline { outer: reg.outer, holes: reg.holes, space: None, ceiling: is_ceiling(e).then_some(id) }
            }
        }
        RegionSpec::Drawn { .. } => {
            let reg = planar_arrays::region(store, &r.region)?;
            Outline { outer: reg.outer, holes: reg.holes, space: None, ceiling: None }
        }
    };
    if o.space.is_none()
        && let Some(p) = interior(&o)
    {
        o.space = crate::rooms::room_at(store, level, p).or_else(|| crate::mep_spaces::space_at(store, level, p));
    }
    Ok(o)
}

// ---- Limits ----

/// The code limits a grid is laid out and checked to.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Limits {
    pub pack: String,
    pub standard: String,
    pub hazard: String,
    pub hazard_name: String,
    pub model: Model,
    /// The most a spacing may be (metres).
    pub max_spacing: f64,
    /// The most a head may be from a wall (metres): each head covers this far along each axis.
    pub max_wall: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_area: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_spacing: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    pub clause: String,
    pub source: String,
    pub confidence: Confidence,
}

impl Limits {
    fn quote(&self) -> String {
        let c = match self.confidence {
            Confidence::V => "verified in an authority's restatement",
            Confidence::S => "from secondary sources",
            Confidence::U => "unconfirmed: check against the standard (E-144)",
        };
        format!("{} {}, {} ({}; {c})", self.standard, self.hazard_name, self.clause, self.source)
    }
}

/// A head type, checked: (its id, its mounting, its listed coverage area).
fn head_type(store: &Store, guid: &str) -> Result<(ElementId, Mounting, Option<f64>)> {
    let id = by_guid(store, guid).ok_or_else(|| bad("sprinkler.grid_type", "the grid's head type no longer exists"))?;
    let t = store.get(id).expect("found");
    let ty = mesh_objects::mesh_object_type(t).ok_or_else(|| bad("mesh_object.not_a_type", format!("element {id} is not a component type")))?;
    if ty.category != Category::Sprinkler {
        return Err(bad("sprinkler.not_a_sprinkler", format!("{} is a {}, not a sprinkler", t.name.clone().unwrap_or_default(), ty.category.label())));
    }
    let m = mep_sprinklers::mounting(t);
    if m == Mounting::Sidewall {
        return Err(bad("sprinkler.grid_sidewall", "sidewall heads line walls; a grid takes ceiling heads (pendent, recessed, concealed or upright)"));
    }
    let coverage = t.param(&mep_sprinklers::key("CoverageArea")).and_then(|v| v.get("value").unwrap_or(v).as_f64()).filter(|a| *a > 0.0);
    Ok((id, m, coverage))
}

/// The limits for a grid: its basis's class for it, and its head type's listing.
pub fn limits(store: &Store, r: &SprinklerGridRecipe, space: Option<ElementId>) -> Result<Limits> {
    let (pack, h) = fire_codes::resolve(store, r.hazard.as_deref(), space)?;
    let (_, _, listed) = head_type(store, &r.head_type)?;
    let c = &h.coverage;
    let (max_spacing, max_wall, max_area) = match c.model {
        Model::AreaSpacing => {
            let s = c.max_spacing.or(c.max_area.map(f64::sqrt)).expect("validated");
            (s, c.max_wall.unwrap_or(s / 2.0), c.max_area)
        }
        // Each cell's corners within the radius: a square cell of side R√2, R/√2 from a wall.
        Model::Radius => {
            let rad = c.radius.expect("validated");
            (rad * std::f64::consts::SQRT_2, rad / std::f64::consts::SQRT_2, c.max_area)
        }
        Model::Listing => {
            let a = listed.ok_or_else(|| bad("sprinkler.no_coverage", format!("{} {} spaces heads by their listing: set the head type's coverage area (sprinkler_type.set)", pack.standard, h.name)))?;
            (a.sqrt(), a.sqrt() / 2.0, Some(a))
        }
    };
    Ok(Limits {
        pack: pack.id.clone(),
        standard: pack.standard.clone(),
        hazard: h.id.clone(),
        hazard_name: h.name.clone(),
        model: c.model,
        max_spacing,
        max_wall,
        max_area,
        min_spacing: c.min_spacing,
        radius: c.radius,
        clause: c.clause.clone(),
        source: c.source.clone(),
        confidence: c.confidence,
    })
}

// ---- Layout ----

/// How a grid was laid out.
#[derive(Debug, Clone, Default, PartialEq, Serialize, JsonSchema)]
pub struct Layout {
    pub columns: usize,
    pub rows: usize,
    /// The spacing along each axis (metres).
    pub pitch: [f64; 2],
    /// From the outline's edge to the first head along each axis.
    pub edge: [f64; 2],
    /// The outline's extent along each axis.
    pub extent: [f64; 2],
    /// Heads placed.
    pub placed: usize,
    /// Cells outside the outline or over a hole.
    pub outside: usize,
    /// Cells left empty by hand.
    pub excluded: usize,
    /// Each axis's fit, with a fixed pitch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit_u: Option<FitReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit_v: Option<FitReport>,
}

/// A head the layout places.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Head {
    pub cell: [u32; 2],
    pub point: [f64; 2],
}

fn frame(angle: f64) -> (impl Fn([f64; 2]) -> [f64; 2], impl Fn([f64; 2]) -> [f64; 2]) {
    let (c, s) = (angle.cos(), angle.sin());
    (move |p: [f64; 2]| [p[0] * c + p[1] * s, -p[0] * s + p[1] * c], move |q: [f64; 2]| [q[0] * c - q[1] * s, q[0] * s + q[1] * c])
}

/// The counts along each axis of lengths `len` that the limits allow, evenly spaced.
fn counts(len: [f64; 2], l: &Limits) -> [usize; 2] {
    let eps = 1e-9;
    let s = l.max_spacing.min(2.0 * l.max_wall);
    let mut n = len.map(|x| ((x / s) - eps).ceil().max(1.0) as usize);
    loop {
        let p = [len[0] / n[0] as f64, len[1] / n[1] as f64];
        let over = match l.model {
            Model::Radius => p[0] * p[0] + p[1] * p[1] > 4.0 * l.radius.unwrap_or(0.0).powi(2) + eps || l.max_area.is_some_and(|a| p[0] * p[1] > a + eps),
            _ => l.max_area.is_some_and(|a| p[0] * p[1] > a + eps),
        };
        if !over || n[0] * n[1] > MAX_HEADS {
            return n;
        }
        let k = if p[0] >= p[1] { 0 } else { 1 };
        n[k] += 1;
    }
}

/// The grid's heads as it would lay them out now, with its outline and limits.
pub fn layout(store: &Store, r: &SprinklerGridRecipe) -> Result<(Vec<Head>, Layout, Limits, Outline)> {
    let o = outline(store, r)?;
    let l = limits(store, r, o.space)?;
    let (to_uv, from_uv) = frame(r.angle);
    let uv: Vec<[f64; 2]> = o.outer.iter().map(|&p| to_uv(p)).collect();
    let lo = [uv.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min), uv.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min)];
    let hi = [uv.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max), uv.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max)];
    let len = [hi[0] - lo[0], hi[1] - lo[1]];
    if len.iter().any(|x| *x < 1e-6) {
        return Err(bad("sprinkler.grid_region", "the outline has no area"));
    }
    let mut lay = Layout::default();
    let (n, pitch, edge) = match r.pitch {
        None => {
            let n = counts(len, &l);
            let p = [len[0] / n[0] as f64, len[1] / n[1] as f64];
            (n, p, [p[0] / 2.0, p[1] / 2.0])
        }
        Some(p) => {
            if !p.iter().all(|x| x.is_finite() && *x > 0.0) {
                return Err(bad("sprinkler.grid_pitch", "a spacing is above zero"));
            }
            let precision = duplication::settings(store).precision;
            lay.fit_u = Some(duplication::fit(len[0], p[0], p[0], precision));
            lay.fit_v = Some(duplication::fit(len[1], p[1], p[1], precision));
            // Centred: half the remainder past the heads at each end, at most half a spacing.
            let n = [0, 1].map(|k| ((len[k] / p[k]) - 1e-9).ceil().max(1.0) as usize);
            let edge = [0, 1].map(|k| (len[k] - (n[k] - 1) as f64 * p[k]) / 2.0);
            (n, p, edge)
        }
    };
    if n[0] * n[1] > MAX_HEADS {
        return Err(bad("sprinkler.grid_too_many", format!("the grid would have {} heads; at most {MAX_HEADS}", n[0] * n[1])));
    }
    lay.columns = n[0];
    lay.rows = n[1];
    lay.pitch = pitch;
    lay.edge = edge;
    lay.extent = len;
    let mut heads = Vec::new();
    for j in 0..n[1] {
        for i in 0..n[0] {
            let cell = [i as u32, j as u32];
            if r.excluded.contains(&cell) {
                lay.excluded += 1;
                continue;
            }
            let p = from_uv([lo[0] + edge[0] + i as f64 * pitch[0], lo[1] + edge[1] + j as f64 * pitch[1]]);
            if !o.contains(p) {
                lay.outside += 1;
                continue;
            }
            heads.push(Head { cell, point: p });
        }
    }
    lay.placed = heads.len();
    Ok((heads, lay, l, o))
}

// ---- Placing ----

/// The heads of a grid now: cell → (id, point).
fn heads_of(store: &Store, guid: &str) -> Vec<(ElementId, [u32; 2], [f64; 2])> {
    store
        .iter()
        .filter_map(|e| {
            let h = head_of(e).filter(|h| h.grid == guid)?;
            let r = mesh_objects::mesh_object_recipe(e)?;
            Some((e.id(), h.cell, r.point))
        })
        .collect()
}

/// What a re-layout did to the heads.
#[derive(Debug, Clone, Default, PartialEq, Serialize, JsonSchema)]
pub struct Identity {
    /// Heads kept (moved where needed), their GlobalIds unchanged.
    pub kept: usize,
    pub added: usize,
    pub removed: usize,
    /// Heads remade because their type or ceiling changed.
    pub remade: usize,
}

fn place_heads(txn: &mut Transaction<'_>, grid: ElementId, r: &SprinklerGridRecipe) -> Result<(Layout, Limits, Identity)> {
    let store = txn.store().clone();
    let guid = store.get(grid).expect("exists").guid().to_string();
    let (heads, lay, limits, o) = layout(&store, r)?;
    let (type_id, mounting, _) = head_type(&store, &r.head_type)?;
    let level = by_guid(&store, &r.level).expect("checked by the outline");
    let mut old: BTreeMap<[u32; 2], ElementId> = BTreeMap::new();
    let mut id = Identity::default();
    for (h, cell, _) in heads_of(&store, &guid) {
        if old.insert(cell, h).is_some() {
            txn.delete(h)?;
            id.removed += 1;
        }
    }
    let ceiling_guid = |c: Option<ElementId>| c.and_then(|c| store.get(c)).map(|e| e.guid().to_string());
    for h in heads {
        // The ceiling it should hang from: the grid's, else the one over its point.
        let ceiling = o.ceiling.or_else(|| (mounting != Mounting::Upright).then(|| mep_sprinklers::ceilings_over(&store, &r.level, h.point).into_iter().next()).flatten());
        if let Some(e) = old.remove(&h.cell) {
            let x = store.get(e).expect("exists");
            let same_type = x.param("@type").and_then(Value::as_str) == Some(r.head_type.as_str());
            let same_ceiling = mesh_objects::mesh_object_recipe(x).is_some_and(|m| m.ceiling == ceiling_guid(ceiling));
            if same_type && same_ceiling {
                mesh_objects::set(txn, mesh_objects::SetParams { element_ids: vec![ElementRef::Id(e)], point: Some(h.point), level: None, offset: r.offset, rotation: Some(r.angle), mirror: None, scale: None })?;
                id.kept += 1;
                continue;
            }
            txn.delete(e)?;
            id.remade += 1;
        } else {
            id.added += 1;
        }
        let p = mep_sprinklers::PlaceParams { type_id: ElementRef::Id(type_id), point: h.point, level: ElementRef::Id(level), offset: r.offset, host_ceiling: o.ceiling.map(ElementRef::Id), host_wall: None, work_plane: false, rotation: r.angle };
        let new = mep_sprinklers::place(txn, p)?;
        let v = serde_json::to_value(HeadRef { grid: guid.clone(), cell: h.cell }).expect("serialises");
        txn.modify(new, |e| {
            e.params.insert(HEAD_KEY.into(), v);
        })?;
    }
    for (_, e) in old {
        txn.delete(e)?;
        id.removed += 1;
    }
    let s = serde_json::to_value(State { outline: o.signature(), basis: format!("{}/{}", limits.pack, limits.hazard) }).expect("serialises");
    let rv = serde_json::to_value(r).expect("serialises");
    txn.modify(grid, |e| {
        e.params.insert(RECIPE_KEY.into(), rv);
        e.params.insert(STATE_KEY.into(), s);
    })?;
    Ok((lay, limits, id))
}

/// Re-lays every grid whose outline has changed (its room's walls, its ceiling's boundary)
/// since its heads were placed: called inside every editing transaction.
pub(crate) fn follow_hosts(txn: &mut Transaction<'_>) -> Result<()> {
    let store = txn.store().clone();
    let grids: Vec<(ElementId, SprinklerGridRecipe, State)> = store.iter().filter_map(|e| Some((e.id(), recipe(e)?, state(e)))).collect();
    if grids.is_empty() || crate::groups::editing(&store).is_some() {
        return Ok(());
    }
    for (id, r, st) in grids {
        let Ok(o) = outline(&store, &r) else { continue };
        if o.signature() == st.outline {
            continue;
        }
        if let Err(e) = place_heads(txn, id, &r) {
            txn.warn(crate::txn::Warning { id: "sprinkler.grid".into(), message: format!("a sprinkler grid's outline changed but it could not be laid out again ({}); its heads were left where they were", e.message), element_ids: vec![id] });
        }
    }
    Ok(())
}

// ---- Confirmation ----

/// One way the heads fail the code.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Violation {
    /// coverage, max_spacing, max_area or min_spacing.
    pub rule: String,
    pub message: String,
    /// The size of the problem: m² uncovered, metres over or under, m² over.
    pub magnitude: f64,
    /// The heads involved (none for a coverage gap).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub heads: Vec<ElementId>,
}

/// A grid's confirmation against the basis.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Check {
    pub grid_id: ElementId,
    /// No violations.
    pub confirmed: bool,
    pub heads: usize,
    /// Area beyond every head's coverage (m², sampled).
    pub uncovered_area: f64,
    /// Boundary beyond every head's coverage (metres, sampled).
    pub uncovered_edge: f64,
    pub violations: Vec<Violation>,
    pub limits: Limits,
    /// The heads' spacing as they are, along and across: the widest gap between heads in
    /// neighbouring cells (the outline's extent where an axis has one head).
    pub spacing: [f64; 2],
    /// The layout as the grid would make it now (laid out again to the current basis).
    pub layout: Layout,
    /// Laid out to another basis or class than the current one.
    pub stale: bool,
}

/// Confirms a grid's heads, as they are, against its basis.
pub fn check(store: &Store, grid: ElementId) -> Result<Check> {
    let e = store.get(grid).ok_or_else(|| bad("element.not_found", format!("no element {grid}")))?;
    let r = recipe(e).ok_or_else(|| bad("sprinkler.not_grid", format!("element {grid} is not a sprinkler grid")))?;
    let (_, lay, l, o) = layout(store, &r)?;
    let heads = heads_of(store, &e.guid().to_string());
    let tol = duplication::settings(store).tolerance;
    let (to_uv, from_uv) = frame(r.angle);
    let at: Vec<[f64; 2]> = heads.iter().map(|h| to_uv(h.2)).collect();
    let mut v = Vec::new();
    // Coverage: every sampled point of the outline within a head's reach.
    let reach = match l.model {
        Model::Radius => l.radius.unwrap_or(0.0),
        _ => l.max_wall,
    } + tol;
    let mut buckets: HashMap<(i64, i64), Vec<[f64; 2]>> = HashMap::new();
    let key = |q: [f64; 2]| ((q[0] / reach).floor() as i64, (q[1] / reach).floor() as i64);
    for &q in &at {
        buckets.entry(key(q)).or_default().push(q);
    }
    let covered = |q: [f64; 2]| {
        let (a, b) = key(q);
        (a - 1..=a + 1).flat_map(|i| (b - 1..=b + 1).map(move |j| (i, j))).filter_map(|k| buckets.get(&k)).flatten().any(|h| match l.model {
            Model::Radius => (h[0] - q[0]).powi(2) + (h[1] - q[1]).powi(2) <= reach * reach,
            _ => (h[0] - q[0]).abs() <= reach && (h[1] - q[1]).abs() <= reach,
        })
    };
    let step = (l.max_wall / 4.0).clamp(0.1, 0.5);
    let uv: Vec<[f64; 2]> = o.outer.iter().map(|&p| to_uv(p)).collect();
    let lo = [uv.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min), uv.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min)];
    let hi = [uv.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max), uv.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max)];
    let n = [((hi[0] - lo[0]) / step).ceil() as usize, ((hi[1] - lo[1]) / step).ceil() as usize];
    let mut gap = 0usize;
    if n[0] * n[1] <= 4_000_000 {
        for j in 0..n[1] {
            for i in 0..n[0] {
                let q = [lo[0] + (i as f64 + 0.5) * step, lo[1] + (j as f64 + 0.5) * step];
                if o.contains(from_uv(q)) && !covered(q) {
                    gap += 1;
                }
            }
        }
    }
    let mut edge = 0.0;
    for ring in std::iter::once(&o.outer).chain(&o.holes) {
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            let m = (len / step).ceil().max(1.0) as usize;
            for s in 0..m {
                let t = (s as f64 + 0.5) / m as f64;
                if !covered(to_uv([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])) {
                    edge += len / m as f64;
                }
            }
        }
    }
    let uncovered_area = gap as f64 * step * step;
    if gap > 0 || edge > 0.0 {
        let reach_text = match l.model {
            Model::Radius => format!("within {:.2} m of a head", l.radius.unwrap_or(0.0)),
            _ => format!("within {:.2} m of a head along each axis (the maximum distance to a wall)", l.max_wall),
        };
        v.push(Violation {
            rule: "coverage".into(),
            message: format!("About {uncovered_area:.1} m² of the outline and {edge:.1} m of its walls are not {reach_text}."),
            magnitude: uncovered_area + edge * step,
            heads: Vec::new(),
        });
    }
    // The heads' spacing as placed (not as the grid would lay them out now: a grid laid out to
    // another basis keeps its heads until laid out again).
    let by_cell: HashMap<[u32; 2], [f64; 2]> = heads.iter().zip(&at).map(|(h, &q)| (h.1, q)).collect();
    let mut spacing = [0.0f64; 2];
    let mut paired = [false; 2];
    for (cell, q) in &by_cell {
        for k in 0..2 {
            let mut next = *cell;
            next[k] += 1;
            if let Some(n) = by_cell.get(&next) {
                spacing[k] = spacing[k].max((n[k] - q[k]).abs());
                paired[k] = true;
            }
        }
    }
    for k in 0..2 {
        if !paired[k] {
            // One head across this axis (or none): it covers the whole width.
            spacing[k] = lay.extent[k];
        }
    }
    // Spacing and area per head (area-and-spacing and listing classes).
    if l.model != Model::Radius && !heads.is_empty() {
        for (k, axis) in ["along", "across"].iter().enumerate() {
            let used = if paired[k] { spacing[k] } else { 0.0 };
            if used > l.max_spacing + tol {
                v.push(Violation { rule: "max_spacing".into(), message: format!("Heads are {used:.2} m apart {axis} the grid; the most is {:.2} m.", l.max_spacing), magnitude: used - l.max_spacing, heads: Vec::new() });
            }
        }
        if let Some(a) = l.max_area {
            let per = spacing[0] * spacing[1];
            if per > a + tol {
                v.push(Violation { rule: "max_area".into(), message: format!("Each head covers {per:.1} m² ({:.2} × {:.2} m); the most is {a:.1} m².", spacing[0], spacing[1]), magnitude: per - a, heads: Vec::new() });
            }
        }
    }
    // Minimum spacing: no two heads closer (they would wet each other's bulbs).
    if let Some(min) = l.min_spacing {
        let mut close: Vec<ElementId> = Vec::new();
        let mut worst: f64 = 0.0;
        for a in 0..heads.len() {
            for b in a + 1..heads.len() {
                let d = ((heads[a].2[0] - heads[b].2[0]).powi(2) + (heads[a].2[1] - heads[b].2[1]).powi(2)).sqrt();
                if d + tol < min {
                    worst = worst.max(min - d);
                    for h in [heads[a].0, heads[b].0] {
                        if !close.contains(&h) {
                            close.push(h);
                        }
                    }
                }
            }
        }
        if !close.is_empty() {
            v.push(Violation { rule: "min_spacing".into(), message: format!("{} heads are closer than {min:.2} m to another (by up to {worst:.2} m), unless baffled.", close.len()), magnitude: worst, heads: close });
        }
    }
    let stale = state(e).basis != format!("{}/{}", l.pack, l.hazard);
    Ok(Check { grid_id: grid, confirmed: v.is_empty(), heads: heads.len(), uncovered_area, uncovered_edge: edge, violations: v, limits: l, spacing, layout: lay, stale })
}

// ---- Commands ----

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateParams {
    /// A sprinkler type (pendent, recessed, concealed or upright heads).
    pub head_type: ElementRef,
    /// Drawn `points`, or a `host`: a room, MEP space or ceiling.
    pub region: RegionArg,
    pub level: ElementRef,
    /// The columns' direction (radians from x).
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub angle: f64,
    /// The grid's own hazard class, in the basis's terms (else its space's, else the model's).
    pub hazard: Option<String>,
    /// A fixed spacing [along, across] (metres) in place of the code's.
    pub pitch: Option<[f64; 2]>,
    /// The heads' offset (as `sprinkler.place`'s).
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub offset: Option<f64>,
    pub name: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub grid_id: ElementId,
    pub layout: Layout,
    pub identity: Identity,
    /// The confirmation against the basis: a grid that does not confirm is placed, reported
    /// here and flagged on the suggestions banner.
    pub check: Check,
}

fn region_spec(store: &Store, r: &RegionArg) -> Result<RegionSpec> {
    match (&r.points, &r.host) {
        (Some(p), None) => Ok(RegionSpec::Drawn { points: p.clone() }),
        (None, Some(h)) => {
            let id = store.resolve(h).ok_or_else(|| bad("element.not_found", "no such room, space or ceiling"))?;
            let e = store.get(id).expect("resolved");
            if e.class != "IfcSpace" && crate::sketch::sketch_of(e).is_none() {
                return Err(bad("sprinkler.grid_region", format!("element {id} is not a room, space or ceiling")));
            }
            Ok(RegionSpec::Host { element: e.guid().to_string() })
        }
        _ => Err(bad("sprinkler.grid_region", "give the outline's points or a room, space or ceiling")),
    }
}

/// `sprinkler.grid`.
pub(crate) fn create(txn: &mut Transaction<'_>, p: CreateParams) -> Result<Report> {
    let store = txn.store().clone();
    let head = crate::path_arrays::guid_of(&store, &p.head_type, "sprinkler type")?;
    let level = crate::path_arrays::guid_of(&store, &p.level, "level")?;
    let r = SprinklerGridRecipe { kind: RECIPE.into(), head_type: head, region: region_spec(&store, &p.region)?, level, angle: p.angle, hazard: p.hazard, pitch: p.pitch, offset: p.offset, excluded: Vec::new() };
    // Fails here, before anything is made, with no basis or a bad outline.
    layout(&store, &r)?;
    let grid = txn.create(NewElement::new("IfcGroup").name(p.name.unwrap_or_else(|| "Sprinkler Grid".into())).param("@ObjectType", OBJECT_TYPE).param(RECIPE_KEY, serde_json::to_value(&r).expect("serialises")))?;
    let (layout, _, identity) = place_heads(txn, grid, &r)?;
    Ok(Report { grid_id: grid, layout, identity, check: check(txn.store(), grid)? })
}

fn resolve(store: &Store, r: &ElementRef) -> Result<(ElementId, SprinklerGridRecipe)> {
    let id = store.resolve(r).ok_or_else(|| bad("element.not_found", "no such grid"))?;
    let rec = recipe(store.get(id).expect("resolved")).ok_or_else(|| bad("sprinkler.not_grid", format!("element {id} is not a sprinkler grid")))?;
    Ok((id, rec))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetParams {
    pub grid_id: ElementRef,
    pub head_type: Option<ElementRef>,
    pub region: Option<RegionArg>,
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub angle: Option<f64>,
    pub hazard: Option<String>,
    /// Back to the space's or the model's hazard class.
    #[serde(default)]
    pub clear_hazard: bool,
    pub pitch: Option<[f64; 2]>,
    /// Back to the code's spacing.
    #[serde(default)]
    pub clear_pitch: bool,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub offset: Option<f64>,
    /// Cells [column, row] to leave empty.
    #[serde(default)]
    pub exclude: Vec<[u32; 2]>,
    /// Excluded cells to fill again.
    #[serde(default)]
    pub include: Vec<[u32; 2]>,
    /// Fill every excluded cell again.
    #[serde(default)]
    pub include_all: bool,
}

/// `sprinkler.set_grid`: changes a grid and lays it out again, to the current basis.
pub(crate) fn set(txn: &mut Transaction<'_>, p: SetParams) -> Result<Report> {
    let store = txn.store().clone();
    let (id, mut r) = resolve(&store, &p.grid_id)?;
    if let Some(t) = &p.head_type {
        r.head_type = crate::path_arrays::guid_of(&store, t, "sprinkler type")?;
    }
    if let Some(g) = &p.region {
        r.region = region_spec(&store, g)?;
    }
    if let Some(a) = p.angle {
        r.angle = a;
    }
    if p.clear_hazard {
        r.hazard = None;
    }
    if let Some(h) = p.hazard {
        r.hazard = Some(h);
    }
    if p.clear_pitch {
        r.pitch = None;
    }
    if let Some(x) = p.pitch {
        r.pitch = Some(x);
    }
    if let Some(o) = p.offset {
        r.offset = Some(o);
    }
    if p.include_all {
        r.excluded.clear();
    }
    r.excluded.retain(|c| !p.include.contains(c));
    for c in p.exclude {
        if !r.excluded.contains(&c) {
            r.excluded.push(c);
        }
    }
    let (layout, _, identity) = place_heads(txn, id, &r)?;
    Ok(Report { grid_id: id, layout, identity, check: check(txn.store(), id)? })
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GridParams {
    pub grid_id: ElementRef,
}

/// `sprinkler.grid_check`.
pub(crate) fn check_command(store: &Store, p: GridParams) -> Result<Check> {
    let (id, _) = resolve(store, &p.grid_id)?;
    check(store, id)
}

/// One grid, listed.
#[derive(Debug, Serialize, JsonSchema)]
pub struct GridInfo {
    pub grid_id: ElementId,
    pub name: String,
    pub recipe: SprinklerGridRecipe,
    /// Its heads: id and cell.
    pub heads: Vec<(ElementId, [u32; 2])>,
    /// Its confirmation, or why it cannot be checked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Check>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// `sprinkler.grids`.
pub(crate) fn list(store: &Store, _: Option<Value>) -> Result<Vec<GridInfo>> {
    Ok(store
        .iter()
        .filter_map(|e| {
            let r = recipe(e)?;
            let c = check(store, e.id());
            Some(GridInfo {
                grid_id: e.id(),
                name: e.name.clone().unwrap_or_default(),
                heads: heads_of(store, &e.guid().to_string()).into_iter().map(|h| (h.0, h.1)).collect(),
                recipe: r,
                problem: c.as_ref().err().map(|e| e.message.clone()),
                check: c.ok(),
            })
        })
        .collect())
}

/// `sprinkler.release_grid`: the heads become ordinary heads and the grid goes.
pub(crate) fn release(txn: &mut Transaction<'_>, p: GridParams) -> Result<usize> {
    let store = txn.store().clone();
    let (id, _) = resolve(&store, &p.grid_id)?;
    let heads = heads_of(&store, &store.get(id).expect("resolved").guid().to_string());
    for (h, _, _) in &heads {
        txn.modify(*h, |e| {
            e.params.remove(HEAD_KEY);
        })?;
    }
    txn.delete(id)?;
    Ok(heads.len())
}

// ---- Suggestions ----

/// Grids that do not confirm against the basis, grids whose basis is unset, and grids laid
/// out to another basis or class than the current one.
pub fn suggestions(store: &Store) -> Vec<crate::suggestions::Suggestion> {
    use crate::suggestions::{Remedy, Severity, Suggestion};
    let grids: Vec<(ElementId, String, String, SprinklerGridRecipe)> = store.iter().filter_map(|e| Some((e.id(), e.guid().to_string(), e.name.clone().unwrap_or_else(|| "Sprinkler grid".into()), recipe(e)?))).collect();
    if grids.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if fire_codes::basis(store).is_none() {
        let suggested = fire_codes::get_basis(store, None).map(|b| b.suggested).unwrap_or_default();
        out.push(Suggestion {
            id: "sprinkler.basis".into(),
            severity: Severity::ModelError,
            title: "Choose the fire code basis: sprinkler grids cannot be confirmed".into(),
            detail: format!(
                "The model has {} sprinkler grid(s) but no fire code basis, so none can be checked. Choose one in Model Properties › Fire Code (fire_code.set_basis){}.",
                grids.len(),
                if suggested.is_empty() { String::new() } else { format!("; for this model's location: {}", suggested.join(", ")) }
            ),
            element_ids: grids.iter().map(|g| g.0).collect(),
            magnitude: grids.len() as f64,
            remedies: Vec::new(),
            dismissed: false,
        });
        return out;
    }
    for (id, guid, name, r) in grids {
        let c = match check(store, id) {
            Ok(c) => c,
            Err(e) => {
                out.push(Suggestion { id: format!("sprinkler.grid:{guid}:error"), severity: Severity::ModelError, title: format!("{name}: {}", e.message), detail: format!("{name} cannot be laid out or checked: {}", e.message), element_ids: vec![id], magnitude: 1.0, remedies: Vec::new(), dismissed: false });
                continue;
            }
        };
        let relayout = |what: &str| Remedy { id: "relayout".into(), label: "Lay out to the code".into(), effect: format!("{what}Heads spaced to {} {} ({:.2} m at most, {}).", c.limits.standard, c.limits.hazard_name, c.limits.max_spacing.min(2.0 * c.limits.max_wall), c.limits.max_area.map(|a| format!("{a:.1} m² a head")).unwrap_or_else(|| "radius coverage".into())) };
        for v in &c.violations {
            let mut remedies = Vec::new();
            if r.pitch.is_some() || !r.excluded.is_empty() || c.stale {
                remedies.push(relayout(if r.excluded.is_empty() { "" } else { "Excluded cells filled again. " }));
            }
            let mut ids = vec![id];
            ids.extend(v.heads.iter().copied());
            out.push(Suggestion {
                id: format!("sprinkler.grid:{guid}:{}", v.rule),
                severity: Severity::CodeViolation,
                title: format!("{name}: {}", v.message),
                detail: format!("{} Limit: {}.{}", v.message, c.limits.quote(), if remedies.is_empty() { " The outline's shape leaves this: exclude or add heads by hand, or change the outline." } else { "" }),
                element_ids: ids,
                magnitude: v.magnitude,
                remedies,
                dismissed: false,
            });
        }
        for (k, f) in [&c.layout.fit_u, &c.layout.fit_v].into_iter().enumerate() {
            let Some(f) = f.as_ref().filter(|f| !f.even) else { continue };
            let axis = if k == 0 { "along" } else { "across" };
            // The same heads, evenly spaced: half a space at each wall.
            let count = if k == 0 { c.layout.columns } else { c.layout.rows };
            let size = c.layout.extent[k] / count as f64;
            let remedies = vec![Remedy { id: format!("even:{k}"), label: format!("Even {axis}: {size:.3} m"), effect: format!("{count} heads {axis} at {size:.3} m, half a space from each wall.") }, relayout("")];
            out.push(Suggestion {
                id: format!("sprinkler.grid:{guid}:fit:{k}"),
                severity: Severity::FitWarning,
                title: format!("{name}: {:.2} m spacing {axis} leaves {:.3} m", f.pitch, f.remainder),
                detail: format!("The fixed spacing of {:.3} m {axis} the grid does not divide the outline's {:.3} m: {} whole spaces and {:.3} m over, split between the two walls.", f.pitch, f.usable, f.whole, f.remainder),
                element_ids: vec![id],
                magnitude: f.remainder,
                remedies,
                dismissed: false,
            });
        }
        if c.stale && c.violations.is_empty() {
            out.push(Suggestion {
                id: format!("sprinkler.grid:{guid}:basis"),
                severity: Severity::Advisory,
                title: format!("{name}: laid out to another basis or hazard class"),
                detail: format!("{name}'s heads were laid out to another code basis or hazard class; they still confirm against {} {}. Laying out again would make {} heads ({} now).", c.limits.standard, c.limits.hazard_name, c.layout.placed, c.heads),
                element_ids: vec![id],
                magnitude: (c.layout.placed as f64 - c.heads as f64).abs(),
                remedies: vec![relayout("")],
                dismissed: false,
            });
        }
    }
    out
}

pub(crate) fn apply_remedy(txn: &mut Transaction<'_>, s: &crate::suggestions::Suggestion, remedy: &str) -> Result<String> {
    let id = *s.element_ids.first().ok_or_else(|| bad("suggestion.no_remedy", "no grid"))?;
    let store = txn.store().clone();
    let (_, mut r) = resolve(&store, &ElementRef::Id(id))?;
    match remedy {
        "relayout" => {
            r.pitch = None;
            r.excluded.clear();
        }
        _ => {
            let k: usize = remedy.strip_prefix("even:").and_then(|k| k.parse().ok()).filter(|k| *k < 2).ok_or_else(|| bad("suggestion.no_remedy", format!("bad remedy {remedy}")))?;
            let (_, lay, _, _) = layout(&store, &r)?;
            let mut p = r.pitch.ok_or_else(|| bad("suggestion.no_remedy", "the grid has no fixed spacing"))?;
            p[k] = lay.extent[k] / if k == 0 { lay.columns } else { lay.rows } as f64;
            r.pitch = Some(p);
        }
    }
    let (lay, _, _) = place_heads(txn, id, &r)?;
    Ok(format!("laid out again: {} heads, {:.2} × {:.2} m", lay.placed, lay.pitch[0], lay.pitch[1]))
}
