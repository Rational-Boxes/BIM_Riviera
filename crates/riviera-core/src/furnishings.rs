// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Generic furniture and equipment (ARC-FURN-001): the catalogue the bundled Component Libraries
//! are made from (`libraries/`, DM-LIB-006). Each item is a placeholder at the size research/15
//! gives (its sources named), with its IFC class and predefined type or kind, so the shared rule
//! packs select it (ARC-RULE-002), and its Uniclass code for the libraries' tags. Shapes are simple prisms: an item's front, the
//! side a person uses, is its −y side; it is centred on its insertion point in plan and stands on
//! the floor.
//!
//! `furnishing.load` loads items into a project as types. The bundled libraries hold them as
//! model fragments (DM-LIB-003), one IFC file an item, written by Riviera from this catalogue.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::bath_components::{Shape, rounded};
use crate::error::{Error, Result};
use crate::id::ElementId;
use crate::mep::{Connector, FlowDirection as D};
use crate::mesh_objects::Category as C;
use crate::txn::Transaction;

/// Marks a type as one of these items.
pub const MARK: &str = "rxd:furnishing";

const IN: f64 = 0.0254;

/// Which bundled library an item goes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Library {
    Interiors,
    Gym,
    Retail,
    Pools,
    Foodservice,
}

impl Library {
    pub const ALL: [Library; 5] = [Library::Interiors, Library::Gym, Library::Retail, Library::Pools, Library::Foodservice];

    /// Its folder under `libraries/`.
    pub fn dir(self) -> &'static str {
        match self {
            Library::Interiors => "interiors",
            Library::Gym => "gym",
            Library::Retail => "retail",
            Library::Pools => "pools",
            Library::Foodservice => "foodservice",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Library::Interiors => "Riviera Interiors",
            Library::Gym => "Riviera Gym Equipment",
            Library::Retail => "Riviera Retail and Checkout Fixtures",
            Library::Pools => "Riviera Pools",
            Library::Foodservice => "Riviera Foodservice Equipment",
        }
    }
}

/// One catalogue item (from the configured catalogue, survey §5.4): its metadata is text,
/// its shape is a named compiled builder with configured arguments (or an op list).
#[derive(Debug, Clone)]
pub struct Item {
    pub library: Library,
    pub folder: String,
    pub name: String,
    pub category: C,
    /// Its IFC predefined type; for USERDEFINED, `kind` is its ElementType.
    pub predefined: String,
    pub kind: Option<String>,
    pub uniclass: Option<String>,
    pub color: [f32; 4],
    /// What it is, and where its size comes from.
    pub description: String,
    /// Source IDs in SOURCE_REGISTER.md; empty when its size is judgement (EXPERT_REVIEW E-103).
    pub source: String,
    shape_spec: crate::catalogue_standards::ShapeSpec,
    connector_specs: Vec<crate::catalogue_standards::ConnectorSpec>,
    params_spec: Option<crate::catalogue_standards::FurnishingParams>,
}

fn library_of(key: &str) -> Library {
    match key {
        "interiors" => Library::Interiors,
        "gym" => Library::Gym,
        "retail" => Library::Retail,
        "pools" => Library::Pools,
        "foodservice" => Library::Foodservice,
        other => panic!("catalogue: unknown library {other:?}"),
    }
}

fn category_of(key: &str) -> C {
    serde_json::from_value(serde_json::json!(key)).unwrap_or_else(|_| panic!("catalogue: unknown category {key:?}"))
}

impl Item {
    pub(crate) fn shape(&self) -> Shape {
        build_shape(&self.shape_spec)
    }

    pub(crate) fn connectors(&self) -> Vec<Connector> {
        self.connector_specs.iter().map(connector_of).collect()
    }

    pub(crate) fn params(&self) -> Vec<(String, serde_json::Value)> {
        match &self.params_spec {
            Some(crate::catalogue_standards::FurnishingParams::Foodservice { foodservice }) => vec![(crate::foodservice::KEY.to_owned(), serde_json::json!({ "role": foodservice.role, "duty": foodservice.duty, "flame": foodservice.flame, "grease": foodservice.grease, "surface": foodservice.surface, "indirect": foodservice.indirect }))],
            Some(crate::catalogue_standards::FurnishingParams::Fixture { fixture: fi }) => fixture_params(fi).into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
            None => Vec::new(),
        }
    }
}

fn fixture_params(f: &crate::catalogue_standards::FixtureInfo) -> Vec<(&'static str, serde_json::Value)> {
    vec![
        ("Pset_LightFixtureTypeCommon.LightFixtureMountingType", serde_json::json!({ "type": "IfcLabel", "value": f.mounting })),
        ("Pset_LightFixtureTypeCommon.LightFixturePlacingType", serde_json::json!({ "type": "IfcLabel", "value": f.placing })),
        ("Pset_LightFixtureTypeCommon.TotalWattage", serde_json::json!({ "type": "IfcPowerMeasure", "value": f.watts })),
    ]
}

fn classification_of(key: &str) -> crate::mep::Classification {
    serde_json::from_value(serde_json::json!(key)).unwrap_or_else(|_| panic!("catalogue: unknown classification {key:?}"))
}

fn connector_of(c: &crate::catalogue_standards::ConnectorSpec) -> Connector {
    use crate::catalogue_standards::ConnectorSpec::*;
    match c {
        Power { va, voltage, z, back } => power(*va, *voltage, *z, *back),
        Gas { d, back } => gas(*d, *back),
        ThreePhase { kw, back } => three_phase(*kw, *back),
        Water { name, classification, x, back, z, d, fu } => water(name, classification_of(classification), *x, *back, *z, *d, *fu),
        Waste { x, y, z, d, fu } => waste(*x, *y, *z, *d, *fu),
        BathConnectors { .. } | ShowerConnectors { .. } | Pipe { .. } | PowerNamed { .. } => panic!("catalogue: connector kind belongs to the bathroom catalogue"),
    }
}

/// Applies cuboid/prism ops to a shape (the op-list form of a configured shape).
fn apply_ops(mut s: Shape, ops: &[crate::catalogue_standards::ShapeOp]) -> Shape {
    use crate::catalogue_standards::ShapeOp::*;
    for op in ops {
        s = match op {
            Cuboid { cuboid } => s.cuboid(cuboid[0], cuboid[1], cuboid[2]),
            PrismRounded { prism_rounded, z } => s.prism(&rounded(prism_rounded.centre, prism_rounded.w, prism_rounded.d, prism_rounded.r), z[0], z[1]),
            PrismBowl { prism_bowl, z } => s.prism(&crate::bath_components::bowl(prism_bowl.back, prism_bowl.w, prism_bowl.depth), z[0], z[1]),
        };
    }
    s
}

/// Builds a configured shape: a named compiled builder with its arguments, plus any chained
/// ops. The builders are the former Rust closures.
fn build_shape(spec: &crate::catalogue_standards::ShapeSpec) -> Shape {
    use crate::catalogue_standards::{arg_bool, arg_f64, arg_usize};
    let a = &spec.args;
    let f = |i: usize| arg_f64(a, i, &spec.builder);
    let mut s = match spec.builder.as_str() {
        "bed" => bed(f(0), f(1), f(2)),
        "table" => table(f(0), f(1), f(2)),
        "round_table" => round_table(f(0), f(1)),
        "chair" => chair(f(0), f(1), f(2), f(3)),
        "sofa" => sofa(f(0), f(1), f(2), f(3), f(4)),
        "cabinet" => cabinet(f(0), f(1), f(2)),
        "block" => block(f(0), f(1), f(2)),
        "shelves" => shelves(f(0), f(1), f(2), arg_usize(a, 3, "shelves")),
        "gondola" => gondola(f(0), f(1), f(2), arg_usize(a, 3, "gondola"), arg_bool(a, 4, "gondola")),
        "rounder" => rounder(f(0), f(1)),
        "machine" => machine(f(0), f(1), f(2), f(3)),
        "rack" => rack(f(0), f(1), f(2)),
        "checkstand" => checkstand(f(0), f(1), f(2)),
        "ceiling_fan" => ceiling_fan(f(0), f(1)),
        "chandelier" => chandelier(f(0), f(1)),
        "pendant" => pendant(f(0), f(1)),
        "sconce" => sconce(f(0), f(1), f(2)),
        "lamp" => lamp(f(0), f(1), f(2)),
        "on_legs" => on_legs(f(0), f(1), f(2), f(3)),
        "cooker" => cooker(f(0), f(1), f(2), f(3), f(4)),
        "on_stand" => on_stand(f(0), f(1), f(2), f(3)),
        "work_table" => work_table(f(0), f(1), f(2)),
        "sink_table" => sink_table(f(0), f(1), f(2), f(3)),
        "pool_ladder" => pool_ladder(f(0), f(1), f(2), arg_usize(a, 3, "pool_ladder")),
        "pool_lift" => pool_lift(f(0), f(1)),
        "lifeguard_chair" => lifeguard_chair(f(0), f(1), f(2)),
        "diving_board" => diving_board(f(0), f(1), f(2)),
        "ops" => apply_ops(Shape::default(), &spec.ops),
        "legs" => legs(apply_ops(Shape::default(), &spec.base_ops), f(0), f(1), f(2), f(3)),
        other => panic!("catalogue: unknown shape builder {other:?}"),
    };
    if !spec.then.is_empty() {
        s = apply_ops(s, &spec.then);
    }
    s
}

const WOOD: [f32; 4] = [0.62, 0.47, 0.32, 1.0];
const LINEN: [f32; 4] = [0.88, 0.86, 0.80, 1.0];
const FABRIC: [f32; 4] = [0.42, 0.48, 0.55, 1.0];
const BLACK: [f32; 4] = [0.18, 0.18, 0.20, 1.0];
const STEEL: [f32; 4] = [0.66, 0.68, 0.70, 1.0];
const WHITE: [f32; 4] = [0.93, 0.93, 0.92, 1.0];
const GLASS: [f32; 4] = [0.75, 0.85, 0.90, 0.6];
const RUBBER: [f32; 4] = [0.25, 0.25, 0.27, 1.0];
const BRASS: [f32; 4] = [0.78, 0.64, 0.32, 1.0];

// ---- Shapes ----

/// Four legs `t` square under a top `w` × `d` from `z0` to `z1`.
fn legs(s: Shape, w: f64, d: f64, t: f64, z1: f64) -> Shape {
    let (x, y) = (w / 2.0 - t, d / 2.0 - t);
    let mut s = s;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (cx, cy) = (sx * x, sy * y);
        s = s.cuboid([cx - t / 2.0, cx + t / 2.0], [cy - t / 2.0, cy + t / 2.0], [0.0, z1]);
    }
    s
}

/// A table: a top 30 mm thick at `h`, on four legs.
fn table(w: f64, d: f64, h: f64) -> Shape {
    legs(Shape::default().cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [h - 0.03, h]), w, d, 0.05, h - 0.03)
}

/// A round table on a pedestal.
fn round_table(dia: f64, h: f64) -> Shape {
    Shape::default()
        .prism(&rounded([0.0, 0.0], dia, dia, dia / 2.0), h - 0.03, h)
        .prism(&rounded([0.0, 0.0], 0.1, 0.1, 0.05), 0.04, h - 0.03)
        .prism(&rounded([0.0, 0.0], dia * 0.55, dia * 0.55, dia * 0.275), 0.0, 0.04)
}

/// A chair: a seat at `seat`, legs, and a back at +y up to `top`.
fn chair(w: f64, d: f64, seat: f64, top: f64) -> Shape {
    legs(Shape::default().cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [seat - 0.04, seat]), w, d, 0.035, seat - 0.04)
        .cuboid([-w / 2.0, w / 2.0], [d / 2.0 - 0.04, d / 2.0], [seat, top])
}

/// An upholstered seat (sofa, armchair): a base to the seat, a back at +y, an arm each side.
fn sofa(w: f64, d: f64, seat: f64, top: f64, arm: f64) -> Shape {
    let back = 0.2;
    Shape::default()
        .cuboid([-w / 2.0 + arm, w / 2.0 - arm], [-d / 2.0, d / 2.0 - back], [0.05, seat])
        .cuboid([-w / 2.0, w / 2.0], [d / 2.0 - back, d / 2.0], [0.05, top])
        .cuboid([-w / 2.0, -w / 2.0 + arm], [-d / 2.0, d / 2.0 - back], [0.05, seat + 0.2])
        .cuboid([w / 2.0 - arm, w / 2.0], [-d / 2.0, d / 2.0 - back], [0.05, seat + 0.2])
}

/// A bed: a frame 50 mm larger than the mattress all round to 300 mm, the mattress to `top`, and
/// a headboard at +y (its foot is its front, −y).
fn bed(mw: f64, ml: f64, top: f64) -> Shape {
    let (w, l) = (mw + 0.1, ml + 0.1);
    Shape::default()
        .cuboid([-w / 2.0, w / 2.0], [-l / 2.0, l / 2.0 - 0.05], [0.0, 0.3])
        .cuboid([-mw / 2.0, mw / 2.0], [-ml / 2.0, ml / 2.0 - 0.05], [0.3, top])
        .cuboid([-w / 2.0, w / 2.0], [l / 2.0 - 0.05, l / 2.0], [0.0, top + 0.45])
}

/// A cabinet on a 75 mm plinth set back 50 mm at the front.
fn cabinet(w: f64, d: f64, h: f64) -> Shape {
    Shape::default().cuboid([-w / 2.0, w / 2.0], [-d / 2.0 + 0.05, d / 2.0], [0.0, 0.075]).cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [0.075, h])
}

/// A plain block.
fn block(w: f64, d: f64, h: f64) -> Shape {
    Shape::default().cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [0.0, h])
}

/// Open shelving: two end panels, a base and `n` shelves, a back at +y.
fn shelves(w: f64, d: f64, h: f64, n: usize) -> Shape {
    let t = 0.02;
    let mut s = Shape::default()
        .cuboid([-w / 2.0, -w / 2.0 + t], [-d / 2.0, d / 2.0], [0.0, h])
        .cuboid([w / 2.0 - t, w / 2.0], [-d / 2.0, d / 2.0], [0.0, h])
        .cuboid([-w / 2.0 + t, w / 2.0 - t], [d / 2.0 - t, d / 2.0], [0.0, h]);
    for k in 0..n {
        let z = 0.08 + (h - 0.1) * k as f64 / (n.max(2) - 1) as f64;
        s = s.cuboid([-w / 2.0 + t, w / 2.0 - t], [-d / 2.0, d / 2.0 - t], [z, z + t]);
    }
    s
}

/// A gondola section `w` wide (centre to centre of uprights), its base decks `deck` deep each
/// side of a 2½ in upright (one side for a wall section), `h` high, with `n` shelves a side.
fn gondola(w: f64, deck: f64, h: f64, n: usize, island: bool) -> Shape {
    let up = 2.5 * IN;
    let (y0, y1) = if island { (-(deck + up / 2.0), deck + up / 2.0) } else { (-(deck + up / 2.0), up / 2.0) };
    let base = 8.0 * IN;
    let mut s = Shape::default()
        // The back (pegboard) between the uprights, and the uprights at each end.
        .cuboid([-w / 2.0, w / 2.0], [-up / 2.0, up / 2.0], [0.0, h])
        .cuboid([-w / 2.0 - 0.02, -w / 2.0], [-up, up], [0.0, h])
        .cuboid([w / 2.0, w / 2.0 + 0.02], [-up, up], [0.0, h])
        // The base decks.
        .cuboid([-w / 2.0, w / 2.0], [y0, -up / 2.0], [0.0, base]);
    if island {
        s = s.cuboid([-w / 2.0, w / 2.0], [up / 2.0, y1], [0.0, base]);
    }
    for k in 1..=n {
        let z = base + (h - base - 0.15) * k as f64 / n as f64;
        let shelf = deck - 2.0 * IN;
        s = s.cuboid([-w / 2.0, w / 2.0], [-up / 2.0 - shelf, -up / 2.0], [z - 0.02, z]);
        if island {
            s = s.cuboid([-w / 2.0, w / 2.0], [up / 2.0, up / 2.0 + shelf], [z - 0.02, z]);
        }
    }
    s
}

/// A ring of rail at `z` on a post and round base: a garment rounder.
fn rounder(dia: f64, z: f64) -> Shape {
    let ring = rounded([0.0, 0.0], dia, dia, dia / 2.0);
    let mut s = Shape::default().prism(&rounded([0.0, 0.0], 0.5, 0.5, 0.25), 0.0, 0.05).prism(&rounded([0.0, 0.0], 0.05, 0.05, 0.025), 0.05, z);
    // The rail as short straight pieces round the ring.
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let (x0, x1) = (a[0].min(b[0]) - 0.012, a[0].max(b[0]) + 0.012);
        let (y0, y1) = (a[1].min(b[1]) - 0.012, a[1].max(b[1]) + 0.012);
        s = s.cuboid([x0, x1], [y0, y1], [z - 0.025, z]);
    }
    s.cuboid([-dia / 2.0, dia / 2.0], [-0.012, 0.012], [z - 0.025, z]).cuboid([-0.012, 0.012], [-dia / 2.0, dia / 2.0], [z - 0.025, z])
}

/// A machine: a frame `l` long (along y, its user side at −y) and `w` wide, a body over the
/// back half to `h`, a deck or seat over the front half to `deck`.
fn machine(w: f64, l: f64, h: f64, deck: f64) -> Shape {
    Shape::default()
        .cuboid([-w / 2.0, w / 2.0], [-l / 2.0, l / 2.0], [0.0, deck])
        .cuboid([-w / 2.0, w / 2.0], [l / 2.0 - l * 0.3, l / 2.0], [deck, h])
}

/// A rack: four uprights to `h` round a `w` × `d` base, and two crossbars on top.
fn rack(w: f64, d: f64, h: f64) -> Shape {
    let t = 0.075;
    legs(Shape::default(), w, d, t, h)
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0 + t / 2.0, -d / 2.0 + 1.5 * t], [h - t, h])
        .cuboid([-w / 2.0, w / 2.0], [d / 2.0 - 1.5 * t, d / 2.0 - t / 2.0], [h - t, h])
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0, -d / 2.0 + t], [0.0, 0.05])
        .cuboid([-w / 2.0, w / 2.0], [d / 2.0 - t, d / 2.0], [0.0, 0.05])
}

/// A checkstand: a cabinet `l` long (along x) and `w` across, its deck at `deck`, the cashier's
/// side at +y; a lane light pole at its +x end.
fn checkstand(l: f64, w: f64, deck: f64) -> Shape {
    Shape::default()
        .cuboid([-l / 2.0, l / 2.0], [-w / 2.0, w / 2.0 - 0.5], [0.0, deck])
        .cuboid([l / 2.0 - 0.6, l / 2.0], [w / 2.0 - 0.5, w / 2.0], [0.0, deck])
        .cuboid([l / 2.0 - 0.1, l / 2.0 - 0.05], [w / 2.0 - 0.1, w / 2.0 - 0.05], [deck, 2.38])
}

/// A ceiling fan `dia` across, its blades at 0 and its canopy `drop` up: four blades, a motor
/// housing and a downrod.
fn ceiling_fan(dia: f64, drop: f64) -> Shape {
    let (r, b) = (dia / 2.0, 0.06);
    Shape::default()
        .cuboid([-r, r], [-b, b], [0.04, 0.05])
        .cuboid([-b, b], [-r, r], [0.04, 0.05])
        .prism(&rounded([0.0, 0.0], 0.22, 0.22, 0.11), 0.0, 0.18)
        .prism(&rounded([0.0, 0.0], 0.03, 0.03, 0.015), 0.18, drop - 0.06)
        .prism(&rounded([0.0, 0.0], 0.14, 0.14, 0.07), drop - 0.06, drop)
}

/// A chandelier, its bottom at 0: a bowl, a ring of arms and candles, a canopy stem up to `h`.
fn chandelier(dia: f64, h: f64) -> Shape {
    let mut s = Shape::default()
        .prism(&rounded([0.0, 0.0], dia * 0.3, dia * 0.3, dia * 0.15), 0.0, h * 0.2)
        .prism(&rounded([0.0, 0.0], 0.03, 0.03, 0.015), h * 0.2, h);
    for k in 0..6 {
        let a = std::f64::consts::PI / 3.0 * f64::from(k);
        let (x, y) = (a.cos() * (dia / 2.0 - 0.03), a.sin() * (dia / 2.0 - 0.03));
        s = s.prism(&rounded([x / 2.0, y / 2.0], (x.abs() + 0.02).max(0.02), (y.abs() + 0.02).max(0.02), 0.01), h * 0.25, h * 0.3).prism(&rounded([x, y], 0.04, 0.04, 0.02), h * 0.3, h * 0.55);
    }
    s
}

/// A pendant shade, its bottom at 0, on a cord to `h`.
fn pendant(dia: f64, h: f64) -> Shape {
    Shape::default()
        .prism(&rounded([0.0, 0.0], dia, dia, dia / 2.0), 0.0, h * 0.25)
        .prism(&rounded([0.0, 0.0], dia * 0.6, dia * 0.6, dia * 0.3), h * 0.25, h * 0.55)
        .prism(&rounded([0.0, 0.0], 0.01, 0.01, 0.005), h * 0.55, h)
}

/// A wall sconce, its bottom at 0, its back plate at +y against the wall.
fn sconce(w: f64, d: f64, h: f64) -> Shape {
    Shape::default()
        .cuboid([-w / 4.0, w / 4.0], [d / 2.0 - 0.015, d / 2.0], [h * 0.2, h * 0.8])
        .prism(&rounded([0.0, -0.01], w, d - 0.02, (w.min(d) - 0.02) / 2.0), 0.0, h)
}

/// A lamp: a base, a stem, and a shade `dia` across and `shade` tall at the top of `h`.
fn lamp(dia: f64, h: f64, shade: f64) -> Shape {
    Shape::default()
        .prism(&rounded([0.0, 0.0], dia * 0.6, dia * 0.6, dia * 0.3), 0.0, 0.03)
        .prism(&rounded([0.0, 0.0], 0.03, 0.03, 0.015), 0.03, h - shade)
        .prism(&rounded([0.0, 0.0], dia, dia, dia / 2.0), h - shade, h)
}

fn power(va: f64, voltage: f64, z: f64, back: f64) -> Connector {
    crate::mep::power("Power", [0.0, back, z], [0.0, 1.0, 0.0], D::In, voltage, 1, va, "Power")
}

// Foodservice equipment (ARC-KIT-003): its front, where the cook stands, at −y; its back, with
// its connections, at +y against the wall.

/// A body from `z0` to `h` on four 6 in legs (or a stand) under it.
fn on_legs(w: f64, d: f64, z0: f64, h: f64) -> Shape {
    legs(Shape::default(), w, d, 0.04, z0).cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [z0, h])
}

/// A cooking appliance on legs: its body up to the cooking surface at `top`, and a backguard or
/// flue 0.1 m deep at the back up to `back`.
fn cooker(w: f64, d: f64, legs_h: f64, top: f64, back: f64) -> Shape {
    on_legs(w, d, legs_h, top).cuboid([-w / 2.0, w / 2.0], [d / 2.0 - 0.1, d / 2.0], [top, back])
}

/// A countertop appliance `h` tall on a stand whose top is at `stand`.
fn on_stand(w: f64, d: f64, stand: f64, h: f64) -> Shape {
    legs(Shape::default().cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [0.15, 0.18]), w, d, 0.04, stand - 0.03)
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [stand - 0.03, stand])
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [stand, stand + h])
}

/// A stainless table: a top at `h` with a 4 in backsplash, an undershelf 8 in up, on legs.
fn work_table(w: f64, d: f64, h: f64) -> Shape {
    legs(Shape::default(), w, d, 0.04, h - 0.04)
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [0.2, 0.22])
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [h - 0.04, h])
        .cuboid([-w / 2.0, w / 2.0], [d / 2.0 - 0.02, d / 2.0], [h, h + 4.0 * IN])
}

/// A stainless sink on legs, its rim at `rim` and a backsplash to `splash`.
fn sink_table(w: f64, d: f64, rim: f64, splash: f64) -> Shape {
    legs(Shape::default(), w, d, 0.04, rim - 0.3)
        .cuboid([-w / 2.0, w / 2.0], [-d / 2.0, d / 2.0], [rim - 0.3, rim])
        .cuboid([-w / 2.0, w / 2.0], [d / 2.0 - 0.03, d / 2.0], [rim, splash])
}

fn gas(d: f64, back: f64) -> Connector {
    crate::mep::pipe("Gas", [0.0, back, 0.3], [0.0, 1.0, 0.0], crate::mep::Classification::Gas, D::In, d, 0.0)
}

fn water(name: &str, cl: crate::mep::Classification, x: f64, back: f64, z: f64, d: f64, fu: f64) -> Connector {
    crate::mep::pipe(name, [x, back, z], [0.0, 1.0, 0.0], cl, D::In, d, fu)
}

fn waste(x: f64, y: f64, z: f64, d: f64, fu: f64) -> Connector {
    crate::mep::pipe("Waste", [x, y, z], [0.0, 0.0, -1.0], crate::mep::Classification::Sanitary, D::Out, d, fu)
}

fn three_phase(kw: f64, back: f64) -> Connector {
    crate::mep::power("Power", [0.0, back, 0.3], [0.0, 1.0, 0.0], D::In, 208.0, 3, kw * 1000.0, "Power")
}

/// What `foodservice.lineup` and `foodservice.check` need to know of a piece (`rxd:foodservice`
/// on its type): its role, its hood duty class, whether it has open flames or makes grease
/// laden vapour, its cooking surface's height, and whether it drains indirectly to a floor sink.
fn fs(role: &str, duty: Option<&str>, flame: bool, grease: bool, surface: f64, indirect: bool) -> Vec<(&'static str, serde_json::Value)> {
    vec![(crate::foodservice::KEY, serde_json::json!({ "role": role, "duty": duty, "flame": flame, "grease": grease, "surface": surface, "indirect": indirect }))]
}

// Pool equipment (ARC-POOL-004): its front, toward the water, at −y.

/// A pool ladder hung on the wall at y = 0: two rails `gap` apart rising `up` over the deck and
/// back to their anchors, down `down` into the water 75 mm off the wall, and `n` treads 12 in
/// apart.
fn pool_ladder(gap: f64, up: f64, down: f64, n: usize) -> Shape {
    let (r, x) = (0.024, gap / 2.0);
    let mut s = Shape::default();
    for sx in [-1.0, 1.0] {
        let x0 = sx * x;
        s = s
            .cuboid([x0 - r, x0 + r], [-0.075 - r, -0.075 + r], [-down, up])
            .cuboid([x0 - r, x0 + r], [-0.075 - r, 0.3], [up - 2.0 * r, up])
            .cuboid([x0 - r, x0 + r], [0.3 - 2.0 * r, 0.3], [0.0, up]);
    }
    for k in 1..=n {
        let z = -(k as f64) * 12.0 * IN;
        s = s.cuboid([-x + r, x - r], [-0.075 - 0.05, -0.075 + r], [z - 0.02, z]);
    }
    s
}

/// A pool lift on the deck: a post behind a seat `w` wide whose top is `h` over the deck.
fn pool_lift(w: f64, h: f64) -> Shape {
    Shape::default()
        .cuboid([-0.08, 0.08], [0.3, 0.46], [0.0, 1.4])
        .cuboid([-0.08, 0.08], [-0.05, 0.46], [1.3, 1.4])
        .cuboid([-w / 2.0, w / 2.0], [-0.23, 0.23], [h - 0.04, h])
        .cuboid([-w / 2.0, w / 2.0], [0.21, 0.23], [h, h + 0.6])
}

/// A lifeguard chair: four legs under a platform at `h`, a seat with a back, a footprint `w` × `d`.
fn lifeguard_chair(w: f64, d: f64, h: f64) -> Shape {
    let t = 0.05;
    let mut s = Shape::default();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (cx, cy) = (x * (w / 2.0 - t), y * (d / 2.0 - t));
        s = s.cuboid([cx - t, cx + t], [cy - t, cy + t], [0.0, h]);
    }
    s.cuboid([-0.35, 0.35], [-0.3, 0.3], [h, h + 0.05]).cuboid([-0.3, 0.3], [0.25, 0.3], [h + 0.05, h + 0.75])
}

/// A springboard `l` long and `w` wide at `h` over the deck, on a stand under its back part.
fn diving_board(l: f64, w: f64, h: f64) -> Shape {
    Shape::default()
        .cuboid([-w / 2.0, w / 2.0], [-l / 2.0, l / 2.0], [h - 0.06, h])
        .cuboid([-0.4, 0.4], [0.1 * l, 0.45 * l], [0.0, h - 0.06])
}

// ---- The catalogue ----

/// The catalogue: the configured items (`catalogues/furnishings.json`, runtime-loaded so a
/// human can refine a size without recompiling), mapped to owned items.
pub fn catalogue() -> Vec<Item> {
    crate::catalogue_standards::furnishings()
        .iter()
        .map(|i| Item {
            library: library_of(&i.library),
            folder: i.folder.clone(),
            name: i.name.clone(),
            category: category_of(&i.category),
            predefined: i.predefined.clone(),
            kind: i.kind.clone(),
            uniclass: i.uniclass.clone(),
            color: i.color,
            description: i.description.clone(),
            source: i.source.clone(),
            shape_spec: i.shape.clone(),
            connector_specs: i.connectors.clone(),
            params_spec: i.params.clone(),
        })
        .collect()
}

/// The items' names.
pub fn names() -> Vec<String> {
    catalogue().iter().map(|c| c.name.clone()).collect()
}

/// An item, for listing.
#[derive(Debug, Serialize, JsonSchema)]
pub struct ItemInfo {
    pub library: Library,
    pub folder: String,
    pub name: String,
    pub predefined_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uniclass: Option<String>,
    pub description: String,
    pub source: String,
    /// Width, depth and height (metres).
    pub size: [f64; 3],
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CatalogueParams {
    /// Only this library's items.
    pub library: Option<Library>,
}

/// `furnishing.catalogue`.
pub fn list(_: &crate::store::Store, p: Option<CatalogueParams>) -> Result<Vec<ItemInfo>> {
    let only = p.and_then(|p| p.library);
    Ok(catalogue()
        .into_iter()
        .filter(|i| only.is_none_or(|l| l == i.library))
        .map(|i| {
            let s = i.shape();
            let mut lo = [f64::MAX; 3];
            let mut hi = [f64::MIN; 3];
            for q in &s.p {
                for k in 0..3 {
                    lo[k] = lo[k].min(q[k]);
                    hi[k] = hi[k].max(q[k]);
                }
            }
            ItemInfo {
                library: i.library,
                folder: i.folder.into(),
                name: i.name.into(),
                predefined_type: i.predefined.into(),
                kind: i.kind.clone(),
                uniclass: i.uniclass.clone(),
                description: i.description.into(),
                source: i.source.into(),
                size: [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]],
            }
        })
        .collect())
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoadParams {
    /// Which (by name); all when empty.
    #[serde(default)]
    pub names: Vec<String>,
}

/// Loads items into the project as types (`furnishing.load`); a type of the same name already
/// there is reused. Returns the types by name.
pub(crate) fn load(txn: &mut Transaction<'_>, p: LoadParams) -> Result<BTreeMap<String, ElementId>> {
    let all = catalogue();
    for n in &p.names {
        if !all.iter().any(|c| c.name == *n) {
            return Err(Error::new("furnishing.no_item", format!("no furnishing {n:?}; see furnishing.catalogue")));
        }
    }
    let mut out = BTreeMap::new();
    for c in all.into_iter().filter(|c| p.names.is_empty() || p.names.iter().any(|n| n == &c.name)) {
        let store = txn.store().clone();
        let existing = store.iter().find(|e| e.name.as_deref() == Some(c.name.as_str()) && crate::mesh_objects::mesh_object_type(e).is_some()).map(crate::element::Element::id);
        let id = match existing {
            Some(id) => id,
            None => {
                let s = c.shape();
                let connectors = c.connectors().into_iter().map(crate::mep::validate).collect::<Result<Vec<_>>>()?;
                let id = crate::mesh_objects::create_generated_type(txn, &c.name, c.category, &s.p, &s.t, c.color, connectors, Some(&c.predefined))?;
                let (kind, description, params) = (c.kind.clone(), c.description.clone(), c.params());
                txn.modify(id, |e| {
                    e.params.insert(MARK.into(), true.into());
                    e.params.insert("@Description".into(), description.into());
                    for (k, v) in params {
                        e.params.insert(k.into(), v);
                    }
                    if let Some(k) = kind {
                        e.params.insert("@ElementType".into(), k.into());
                    }
                })?;
                id
            }
        };
        out.insert(c.name.to_owned(), id);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_is_unique_valid_and_sourced() {
        let register = include_str!("../../../design_documents/SOURCE_REGISTER.md");
        let items = catalogue();
        let mut seen = std::collections::BTreeSet::new();
        for i in &items {
            assert!(seen.insert(i.name.clone()), "{} twice", i.name);
            assert!(i.category.predefined_types().contains(&i.predefined.as_str()), "{}: {} is not a {:?} type", i.name, i.predefined, i.category);
            if i.predefined == "USERDEFINED" {
                assert!(i.kind.is_some(), "{}: a USERDEFINED item needs its kind", i.name);
            }
            for s in i.source.split(' ').filter(|s| !s.is_empty()) {
                assert!(register.contains(&format!("| {s} |")), "{}: {s} is not in SOURCE_REGISTER.md", i.name);
            }
            let s = i.shape();
            // Pool equipment may reach down into the water from the deck (ladders, rails, lights).
            assert!(!s.t.is_empty() && (i.library == Library::Pools || s.p.iter().all(|q| q[2] >= -1e-9)), "{}: it stands on the floor", i.name);
        }
        for l in Library::ALL {
            assert!(items.iter().any(|i| i.library == l));
        }
    }
}
