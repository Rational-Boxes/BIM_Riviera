// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Room layouts (ARC-INT-001, `INTERIORS_PLAN.md` §4.2): a bedroom, living room, dining room,
//! home office, private office or meeting room furnished from a template, fitted to a
//! rectangular room closed by walls.
//!
//! The room's frame has its origin at the middle of the **head wall's** face: `along` runs
//! along that wall (positive to the right as one faces it from the room), `out` into the room.
//! Each template piece is a generic furnishing ([`crate::furnishings`]) set against the head wall,
//! the opposite wall, a side wall, or free in the room, facing a way. The layout fits when every
//! piece, and every use zone the rule packs in use give it ([`crate::rules`]), stays inside the
//! room and clear of the other pieces. When it does not, nothing is placed and the shortfall is
//! reported.
//!
//! The hotel templates (ARC-INT-002) also mark the room as a guest room ([`crate::hotels`]); a
//! standard room's pieces are marked not accessible, so only the accessible room has the ADA's
//! bed spaces.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::{Error, Result};
use crate::id::{ElementId, ElementRef};
use crate::store::Store;
use crate::txn::Transaction;

/// The tag on a layout's pieces: its template and the room's walls.
pub const LAYOUT_KEY: &str = "rxd:interior_layout";

fn bad(code: &'static str, msg: impl Into<String>) -> Error {
    Error::new(code, msg)
}

/// Which way a piece's front (its −y side) faces, in the room's frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    /// Into the room, away from the head wall.
    Away,
    /// Toward the head wall.
    Toward,
    /// Along the head wall, to the right / left.
    Right,
    Left,
}

/// Where a piece sits across the room (out from the head wall).
#[derive(Debug, Clone, Copy)]
enum Out {
    /// Against the head wall.
    Head,
    /// Against the opposite wall.
    Opposite,
    /// This far from the head wall's face (its centre).
    At(f64),
    /// In the middle of the room, plus this.
    Middle(f64),
    /// This far from the opposite wall's face (its centre).
    FromOpposite(f64),
}

/// Where a piece sits along the head wall.
#[derive(Debug, Clone, Copy)]
enum Along {
    /// From the middle (its centre).
    Mid(f64),
    /// Against the left / right wall.
    LeftWall,
    RightWall,
    /// This far from the right wall's face (its centre).
    FromRight(f64),
}

#[derive(Debug, Clone)]
struct Piece {
    item: String,
    along: Along,
    out: Out,
    facing: Facing,
}

/// A layout template.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Template {
    pub id: String,
    pub title: String,
    /// The furnishings it places.
    pub items: Vec<String>,
}

/// The catalogue's sizes, by name: width (x), depth (y), height.
pub(crate) fn sizes() -> BTreeMap<String, [f64; 3]> {
    crate::furnishings::list(&Store::default(), None).expect("the catalogue lists").into_iter().map(|i| (i.name, i.size)).collect()
}

fn gap() -> f64 {
    crate::catalogue_standards::bath_layouts().interior_gap
}

fn reach() -> f64 {
    crate::catalogue_standards::bath_layouts().interior_reach
}

/// Evaluates a configured placement expression over catalogue sizes.
fn eval_expr(v: &Value, s: &BTreeMap<String, [f64; 3]>) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::Array(a) => a.first().and_then(Value::as_f64).unwrap_or(0.0),
        Value::Object(o) => {
            if let Some(sz) = o.get("size") {
                let name = sz[0].as_str().expect("size name");
                let idx = sz[1].as_u64().expect("size index") as usize;
                return s[name][idx];
            }
            let op = o["op"].as_str().expect("op");
            let args: Vec<f64> = o["args"].as_array().expect("args").iter().map(|a| eval_expr(a, s)).collect();
            match op {
                "+" => args.iter().sum(),
                "-" => args.iter().copied().reduce(|a, b| a - b).unwrap_or(0.0),
                "*" => args.iter().product(),
                "/" => args[0] / args[1],
                "neg" => -args[0],
                other => panic!("interior_layouts: unknown expression op {other:?}"),
            }
        }
        other => panic!("interior_layouts: bad placement expression {other}"),
    }
}

fn along_of(spec: &crate::catalogue_standards::AlongSpec, s: &BTreeMap<String, [f64; 3]>) -> Along {
    match spec.kind.as_str() {
        "mid" => Along::Mid(eval_expr(spec.value.as_ref().expect("mid value"), s)),
        "left_wall" => Along::LeftWall,
        "right_wall" => Along::RightWall,
        "from_right" => Along::FromRight(eval_expr(spec.value.as_ref().expect("from_right value"), s)),
        other => panic!("interior_layouts: unknown along kind {other:?}"),
    }
}

fn out_of(spec: &crate::catalogue_standards::OutSpec, s: &BTreeMap<String, [f64; 3]>) -> Out {
    match spec.kind.as_str() {
        "head" => Out::Head,
        "opposite" => Out::Opposite,
        "at" => Out::At(eval_expr(spec.value.as_ref().expect("at value"), s)),
        "middle" => Out::Middle(eval_expr(spec.value.as_ref().expect("middle value"), s)),
        "from_opposite" => Out::FromOpposite(eval_expr(spec.value.as_ref().expect("from_opposite value"), s)),
        other => panic!("interior_layouts: unknown out kind {other:?}"),
    }
}

fn facing_of(kind: &str) -> Facing {
    match kind {
        "away" => Facing::Away,
        "toward" => Facing::Toward,
        "right" => Facing::Right,
        "left" => Facing::Left,
        other => panic!("interior_layouts: unknown facing {other:?}"),
    }
}

/// The configured interior templates as pieces (survey §5.4: templates are data,
/// the fitter stays compiled).
fn build_pieces(id: &str, s: &BTreeMap<String, [f64; 3]>) -> Vec<Piece> {
    let tpl = crate::catalogue_standards::bath_layouts()
        .interior_templates
        .iter()
        .find(|t| t.id == id)
        .unwrap_or_else(|| panic!("interior_layouts: no configured template {id:?}"));
    tpl.pieces
        .iter()
        .map(|pc| Piece { item: pc.item.clone(), along: along_of(&pc.along, s), out: out_of(&pc.out, s), facing: facing_of(&pc.facing) })
        .collect()
}

pub fn templates() -> Vec<Template> {
    let s = sizes();
    crate::catalogue_standards::bath_layouts()
        .interior_templates
        .iter()
        .map(|def| {
            let mut items: Vec<String> = build_pieces(&def.id, &s).into_iter().map(|p| p.item).collect();
            items.dedup();
            Template { id: def.id.clone(), title: def.title.clone(), items }
        })
        .collect()
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoParams {}

/// `interior.layouts`.
pub(crate) fn list(_: &Store, _: Option<NoParams>) -> Result<Vec<Template>> {
    Ok(templates())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LayoutParams {
    pub template: String,
    /// A point inside the room, in plan.
    pub point: [f64; 2],
    pub level: ElementRef,
    /// The wall the main piece goes against (the bed's head, the sofa's back, the desk); default
    /// one of the room's longer walls.
    pub wall_id: Option<ElementRef>,
    /// Remove the pieces an earlier layout placed in this room first.
    #[serde(default)]
    pub replace: bool,
    /// Report the fit without placing anything.
    #[serde(default)]
    pub fit_only: bool,
}

/// How the template fits (metres).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Fit {
    /// Along the head wall: available, needed, short (0 when it fits).
    pub length: f64,
    pub length_needed: f64,
    pub length_short: f64,
    /// Out from the head wall to the opposite wall.
    pub depth: f64,
    pub depth_needed: f64,
    pub depth_short: f64,
    /// Use zones another piece of the layout stands in: (piece, zone rule, other piece).
    pub conflicts: Vec<(String, String, String)>,
}

impl Fit {
    pub fn fits(&self) -> bool {
        self.length_short <= 1e-6 && self.depth_short <= 1e-6 && self.conflicts.is_empty()
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Layout {
    pub placed: Vec<ElementId>,
    pub fit: Fit,
    /// The rule packs whose zones were fitted.
    pub packs: Vec<String>,
    /// The room a hotel template marked as a guest room (ARC-INT-002), placed when there was none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guest_room: Option<ElementId>,
}

/// The room round a point: its head wall's face midpoint, the frame and its size.
struct Room {
    origin: [f64; 2],
    along: [f64; 2],
    out: [f64; 2],
    length: f64,
    depth: f64,
    key: String,
}

fn find_room(store: &Store, p: &LayoutParams, z: f64) -> Result<Room> {
    let ray = |d: [f64; 2]| crate::bath_rules::ray_to_walls(store, p.point, d, z, reach());
    let given = p
        .wall_id
        .as_ref()
        .map(|r| store.resolve(r).filter(|id| store.get(*id).is_some_and(|e| crate::walls::wall_recipe(e).is_some())).ok_or_else(|| bad("interior.no_wall", "no such Riviera wall")))
        .transpose()?;
    let axis = match given {
        Some(w) => crate::walls::regenerate(store, store.get(w).expect("resolved"))?.direction(),
        None => {
            let near = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().filter_map(|d| ray(*d)).min_by(|a, b| a.0.total_cmp(&b.0)).ok_or_else(|| bad("interior.open_room", "no walls around the point"))?;
            crate::walls::regenerate(store, store.get(near.1).expect("found"))?.direction()
        }
    };
    let (u, v) = (axis, [-axis[1], axis[0]]);
    let look = |d: [f64; 2], name: &str| ray(d).ok_or_else(|| bad("interior.open_room", format!("the room is open {name}: no wall that way")));
    let (pu, mu) = (look(u, "one way along its walls")?, look([-u[0], -u[1]], "the other way along its walls")?);
    let (pv, mv) = (look(v, "to one side")?, look([-v[0], -v[1]], "to the other side")?);
    let (len_u, len_v) = (pu.0 + mu.0, pv.0 + mv.0);
    // The head wall and the way into the room from it.
    let (head_t, n) = match given {
        Some(id) if id == pv.1 => (pv.0, [-v[0], -v[1]]),
        Some(id) if id == mv.1 => (mv.0, v),
        Some(id) if id == pu.1 => (pu.0, [-u[0], -u[1]]),
        Some(id) if id == mu.1 => (mu.0, u),
        Some(_) => return Err(bad("interior.no_wall", "the wall is not one of the room's walls")),
        // One of the longer walls.
        None if len_u >= len_v => (mv.0, v),
        None => (mu.0, u),
    };
    let head_face = [p.point[0] - n[0] * head_t, p.point[1] - n[1] * head_t];
    // Along the head wall, positive to the right as one faces it from the room.
    let along = [-n[1], n[0]];
    let (right, left) = (look(along, "to the right")?, look([-along[0], -along[1]], "to the left")?);
    let opposite = look(n, "opposite the head wall")?;
    let mid = (right.0 - left.0) / 2.0;
    let origin = [head_face[0] + along[0] * mid, head_face[1] + along[1] * mid];
    let mut walls: Vec<String> = [pu.1, mu.1, pv.1, mv.1].iter().filter_map(|id| store.get(*id)).map(|e| e.guid().to_string()).collect();
    walls.sort();
    Ok(Room { origin, along, out: n, length: right.0 + left.0, depth: head_t + opposite.0, key: walls.join("|") })
}

/// A piece's footprint in the room's frame and its placement.
struct Placed {
    item: String,
    /// Set against a side wall, or the opposite wall: it reaches that wall whatever the room's
    /// size, so it is checked against the other pieces, not counted in the size needed.
    to_side: bool,
    to_opposite: bool,
    /// along range, out range.
    rect: [[f64; 2]; 2],
    centre: [f64; 2],
    rotation: f64,
}

fn place_piece(piece: &Piece, size: [f64; 3], room: &Room) -> Placed {
    // Its extents along and out, turned by its facing.
    let (ea, eo) = match piece.facing {
        Facing::Away | Facing::Toward => (size[0], size[1]),
        Facing::Left | Facing::Right => (size[1], size[0]),
    };
    let a = match piece.along {
        Along::Mid(x) => x,
        Along::LeftWall => -room.length / 2.0 + gap() + ea / 2.0,
        Along::RightWall => room.length / 2.0 - gap() - ea / 2.0,
        Along::FromRight(x) => room.length / 2.0 - x,
    };
    let o = match piece.out {
        Out::Head => gap() + eo / 2.0,
        Out::Opposite => room.depth - gap() - eo / 2.0,
        Out::At(x) => x,
        Out::Middle(x) => room.depth / 2.0 + x,
        Out::FromOpposite(x) => room.depth - x,
    };
    // The direction the front faces, in plan.
    let f = match piece.facing {
        Facing::Away => room.out,
        Facing::Toward => [-room.out[0], -room.out[1]],
        Facing::Right => room.along,
        Facing::Left => [-room.along[0], -room.along[1]],
    };
    // A copy's local −y is its front: turned so that (0, −1) maps to f.
    let rotation = f[0].atan2(-f[1]);
    let centre = [room.origin[0] + room.along[0] * a + room.out[0] * o, room.origin[1] + room.along[1] * a + room.out[1] * o];
    Placed {
        item: piece.item.clone(),
        to_side: matches!(piece.along, Along::LeftWall | Along::RightWall | Along::FromRight(_)),
        to_opposite: matches!(piece.out, Out::Opposite | Out::FromOpposite(_)),
        rect: [[a - ea / 2.0, a + ea / 2.0], [o - eo / 2.0, o + eo / 2.0]],
        centre,
        rotation,
    }
}

/// A plan point in the room's frame.
fn to_frame(room: &Room, q: [f64; 2]) -> [f64; 2] {
    let d = [q[0] - room.origin[0], q[1] - room.origin[1]];
    [d[0] * room.along[0] + d[1] * room.along[1], d[0] * room.out[0] + d[1] * room.out[1]]
}

fn overlaps(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> bool {
    a[0][0] < b[0][1] - 1e-6 && b[0][0] < a[0][1] - 1e-6 && a[1][0] < b[1][1] - 1e-6 && b[1][0] < a[1][1] - 1e-6
}

/// Lays out a room (`interior.layout`).
pub(crate) fn layout(txn: &mut Transaction<'_>, p: LayoutParams) -> Result<Layout> {
    let all = templates();
    let template_id = all.iter().find(|t| t.id == p.template).map(|t| t.id.clone()).ok_or_else(|| {
        let ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        bad("interior.no_template", format!("no layout template {:?}; there are: {}", p.template, ids.join(", ")))
    })?;
    let template_id = template_id.as_str();
    let store = txn.store().clone();
    let level = store.resolve(&p.level).and_then(|l| store.get(l)).ok_or_else(|| bad("element.not_found", "no such level"))?;
    let level_guid = level.guid().to_string();
    let z = crate::levels::elevation_of(&store, &level_guid).unwrap_or(0.0) + 0.6;
    let room = find_room(&store, &p, z)?;
    let s = sizes();
    let pieces: Vec<Placed> = build_pieces(template_id, &s).iter().map(|pc| place_piece(pc, s[pc.item.as_str()], &room)).collect();
    // Earlier pieces of a layout in this room.
    let earlier: Vec<ElementId> = store
        .iter()
        .filter(|e| e.param(LAYOUT_KEY).and_then(|v| v.get("room")).and_then(Value::as_str) == Some(room.key.as_str()))
        .map(crate::element::Element::id)
        .collect();
    if p.replace && !p.fit_only {
        for e in &earlier {
            txn.delete(*e)?;
        }
    }
    // Place them, then measure the pieces and their use zones in the room's frame.
    let names: Vec<String> = pieces.iter().map(|x| x.item.to_owned()).collect();
    let types = crate::furnishings::load(txn, crate::furnishings::LoadParams { names })?;
    let standard_guest_room = crate::hotels::template_room(template_id).is_some_and(|t| !t.2.accessible());
    let mut placed = Vec::new();
    for x in &pieces {
        let id = crate::mesh_objects::place(
            txn,
            crate::mesh_objects::PlaceParams { type_id: ElementRef::Id(types[x.item.as_str()]), point: x.centre, level: p.level.clone(), offset: 0.0, rotation: x.rotation, mirror: false, scale: 1.0 },
        )?;
        let tag = json!({ "template": template_id, "room": room.key });
        txn.modify(id, |e| {
            e.params.insert(LAYOUT_KEY.into(), tag);
            // A standard guest room's pieces need no ADA clear spaces (only mobility rooms do).
            if standard_guest_room {
                e.params.insert(crate::rules::ACCESSIBLE_KEY.into(), Value::Bool(false));
            }
        })?;
        placed.push(id);
    }
    let packs = crate::rules::all_active(txn.store());
    let (mut lo_a, mut hi_a, mut hi_o) = (f64::MAX, f64::MIN, 0.0f64);
    let grow = |r: [[f64; 2]; 2], lo_a: &mut f64, hi_a: &mut f64, hi_o: &mut f64| {
        *lo_a = lo_a.min(r[0][0]);
        *hi_a = hi_a.max(r[0][1]);
        *hi_o = hi_o.max(r[1][1]);
    };
    let mut conflicts = Vec::new();
    for (k, x) in pieces.iter().enumerate() {
        let (a, o) = ([x.rect[0][0] - gap(), x.rect[0][1] + gap()], [0.0, x.rect[1][1] + gap()]);
        let (mut l, mut h, mut d) = (lo_a, hi_a, hi_o);
        grow([a, o], &mut l, &mut h, &mut d);
        if !x.to_side {
            (lo_a, hi_a) = (l, h);
        }
        if !x.to_opposite {
            hi_o = d;
        }
        // Pieces must not stand in each other.
        for other in &pieces[k + 1..] {
            if overlaps(x.rect, other.rect) {
                conflicts.push((x.item.to_owned(), "overlaps".to_owned(), other.item.to_owned()));
            }
        }
    }
    let store_now = txn.store().clone();
    for (k, id) in placed.iter().enumerate() {
        let e = store_now.get(*id).expect("placed");
        for z in crate::rules::zones_of(&store_now, e, &packs) {
            let pts: Vec<[f64; 2]> = z.clearance.mesh.0.iter().map(|q| to_frame(&room, [q[0], q[1]])).collect();
            let r = [
                [pts.iter().map(|q| q[0]).fold(f64::MAX, f64::min), pts.iter().map(|q| q[0]).fold(f64::MIN, f64::max)],
                [pts.iter().map(|q| q[1]).fold(f64::MAX, f64::min), pts.iter().map(|q| q[1]).fold(f64::MIN, f64::max)],
            ];
            grow(r, &mut lo_a, &mut hi_a, &mut hi_o);
            // A zone reaching behind the head wall is short of depth too.
            if r[1][0] < -1e-6 {
                hi_o = hi_o.max(room.depth - r[1][0]);
            }
            for (j, other) in pieces.iter().enumerate() {
                let allowed = store_now.get(placed[j]).is_some_and(|o| z.zone.allows(&store_now, o));
                if j != k && !allowed && overlaps(r, other.rect) {
                    conflicts.push((pieces[k].item.to_owned(), z.zone.id.clone(), other.item.to_owned()));
                }
            }
        }
    }
    let length_needed = 2.0 * lo_a.abs().max(hi_a.abs());
    // Shortfalls under a micrometre are rounding.
    let short = |need: f64, have: f64| if need - have > 1e-6 { need - have } else { 0.0 };
    let fit = Fit {
        length: room.length,
        length_needed,
        length_short: short(length_needed, room.length),
        depth: room.depth,
        depth_needed: hi_o,
        depth_short: short(hi_o, room.depth),
        conflicts,
    };
    let packs: Vec<String> = packs.into_iter().filter(|p| !p.zones.is_empty()).map(|p| p.id).collect();
    if p.fit_only || !fit.fits() {
        for id in &placed {
            txn.delete(*id)?;
        }
        return Ok(Layout { placed: Vec::new(), fit, packs, guest_room: None });
    }
    let guest_room = crate::hotels::mark_layout(txn, template_id, level.id(), p.point)?;
    Ok(Layout { placed, fit, packs, guest_room })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_uses_catalogue_items() {
        let names = crate::furnishings::names();
        for t in templates() {
            assert!(t.items.iter().all(|i| names.contains(&i.to_string())), "{}: {:?}", t.id, t.items);
        }
    }
}
