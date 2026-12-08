// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! The generic bathroom components (ARC-BATH-004): placeholder fixtures and accessories with the
//! sizes, mounting heights, IFC classes and connectors of research/13's catalogue (E3), to stand
//! in until a product is chosen (then a manufacturer's type takes their place, keeping each
//! copy's identity). Each is a generated custom-object type ([`crate::mesh_objects`]) shaped from
//! simple prisms: its back (+y) goes against the wall, its geometry stands at its mounting height
//! above the floor, and it is centred on its insertion point in plan.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::error::{Error, Result};
use crate::id::{ElementId, ElementRef};
use crate::mep::{Classification as K, Connector, FlowDirection as D};
use crate::mesh_objects::Category as C;
use crate::txn::Transaction;

type V2 = [f64; 2];

/// Marks a type as one of these components, for the Place Bathroom Component tool.
pub const MARK: &str = "rxd:bath_component";

/// Whether a type is one of these components.
pub fn is_component(e: &crate::element::Element) -> bool {
    e.param(MARK).and_then(serde_json::Value::as_bool) == Some(true)
}

/// Triangles built from prisms.
#[derive(Debug, Default)]
pub(crate) struct Shape {
    pub(crate) p: Vec<[f64; 3]>,
    pub(crate) t: Vec<[u32; 3]>,
}

impl Shape {
    /// A convex polygon (counter-clockwise from above) extruded from `z0` to `z1`.
    pub(crate) fn prism(mut self, poly: &[V2], z0: f64, z1: f64) -> Self {
        let n = poly.len() as u32;
        let base = self.p.len() as u32;
        for z in [z0, z1] {
            for q in poly {
                self.p.push([q[0], q[1], z]);
            }
        }
        for k in 1..n - 1 {
            self.t.push([base, base + k + 1, base + k]);
            self.t.push([base + n, base + n + k, base + n + k + 1]);
        }
        for k in 0..n {
            let j = (k + 1) % n;
            self.t.push([base + k, base + j, base + n + j]);
            self.t.push([base + k, base + n + j, base + n + k]);
        }
        self
    }

    pub(crate) fn cuboid(self, x: V2, y: V2, z: V2) -> Self {
        self.prism(&[[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]], z[0], z[1])
    }
}

/// A rectangle with rounded corners, centred on `c`.
pub(crate) fn rounded(c: V2, w: f64, d: f64, r: f64) -> Vec<V2> {
    let r = r.min(w / 2.0).min(d / 2.0);
    let (hx, hy) = (w / 2.0 - r, d / 2.0 - r);
    let mut out = Vec::new();
    for (k, (sx, sy)) in [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].iter().enumerate() {
        for s in 0..=4 {
            let a = std::f64::consts::FRAC_PI_2 * (k as f64 - 1.0 + f64::from(s) / 4.0);
            out.push([c[0] + sx * hx + r * a.cos(), c[1] + sy * hy + r * a.sin()]);
        }
    }
    out
}

/// A bowl in plan: straight along the back at `back`, round to the front `depth` ahead of it,
/// `w` wide.
pub(crate) fn bowl(back: f64, w: f64, depth: f64) -> Vec<V2> {
    let mut out: Vec<V2> = (0..=16)
        .map(|k| {
            let a = std::f64::consts::PI * (1.0 + f64::from(k) / 16.0);
            [w / 2.0 * a.cos(), back + depth * a.sin()]
        })
        .collect();
    out.push([-w / 2.0, back]);
    out.dedup();
    out
}

fn pipe(name: &str, origin: [f64; 3], direction: [f64; 3], cl: K, d: f64, fu: f64) -> Connector {
    let flow = if cl == K::Sanitary { D::Out } else { D::In };
    crate::mep::pipe(name, origin, direction, cl, flow, d, fu)
}

const WHITE: [f32; 4] = [0.96, 0.96, 0.97, 1.0];
const MIRROR: [f32; 4] = [0.78, 0.86, 0.92, 1.0];
const STEEL: [f32; 4] = [0.75, 0.76, 0.78, 1.0];
const GREY: [f32; 4] = [0.55, 0.56, 0.58, 1.0];
const WOOD: [f32; 4] = [0.74, 0.6, 0.42, 1.0];

/// One generic component (from the configured catalogue, survey §5.4).
#[derive(Debug, Clone)]
pub struct Component {
    pub name: String,
    pub category: C,
    /// Its IFC predefined type, and for USERDEFINED its element type (Mirror, …).
    pub predefined: String,
    pub element_type: Option<String>,
    pub color: [f32; 4],
    shape_spec: crate::catalogue_standards::ShapeSpec,
    connector_specs: Vec<crate::catalogue_standards::ConnectorSpec>,
}

fn category_of(key: &str) -> C {
    serde_json::from_value(serde_json::json!(key)).unwrap_or_else(|_| panic!("catalogue: unknown category {key:?}"))
}

fn classification_of(key: &str) -> K {
    serde_json::from_value(serde_json::json!(key)).unwrap_or_else(|_| panic!("catalogue: unknown classification {key:?}"))
}

fn apply_ops(mut s: Shape, ops: &[crate::catalogue_standards::ShapeOp]) -> Shape {
    use crate::catalogue_standards::ShapeOp::*;
    for op in ops {
        s = match op {
            Cuboid { cuboid } => s.cuboid(cuboid[0], cuboid[1], cuboid[2]),
            PrismRounded { prism_rounded, z } => s.prism(&rounded(prism_rounded.centre, prism_rounded.w, prism_rounded.d, prism_rounded.r), z[0], z[1]),
            PrismBowl { prism_bowl, z } => s.prism(&bowl(prism_bowl.back, prism_bowl.w, prism_bowl.depth), z[0], z[1]),
        };
    }
    s
}

fn build_shape(spec: &crate::catalogue_standards::ShapeSpec) -> Shape {
    match spec.builder.as_str() {
        "ops" => apply_ops(Shape::default(), &spec.ops),
        "bath_shape" => bath_shape(crate::catalogue_standards::arg_f64(&spec.args, 0, "bath_shape"), crate::catalogue_standards::arg_f64(&spec.args, 1, "bath_shape"), crate::catalogue_standards::arg_f64(&spec.args, 2, "bath_shape")),
        other => panic!("catalogue: unknown bathroom shape builder {other:?}"),
    }
}

fn connectors_of(c: &crate::catalogue_standards::ConnectorSpec) -> Vec<Connector> {
    use crate::catalogue_standards::ConnectorSpec::*;
    match c {
        Pipe { name, origin, direction, classification, d, fu } => vec![pipe(name, *origin, *direction, classification_of(classification), *d, *fu)],
        PowerNamed { name, origin, direction, voltage, phases, va } => vec![crate::mep::power(name, *origin, *direction, D::In, *voltage, *phases as u8, *va, "Power")],
        BathConnectors { args } => bath_connectors(args[0], args[1]),
        ShowerConnectors { args } => shower_connectors(args[0]),
        other => panic!("catalogue: connector kind belongs to the furnishings catalogue: {other:?}"),
    }
}

fn none() -> Vec<Connector> {
    Vec::new()
}

/// The catalogue: the configured components (`catalogues/bath-components.json`,
/// runtime-loaded so a human can refine a size without recompiling).
pub fn catalogue() -> Vec<Component> {
    crate::catalogue_standards::bath_components()
        .iter()
        .map(|c| Component {
            name: c.name.clone(),
            category: category_of(&c.category),
            predefined: c.predefined.clone(),
            element_type: c.element_type.clone(),
            color: c.color,
            shape_spec: c.shape.clone(),
            connector_specs: c.connectors.clone(),
        })
        .collect()
}

fn bath_shape(l: f64, w: f64, h: f64) -> Shape {
    let (x, y, t) = (l / 2.0, w / 2.0, 0.06);
    Shape::default()
        .cuboid([-x, x], [-y, y], [0.0, 0.1])
        .cuboid([-x, x], [-y, -y + t], [0.1, h])
        .cuboid([-x, x], [y - t, y], [0.1, h])
        .cuboid([-x, -x + t], [-y + t, y - t], [0.1, h])
        .cuboid([x - t, x], [-y + t, y - t], [0.1, h])
}

fn bath_connectors(l: f64, w: f64) -> Vec<Connector> {
    let (x, y) = (l / 2.0, w / 2.0);
    vec![
        pipe("Cold", [-x + 0.15, y, 0.6], [0.0, 1.0, 0.0], K::DomesticColdWater, 0.02, 2.0),
        pipe("Hot", [-x + 0.3, y, 0.6], [0.0, 1.0, 0.0], K::DomesticHotWater, 0.02, 2.0),
        pipe("Waste", [-x + 0.2, 0.0, 0.0], [0.0, 0.0, -1.0], K::Sanitary, 0.04, 2.0),
    ]
}

/// A shower's valve on the wall behind it, 1100 mm up, and its waste in the middle of the tray.
fn shower_connectors(w: f64) -> Vec<Connector> {
    let y = w / 2.0;
    vec![
        pipe("Cold", [-0.08, y, 1.1], [0.0, 1.0, 0.0], K::DomesticColdWater, 0.015, 2.0),
        pipe("Hot", [0.08, y, 1.1], [0.0, 1.0, 0.0], K::DomesticHotWater, 0.015, 2.0),
        pipe("Waste", [0.0, 0.0, 0.0], [0.0, 0.0, -1.0], K::Sanitary, 0.05, 2.0),
    ]
}

/// A hot tub's filled weight (kg) and seats (configured, `catalogues/bath-components.json`).
fn spa_props(name: &str) -> Option<(f64, u32)> {
    crate::catalogue_standards::spa_prop(name).map(|s| (s.weight_kg, s.seats))
}

/// The components' names.
pub fn names() -> Vec<String> {
    catalogue().iter().map(|c| c.name.clone()).collect()
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LoadParams {
    /// Which (by name); all when empty.
    #[serde(default)]
    pub names: Vec<String>,
}

/// Loads generic bathroom components into the project (`bath.load_components`); a type of the
/// same name already there is reused. Returns the types by name.
pub(crate) fn load(txn: &mut Transaction<'_>, p: LoadParams) -> Result<BTreeMap<String, ElementId>> {
    let all = catalogue();
    for n in &p.names {
        if !all.iter().any(|c| c.name == *n) {
            return Err(Error::new("bath.no_component", format!("no bathroom component {n:?}; there are: {}", names().join(", "))));
        }
    }
    let mut out = BTreeMap::new();
    for c in all.into_iter().filter(|c| p.names.is_empty() || p.names.iter().any(|n| n == &c.name)) {
        let store = txn.store().clone();
        let existing = store.iter().find(|e| e.name.as_deref() == Some(c.name.as_str()) && crate::mesh_objects::mesh_object_type(e).is_some()).map(crate::element::Element::id);
        let id = match existing {
            Some(id) => id,
            None => {
                let s = build_shape(&c.shape_spec);
                let connectors = c.connector_specs.iter().flat_map(connectors_of).map(crate::mep::validate).collect::<Result<Vec<_>>>()?;
                let id = crate::mesh_objects::create_generated_type(txn, &c.name, c.category, &s.p, &s.t, c.color, connectors, Some(&c.predefined))?;
                let element_type = c.element_type.clone();
                txn.modify(id, |e| {
                    e.params.insert(MARK.into(), true.into());
                    if let Some(t) = element_type {
                        e.params.insert("@ElementType".into(), t.into());
                    }
                    if let Some(extra) = crate::catalogue_standards::special_params(&c.name) {
                        for (k, v) in extra {
                            e.params.insert(k.clone(), v.clone());
                        }
                    }
                    if let Some((kg, seats)) = spa_props(&c.name) {
                        e.params.insert(crate::bath_rules::SPA_WEIGHT.into(), serde_json::json!({ "type": "IfcMassMeasure", "value": kg }));
                        e.params.insert(crate::bath_rules::SPA_SEATS.into(), serde_json::json!({ "type": "IfcCountMeasure", "value": seats }));
                    }
                })?;
                id
            }
        };
        out.insert(c.name.to_owned(), id);
    }
    Ok(out)
}

/// Places a bathroom component on the nearest wall face, or the one given, its back to the wall
/// (`bath.place_component`). Its mounting height is in its geometry, so it stands on the level
/// unless `offset` says otherwise.
pub(crate) fn place(txn: &mut Transaction<'_>, p: crate::mep_controls::PlaceParams) -> Result<ElementId> {
    let store = txn.store().clone();
    let ty = store.resolve(&p.type_id).and_then(|t| store.get(t)).ok_or_else(|| Error::new("element.not_found", "no such type"))?;
    if !is_component(ty) {
        return Err(Error::new("bath.not_a_component", format!("{} is not a bathroom component (bath.load_components)", ty.name.clone().unwrap_or_default())));
    }
    crate::mep_controls::place_hosted(txn, p, |_| true, "bath.not_a_component", "a bathroom component", 0.0)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MakeProductParams {
    /// The generic component it stands for (a type from `bath.load_components`).
    pub generic: ElementRef,
    /// The manufacturer's mesh (OBJ, STL, PLY, glTF, GLB).
    #[schemars(extend("x-riviera-file" = "read_set"))]
    pub path: String,
    /// The product type's name; the file's name when omitted.
    pub name: Option<String>,
    /// A turn about the vertical, degrees anticlockwise, to put its back to +y (toward the wall).
    #[serde(default)]
    pub turn: f64,
    #[serde(default)]
    pub units: crate::mesh_objects::Units,
    #[serde(default)]
    pub up_axis: crate::mesh_objects::UpAxis,
    pub manufacturer: Option<String>,
    pub model_reference: Option<String>,
    pub model_label: Option<String>,
    pub article_number: Option<String>,
    pub gtin: Option<String>,
}

/// Makes a product type from a manufacturer's mesh, of a generic component's kind
/// (`bath.make_product`): its category, IFC predefined type and element type, its connectors at
/// the same places relative to its back and centre, and its geometry raised to the generic's
/// lowest point (its mounting height). Manufacturer data go in `Pset_ManufacturerTypeInformation`.
pub(crate) fn make_product(txn: &mut Transaction<'_>, p: MakeProductParams) -> Result<ElementId> {
    use crate::mesh_objects::{self as mo, ImportOptions, Insertion};
    let store = txn.store().clone();
    let g = store.resolve(&p.generic).and_then(|t| store.get(t)).filter(|e| is_component(e)).ok_or_else(|| Error::new("bath.not_a_component", "the generic is not a bathroom component (bath.load_components)"))?;
    let gt = mo::mesh_object_type(g).expect("a component type");
    let gm = gt.mesh.decode()?;
    let g_min_z = gm.positions.iter().map(|q| f64::from(q[2])).fold(f64::MAX, f64::min) * gt.scale;
    let options = ImportOptions { units: p.units, up_axis: p.up_axis, insertion: Insertion::BottomCentre, clean: true };
    let id = mo::import(txn, mo::ImportParams { path: p.path.clone(), name: p.name.clone(), category: gt.category, options, allow_large: false })?;
    let mut t = mo::mesh_object_type(txn.store().get(id).expect("imported")).expect("a type");
    let m = t.mesh.decode()?;
    // Turned, then centred again in plan and raised to the generic's lowest point.
    let (s, c) = p.turn.to_radians().sin_cos();
    let turned: Vec<[f64; 3]> = m.positions.iter().map(|q| {
        let (x, y) = (f64::from(q[0]), f64::from(q[1]));
        [x * c - y * s, x * s + y * c, f64::from(q[2])]
    }).collect();
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for q in &turned {
        for k in 0..3 {
            lo[k] = lo[k].min(q[k]);
            hi[k] = hi[k].max(q[k]);
        }
    }
    let (cx, cy) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0);
    let dz = g_min_z / t.scale - lo[2];
    let positions: Vec<[f64; 3]> = turned.iter().map(|q| [q[0] - cx, q[1] - cy, q[2] + dz]).collect();
    let slots: Vec<u32> = m.tri_slot.iter().map(|s| u32::from(*s)).collect();
    t.mesh = mo::StoredMesh::encode(&positions, &m.triangles, &slots);
    t.size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    // The generic's connectors, kept on the product's back plane.
    if t.connectors.is_empty() {
        let back_g = gt.size[1] * gt.scale / 2.0;
        let back_p = t.size[1] * t.scale / 2.0;
        t.connectors = gt.connectors.iter().cloned().map(|mut k| {
            if (k.origin[1] - back_g).abs() < 1e-6 {
                k.origin[1] = back_p;
            }
            k
        }).collect();
    }
    t.predefined = gt.predefined.clone();
    let element_type = g.param("@ElementType").cloned();
    let predefined = gt.predefined_type().to_owned();
    let recipe = serde_json::to_value(&t).expect("serialises");
    // With their IFC types (IFC4 Pset_ManufacturerTypeInformation).
    let data: Vec<(&str, &str, Option<String>)> = vec![
        ("Manufacturer", "IfcLabel", p.manufacturer),
        ("ModelReference", "IfcLabel", p.model_reference),
        ("ModelLabel", "IfcLabel", p.model_label),
        ("ArticleNumber", "IfcIdentifier", p.article_number),
        ("GlobalTradeItemNumber", "IfcIdentifier", p.gtin),
    ];
    txn.modify(id, |e| {
        e.params.insert(crate::walls::RECIPE_KEY.into(), recipe);
        e.params.insert("@PredefinedType".into(), predefined.into());
        e.params.insert(MARK.into(), true.into());
        if let Some(v) = element_type {
            e.params.insert("@ElementType".into(), v);
        }
        for (k, ty, v) in data {
            if let Some(v) = v.filter(|v| !v.trim().is_empty()) {
                e.params.insert(format!("Pset_ManufacturerTypeInformation.{k}"), serde_json::json!({ "type": ty, "value": v }));
            }
        }
    })?;
    Ok(id)
}
