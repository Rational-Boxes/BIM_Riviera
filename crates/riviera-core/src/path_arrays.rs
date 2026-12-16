// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Array along a path (ARC-MOD-033): a component repeated along a path, staying parametric even
//! when the component is a plain mesh.
//!
//! A path array is one element (an `IfcElementAssembly`, `ObjectType` "PathArray") with a
//! `recipe.path_array`: its source components (custom object types, with weights when there are
//! several), its path, the distribution and its options. Its members are generated from them
//! whenever it regenerates, so they follow the path element when it changes:
//!
//! - **Paths**: drawn (a polyline, possibly closed; an arc through three points; a spline through
//!   points), or picked: a wall's location line (straight or curved), a grid line, or the edges of
//!   a host with a boundary sketch (a floor, ceiling or deck), one closed loop, with the copies on
//!   the host's top.
//! - **Distribution**: a number of copies, a fixed distance (the remainder at the start, the end
//!   or both), or a maximum or minimum spacing. **Corners**: spaced through them, a copy at every
//!   corner with the rest spaced along each side (with a count per side), or corners left empty.
//! - **Orientation**: along the path, fixed, or facing outward or inward (perpendicular; for a
//!   closed path, away from or towards its inside), plus an offset.
//! - **Variation** (seeded, stable): a random turn within a range, a random scale within a range,
//!   a weighted choice among the sources, and a random offset across the path.
//! - **Members** can be excluded by index; Unarray turns them into independent copies.
//!
//! In IFC each member is an element of its component's class with an `IfcMappedItem` of the
//! type's representation map, aggregated by the array.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::element::{Element, NewElement};
use crate::error::{Error, Result};
use crate::id::{ElementId, ElementRef, GlobalId};
use crate::mesh_objects::{self, MeshObjectGeometry, Placement};
use crate::store::Store;
use crate::walls::RECIPE_KEY;

use crate::duplication;
pub use crate::duplication::{
    path_geometry, path_spec, Corners, Distribution, Justify, Mode, Orientation, PathArg,
    PathGeometry, PathSpec, Shape, Variation,
};
use crate::duplication::random;

pub const RECIPE: &str = "recipe.path_array";
pub const CLASS: &str = "IfcElementAssembly";
/// Most members an array may have.
pub const MAX_MEMBERS: usize = 10_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Height {
    /// On the array's level, plus its offset.
    #[default]
    Level,
    /// On the host's top (host edges only), plus the offset.
    HostTop,
    /// Hung under the host (a ceiling's underside, for luminaires and sprinklers): each copy's
    /// top at the underside, plus the offset.
    HostBottom,
}

/// The underside of a floor or ceiling `guid` (absolute).
pub fn host_bottom(store: &Store, guid: &str) -> Option<f64> {
    let e = GlobalId::parse(guid).and_then(|g| store.find_by_guid(&g)).and_then(|id| store.get(id))?;
    crate::floors::regenerate(store, e).ok().map(|g| g.top - g.thickness)
}

/// How far a component type's mesh rises above its insertion point (scaled): a copy hung
/// under a host is lowered by it, so its top meets the underside.
pub fn mesh_top(store: &Store, ty: &str) -> f64 {
    mesh_objects::type_geometry(store, ty)
        .map(|(_, t, m)| m.positions.iter().map(|p| f64::from(p[2])).fold(0.0, f64::max) * t.scale)
        .unwrap_or(0.0)
}

/// Whether `guid` is a ceiling (its copies hang under it by default).
pub fn is_ceiling(store: &Store, guid: &str) -> bool {
    GlobalId::parse(guid)
        .and_then(|g| store.find_by_guid(&g))
        .and_then(|id| store.get(id))
        .and_then(crate::floors::slab_recipe)
        .is_some_and(|(k, _)| k == crate::floors::SlabKind::Ceiling)
}

/// A source component and its weight in a random choice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Source {
    /// The custom object type (GlobalId).
    pub r#type: String,
    #[serde(default = "one")]
    pub weight: f64,
}

fn one() -> f64 {
    1.0
}

fn yes() -> bool {
    true
}

/// The stored recipe of a path array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PathArrayRecipe {
    pub kind: String,
    pub sources: Vec<Source>,
    pub path: PathSpec,
    /// The level (GlobalId).
    pub level: String,
    #[serde(default)]
    pub offset: f64,
    pub distribution: Distribution,
    #[serde(default = "yes")]
    pub include_start: bool,
    #[serde(default = "yes")]
    pub include_end: bool,
    #[serde(default)]
    pub start_inset: f64,
    #[serde(default)]
    pub end_inset: f64,
    #[serde(default)]
    pub corners: Corners,
    #[serde(default)]
    pub orientation: Orientation,
    #[serde(default)]
    pub rotation_offset: f64,
    #[serde(default)]
    pub variation: Variation,
    #[serde(default)]
    pub height: Height,
    /// Excluded members, by index.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<usize>,
}

pub fn path_array_recipe(e: &Element) -> Option<PathArrayRecipe> {
    let v = e.param(RECIPE_KEY)?;
    (v.get("kind")?.as_str()? == RECIPE).then(|| serde::Deserialize::deserialize(v).ok())?
}

/// One generated copy.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Member {
    pub index: usize,
    pub point: [f64; 2],
    pub z: f64,
    /// Counter-clockwise from x (radians).
    pub rotation: f64,
    /// Its extra scale (variation), times the type's own.
    pub scale: f64,
    /// Its component type (GlobalId).
    pub r#type: String,
    /// A planar array's cell, [column, row].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<[u32; 2]>,
    /// Mirrored (a planar array's alternate rows).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mirrored: bool,
}

impl Member {
    /// What identifies the copy within its array across changes: its cell, else its index. Its
    /// IFC GlobalId is derived from the array's and this.
    pub fn key(&self) -> String {
        match self.cell {
            Some([c, r]) => format!("cell {c},{r}"),
            None => format!("index {}", self.index),
        }
    }
}

/// The array's copies as it is now (excluded ones left out).
pub fn members(store: &Store, r: &PathArrayRecipe) -> Result<Vec<Member>> {
    if r.sources.is_empty() {
        return Err(Error::new("array.no_source", "the array has no component"));
    }
    let g = path_geometry(store, &r.path)?;
    let run = duplication::Run::new(&g);
    let dist = run.distances(
        &r.distribution,
        (r.include_start, r.include_end),
        (r.start_inset, r.end_inset),
        r.corners,
    )?;
    if dist.len() > MAX_MEMBERS {
        return Err(Error::new(
            "array.too_many",
            format!(
                "the array would have {} copies; at most {MAX_MEMBERS}",
                dist.len()
            ),
        ));
    }
    // A closed path's inside is on the left when it runs counter-clockwise.
    let ccw = !g.closed || crate::sketch::signed_area(&g.points) >= 0.0;
    let bottom = match (&r.height, &r.path) {
        (Height::HostBottom, PathSpec::HostEdges { element, .. }) => host_bottom(store, element),
        _ => None,
    };
    let z = match (r.height, g.host_top) {
        (Height::HostTop, Some(top)) => top + r.offset,
        (Height::HostBottom, _) if bottom.is_some() => bottom.expect("some") + r.offset,
        _ => crate::levels::elevation_of(store, &r.level)? + r.offset,
    };
    let total_weight: f64 = r.sources.iter().map(|s| s.weight.max(0.0)).sum();
    let mut out = Vec::with_capacity(dist.len());
    for (index, d) in dist.into_iter().enumerate() {
        if r.excluded.contains(&index) {
            continue;
        }
        let (mut p, t) = run.at(d);
        let right = [t[1], -t[0]];
        let outward = if ccw { right } else { [-right[0], -right[1]] };
        let base = match r.orientation {
            Orientation::Follow => t[1].atan2(t[0]),
            Orientation::Fixed => 0.0,
            Orientation::Outward => outward[1].atan2(outward[0]),
            Orientation::Inward => (-outward[1]).atan2(-outward[0]),
        };
        let v = &r.variation;
        let mut rotation = base + r.rotation_offset;
        if let Some([lo, hi]) = v.rotation {
            rotation += lo + (hi - lo) * random(v.seed, index, 1);
        }
        let scale = v
            .scale
            .map_or(1.0, |[lo, hi]| lo + (hi - lo) * random(v.seed, index, 2));
        if v.jitter > 0.0 {
            let j = (random(v.seed, index, 3) * 2.0 - 1.0) * v.jitter;
            p = [p[0] + right[0] * j, p[1] + right[1] * j];
        }
        let source = if r.sources.len() == 1 || total_weight <= 0.0 {
            &r.sources[0]
        } else {
            let mut pick = random(v.seed, index, 4) * total_weight;
            r.sources
                .iter()
                .find(|s| {
                    pick -= s.weight.max(0.0);
                    pick < 0.0
                })
                .unwrap_or(&r.sources[0])
        };
        let z = if bottom.is_some() { z - mesh_top(store, &source.r#type) } else { z };
        out.push(Member {
            index,
            point: p,
            z,
            rotation,
            scale,
            r#type: source.r#type.clone(),
            cell: None,
            mirrored: false,
        });
    }
    Ok(out)
}

/// A member's mesh, placed.
pub fn member_geometry(store: &Store, m: &Member) -> Result<MeshObjectGeometry> {
    let (type_id, ty, mesh) = mesh_objects::type_geometry(store, &m.r#type)?;
    Ok(MeshObjectGeometry {
        type_id,
        placement: Placement {
            origin: [m.point[0], m.point[1], m.z],
            rotation: m.rotation,
            mirror: m.mirrored,
            scale: ty.scale * m.scale,
            tilt: crate::mesh_objects::IDENTITY,
        },
        ty,
        mesh,
    })
}

/// The level (GlobalId) of a path or planar array.
pub fn level_of(e: &Element) -> Option<String> {
    path_array_recipe(e).map(|r| r.level).or_else(|| crate::planar_arrays::recipe(e).map(|r| r.level))
}

/// Whether `e` is an array of components made from its recipe (a path or planar array).
pub fn is_array(e: &Element) -> bool {
    path_array_recipe(e).is_some() || crate::planar_arrays::recipe(e).is_some()
}

/// Every path and planar array that regenerates, with its members' geometry.
pub fn all(store: &Store) -> Vec<(ElementId, Vec<(Member, MeshObjectGeometry)>)> {
    store
        .iter()
        .filter_map(|e| {
            let ms = match (path_array_recipe(e), crate::planar_arrays::recipe(e)) {
                (Some(r), _) => members(store, &r).ok()?,
                (None, Some(r)) => crate::planar_arrays::layout(store, &r).ok()?.0,
                (None, None) => return None,
            };
            let gs = ms
                .into_iter()
                .filter_map(|m| {
                    let g = member_geometry(store, &m).ok()?;
                    Some((m, g))
                })
                .collect();
            Some((e.id(), gs))
        })
        .collect()
}

/// Whether the array uses `guid` (a source type, its level, or its path element).
pub fn uses(r: &PathArrayRecipe, guid: &str) -> bool {
    r.level == guid
        || r.sources.iter().any(|s| s.r#type == guid)
        || match &r.path {
            PathSpec::Element { element } | PathSpec::HostEdges { element, .. } => element == guid,
            PathSpec::Drawn { .. } => false,
        }
}

// ---- Commands ----

/// A source to repeat: a custom object type, or a library item (loaded as a type).
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceArg {
    pub type_id: Option<ElementRef>,
    #[schemars(extend("x-riviera-file" = "library_read"))]
    pub library: Option<String>,
    pub item: Option<String>,
    #[serde(default = "one")]
    pub weight: f64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AlongPathParams {
    /// The components to repeat; with several, each copy is a weighted random choice.
    pub sources: Vec<SourceArg>,
    pub path: PathArg,
    pub level: ElementRef,
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub offset: f64,
    pub distribution: Distribution,
    #[serde(default = "yes")]
    pub include_start: bool,
    #[serde(default = "yes")]
    pub include_end: bool,
    #[serde(default)]
    pub start_inset: f64,
    #[serde(default)]
    pub end_inset: f64,
    #[serde(default)]
    pub corners: Corners,
    #[serde(default)]
    pub orientation: Orientation,
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub rotation_offset: f64,
    #[serde(default)]
    pub variation: Variation,
    /// Default: under a ceiling, on another host's top, else on the level.
    pub height: Option<Height>,
    pub name: Option<String>,
}

pub(crate) fn guid_of(store: &Store, r: &ElementRef, what: &str) -> Result<String> {
    let id = store
        .resolve(r)
        .ok_or_else(|| Error::new("element.not_found", format!("no such {what}")))?;
    Ok(store.get(id).expect("resolved").guid().to_string())
}

pub(crate) fn resolve_sources(
    txn: &mut crate::txn::Transaction<'_>,
    sources: &[SourceArg],
) -> Result<Vec<Source>> {
    if sources.is_empty() {
        return Err(Error::new("array.no_source", "give a component to repeat"));
    }
    sources
        .iter()
        .map(|s| {
            let id = match (&s.type_id, &s.library, &s.item) {
                (Some(t), None, None) => txn
                    .store()
                    .resolve(t)
                    .ok_or_else(|| Error::new("element.not_found", "no such type"))?,
                (None, Some(l), Some(i)) => crate::library::load_item(txn, l, i)?,
                _ => {
                    return Err(Error::new(
                        "array.bad_source",
                        "a source is a type_id, or a library and an item",
                    ));
                }
            };
            let e = txn.store().get(id).expect("resolved");
            if mesh_objects::mesh_object_type(e).is_none() {
                return Err(Error::new(
                    "array.bad_source",
                    format!("element {id} is not a component type (an imported custom object)"),
                ));
            }
            Ok(Source {
                r#type: e.guid().to_string(),
                weight: s.weight,
            })
        })
        .collect()
}

fn write(txn: &mut crate::txn::Transaction<'_>, id: ElementId, r: &PathArrayRecipe) -> Result<()> {
    let value = serde_json::to_value(r).expect("serialises");
    txn.modify(id, |e| {
        e.params.insert(RECIPE_KEY.into(), value);
    })?;
    let store = txn.store().clone();
    members(&store, r)?;
    Ok(())
}

/// Array along Path (`array.along_path`).
pub(crate) fn along_path(
    txn: &mut crate::txn::Transaction<'_>,
    p: AlongPathParams,
) -> Result<ElementId> {
    let sources = resolve_sources(txn, &p.sources)?;
    let store = txn.store().clone();
    let path = path_spec(&store, &p.path)?;
    let level = guid_of(&store, &p.level, "level")?;
    let height = p.height.unwrap_or(match &path {
        PathSpec::HostEdges { element, .. } if is_ceiling(&store, element) => Height::HostBottom,
        PathSpec::HostEdges { .. } => Height::HostTop,
        _ => Height::Level,
    });
    let r = PathArrayRecipe {
        kind: RECIPE.into(),
        sources,
        path,
        level,
        offset: p.offset,
        distribution: p.distribution,
        include_start: p.include_start,
        include_end: p.include_end,
        start_inset: p.start_inset,
        end_inset: p.end_inset,
        corners: p.corners,
        orientation: p.orientation,
        rotation_offset: p.rotation_offset,
        variation: p.variation,
        height,
        excluded: Vec::new(),
    };
    members(&store, &r)?;
    let name = p.name.unwrap_or_else(|| "Path Array".into());
    txn.create(
        NewElement::new(CLASS)
            .name(name)
            .param("@PredefinedType", "USERDEFINED")
            .param("@ObjectType", "PathArray")
            .param(RECIPE_KEY, serde_json::to_value(&r).expect("serialises")),
    )
}

fn resolve(store: &Store, r: &ElementRef) -> Result<(ElementId, PathArrayRecipe)> {
    let id = store
        .resolve(r)
        .ok_or_else(|| Error::new("element.not_found", "no such array"))?;
    let rec = path_array_recipe(store.get(id).expect("resolved")).ok_or_else(|| {
        Error::new(
            "array.not_path_array",
            format!("element {id} is not a path array"),
        )
    })?;
    Ok((id, rec))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetParams {
    pub array_id: ElementRef,
    pub sources: Option<Vec<SourceArg>>,
    pub path: Option<PathArg>,
    pub level: Option<ElementRef>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub offset: Option<f64>,
    pub distribution: Option<Distribution>,
    pub include_start: Option<bool>,
    pub include_end: Option<bool>,
    pub start_inset: Option<f64>,
    pub end_inset: Option<f64>,
    pub corners: Option<Corners>,
    pub orientation: Option<Orientation>,
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub rotation_offset: Option<f64>,
    pub variation: Option<Variation>,
    pub height: Option<Height>,
    /// Pick a new random arrangement (a new seed).
    #[serde(default)]
    pub reseed: bool,
}

/// Changes a path array (`array.set`); omitted values are kept.
pub(crate) fn set(txn: &mut crate::txn::Transaction<'_>, p: SetParams) -> Result<()> {
    let store = txn.store().clone();
    let (id, mut r) = resolve(&store, &p.array_id)?;
    crate::modify::check_unpinned(&store, id)?;
    if let Some(s) = &p.sources {
        r.sources = resolve_sources(txn, s)?;
    }
    let store = txn.store().clone();
    if let Some(path) = &p.path {
        r.path = path_spec(&store, path)?;
    }
    if let Some(l) = &p.level {
        r.level = guid_of(&store, l, "level")?;
    }
    macro_rules! take {
        ($($f:ident),*) => { $( if let Some(v) = p.$f { r.$f = v; } )* };
    }
    take!(
        offset,
        include_start,
        include_end,
        start_inset,
        end_inset,
        corners,
        orientation,
        rotation_offset,
        height
    );
    if let Some(d) = p.distribution {
        r.distribution = d;
    }
    if let Some(v) = p.variation {
        r.variation = v;
    }
    if p.reseed {
        r.variation.seed = r.variation.seed.wrapping_add(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
    }
    write(txn, id, &r)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MemberParams {
    pub array_id: ElementRef,
    /// The member's index, or `"all"` (restore only).
    pub index: Value,
}

/// Excludes a member, leaving a gap (`array.exclude_member`).
pub(crate) fn exclude_member(txn: &mut crate::txn::Transaction<'_>, p: MemberParams) -> Result<()> {
    let store = txn.store().clone();
    let (id, mut r) = resolve(&store, &p.array_id)?;
    let i = p
        .index
        .as_u64()
        .ok_or_else(|| Error::new("array.bad_index", "give the member's index"))?
        as usize;
    if !r.excluded.contains(&i) {
        r.excluded.push(i);
        r.excluded.sort_unstable();
    }
    write(txn, id, &r)
}

/// Restores an excluded member, or all (`array.restore_member`).
pub(crate) fn restore_member(txn: &mut crate::txn::Transaction<'_>, p: MemberParams) -> Result<()> {
    let store = txn.store().clone();
    let (id, mut r) = resolve(&store, &p.array_id)?;
    if p.index.as_str() == Some("all") {
        r.excluded.clear();
    } else {
        let i =
            p.index.as_u64().ok_or_else(|| {
                Error::new("array.bad_index", "give the member's index or \"all\"")
            })? as usize;
        r.excluded.retain(|x| *x != i);
    }
    write(txn, id, &r)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArrayParams {
    pub array_id: ElementRef,
}

/// The members of a path array as it is now (`array.members`).
pub(crate) fn list_members(store: &Store, p: ArrayParams) -> Result<Vec<Member>> {
    let (_, r) = resolve(store, &p.array_id)?;
    members(store, &r)
}

/// Unarray: the members become independent custom objects, and the array goes
/// (`array.unarray`).
pub(crate) fn unarray(
    txn: &mut crate::txn::Transaction<'_>,
    p: ArrayParams,
) -> Result<Vec<ElementId>> {
    let store = txn.store().clone();
    let id = store
        .resolve(&p.array_id)
        .ok_or_else(|| Error::new("element.not_found", "no such array"))?;
    let e = store.get(id).expect("resolved");
    let (level, list) = match (path_array_recipe(e), crate::planar_arrays::recipe(e)) {
        (Some(r), _) => (r.level.clone(), members(&store, &r)?),
        (None, Some(r)) => (r.level.clone(), crate::planar_arrays::layout(&store, &r)?.0),
        (None, None) => {
            return Err(Error::new("array.not_path_array", format!("element {id} is not a path or planar array")));
        }
    };
    crate::modify::check_unpinned(&store, id)?;
    let level_z = crate::levels::elevation_of(&store, &level)?;
    let mut out = Vec::new();
    for m in list {
        let (type_id, _, _) = mesh_objects::type_geometry(&store, &m.r#type)?;
        out.push(mesh_objects::place(
            txn,
            mesh_objects::PlaceParams {
                type_id: ElementRef::Id(type_id),
                point: m.point,
                level: ElementRef::Guid(GlobalId::parse(&level).expect("a guid")),
                offset: m.z - level_z,
                rotation: m.rotation,
                mirror: m.mirrored,
                scale: m.scale,
            },
        )?);
    }
    txn.delete(id)?;
    Ok(out)
}

/// Moves, turns or mirrors a path array with a drawn path (Move, Copy, Rotate, Mirror). An array
/// on a picked path follows its element instead.
pub(crate) fn transform(
    txn: &mut crate::txn::Transaction<'_>,
    id: ElementId,
    x: &dyn Fn([f64; 2]) -> [f64; 2],
    turn: f64,
    mirror: Option<f64>,
    dz: f64,
) -> Result<()> {
    let store = txn.store().clone();
    let mut r = path_array_recipe(store.get(id).expect("exists")).expect("a path array");
    match &mut r.path {
        PathSpec::Drawn { points, .. } => {
            for p in points.iter_mut() {
                *p = x(*p);
            }
            if mirror.is_some() {
                // The path now runs the other way round; reversing keeps "outward" outward.
                points.reverse();
                std::mem::swap(&mut r.include_start, &mut r.include_end);
                std::mem::swap(&mut r.start_inset, &mut r.end_inset);
            }
        }
        _ => {
            return Err(Error::new(
                "array.follows_path",
                "this array follows its path element: move the element, or redraw the path",
            ));
        }
    }
    if mirror.is_none() && r.orientation == Orientation::Fixed {
        r.rotation_offset += turn;
    }
    r.offset += dz;
    write(txn, id, &r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::duplication::spaced;

    #[test]
    fn spacing_modes() {
        let d = |m, v, closed, ends| spaced(10.0, m, v, Justify::Start, closed, ends).unwrap();
        assert_eq!(
            d(Mode::Number, 3.0, false, (true, true)),
            vec![0.0, 5.0, 10.0]
        );
        assert_eq!(
            d(Mode::Number, 2.0, false, (false, false)),
            vec![10.0 / 3.0, 20.0 / 3.0]
        );
        assert_eq!(
            d(Mode::Number, 4.0, true, (true, true)),
            vec![0.0, 2.5, 5.0, 7.5]
        );
        assert_eq!(
            d(Mode::Fixed, 3.0, false, (true, true)),
            vec![0.0, 3.0, 6.0, 9.0]
        );
        let c = spaced(10.0, Mode::Fixed, 3.0, Justify::Centre, false, (true, true)).unwrap();
        assert!((c[0] - 0.5).abs() < 1e-12);
        assert_eq!(d(Mode::Max, 3.0, false, (true, true)).len(), 5); // 4 spaces of 2.5
        assert_eq!(d(Mode::Min, 3.0, false, (true, true)).len(), 4); // 3 spaces of 3.33
    }

    #[test]
    fn random_is_stable_and_spread() {
        assert_eq!(random(7, 3, 1), random(7, 3, 1));
        assert_ne!(random(7, 3, 1), random(8, 3, 1));
        let v: Vec<f64> = (0..1000).map(|i| random(1, i, 1)).collect();
        assert!(v.iter().all(|x| (0.0..1.0).contains(x)));
        let mean = v.iter().sum::<f64>() / 1000.0;
        assert!((mean - 0.5).abs() < 0.05);
    }
}
