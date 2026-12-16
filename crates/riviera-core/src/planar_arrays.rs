// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Planar arrays (`DUPLICATION_ENGINE.md` §4): a component repeated over a region of a plane —
//! luminaires or sprinklers over a ceiling, bollards over a plaza, planters over a deck — as two
//! one-dimensional distributions of the shared duplication base, one per axis.
//!
//! A planar array is one element (an `IfcElementAssembly`, `ObjectType` "PlanarArray") with a
//! `recipe.planar_array`. Its copies are made from it whenever it regenerates, in the same way as
//! a path array's (`path_arrays.rs`), so they are drawn, checked for overlaps and written to IFC
//! by the same code, and they follow their region when it changes:
//!
//! - **Region**: a drawn polygon, or a host's boundary (a floor, ceiling, deck or other element
//!   with a boundary sketch), whose inner loops are holes; minus drawn no-go zones kept clear by
//!   a clearance. On a host the copies sit on its top, or hang under a ceiling.
//! - **Axes**: the grid's direction, then per axis a distribution (a number, a fixed pitch, or a
//!   maximum or minimum spacing), its justification and its edge insets. The insets come off the
//!   region's extent before distributing, so the copies' footprints stay inside them.
//! - **Cells** outside the region, over a hole or in a no-go zone are left out and counted. A
//!   copy whose footprint is partly outside (or over a hole) follows the array's chosen
//!   **partial-cell policy**: dropped, kept (overhanging), or the axes' spacing evened so the
//!   copies sit flush with the insets (any still partly outside then dropped). With no policy
//!   chosen (there is no global default; decided case by case) such copies are kept and flagged
//!   on the suggestions banner, quantified, with the policies as remedies.
//! - **Fits** per axis: a fixed pitch that leaves more than the model's tolerance over is
//!   offered the §2 alternatives (adjust the pitch, centre, fewer copies) on the banner.
//! - **Stagger** shifts every other row (or column) by half a pitch; **handing** mirrors every
//!   other row. Cells are excluded by their column and row; a copy keeps its IFC GlobalId by its
//!   cell (`GlobalId::derived`), across saves and as the array changes.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::duplication::{self, Handing, Justify, Mode};
use crate::element::{Element, NewElement};
use crate::error::{Error, Result};
use crate::id::{ElementId, ElementRef};
use crate::mesh_objects;
use crate::path_arrays::{self, Height, Member, Source, SourceArg};
use crate::store::Store;
use crate::txn::Transaction;
use crate::walls::RECIPE_KEY;

pub const RECIPE: &str = "recipe.planar_array";
pub const OBJECT_TYPE: &str = "PlanarArray";

/// Where the copies go.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "from")]
pub enum RegionSpec {
    /// A polygon drawn in plan.
    Drawn { points: Vec<[f64; 2]> },
    /// A host's boundary (GlobalId): its outer loop, its inner loops as holes.
    Host { element: String },
}

/// One axis's distribution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Axis {
    /// A number of copies, a fixed pitch, or the fewest (max) or most (min) equal spaces.
    pub mode: Mode,
    /// The count or the distance (metres).
    pub value: f64,
    /// Where a fixed pitch's remainder goes (chosen per array; there is no default).
    pub justify: Justify,
    /// The edge offset at the axis's start (edge distance, setback, cover).
    #[serde(default)]
    pub inset_start: f64,
    #[serde(default)]
    pub inset_end: f64,
}

/// What happens to a copy whose footprint is partly outside the region (§4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Partial {
    /// Left out.
    Drop,
    /// Kept, overhanging.
    Keep,
    /// The axes' spacing evened so the copies sit flush with the insets; any copy still partly
    /// outside (an irregular boundary) left out.
    Resize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Stagger {
    #[default]
    None,
    /// Every other row shifted half a pitch along it.
    Rows,
    /// Every other column shifted half a pitch along it.
    Columns,
}

/// The stored recipe of a planar array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PlanarArrayRecipe {
    pub kind: String,
    pub sources: Vec<Source>,
    pub region: RegionSpec,
    /// No-go zones (polygons) the copies keep `clearance` from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub obstacles: Vec<Vec<[f64; 2]>>,
    #[serde(default)]
    pub clearance: f64,
    /// The level (GlobalId).
    pub level: String,
    #[serde(default)]
    pub offset: f64,
    pub height: Height,
    /// The direction of the first axis (the columns run along it), radians from x.
    #[serde(default)]
    pub angle: f64,
    /// Along the first axis (columns).
    pub u: Axis,
    /// Along the second (rows).
    pub v: Axis,
    /// None: not chosen; partial copies are kept and flagged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partial: Option<Partial>,
    #[serde(default)]
    pub stagger: Stagger,
    #[serde(default = "no_handing")]
    pub handing: Handing,
    /// The copies' turn on top of the grid's direction (radians).
    #[serde(default)]
    pub rotation_offset: f64,
    /// Excluded cells, [column, row].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<[u32; 2]>,
}

fn no_handing() -> Handing {
    Handing::None
}

pub fn recipe(e: &Element) -> Option<PlanarArrayRecipe> {
    let v = e.param(RECIPE_KEY)?;
    (v.get("kind")?.as_str()? == RECIPE).then(|| serde::Deserialize::deserialize(v).ok())?
}

// ---- Plane geometry ----

/// Even-odd point in polygon.
fn in_ring(p: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
    }
    inside
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 <= 0.0 { 0.0 } else { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) };
    let q = [a[0] + d[0] * t - p[0], a[1] + d[1] * t - p[1]];
    (q[0] * q[0] + q[1] * q[1]).sqrt()
}

pub(crate) fn ring_dist(p: [f64; 2], ring: &[[f64; 2]]) -> f64 {
    (0..ring.len()).map(|i| seg_dist(p, ring[i], ring[(i + 1) % ring.len()])).fold(f64::INFINITY, f64::min)
}

/// Whether segments ab and cd cross (touching ends excluded).
fn crosses(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let o = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let (d1, d2, d3, d4) = (o(c, d, a), o(c, d, b), o(a, b, c), o(a, b, d));
    let eps = 1e-9;
    ((d1 > eps && d2 < -eps) || (d1 < -eps && d2 > eps)) && ((d3 > eps && d4 < -eps) || (d3 < -eps && d4 > eps))
}

fn rings_cross(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    (0..a.len()).any(|i| (0..b.len()).any(|j| crosses(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()])))
}

/// How far the footprint `f` reaches past the region: its corners outside the boundary or inside
/// a hole, and the boundary's or a hole's corners inside it (0 when it is wholly inside).
fn overhang(f: &[[f64; 2]], outer: &[[f64; 2]], holes: &[Vec<[f64; 2]>]) -> f64 {
    let mut worst: f64 = 0.0;
    for &c in f {
        if !in_ring(c, outer) {
            worst = worst.max(ring_dist(c, outer));
        }
        for h in holes {
            if in_ring(c, h) {
                worst = worst.max(ring_dist(c, h));
            }
        }
    }
    for ring in std::iter::once(outer).chain(holes.iter().map(Vec::as_slice)) {
        for &c in ring {
            if in_ring(c, f) {
                worst = worst.max(ring_dist(c, f));
            }
        }
    }
    if worst < EPS {
        // On the boundary is inside; an edge passing right through without a corner past it (a
        // thin sliver) counts barely.
        worst = if rings_cross(f, outer) || holes.iter().any(|h| rings_cross(f, h)) { 1e-6 } else { 0.0 };
    }
    worst
}

/// Distances below this (metres) are rounding: a point this close to a boundary is on it.
const EPS: f64 = 1e-7;

/// Whether `p` is inside `ring`, a point on its boundary counting as inside.
pub(crate) fn inside(p: [f64; 2], ring: &[[f64; 2]]) -> bool {
    in_ring(p, ring) || ring_dist(p, ring) < EPS
}

/// Whether `p` is strictly inside `ring`, clear of its boundary.
pub(crate) fn within(p: [f64; 2], ring: &[[f64; 2]]) -> bool {
    in_ring(p, ring) && ring_dist(p, ring) >= EPS
}

/// A polygon grown by `d` (each vertex pushed out along its bisector; enough for clearance
/// around simple no-go zones).
fn grown(ring: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    if d <= 0.0 || ring.len() < 3 {
        return ring.to_vec();
    }
    let ccw = crate::sketch::signed_area(ring) >= 0.0;
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (p, a, b) = (ring[i], ring[(i + n - 1) % n], ring[(i + 1) % n]);
            let norm = |u: [f64; 2], v: [f64; 2]| {
                let t = [v[0] - u[0], v[1] - u[1]];
                let l = (t[0] * t[0] + t[1] * t[1]).sqrt().max(1e-12);
                // Outward: right of the direction for a counter-clockwise ring.
                if ccw { [t[1] / l, -t[0] / l] } else { [-t[1] / l, t[0] / l] }
            };
            let (n1, n2) = (norm(a, p), norm(p, b));
            let m = [n1[0] + n2[0], n1[1] + n2[1]];
            let dot = (m[0] * n1[0] + m[1] * n1[1]).max(0.2);
            [p[0] + m[0] / dot * d, p[1] + m[1] / dot * d]
        })
        .collect()
}

/// The region as it is now: its boundary, holes, and the top of its host.
#[derive(Debug, Clone)]
pub struct Region {
    pub outer: Vec<[f64; 2]>,
    pub holes: Vec<Vec<[f64; 2]>>,
    pub host_top: Option<f64>,
}

pub fn region(store: &Store, spec: &RegionSpec) -> Result<Region> {
    let bad = |m: &str| Error::new("array.bad_region", m.to_owned());
    match spec {
        RegionSpec::Drawn { points } => {
            if points.len() < 3 || crate::sketch::signed_area(points).abs() < 1e-9 {
                return Err(bad("a region is three points or more enclosing an area"));
            }
            Ok(Region { outer: points.clone(), holes: Vec::new(), host_top: None })
        }
        RegionSpec::Host { element } => {
            let e = crate::id::GlobalId::parse(element)
                .and_then(|g| store.find_by_guid(&g))
                .and_then(|id| store.get(id))
                .ok_or_else(|| bad("the region's host no longer exists"))?;
            let sketch = crate::sketch::sketch_of(e).ok_or_else(|| bad("the host has no boundary to fill"))?;
            let mut rings: Vec<Vec<[f64; 2]>> = crate::sketch::rings(store, &sketch).into_iter().map(|(p, _)| p).filter(|p| p.len() >= 3).collect();
            if rings.is_empty() {
                return Err(bad("the host's boundary is not closed"));
            }
            // The largest loop is the boundary; the others are its holes.
            let k = (0..rings.len()).max_by(|&a, &b| crate::sketch::signed_area(&rings[a]).abs().total_cmp(&crate::sketch::signed_area(&rings[b]).abs())).expect("one");
            let outer = rings.swap_remove(k);
            let host_top = crate::floors::regenerate(store, e).ok().map(|g| g.top);
            Ok(Region { outer, holes: rings, host_top })
        }
    }
}

/// A component's footprint in plan, in its own frame (min and max corners), scaled.
pub fn footprint(store: &Store, ty: &str) -> Result<([f64; 2], [f64; 2])> {
    let (_, t, mesh) = mesh_objects::type_geometry(store, ty)?;
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for p in &mesh.positions {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k] as f64 * t.scale);
            hi[k] = hi[k].max(p[k] as f64 * t.scale);
        }
    }
    if !lo[0].is_finite() {
        return Ok(([0.0; 2], [0.0; 2]));
    }
    // Meshes are stored in single precision: to the micrometre, a 0.6 m panel is 0.6 m.
    let um = |v: f64| (v * 1e6).round() / 1e6;
    Ok(([um(lo[0]), um(lo[1])], [um(hi[0]), um(hi[1])]))
}

// ---- Layout ----

/// How the array was laid out: what was left out, what overhangs, and each axis's fit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, JsonSchema)]
pub struct Layout {
    /// The copies placed.
    pub placed: usize,
    /// Cells whose point is outside the region, over a hole or in a no-go zone.
    pub outside: usize,
    /// Copies partly outside the region, and what was done with them.
    pub partial: usize,
    /// Partial copies kept (overhanging): their cells and the worst overhang (metres).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overhanging: Vec<[u32; 2]>,
    pub worst_overhang: f64,
    /// Partial copies left out by the policy.
    pub dropped: usize,
    /// Cells excluded by hand.
    pub excluded: usize,
    /// The columns' and rows' fits (fixed pitches only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit_u: Option<duplication::FitReport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit_v: Option<duplication::FitReport>,
    /// The spacing used along each axis.
    pub pitch: [f64; 2],
    pub columns: usize,
    pub rows: usize,
}

/// Positions of one axis's copies along a range of origins `[lo, hi]`.
fn axis_positions(a: &Axis, lo: f64, hi: f64, resize: bool) -> Result<Vec<f64>> {
    let len = hi - lo;
    if len < -1e-9 {
        return Ok(Vec::new());
    }
    let len = len.max(0.0);
    let d = if resize && a.mode == Mode::Fixed {
        // As many as the pitch allows, spread to sit flush at both ends.
        let n = (len / a.value + 1e-9).floor() as usize + 1;
        duplication::spaced(len, Mode::Number, n as f64, a.justify, false, (true, true))?
    } else {
        duplication::spaced(len, a.mode, a.value, a.justify, false, (true, true))?
    };
    Ok(d.into_iter().map(|x| lo + x).collect())
}

/// The array's copies as they are now (excluded and dropped ones left out), with how it was
/// laid out.
pub fn layout(store: &Store, r: &PlanarArrayRecipe) -> Result<(Vec<Member>, Layout)> {
    let source = r.sources.first().ok_or_else(|| Error::new("array.no_source", "the array has no component"))?;
    let reg = region(store, &r.region)?;
    let (flo, fhi) = footprint(store, &source.r#type)?;
    let (cu, su) = (r.angle.cos(), r.angle.sin());
    let to_uv = |p: [f64; 2]| [p[0] * cu + p[1] * su, -p[0] * su + p[1] * cu];
    let from_uv = |q: [f64; 2]| [q[0] * cu - q[1] * su, q[0] * su + q[1] * cu];
    // The footprint's corners relative to a copy's point, in the grid's frame.
    let turn = r.rotation_offset;
    let (ct, st) = (turn.cos(), turn.sin());
    let corners: Vec<[f64; 2]> = [[flo[0], flo[1]], [fhi[0], flo[1]], [fhi[0], fhi[1]], [flo[0], fhi[1]]].iter().map(|c| [c[0] * ct - c[1] * st, c[0] * st + c[1] * ct]).collect();
    let fmin = [corners.iter().map(|c| c[0]).fold(f64::INFINITY, f64::min), corners.iter().map(|c| c[1]).fold(f64::INFINITY, f64::min)];
    let fmax = [corners.iter().map(|c| c[0]).fold(f64::NEG_INFINITY, f64::max), corners.iter().map(|c| c[1]).fold(f64::NEG_INFINITY, f64::max)];
    let size = [fmax[0] - fmin[0], fmax[1] - fmin[1]];
    // The region's extent in the grid's frame.
    let uv: Vec<[f64; 2]> = reg.outer.iter().map(|&p| to_uv(p)).collect();
    let ext_lo = [uv.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min), uv.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min)];
    let ext_hi = [uv.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max), uv.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max)];
    let resize = r.partial == Some(Partial::Resize);
    let settings = duplication::settings(store);
    let mut lay = Layout::default();
    let mut positions = [Vec::new(), Vec::new()];
    for (k, a) in [&r.u, &r.v].into_iter().enumerate() {
        if !(a.value.is_finite() && a.value > 0.0) {
            return Err(Error::new("array.bad_distribution", "each axis needs a count or a distance above zero"));
        }
        if a.inset_start < 0.0 || a.inset_end < 0.0 {
            return Err(Error::new("array.bad_distribution", "insets are zero or more"));
        }
        let usable = ext_hi[k] - ext_lo[k] - a.inset_start - a.inset_end;
        // Copies' points run from where the first footprint is flush with the start inset to
        // where the last is flush with the end inset.
        let lo = ext_lo[k] + a.inset_start - fmin[k];
        let hi = ext_hi[k] - a.inset_end - fmax[k];
        positions[k] = axis_positions(a, lo, hi, resize)?;
        if a.mode == Mode::Fixed && !resize {
            let f = duplication::fit(usable.max(0.0), size[k], a.value, settings.precision);
            if k == 0 { lay.fit_u = Some(f) } else { lay.fit_v = Some(f) }
        }
        lay.pitch[k] = match positions[k].as_slice() {
            [a, b, ..] => b - a,
            _ => a.value,
        };
    }
    let (cols, rows) = (positions[0].len(), positions[1].len());
    lay.columns = cols;
    lay.rows = rows;
    if cols * rows > path_arrays::MAX_MEMBERS {
        return Err(Error::new("array.too_many", format!("the array would have {} copies; at most {}", cols * rows, path_arrays::MAX_MEMBERS)));
    }
    let obstacles: Vec<Vec<[f64; 2]>> = r.obstacles.iter().map(|o| grown(o, r.clearance)).collect();
    let mut no_go = reg.holes.clone();
    no_go.extend(obstacles.iter().cloned());
    let level_z = crate::levels::elevation_of(store, &r.level)?;
    let bottom = match (&r.height, &r.region) {
        (Height::HostBottom, RegionSpec::Host { element }) => path_arrays::host_bottom(store, element),
        _ => None,
    };
    let z = match (r.height, reg.host_top, bottom) {
        (Height::HostTop, Some(top), _) => top + r.offset,
        (Height::HostBottom, _, Some(b)) => b + r.offset - path_arrays::mesh_top(store, &source.r#type),
        _ => level_z + r.offset,
    };
    let mut out = Vec::new();
    for (j, &v) in positions[1].iter().enumerate() {
        for (i, &u) in positions[0].iter().enumerate() {
            let cell = [i as u32, j as u32];
            let mut q = [u, v];
            match r.stagger {
                Stagger::Rows if j % 2 == 1 => q[0] += lay.pitch[0] / 2.0,
                Stagger::Columns if i % 2 == 1 => q[1] += lay.pitch[1] / 2.0,
                _ => {}
            }
            if r.excluded.contains(&cell) {
                lay.excluded += 1;
                continue;
            }
            let p = from_uv(q);
            if !inside(p, &reg.outer) || no_go.iter().any(|h| within(p, h)) {
                lay.outside += 1;
                continue;
            }
            let f: Vec<[f64; 2]> = corners.iter().map(|c| from_uv([q[0] + c[0], q[1] + c[1]])).collect();
            let over = overhang(&f, &reg.outer, &no_go);
            if over > 0.0 {
                lay.partial += 1;
                match r.partial {
                    Some(Partial::Drop) | Some(Partial::Resize) => {
                        lay.dropped += 1;
                        continue;
                    }
                    Some(Partial::Keep) | None => {
                        lay.overhanging.push(cell);
                        lay.worst_overhang = lay.worst_overhang.max(over);
                    }
                }
            }
            let mirrored = duplication::mirrored(r.handing, j as u32, &[]);
            out.push(Member {
                index: j * cols + i,
                point: p,
                z,
                rotation: r.angle + r.rotation_offset,
                scale: 1.0,
                r#type: source.r#type.clone(),
                cell: Some(cell),
                mirrored,
            });
        }
    }
    lay.placed = out.len();
    Ok((out, lay))
}

/// Whether the array uses `guid` (its type, level or host).
pub fn uses(r: &PlanarArrayRecipe, guid: &str) -> bool {
    r.level == guid || r.sources.iter().any(|s| s.r#type == guid) || matches!(&r.region, RegionSpec::Host { element } if element == guid)
}

// ---- Commands ----

/// The region: drawn points, or a host whose boundary it fills.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegionArg {
    #[schemars(extend("x-riviera-data-type" = "point2d"))]
    pub points: Option<Vec<[f64; 2]>>,
    /// A floor, ceiling, deck or other element with a boundary.
    pub host: Option<ElementRef>,
}

fn region_spec(store: &Store, r: &RegionArg) -> Result<RegionSpec> {
    match (&r.points, &r.host) {
        (Some(p), None) => Ok(RegionSpec::Drawn { points: p.clone() }),
        (None, Some(h)) => {
            let id = store.resolve(h).ok_or_else(|| Error::new("element.not_found", "no such host"))?;
            let e = store.get(id).expect("resolved");
            if crate::sketch::sketch_of(e).is_none() {
                return Err(Error::new("array.bad_region", format!("element {id} has no boundary to fill")));
            }
            Ok(RegionSpec::Host { element: e.guid().to_string() })
        }
        _ => Err(Error::new("array.bad_region", "give the region's points or a host")),
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateParams {
    /// The component to repeat.
    pub source: SourceArg,
    pub region: RegionArg,
    /// No-go zones (polygons) kept clear by `clearance`.
    #[serde(default)]
    pub obstacles: Vec<Vec<[f64; 2]>>,
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub clearance: f64,
    pub level: ElementRef,
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub offset: f64,
    /// Default: under a ceiling, on another host's top, else on the level.
    pub height: Option<Height>,
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub angle: f64,
    pub u: Axis,
    pub v: Axis,
    /// What to do with copies partly outside the region; leave it out to have them flagged.
    pub partial: Option<Partial>,
    #[serde(default)]
    pub stagger: Stagger,
    pub handing: Option<Handing>,
    #[serde(default)]
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub rotation_offset: f64,
    pub name: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub array_id: ElementId,
    pub layout: Layout,
}

fn write(txn: &mut Transaction<'_>, id: ElementId, r: &PlanarArrayRecipe) -> Result<Layout> {
    let store = txn.store().clone();
    let (_, lay) = layout(&store, r)?;
    let value = serde_json::to_value(r).expect("serialises");
    txn.modify(id, |e| {
        e.params.insert(RECIPE_KEY.into(), value);
    })?;
    Ok(lay)
}

/// `array.planar`.
pub(crate) fn create(txn: &mut Transaction<'_>, p: CreateParams) -> Result<Report> {
    let sources = path_arrays::resolve_sources(txn, std::slice::from_ref(&p.source))?;
    let store = txn.store().clone();
    let region = region_spec(&store, &p.region)?;
    let level = path_arrays::guid_of(&store, &p.level, "level")?;
    let height = p.height.unwrap_or(match &region {
        RegionSpec::Host { element } if path_arrays::is_ceiling(&store, element) => Height::HostBottom,
        RegionSpec::Host { .. } => Height::HostTop,
        RegionSpec::Drawn { .. } => Height::Level,
    });
    let r = PlanarArrayRecipe {
        kind: RECIPE.into(),
        sources,
        region,
        obstacles: p.obstacles,
        clearance: p.clearance.max(0.0),
        level,
        offset: p.offset,
        height,
        angle: p.angle,
        u: p.u,
        v: p.v,
        partial: p.partial,
        stagger: p.stagger,
        handing: p.handing.unwrap_or(Handing::None),
        rotation_offset: p.rotation_offset,
        excluded: Vec::new(),
    };
    let (_, layout) = layout(&store, &r)?;
    let array_id = txn.create(
        NewElement::new(path_arrays::CLASS)
            .name(p.name.unwrap_or_else(|| "Planar Array".into()))
            .param("@PredefinedType", "USERDEFINED")
            .param("@ObjectType", OBJECT_TYPE)
            .param(RECIPE_KEY, serde_json::to_value(&r).expect("serialises")),
    )?;
    Ok(Report { array_id, layout })
}

fn resolve(store: &Store, r: &ElementRef) -> Result<(ElementId, PlanarArrayRecipe)> {
    let id = store.resolve(r).ok_or_else(|| Error::new("element.not_found", "no such array"))?;
    let rec = recipe(store.get(id).expect("resolved")).ok_or_else(|| Error::new("array.not_planar", format!("element {id} is not a planar array")))?;
    Ok((id, rec))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetParams {
    pub array_id: ElementRef,
    pub source: Option<SourceArg>,
    pub region: Option<RegionArg>,
    pub obstacles: Option<Vec<Vec<[f64; 2]>>>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub clearance: Option<f64>,
    pub level: Option<ElementRef>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub offset: Option<f64>,
    pub height: Option<Height>,
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub angle: Option<f64>,
    pub u: Option<Axis>,
    pub v: Option<Axis>,
    /// A policy; `null` with `clear_partial` to have partial copies flagged again.
    pub partial: Option<Partial>,
    #[serde(default)]
    pub clear_partial: bool,
    pub stagger: Option<Stagger>,
    pub handing: Option<Handing>,
    #[schemars(extend("x-riviera-data-type" = "angle"))]
    pub rotation_offset: Option<f64>,
    /// Cells to leave out ([column, row]), replacing the list.
    pub excluded: Option<Vec<[u32; 2]>>,
}

/// `array.set_planar`: changes a planar array; omitted values are kept.
pub(crate) fn set(txn: &mut Transaction<'_>, p: SetParams) -> Result<Report> {
    let store = txn.store().clone();
    let (id, mut r) = resolve(&store, &p.array_id)?;
    crate::modify::check_unpinned(&store, id)?;
    if let Some(s) = &p.source {
        r.sources = path_arrays::resolve_sources(txn, std::slice::from_ref(s))?;
    }
    let store = txn.store().clone();
    if let Some(g) = &p.region {
        r.region = region_spec(&store, g)?;
    }
    if let Some(l) = &p.level {
        r.level = path_arrays::guid_of(&store, l, "level")?;
    }
    macro_rules! take {
        ($($f:ident),*) => { $( if let Some(v) = p.$f { r.$f = v; } )* };
    }
    take!(obstacles, offset, height, angle, u, v, stagger, handing, rotation_offset, excluded);
    if let Some(c) = p.clearance {
        r.clearance = c.max(0.0);
    }
    if p.clear_partial {
        r.partial = None;
    }
    if p.partial.is_some() {
        r.partial = p.partial;
    }
    let layout = write(txn, id, &r)?;
    Ok(Report { array_id: id, layout })
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArrayParams {
    pub array_id: ElementRef,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Listing {
    pub members: Vec<Member>,
    pub layout: Layout,
}

/// `array.planar_members`.
pub(crate) fn list(store: &Store, p: ArrayParams) -> Result<Listing> {
    let (_, r) = resolve(store, &p.array_id)?;
    let (members, layout) = layout(store, &r)?;
    Ok(Listing { members, layout })
}

// ---- Suggestions (`SUGGESTIONS_UI.md`) ----

/// Partial copies with no policy chosen (a warning within the tolerance, else a model error;
/// the policies as remedies), and fixed pitches that leave more than the tolerance over.
pub fn suggestions(store: &Store) -> Vec<crate::suggestions::Suggestion> {
    use crate::suggestions::{Remedy, Severity, Suggestion};
    let settings = duplication::settings(store);
    let mut out = Vec::new();
    for e in store.iter() {
        let Some(r) = recipe(e) else { continue };
        let Ok((_, lay)) = layout(store, &r) else { continue };
        let guid = e.guid().to_string();
        let name = e.name.clone().unwrap_or_else(|| "Planar array".into());
        if r.partial.is_none() && !lay.overhanging.is_empty() {
            let severity = match duplication::overrun(lay.worst_overhang, settings.tolerance) {
                Some(duplication::Severity::ModelError) => Severity::ModelError,
                _ => Severity::FitWarning,
            };
            let n = lay.overhanging.len();
            out.push(Suggestion {
                id: format!("planar.partial:{guid}"),
                severity,
                title: format!("{name}: {n} {} partly outside, by up to {:.3} m", if n == 1 { "copy" } else { "copies" }, lay.worst_overhang),
                detail: format!("{n} of {name}'s copies reach past its region or over a hole, the furthest by {:.3} m (tolerance {:.3} m). Choose what partial copies do: drop them, keep them overhanging, or even the spacing so the copies sit flush with the insets.", lay.worst_overhang, settings.tolerance),
                element_ids: vec![e.id()],
                magnitude: lay.worst_overhang,
                remedies: vec![
                    Remedy { id: "partial:drop".into(), label: "Drop partial copies".into(), effect: format!("{n} fewer copies.") },
                    Remedy { id: "partial:keep".into(), label: "Keep them overhanging".into(), effect: "No change to the copies; they are counted, not flagged.".into() },
                    Remedy { id: "partial:resize".into(), label: "Even the spacing".into(), effect: "Fixed pitches become even spacings flush with the insets; copies still partly outside are dropped.".into() },
                ],
                dismissed: false,
            });
        }
        for (k, f) in [(0, &lay.fit_u), (1, &lay.fit_v)] {
            let Some(f) = f else { continue };
            if f.even || f.whole == 0 || f.remainder <= settings.tolerance + 1e-9 {
                continue;
            }
            let axis = if k == 0 { "columns" } else { "rows" };
            let mut remedies = Vec::new();
            for o in &f.options {
                match o {
                    duplication::FitOption::AdjustPitch { count, pitch, leftover } => remedies.push(Remedy {
                        id: format!("pitch:{k}:{pitch}"),
                        label: format!("Adjust the {axis}' pitch to {pitch:.3} m"),
                        effect: format!("{count} {axis} fill the region with {leftover:.3} m left."),
                    }),
                    duplication::FitOption::Margins { .. } => remedies.push(Remedy {
                        id: format!("centre:{k}"),
                        label: format!("Centre the {axis}"),
                        effect: format!("The {:.3} m left over is split, {:.3} m at each side.", f.remainder, f.remainder / 2.0),
                    }),
                    _ => {}
                }
            }
            out.push(Suggestion {
                id: format!("planar.fit:{guid}:{k}"),
                severity: Severity::FitWarning,
                title: format!("{name}: {:.3} m left over across the {axis}", f.remainder),
                detail: format!("Across {:.3} m, {} {axis} {:.3} m wide at a {:.3} m pitch leave {:.3} m over.", f.usable, f.whole, f.size, f.pitch, f.remainder),
                element_ids: vec![e.id()],
                magnitude: f.remainder,
                remedies,
                dismissed: false,
            });
        }
    }
    out
}

/// Applies one of a planar array item's remedies; says what it did.
pub(crate) fn apply_remedy(txn: &mut Transaction<'_>, s: &crate::suggestions::Suggestion, remedy: &str) -> Result<String> {
    let guid = s.id.split(':').nth(1).unwrap_or_default();
    let store = txn.store().clone();
    let id = crate::id::GlobalId::parse(guid).and_then(|g| store.find_by_guid(&g)).ok_or_else(|| Error::new("array.not_planar", "the array no longer exists"))?;
    crate::modify::check_unpinned(&store, id)?;
    let mut r = recipe(store.get(id).expect("found")).ok_or_else(|| Error::new("array.not_planar", "the array no longer exists"))?;
    let bad = || Error::new("suggestion.no_remedy", format!("bad remedy {remedy}"));
    let parts: Vec<&str> = remedy.split(':').collect();
    fn axis<'a>(r: &'a mut PlanarArrayRecipe, k: &str, remedy: &str) -> Result<&'a mut Axis> {
        match k {
            "0" => Ok(&mut r.u),
            "1" => Ok(&mut r.v),
            _ => Err(Error::new("suggestion.no_remedy", format!("bad remedy {remedy}"))),
        }
    }
    let done = match parts.as_slice() {
        ["partial", "drop"] => {
            r.partial = Some(Partial::Drop);
            "partial copies dropped".to_owned()
        }
        ["partial", "keep"] => {
            r.partial = Some(Partial::Keep);
            "partial copies kept".to_owned()
        }
        ["partial", "resize"] => {
            r.partial = Some(Partial::Resize);
            "spacing evened".to_owned()
        }
        ["pitch", k, v] => {
            let v: f64 = v.parse().map_err(|_| bad())?;
            axis(&mut r, k, remedy)?.value = v;
            format!("pitch set to {v} m")
        }
        ["centre", k] => {
            axis(&mut r, k, remedy)?.justify = Justify::Centre;
            "centred".to_owned()
        }
        _ => return Err(bad()),
    };
    write(txn, id, &r)?;
    Ok(done)
}

/// Moves, turns or mirrors a planar array with a drawn region (Move, Copy, Rotate, Mirror). One
/// filling a host follows the host instead.
pub(crate) fn transform(txn: &mut Transaction<'_>, id: ElementId, x: &dyn Fn([f64; 2]) -> [f64; 2], turn: f64, mirror: Option<f64>, dz: f64) -> Result<()> {
    let store = txn.store().clone();
    let mut r = recipe(store.get(id).expect("exists")).expect("a planar array");
    let RegionSpec::Drawn { points } = &mut r.region else {
        return Err(Error::new("array.follows_host", "this array fills its host: move the host, or give the array a drawn region"));
    };
    for p in points.iter_mut() {
        *p = x(*p);
    }
    for o in r.obstacles.iter_mut() {
        for p in o.iter_mut() {
            *p = x(*p);
        }
    }
    match mirror {
        // A mirror about a line at `m` turns the grid's direction to 2m − angle.
        Some(m) => {
            r.angle = 2.0 * m - r.angle;
            r.rotation_offset = -r.rotation_offset;
        }
        None => r.angle += turn,
    }
    r.offset += dz;
    write(txn, id, &r).map(|_| ())
}
