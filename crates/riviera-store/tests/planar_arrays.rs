// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Planar arrays (DUPLICATION_ENGINE.md §4): luminaires over a ceiling with a hole in it — per-axis
//! distribution with insets, cells over the hole left out, a partial copy flagged until a policy
//! is chosen, a fit suggestion per axis, stagger and exclusions, following the host, and IFC
//! members that keep their GlobalIds by cell.

use riviera_core::{Caller, CommandRegistry, Document, ElementId};
use riviera_ifc::{AttrValue, IfcModel, Schema};
use riviera_store::LocalProject;
use serde_json::{Value, json};

fn registry() -> CommandRegistry {
    let mut r = CommandRegistry::with_core();
    riviera_store::commands::register(&mut r);
    r
}

fn run(r: &CommandRegistry, doc: &mut Document, name: &str, args: Value) -> riviera_core::Result<Value> {
    r.execute(doc, name, args, &Caller::user()).map(|o| o.result)
}

fn id(v: &Value) -> ElementId {
    ElementId(v.as_u64().expect("an element id"))
}

/// A box mesh (metres); imported, its insertion point is its base's centre.
fn write_box(path: &std::path::Path, w: f64, d: f64, h: f64) {
    let mut obj = String::new();
    for z in [0.0, h] {
        for (x, y) in [(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)] {
            obj.push_str(&format!("v {x} {y} {z}\n"));
        }
    }
    obj.push_str("f 1 4 3 2\nf 5 6 7 8\nf 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf 4 1 5 8\n");
    std::fs::write(path, obj).unwrap();
}

fn guids(path: &std::path::Path, class: &str) -> std::collections::BTreeMap<String, String> {
    let ifc = IfcModel::open(path).unwrap();
    ifc.entities_of_type(class)
        .unwrap()
        .into_iter()
        .map(|e| {
            let s = |a: &str| match ifc.attribute(e.id, a).unwrap() {
                AttrValue::String(s) => s,
                v => panic!("{a}: {v:?}"),
            };
            (s("Name"), s("GlobalId"))
        })
        .collect()
}

#[test]
fn luminaires_over_a_ceiling_with_a_hole() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ceiling.ifc");
    let (mut project, mut doc) = LocalProject::new(Schema::Ifc4, &path).unwrap();
    let r = registry();
    let l1 = doc.store().iter().find(|e| e.class == "IfcBuildingStorey").unwrap().id();
    write_box(&dir.path().join("panel.obj"), 0.6, 0.6, 0.1);
    let panel = run(&r, &mut doc, "mesh_object.import", json!({ "path": dir.path().join("panel.obj"), "category": "lighting_fixture" })).unwrap();
    // A 10 × 8 m deck with a 2.8 × 2 m hole (3.2–6, 3–5).
    let edge = |a: [f64; 2], b: [f64; 2]| json!({ "line": { "start": a, "end": b } });
    let ring = |x0: f64, y0: f64, x1: f64, y1: f64| json!([edge([x0, y0], [x1, y0]), edge([x1, y0], [x1, y1]), edge([x1, y1], [x0, y1]), edge([x0, y1], [x0, y0])]);
    let deck = run(&r, &mut doc, "floor.create", json!({ "loops": [ring(0.0, 0.0, 10.0, 8.0), ring(3.2, 3.0, 6.0, 5.0)], "level_id": l1.0 })).unwrap();

    // Columns every 1.2 m and rows every 1.5 m, 0.5 m in from the edges, both centred.
    let axis = |pitch: f64| json!({ "mode": "fixed", "value": pitch, "justify": "centre", "inset_start": 0.5, "inset_end": 0.5 });
    let rep = run(&r, &mut doc, "array.planar", json!({ "source": { "type_id": panel }, "region": { "host": deck }, "level": l1.0, "u": axis(1.2), "v": axis(1.5), "name": "Panels" })).unwrap();
    let a = rep["array_id"].clone();
    let lay = &rep["layout"];
    // 9 m across: 8 columns exactly; 7 m: 5 rows with 0.4 m over, centred. 40 cells; two have
    // their point over the hole; one (column 2, row 2, on the hole's edge) reaches 0.3 m into it and
    // is kept, flagged.
    assert_eq!((lay["columns"].as_u64(), lay["rows"].as_u64()), (Some(8), Some(5)), "{lay:#}");
    assert_eq!(lay["outside"], 2, "{lay:#}");
    assert_eq!(lay["partial"], 1);
    assert_eq!(lay["overhanging"], json!([[2, 2]]));
    assert!((lay["worst_overhang"].as_f64().unwrap() - 0.3).abs() < 1e-9);
    assert_eq!(lay["placed"], 38);
    assert_eq!(lay["fit_u"]["even"], true);
    assert!((lay["fit_v"]["remainder"].as_f64().unwrap() - 0.4).abs() < 1e-9);
    let members = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap();
    let first = &members["members"][0];
    assert_eq!(first["cell"], json!([0, 0]));
    // Imported components are centred on their point: the first panel's edge is on the insets.
    assert!((first["point"][0].as_f64().unwrap() - 0.8).abs() < 1e-9 && (first["point"][1].as_f64().unwrap() - 1.0).abs() < 1e-9, "{first:#}");

    // The banner: the overhang (0.3 m, past the 10 mm tolerance) is a model error; the rows'
    // 0.4 m left over a fit warning.
    let list = run(&r, &mut doc, "suggestions.list", json!(null)).unwrap();
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 2, "{list:#?}");
    assert_eq!(list[0]["severity"], "model_error");
    assert!(list[0]["id"].as_str().unwrap().starts_with("planar.partial:"));
    assert!(list[1]["id"].as_str().unwrap().ends_with(":1"));
    // Dropping partial copies resolves it: 37 copies.
    run(&r, &mut doc, "suggestions.apply", json!({ "id": list[0]["id"], "remedy": "partial:drop" })).unwrap();
    let lay = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap()["layout"].clone();
    assert_eq!((lay["placed"].as_u64(), lay["dropped"].as_u64()), (Some(37), Some(1)));
    // The rows' pitch remedy: 4 spaces of 1.6 m fill 7 m exactly.
    let fit = run(&r, &mut doc, "suggestions.list", json!(null)).unwrap()[0].clone();
    let remedies: Vec<&str> = fit["remedies"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert!(remedies.contains(&"pitch:1:1.6"), "{remedies:?}");
    run(&r, &mut doc, "suggestions.apply", json!({ "id": fit["id"], "remedy": "pitch:1:1.6" })).unwrap();
    assert_eq!(run(&r, &mut doc, "suggestions.list", json!(null)).unwrap(), json!([]));

    // IFC: one light fixture per copy, named by index, each GlobalId derived from its cell.
    project.save(&doc).unwrap();
    let before = guids(&path, "IfcLightFixture");
    let placed = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap()["layout"]["placed"].as_u64().unwrap();
    assert_eq!(before.len() as u64, placed);
    // Excluding a cell and saving again: every other copy keeps its GlobalId.
    run(&r, &mut doc, "array.set_planar", json!({ "array_id": a, "excluded": [[0, 0]] })).unwrap();
    project.save(&doc).unwrap();
    let after = guids(&path, "IfcLightFixture");
    assert_eq!(after.len(), before.len() - 1);
    let kept: std::collections::BTreeSet<&String> = after.values().collect();
    assert_eq!(before.values().filter(|g| kept.contains(g)).count(), after.len());

    // Moving the deck moves the copies with it.
    run(&r, &mut doc, "element.move", json!({ "element_ids": [deck], "vector": [2.0, 0.0, 0.0] })).unwrap();
    let m = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap();
    let c = m["members"].as_array().unwrap().iter().find(|m| m["cell"] == json!([1, 0])).unwrap().clone();
    assert!((c["point"][0].as_f64().unwrap() - 4.0).abs() < 1e-9, "{c:#}");

    // Staggered rows and alternate handing: odd rows shift 0.6 m and are mirrored.
    run(&r, &mut doc, "array.set_planar", json!({ "array_id": a, "stagger": "rows", "handing": "alternate", "excluded": [] })).unwrap();
    let m = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap();
    let at = |cell: [u32; 2]| m["members"].as_array().unwrap().iter().find(|m| m["cell"] == json!(cell)).cloned();
    let (r0, r1) = (at([0, 0]).unwrap(), at([0, 1]).unwrap());
    assert!((r1["point"][0].as_f64().unwrap() - r0["point"][0].as_f64().unwrap() - 0.6).abs() < 1e-9);
    assert_eq!(r1["mirrored"], true);
    assert!(r0.get("mirrored").is_none());
    // The last column of a shifted row reaches past the deck's edge: dropped by the policy.
    assert!(at([7, 1]).is_none());

    // Unarray: independent lights where the copies stood.
    let n = m["members"].as_array().unwrap().len();
    let lights = run(&r, &mut doc, "array.unarray", json!({ "array_id": a })).unwrap();
    assert_eq!(lights.as_array().unwrap().len(), n);
}

#[test]
fn a_drawn_region_needs_choices_and_moves_with_the_array() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plaza.ifc");
    let (_project, mut doc) = LocalProject::new(Schema::Ifc4, &path).unwrap();
    let r = registry();
    let l1 = doc.store().iter().find(|e| e.class == "IfcBuildingStorey").unwrap().id();
    write_box(&dir.path().join("bollard.obj"), 0.2, 0.2, 1.0);
    let bollard = run(&r, &mut doc, "mesh_object.import", json!({ "path": dir.path().join("bollard.obj") })).unwrap();
    let tri = json!([[0.0, 0.0], [12.0, 0.0], [0.0, 12.0]]);
    // Justification has no default: it is chosen per array.
    let err = run(&r, &mut doc, "array.planar", json!({ "source": { "type_id": bollard }, "region": { "points": tri }, "level": l1.0, "u": { "mode": "number", "value": 4 }, "v": { "mode": "number", "value": 4, "justify": "start" } })).unwrap_err();
    assert!(format!("{err:?}").contains("justify"), "{err:?}");
    // Four by four over a right triangle: cells beyond the hypotenuse are left out, those
    // straddling it kept (policy chosen: keep) and counted, not flagged.
    let axis = json!({ "mode": "number", "value": 4, "justify": "start" });
    let rep = run(&r, &mut doc, "array.planar", json!({ "source": { "type_id": bollard }, "region": { "points": tri }, "obstacles": [[[5.0, 0.5], [6.0, 0.5], [6.0, 1.5], [5.0, 1.5]]], "clearance": 0.5, "level": l1.0, "u": axis, "v": axis, "partial": "keep" })).unwrap();
    let lay = &rep["layout"];
    assert!(lay["outside"].as_u64().unwrap() >= 6, "{lay:#}");
    assert_eq!(run(&r, &mut doc, "suggestions.list", json!(null)).unwrap(), json!([]));
    // Moved 10 m east, its copies with it.
    let a = rep["array_id"].clone();
    let before = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap();
    run(&r, &mut doc, "element.move", json!({ "element_ids": [a], "vector": [10.0, 0.0, 0.0] })).unwrap();
    let after = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap();
    assert_eq!(before["members"].as_array().unwrap().len(), after["members"].as_array().unwrap().len());
    let x = |v: &Value| v["members"][0]["point"][0].as_f64().unwrap();
    assert!((x(&after) - x(&before) - 10.0).abs() < 1e-9);
    // Turned 90° about the origin: the grid turns with it.
    run(&r, &mut doc, "element.rotate", json!({ "element_ids": [a], "center": [0.0, 0.0], "angle": std::f64::consts::FRAC_PI_2 })).unwrap();
    let turned = run(&r, &mut doc, "array.planar_members", json!({ "array_id": a })).unwrap();
    assert_eq!(turned["members"].as_array().unwrap().len(), after["members"].as_array().unwrap().len());
}
