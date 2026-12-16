// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! The shared duplication base (`DUPLICATION_ENGINE.md` §1): path following, distribution,
//! placement frames, handing and fit reports, used by path arrays (`path_arrays.rs`) and unit
//! arrays (`modular_units.rs`) alike. The adapters keep only their domain behaviour; new
//! duplication features go here or in the owning adapter, never into a third mechanism.
//!
//! - **Paths** (`PathSpec`, `path_geometry`): drawn polylines, arcs and splines; a wall's or a
//!   grid's location line; a host's boundary loop. `Run` measures one and gives the point and
//!   tangent at a distance along it (the bisector at a corner).
//! - **Distribution** (`Distribution`, `Run::distances`): a number, a fixed distance, or a
//!   maximum or minimum spacing, with justification, included ends, insets and corners.
//! - **Handing** (`Handing`, `mirrored`): every other copy mirrored by its place along the
//!   array, with per-copy overrides that do not disturb the others' parity.
//! - **Fitting** (`fit`): how a length divides into copies, with the alternatives a fit
//!   suggestion offers (`DUPLICATION_ENGINE.md` §2).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::id::{ElementId, GlobalId};
use crate::store::Store;
use crate::walls::Line;

fn find(store: &Store, guid: &str) -> Option<ElementId> {
    store.find_by_guid(&GlobalId::parse(guid)?)
}

/// A drawn path's shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// Straight segments between the points (closed: back to the first).
    #[default]
    Polyline,
    /// An arc from the first point through the second to the third.
    Arc,
    /// A smooth curve through the points.
    Spline,
}

/// Where the path comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PathSpec {
    /// Drawn in plan.
    Drawn {
        points: Vec<[f64; 2]>,
        #[serde(default)]
        shape: Shape,
        #[serde(default)]
        closed: bool,
    },
    /// A wall's location line or a grid line (GlobalId).
    Element { element: String },
    /// The edges of a host with a boundary (a floor, ceiling or deck; GlobalId), one loop.
    HostEdges {
        element: String,
        #[serde(default)]
        r#loop: usize,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// `value` copies (per side with corners, or `counts`).
    #[default]
    Number,
    /// Every `value` metres.
    Fixed,
    /// The fewest equal spaces no larger than `value`.
    Max,
    /// The most equal spaces no smaller than `value`.
    Min,
}

/// Where a fixed distance's remainder goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Justify {
    /// The copies start at the start; the remainder is at the end.
    #[default]
    Start,
    End,
    /// Split at both ends.
    Centre,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Distribution {
    #[serde(default)]
    pub mode: Mode,
    pub value: f64,
    /// With corners, a count for each side in turn (Number), repeating.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counts: Vec<u32>,
    #[serde(default)]
    pub justify: Justify,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Corners {
    /// Spaced along the whole path.
    #[default]
    Through,
    /// A copy on every corner, the rest spaced along each side.
    EveryCorner,
    /// Spaced along each side, corners left empty.
    Skip,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Orientation {
    /// The copy's x along the path.
    #[default]
    Follow,
    /// Every copy turned the same way, corners included: the source's own rotation plus the
    /// rotation offset ("same" in scripts too).
    #[serde(alias = "same")]
    Fixed,
    /// The copy's x away from the path's inside (the right of travel on an open path).
    Outward,
    Inward,
}

// Written by hand so that `same`, the alias of `fixed`, is accepted too.
impl JsonSchema for Orientation {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Orientation".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "enum": ["follow", "fixed", "same", "outward", "inward"],
            "description": "How each copy is turned: `follow` the path; `fixed` or `same`, every \
                copy (corners included) the same way, by the rotation offset; or `outward` or \
                `inward`, square to the path (a corner copy along the corner's bisector)."
        })
    }
}

/// Random variation per copy, seeded so it stays the same.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Variation {
    /// A random extra turn between these (radians).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<[f64; 2]>,
    /// A random uniform scale between these.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<[f64; 2]>,
    /// A random offset across the path up to this (metres, either side).
    #[serde(default)]
    pub jitter: f64,
    #[serde(default)]
    pub seed: u64,
}

/// A path as points in plan, with which points are corners, and the host's top for host edges.
#[derive(Debug, Clone, PartialEq)]
pub struct PathGeometry {
    pub points: Vec<[f64; 2]>,
    pub corner: Vec<bool>,
    pub closed: bool,
    pub host_top: Option<f64>,
}

fn smooth(points: Vec<[f64; 2]>) -> PathGeometry {
    let n = points.len();
    PathGeometry {
        corner: (0..n).map(|i| i == 0 || i + 1 == n).collect(),
        points,
        closed: false,
        host_top: None,
    }
}

/// The path as it is now.
pub fn path_geometry(store: &Store, spec: &PathSpec) -> Result<PathGeometry> {
    let bad = |m: &str| Error::new("array.bad_path", m.to_owned());
    let g = match spec {
        PathSpec::Drawn {
            points,
            shape,
            closed,
        } => match shape {
            Shape::Polyline => {
                if points.len() < 2 {
                    return Err(bad("a path needs two points or more"));
                }
                PathGeometry {
                    corner: vec![true; points.len()],
                    points: points.clone(),
                    closed: *closed && points.len() >= 3,
                    host_top: None,
                }
            }
            Shape::Arc => {
                let [a, m, b] = points.as_slice() else {
                    return Err(bad("an arc is three points: start, a point on it, end"));
                };
                let p = crate::walls::curved::path(Line { start: *a, end: *b }, &[*m])
                    .ok_or_else(|| bad("the arc's points are in line"))?;
                smooth(p.points)
            }
            Shape::Spline => {
                if points.len() < 2 {
                    return Err(bad("a spline needs two points or more"));
                }
                let line = Line {
                    start: points[0],
                    end: *points.last().expect("two"),
                };
                let inner = &points[1..points.len() - 1];
                match crate::walls::curved::path(line, inner) {
                    Some(p) => smooth(p.points),
                    None => smooth(points.clone()),
                }
            }
        },
        PathSpec::Element { element } => {
            let e = find(store, element)
                .and_then(|id| store.get(id))
                .ok_or_else(|| bad("the path's element no longer exists"))?;
            if let Some(r) = crate::walls::wall_recipe(e) {
                match crate::walls::curved::path_of(&r) {
                    Some(p) => smooth(p.points),
                    None => smooth(vec![r.curve.start, r.curve.end]),
                }
            } else if let Some(g) = crate::grids::grid_data(e) {
                smooth(vec![g.curve.start, g.curve.end])
            } else {
                return Err(bad("a path element is a wall or a grid line"));
            }
        }
        PathSpec::HostEdges { element, r#loop } => {
            let e = find(store, element)
                .and_then(|id| store.get(id))
                .ok_or_else(|| bad("the path's host no longer exists"))?;
            let sketch = crate::sketch::sketch_of(e)
                .ok_or_else(|| bad("the host has no boundary to follow"))?;
            let rings = crate::sketch::rings(store, &sketch);
            let (points, keys) = rings
                .get(*r#loop)
                .cloned()
                .ok_or_else(|| bad("the host has no such boundary loop"))?;
            // A corner where a curve starts; points along a curved edge are not corners.
            let n = keys.len();
            let corner = (0..n).map(|i| keys[i] != keys[(i + n - 1) % n]).collect();
            let host_top = crate::floors::regenerate(store, e).ok().map(|g| g.top);
            PathGeometry {
                points,
                corner,
                closed: true,
                host_top,
            }
        }
    };
    Ok(g)
}

/// Distances along a run of length `len` for one distribution.
pub fn spaced(
    len: f64,
    mode: Mode,
    value: f64,
    justify: Justify,
    closed: bool,
    ends: (bool, bool),
) -> Result<Vec<f64>> {
    let eps = 1e-9;
    let bad = |m: String| Error::new("array.bad_distribution", m);
    if len <= eps {
        return Ok(if ends.0 || ends.1 {
            vec![0.0]
        } else {
            Vec::new()
        });
    }
    let even = |spaces: usize| -> Vec<f64> {
        let d = len / spaces as f64;
        let mut v: Vec<f64> = (0..=spaces).map(|i| i as f64 * d).collect();
        if closed {
            v.pop();
        }
        v
    };
    let mut out = match mode {
        Mode::Number => {
            let n = value.round();
            if n.is_nan() || n < 1.0 {
                return Err(bad("the number of copies is at least 1".into()));
            }
            let n = n as usize;
            if closed {
                return Ok((0..n).map(|i| i as f64 * len / n as f64).collect());
            }
            // The count includes the ends that are included.
            let inner = n as isize - ends.0 as isize - ends.1 as isize;
            if inner < 0 {
                return Ok(if ends.0 { vec![0.0] } else { vec![len] });
            }
            let spaces = inner as usize + 1;
            let d = len / spaces as f64;
            let mut v = Vec::new();
            if ends.0 {
                v.push(0.0);
            }
            v.extend((1..spaces).map(|i| i as f64 * d));
            if ends.1 {
                v.push(len);
            }
            return Ok(v);
        }
        Mode::Fixed => {
            if value.is_nan() || value <= eps {
                return Err(bad("the distance must be above zero".into()));
            }
            let k = (len / value + eps).floor() as usize;
            let rem = len - k as f64 * value;
            let start = match justify {
                Justify::Start => 0.0,
                Justify::End => rem,
                Justify::Centre => rem / 2.0,
            };
            let count = if closed { k.max(1) } else { k + 1 };
            (0..count)
                .map(|i| start + i as f64 * value)
                .collect::<Vec<_>>()
        }
        Mode::Max => {
            if value.is_nan() || value <= eps {
                return Err(bad("the spacing must be above zero".into()));
            }
            even(((len / value) - eps).ceil().max(1.0) as usize)
        }
        Mode::Min => {
            if value.is_nan() || value <= eps {
                return Err(bad("the spacing must be above zero".into()));
            }
            even(((len / value) + eps).floor().max(1.0) as usize)
        }
    };
    if !closed {
        out.retain(|d| (ends.0 || *d > eps) && (ends.1 || *d < len - eps));
    }
    Ok(out)
}

/// Lengths along a polyline.
pub fn cumulative(points: &[[f64; 2]]) -> Vec<f64> {
    let mut along = vec![0.0];
    for w in points.windows(2) {
        along.push(along.last().expect("one") + (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]));
    }
    along
}

/// The point and unit tangent at distance `s` along a polyline (at a vertex, the bisector).
pub fn at(points: &[[f64; 2]], along: &[f64], s: f64, closed: bool) -> ([f64; 2], [f64; 2]) {
    let n = points.len() - 1;
    let i = along[1..]
        .iter()
        .position(|a| *a >= s - 1e-9)
        .unwrap_or(n - 1)
        .min(n - 1);
    let dir = |k: usize| {
        let (a, b) = (points[k], points[k + 1]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let seg = (along[i + 1] - along[i]).max(1e-12);
    let t = ((s - along[i]) / seg).clamp(0.0, 1.0);
    let p = [
        points[i][0] + (points[i + 1][0] - points[i][0]) * t,
        points[i][1] + (points[i + 1][1] - points[i][1]) * t,
    ];
    let mut d = dir(i);
    // At a vertex between two segments, the bisector of their directions; on a closed path the
    // start (and end) is such a vertex too, between the last segment and the first.
    if t > 1.0 - 1e-9 && (i + 1 < n || closed) {
        let e = dir(if i + 1 < n { i + 1 } else { 0 });
        d = [d[0] + e[0], d[1] + e[1]];
    } else if t < 1e-9 && (i > 0 || closed) {
        let e = dir(if i > 0 { i - 1 } else { n - 1 });
        d = [d[0] + e[0], d[1] + e[1]];
    }
    let l = d[0].hypot(d[1]).max(1e-12);
    (p, [d[0] / l, d[1] / l])
}

/// SplitMix64: a small, stable random number per (seed, index, stream).
pub fn random(seed: u64, index: usize, stream: u64) -> f64 {
    let mut z = seed
        .wrapping_add((index as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add(stream.wrapping_mul(0xD1B5_4A32_D192_ED03));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}


/// A path to follow.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PathArg {
    /// Drawn points (with `shape` and `closed`) …
    #[serde(default)]
    pub points: Vec<[f64; 2]>,
    #[serde(default)]
    pub shape: Shape,
    #[serde(default)]
    pub closed: bool,
    /// … or a wall or grid line to follow …
    pub element: Option<crate::id::ElementRef>,
    /// … or a floor, ceiling or deck whose edges to follow (`loop`: which boundary).
    pub host_edges: Option<crate::id::ElementRef>,
    #[serde(default)]
    pub r#loop: usize,
}

fn guid_of(store: &Store, r: &crate::id::ElementRef, what: &str) -> Result<String> {
    let id = store
        .resolve(r)
        .ok_or_else(|| Error::new("element.not_found", format!("no such {what}")))?;
    Ok(store.get(id).expect("resolved").guid().to_string())
}

/// The stored path for a path argument.
pub fn path_spec(store: &Store, p: &PathArg) -> Result<PathSpec> {
    match (&p.element, &p.host_edges, p.points.is_empty()) {
        (Some(e), None, true) => Ok(PathSpec::Element {
            element: guid_of(store, e, "path element")?,
        }),
        (None, Some(h), true) => Ok(PathSpec::HostEdges {
            element: guid_of(store, h, "host")?,
            r#loop: p.r#loop,
        }),
        (None, None, false) => Ok(PathSpec::Drawn {
            points: p.points.clone(),
            shape: p.shape,
            closed: p.closed,
        }),
        _ => Err(Error::new(
            "array.bad_path",
            "give the path as points, an element, or host_edges (one of them)",
        )),
    }
}

/// A path measured for placing copies along it.
#[derive(Debug, Clone)]
pub struct Run<'a> {
    pub geometry: &'a PathGeometry,
    /// The points, the first repeated at the end when the path is closed.
    pub points: Vec<[f64; 2]>,
    /// Lengths along `points`.
    pub along: Vec<f64>,
    pub total: f64,
    pub closed: bool,
}

impl<'a> Run<'a> {
    pub fn new(geometry: &'a PathGeometry) -> Self {
        let mut points = geometry.points.clone();
        if geometry.closed {
            points.push(points[0]);
        }
        let along = cumulative(&points);
        let total = *along.last().expect("points");
        Run { geometry, points, along, total, closed: geometry.closed }
    }

    /// The point and unit tangent at distance `s` along the path (at a vertex, the bisector).
    pub fn at(&self, s: f64) -> ([f64; 2], [f64; 2]) {
        at(&self.points, &self.along, s, self.closed)
    }

    /// Distances along the path for a distribution: `ends` says whether the start and end get a
    /// copy, `insets` keep copies clear of them (open paths), and `corners` spaces through the
    /// corners or along each side.
    pub fn distances(&self, d: &Distribution, ends: (bool, bool), insets: (f64, f64), corners: Corners) -> Result<Vec<f64>> {
        // Distances along the whole path.
        let mut dist: Vec<f64> = Vec::new();
        let value_for = |side: usize| -> f64 {
            if d.mode == Mode::Number && !d.counts.is_empty() {
                d.counts[side % d.counts.len()] as f64
            } else {
                d.value
            }
        };
        let (s0, s1) = if self.closed {
            (0.0, self.total)
        } else {
            (insets.0.max(0.0), self.total - insets.1.max(0.0))
        };
        if s1 < s0 {
            return Err(Error::new(
                "array.bad_path",
                "the insets are longer than the path",
            ));
        }
        match corners {
            Corners::Through => {
                for x in spaced(s1 - s0, d.mode, value_for(0), d.justify, self.closed, ends)? {
                    dist.push(s0 + x);
                }
            }
            Corners::EveryCorner | Corners::Skip => {
                // Runs between corners.
                let mut marks: Vec<f64> = (0..self.geometry.points.len())
                    .filter(|i| self.geometry.corner[*i])
                    .map(|i| self.along[i])
                    .filter(|a| *a >= s0 - 1e-9 && *a <= s1 + 1e-9)
                    .collect();
                if self.closed {
                    if marks.is_empty() {
                        marks.push(0.0);
                    }
                    marks.push(marks[0] + self.total);
                } else {
                    if marks.first().is_none_or(|m| *m > s0 + 1e-9) {
                        marks.insert(0, s0);
                    }
                    if marks.last().is_none_or(|m| *m < s1 - 1e-9) {
                        marks.push(s1);
                    }
                }
                let runs = marks.len() - 1;
                for k in 0..runs {
                    let (a, b) = (marks[k], marks[k + 1]);
                    let first = k == 0;
                    let last = k + 1 == runs;
                    let corner_mode = corners == Corners::EveryCorner;
                    // Each corner is placed once: by the run it starts.
                    let start_in = if !self.closed && first {
                        ends.0
                    } else {
                        corner_mode
                    };
                    let end_in = if !self.closed && last {
                        ends.1
                    } else {
                        false
                    };
                    // For counting, a run's count includes both its corners in Every Corner mode.
                    let ends_for_count = (
                        corner_mode || (!self.closed && first && ends.0),
                        corner_mode || (!self.closed && last && ends.1),
                    );
                    let mut ds = spaced(
                        b - a,
                        d.mode,
                        value_for(k),
                        d.justify,
                        false,
                        ends_for_count,
                    )?;
                    if ends_for_count.0 && !start_in {
                        ds.retain(|x| *x > 1e-9);
                    }
                    if ends_for_count.1 && !end_in {
                        ds.retain(|x| *x < b - a - 1e-9);
                    }
                    dist.extend(ds.into_iter().map(|x| (a + x) % (self.total + 1e-12)));
                }
            }
        }
        Ok(dist)
    }
}

// ---- Handing ----

/// Even/odd mirroring (`PARAMETRIC_MODULES.md` §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Handing {
    /// Every other copy mirrored, so neighbours share their walls and services.
    Alternate,
    None,
}

/// A copy forced mirrored or not, overriding its place's parity: by its slot (its ordinal along
/// the array, exclusions counted, so an override stays with its bay).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HandOverride {
    pub slot: u32,
    pub mirrored: bool,
}

/// Whether the copy in `slot` is mirrored: its override, else odd slots when alternating.
/// Exclusions do not renumber the slots, so skipping a bay leaves the others' parity alone.
pub fn mirrored(handing: Handing, slot: u32, overrides: &[HandOverride]) -> bool {
    overrides
        .iter()
        .find(|o| o.slot == slot)
        .map_or(handing == Handing::Alternate && slot % 2 == 1, |o| o.mirrored)
}

// ---- Fitting (`DUPLICATION_ENGINE.md` §2) ----

/// Rounds `v` down to a multiple of `precision` (none when it is zero or less).
pub fn round_down(v: f64, precision: f64) -> f64 {
    if precision > 0.0 {
        ((v / precision) + 1e-9).floor() * precision
    } else {
        v
    }
}

/// One way to fit copies into a length that is not an even multiple of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "fit")]
pub enum FitOption {
    /// Keep the count and resize every copy to share the length evenly.
    Stretch { count: usize, size: f64, leftover: f64 },
    /// Keep the copies' size, change the pitch to divide the length (at the precision).
    AdjustPitch { count: usize, pitch: f64, leftover: f64 },
    /// Keep size and pitch, change the count.
    AdjustCount { count: usize, leftover: f64 },
    /// Keep count, size and pitch; centre them, the leftover as equal margins.
    Margins { count: usize, start: f64, end: f64 },
}

/// How a length divides into copies of `size` at `pitch`, and the alternatives to fit it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FitReport {
    /// The length available to the copies.
    pub usable: f64,
    pub size: f64,
    pub pitch: f64,
    /// Whole copies that fit at the pitch.
    pub whole: usize,
    /// What is left over past the last whole copy.
    pub remainder: f64,
    /// Whether the copies fill the length to within the precision (no suggestion needed).
    pub even: bool,
    /// The alternatives, in the order §2 offers them; empty when `even`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<FitOption>,
}

/// Fits copies of `size` at `pitch` (≥ size) into `usable`, suggesting alternatives at
/// `precision` when it does not divide evenly. When not even one copy fits, `whole` is 0 and
/// the only option is a stretch (shrink) to one copy, which the caller flags (§2, a copy
/// exceeding its space).
pub fn fit(usable: f64, size: f64, pitch: f64, precision: f64) -> FitReport {
    let pitch = pitch.max(size);
    let eps = 1e-9;
    let whole = if usable + eps < size || size <= 0.0 { 0 } else { (((usable - size) / pitch) + eps).floor() as usize + 1 };
    let used = if whole == 0 { 0.0 } else { (whole - 1) as f64 * pitch + size };
    let remainder = (usable - used).max(0.0);
    let tol = precision.max(eps);
    let even = whole > 0 && remainder < tol;
    let mut options = Vec::new();
    if !even {
        let n = whole.max(1);
        let stretched = round_down(usable / n as f64, precision);
        options.push(FitOption::Stretch { count: n, size: stretched, leftover: (usable - stretched * n as f64).max(0.0) });
        if whole >= 2 {
            let p = round_down((usable - size) / (whole - 1) as f64, precision);
            if p >= size - eps {
                options.push(FitOption::AdjustPitch { count: whole, pitch: p, leftover: (usable - ((whole - 1) as f64 * p + size)).max(0.0) });
            }
        }
        if whole >= 1 {
            options.push(FitOption::AdjustCount { count: whole, leftover: remainder });
            if whole >= 2 {
                let fewer = (whole - 2) as f64 * pitch + size;
                options.push(FitOption::AdjustCount { count: whole - 1, leftover: usable - fewer });
            }
            options.push(FitOption::Margins { count: whole, start: remainder / 2.0, end: remainder / 2.0 });
        }
    }
    FitReport { usable, size, pitch, whole, remainder, even, options }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FitParams {
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub usable: f64,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub size: f64,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub pitch: Option<f64>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub precision: Option<f64>,
}

/// `duplication.fit`.
pub(crate) fn fit_command(store: &Store, p: FitParams) -> Result<FitReport> {
    if !(p.usable.is_finite() && p.usable >= 0.0 && p.size.is_finite() && p.size > 0.0) {
        return Err(Error::new("duplication.fit", "give a usable length of zero or more and a size above zero"));
    }
    let precision = p.precision.unwrap_or_else(|| settings(store).precision);
    Ok(fit(p.usable, p.size, p.pitch.unwrap_or(p.size), precision))
}

// ---- Copies exceeding their space (`DUPLICATION_ENGINE.md` §2) ----

/// How serious a copy's overrun is: within the tolerance a warning, beyond it a model error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Warning,
    ModelError,
}

/// The severity of a copy overrunning its space by `excess` metres (none when it fits).
pub fn overrun(excess: f64, tolerance: f64) -> Option<Severity> {
    if excess <= 1e-9 {
        None
    } else if excess <= tolerance.max(0.0) + 1e-9 {
        Some(Severity::Warning)
    } else {
        Some(Severity::ModelError)
    }
}

// ---- Model parameters ----

pub const SETTINGS_KEY: &str = "rxd:duplication_settings";

/// The model's duplication parameters (`DUPLICATION_ENGINE.md` §2, decided as model parameters):
/// the precision fit suggestions round to, and the tolerance that separates an overrun warning
/// from a model error. Starter values are provisional (`EXPERT_REVIEW.md` E-145).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Settings {
    /// Suggested pitches and sizes round down to a multiple of this (metres).
    #[serde(default = "default_precision")]
    pub precision: f64,
    /// An overrun up to this is a warning; past it, a model error (metres).
    #[serde(default = "default_tolerance")]
    pub tolerance: f64,
}

fn default_precision() -> f64 {
    0.005
}

fn default_tolerance() -> f64 {
    0.01
}

impl Default for Settings {
    fn default() -> Self {
        Settings { precision: default_precision(), tolerance: default_tolerance() }
    }
}

/// The model's duplication settings (the defaults when none are stored).
pub fn settings(store: &Store) -> Settings {
    store
        .iter()
        .find(|e| e.class == "IfcProject")
        .and_then(|p| p.param(SETTINGS_KEY))
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default()
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetSettingsParams {
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub precision: Option<f64>,
    #[schemars(extend("x-riviera-data-type" = "length"))]
    pub tolerance: Option<f64>,
}

/// `duplication.set_settings`: changes the model's precision or tolerance (omitted ones kept).
pub(crate) fn set_settings(txn: &mut crate::txn::Transaction<'_>, p: SetSettingsParams) -> Result<Settings> {
    let mut s = settings(txn.store());
    if let Some(v) = p.precision {
        if !(v.is_finite() && v >= 0.0) {
            return Err(Error::new("duplication.precision", "the precision is zero or more"));
        }
        s.precision = v;
    }
    if let Some(v) = p.tolerance {
        if !(v.is_finite() && v >= 0.0) {
            return Err(Error::new("duplication.tolerance", "the tolerance is zero or more"));
        }
        s.tolerance = v;
    }
    let id = txn
        .store()
        .iter()
        .find(|e| e.class == "IfcProject")
        .map(|e| e.id())
        .ok_or_else(|| Error::new("project.missing", "the model has no project"))?;
    let v = serde_json::to_value(s).expect("serialises");
    txn.modify(id, |e| {
        e.params.insert(SETTINGS_KEY.into(), v);
    })?;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handing_keeps_parity_and_overrides() {
        let o = [HandOverride { slot: 2, mirrored: true }];
        let m: Vec<bool> = (0..5).map(|k| mirrored(Handing::Alternate, k, &o)).collect();
        assert_eq!(m, vec![false, true, true, true, false]);
        assert!(!mirrored(Handing::None, 1, &[]));
    }

    #[test]
    fn fit_reports_and_suggests() {
        // 10.3 m of 3 m bays: 3 whole, 1.3 m over.
        let f = fit(10.3, 3.0, 3.0, 0.005);
        assert_eq!(f.whole, 3);
        assert!((f.remainder - 1.3).abs() < 1e-9 && !f.even);
        assert!(f.options.contains(&FitOption::Margins { count: 3, start: 0.65, end: 0.65 }) || f.options.iter().any(|o| matches!(o, FitOption::Margins { start, .. } if (start - 0.65).abs() < 1e-9)));
        let FitOption::Stretch { count, size, .. } = f.options[0] else { panic!() };
        assert_eq!(count, 3);
        assert!((size - 3.43).abs() < 1e-9); // 10.3 / 3 = 3.4333 rounded down to 5 mm
        let FitOption::AdjustPitch { pitch, .. } = f.options[1] else { panic!() };
        assert!((pitch - 3.65).abs() < 1e-9);
        // An even fit suggests nothing.
        let e = fit(9.0, 3.0, 3.0, 0.005);
        assert!(e.even && e.options.is_empty());
        // Nothing fits: one copy, stretched (shrunk).
        let n = fit(2.0, 3.0, 3.0, 0.005);
        assert_eq!(n.whole, 0);
        assert!(matches!(n.options[0], FitOption::Stretch { count: 1, .. }));
    }

    #[test]
    fn overrun_graduates() {
        assert_eq!(overrun(0.0, 0.01), None);
        assert_eq!(overrun(0.005, 0.01), Some(Severity::Warning));
        assert_eq!(overrun(0.05, 0.01), Some(Severity::ModelError));
    }
}
