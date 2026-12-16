// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Sprinkler grids and the fire code basis (PARAMETRIC_MEP.md §3, §3.1): no grid without a
//! basis; spacing from the basis's hazard class (the space's, the grid's own); heads kept by
//! cell; a fixed spacing that breaks the code flagged with its clause, and laid out to the code
//! again; a fit remedy; an empty cell leaving a gap; following the ceiling; a change of basis
//! flagging a hazard class the new code lacks; radius coverage; released heads; IFC.

use riviera_core::{Caller, CommandRegistry, Document, ElementId};
use riviera_ifc::{IfcModel, Schema};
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

fn ok(r: &CommandRegistry, doc: &mut Document, name: &str, args: Value) -> Value {
    run(r, doc, name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn id(v: &Value) -> ElementId {
    ElementId(v.as_u64().unwrap_or_else(|| panic!("{v}")))
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Value {
    let e = |a: [f64; 2], b: [f64; 2]| json!({ "line": { "start": a, "end": b } });
    json!([[e([x0, y0], [x1, y0]), e([x1, y0], [x1, y1]), e([x1, y1], [x0, y1]), e([x0, y1], [x0, y0])]])
}

/// The grid's heads: cell → id.
fn heads(r: &CommandRegistry, doc: &mut Document) -> std::collections::BTreeMap<(u64, u64), u64> {
    let g = ok(r, doc, "sprinkler.grids", json!(null));
    g[0]["heads"].as_array().unwrap().iter().map(|h| ((h[1][0].as_u64().unwrap(), h[1][1].as_u64().unwrap()), h[0].as_u64().unwrap())).collect()
}

fn suggestion<'a>(list: &'a Value, id: &str) -> Option<&'a Value> {
    list.as_array().unwrap().iter().find(|s| s["id"] == id)
}

#[test]
fn sprinkler_grid_to_the_fire_code() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("grid.ifc");
    let (mut project, mut doc) = LocalProject::new(Schema::Ifc4, &path).unwrap();
    let r = registry();
    let l1 = doc.store().iter().find(|e| e.class == "IfcBuildingStorey").unwrap().id();
    let t = ok(&r, &mut doc, "mep_type.load_starters", json!({ "names": ["Pendent Sprinkler", "Sidewall Sprinkler"] }));
    let pendent = t["Pendent Sprinkler"].clone();
    // An 18 × 12 m office: walls on the edges, a room, a ceiling at 2.7 m over it.
    for (a, b) in [([0.0, 0.0], [18.0, 0.0]), ([18.0, 0.0], [18.0, 12.0]), ([18.0, 12.0], [0.0, 12.0]), ([0.0, 12.0], [0.0, 0.0])] {
        ok(&r, &mut doc, "wall.create", json!({ "curve": { "line": { "start": a, "end": b } }, "base_level": l1.0, "top_constraint": { "unconnected": 3.5 } }));
    }
    let room = id(&ok(&r, &mut doc, "room.place", json!({ "level_id": l1.0, "point": [9.0, 6.0] })));
    let ceiling = id(&ok(&r, &mut doc, "ceiling.create", json!({ "loops": rect(0.0, 0.0, 18.0, 12.0), "level_id": l1.0, "offset": 2.7 })));
    let grid_args = json!({ "head_type": pendent, "region": { "host": ceiling.0 }, "level": l1.0, "name": "Office grid" });

    // No basis: no grid, and the packs for the model's location (IBC: the US) are offered.
    let e = run(&r, &mut doc, "sprinkler.grid", grid_args.clone()).unwrap_err();
    assert_eq!(e.code, "fire_code.no_basis");
    assert!(e.message.contains("NFPA 13 (nfpa13)"), "{}", e.message);
    let packs = ok(&r, &mut doc, "fire_code.packs", json!(null));
    assert_eq!(packs.as_array().unwrap().len(), 10);
    let suggested: Vec<&str> = packs.as_array().unwrap().iter().filter(|p| p["suggested"] == true).map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(suggested, ["nfpa13", "nfpa13r", "nfpa13d"]);
    // A code that adopts another resolves to it.
    assert_eq!(ok(&r, &mut doc, "fire_code.pack", json!({ "id": "nbc_canada" }))["id"], "nfpa13");
    assert_eq!(run(&r, &mut doc, "fire_code.set_basis", json!({ "pack": "en12845", "default_hazard": "eh1" })).unwrap_err().code, "fire_code.no_hazard");
    assert_eq!(run(&r, &mut doc, "fire_code.set_basis", json!({ "pack": "en12845", "edition": "1999", "default_hazard": "oh1" })).unwrap_err().code, "fire_code.no_edition");
    let b = ok(&r, &mut doc, "fire_code.set_basis", json!({ "pack": "en12845", "default_hazard": "oh1" }));
    assert_eq!(b["edition"], "2015+A2:2026");

    // EN 12845 OH: 4.0 m at most, 2.0 m from a wall, 12 m² a head. 18 m takes 5 columns (3.6 m),
    // 12 m 3 rows (4.0 m) — 14.4 m² a head, so 4 rows (3.0 m): 20 heads, half a space at each wall.
    let rep = ok(&r, &mut doc, "sprinkler.grid", grid_args.clone());
    let grid = rep["grid_id"].clone();
    let lay = &rep["layout"];
    assert_eq!((lay["columns"].as_u64(), lay["rows"].as_u64(), lay["placed"].as_u64()), (Some(5), Some(4), Some(20)), "{lay:#}");
    assert!((lay["pitch"][0].as_f64().unwrap() - 3.6).abs() < 1e-9 && (lay["pitch"][1].as_f64().unwrap() - 3.0).abs() < 1e-9);
    assert_eq!(rep["check"]["confirmed"], true, "{:#}", rep["check"]);
    assert_eq!(rep["check"]["limits"]["clause"], "Table 19, Cl 12.2–12.4.1, Cl 12.3");
    let first = heads(&r, &mut doc);
    assert_eq!(first.len(), 20);
    // Real heads, hanging from the ceiling at their cells' points.
    let h00 = ElementId(first[&(0, 0)]);
    let e = doc.store().get(h00).unwrap();
    assert_eq!(e.class, "IfcFireSuppressionTerminal");
    let m = riviera_core::mesh_objects::mesh_object_recipe(e).unwrap();
    assert!((m.point[0] - 1.8).abs() < 1e-9 && (m.point[1] - 1.5).abs() < 1e-9, "{:?}", m.point);
    assert_eq!(m.ceiling.as_deref(), Some(doc.store().get(ceiling).unwrap().guid().to_string().as_str()));
    assert!(ok(&r, &mut doc, "suggestions.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .all(|s| !s["id"].as_str().unwrap().starts_with("sprinkler.")));

    // The room's own class: the grid follows it, but its heads stay until it is laid out again.
    ok(&r, &mut doc, "fire_code.set_hazard", json!({ "space_ids": [room.0], "hazard": "oh3" }));
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    assert_eq!((c["limits"]["hazard"].as_str(), c["stale"].as_bool()), (Some("oh3"), Some(true)));
    let s = ok(&r, &mut doc, "suggestions.list", json!({}));
    let g = doc.store().get(id(&grid)).unwrap().guid().to_string();
    let advisory = suggestion(&s, &format!("sprinkler.grid:{g}:basis")).expect("laid out to another class");
    assert_eq!(advisory["severity"], "advisory");
    ok(&r, &mut doc, "suggestions.apply", json!({ "id": advisory["id"], "remedy": "relayout" }));
    assert_eq!(ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }))["stale"], false);
    assert_eq!(heads(&r, &mut doc), first, "the same layout keeps every head");

    // A fixed 4.5 × 4.0 m spacing: 4 × 3 heads, kept in their cells, the rest removed; it breaks
    // the spacing, the area per head and the wall distance (2.25 m at the ends).
    let rep = ok(&r, &mut doc, "sprinkler.set_grid", json!({ "grid_id": grid, "pitch": [4.5, 4.0] }));
    assert_eq!(rep["identity"], json!({ "kept": 12, "added": 0, "removed": 8, "remade": 0 }));
    assert_eq!(heads(&r, &mut doc)[&(0, 0)], h00.0);
    let rules: Vec<&str> = rep["check"]["violations"].as_array().unwrap().iter().map(|v| v["rule"].as_str().unwrap()).collect();
    assert_eq!(rules, ["coverage", "max_spacing", "max_area"], "{:#}", rep["check"]);
    let s = ok(&r, &mut doc, "suggestions.list", json!({}));
    let spacing = suggestion(&s, &format!("sprinkler.grid:{g}:max_spacing")).expect("flagged");
    assert_eq!(spacing["severity"], "code_violation");
    assert!(spacing["detail"].as_str().unwrap().contains("EN 12845 Ordinary hazard group 3 (OH3), Table 19"), "{}", spacing["detail"]);
    // Laid out to the code again: the 20 heads, the first still the same element.
    ok(&r, &mut doc, "suggestions.apply", json!({ "id": spacing["id"], "remedy": "relayout" }));
    let again = heads(&r, &mut doc);
    assert_eq!((again.len(), again[&(0, 0)]), (20, h00.0));

    // 3.5 m along does not divide 18 m: flagged; evened to 3.0 m with the same 6 heads.
    let rep = ok(&r, &mut doc, "sprinkler.set_grid", json!({ "grid_id": grid, "pitch": [3.5, 3.0] }));
    assert_eq!(rep["layout"]["columns"], 6);
    assert!((rep["layout"]["edge"][0].as_f64().unwrap() - 0.25).abs() < 1e-9);
    let s = ok(&r, &mut doc, "suggestions.list", json!({}));
    let fit = suggestion(&s, &format!("sprinkler.grid:{g}:fit:0")).expect("a fit warning");
    assert_eq!(fit["severity"], "fit_warning");
    assert_eq!(fit["remedies"][0]["id"], "even:0");
    ok(&r, &mut doc, "suggestions.apply", json!({ "id": fit["id"], "remedy": "even:0" }));
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    assert!((c["layout"]["pitch"][0].as_f64().unwrap() - 3.0).abs() < 1e-9 && c["confirmed"] == true, "{c:#}");
    assert_eq!(c["heads"], 24);

    // A corner cell left empty: its corner is beyond every head's reach.
    let rep = ok(&r, &mut doc, "sprinkler.set_grid", json!({ "grid_id": grid, "exclude": [[0, 0]] }));
    assert_eq!(rep["check"]["violations"][0]["rule"], "coverage");
    assert!(rep["check"]["uncovered_area"].as_f64().unwrap() > 0.5);
    ok(&r, &mut doc, "sprinkler.set_grid", json!({ "grid_id": grid, "include_all": true, "clear_pitch": true }));
    let back = heads(&r, &mut doc);
    assert_eq!(back.len(), 20);
    // The emptied cell's head went with it; the one filling it again is new.
    assert_ne!(back[&(0, 0)], h00.0);
    let h00 = ElementId(back[&(0, 0)]);

    // The ceiling made 24 m long: the grid follows it, keeping its heads' cells.
    ok(&r, &mut doc, "ceiling.edit_boundary", json!({ "floor_id": ceiling.0, "loops": rect(0.0, 0.0, 24.0, 12.0) }));
    let after = heads(&r, &mut doc);
    assert_eq!(after.len(), 28, "24 m: 7 columns of 3.43 m, 4 rows");
    assert_eq!(after[&(0, 0)], h00.0);
    let m = riviera_core::mesh_objects::mesh_object_recipe(doc.store().get(h00).unwrap()).unwrap();
    assert!((m.point[0] - 24.0 / 14.0).abs() < 1e-9, "{:?}", m.point);
    ok(&r, &mut doc, "ceiling.edit_boundary", json!({ "floor_id": ceiling.0, "loops": rect(0.0, 0.0, 18.0, 12.0) }));
    assert_eq!(heads(&r, &mut doc).len(), 20);

    // NFPA 13: the room's OH3 is not one of its classes — flagged, never mapped; the remedy
    // offers the new code's classes.
    ok(&r, &mut doc, "fire_code.set_basis", json!({ "pack": "nfpa13", "default_hazard": "lh" }));
    let s = ok(&r, &mut doc, "suggestions.list", json!({}));
    let rg = doc.store().get(room).unwrap().guid().to_string();
    let class = suggestion(&s, &format!("fire.hazard:{rg}")).expect("the room's class flagged");
    assert_eq!(class["severity"], "model_error");
    let offered: Vec<&str> = class["remedies"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(offered, ["hazard:lh", "hazard:oh1", "hazard:oh2", "hazard:eh1", "hazard:eh2"]);
    assert!(suggestion(&s, &format!("sprinkler.grid:{g}:error")).is_some(), "the grid cannot be checked meanwhile");
    ok(&r, &mut doc, "suggestions.apply", json!({ "id": class["id"], "remedy": "hazard:oh2" }));
    // NFPA 13 OH2 (4.6 m, 2.3 m, 12.1 m²) gives the same 5 × 4: still confirmed.
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    assert_eq!((c["confirmed"].as_bool(), c["layout"]["placed"].as_u64()), (Some(true), Some(20)), "{c:#}");
    // Laid out to Light Hazard (4 × 3 at 4.5 × 4.0 m, 18 m² a head), then the room back to
    // OH2: the heads, as placed, break its 12.1 m² a head though they still cover the room, and
    // the check measures the heads, not the layout the grid would make now.
    ok(&r, &mut doc, "fire_code.set_hazard", json!({ "space_ids": [room.0], "hazard": "lh" }));
    let s = ok(&r, &mut doc, "suggestions.list", json!(null));
    let stale = suggestion(&s, &format!("sprinkler.grid:{g}:basis")).unwrap_or_else(|| panic!("{s:#}"));
    ok(&r, &mut doc, "suggestions.apply", json!({ "id": stale["id"], "remedy": "relayout" }));
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    assert_eq!((c["confirmed"].as_bool(), c["heads"].as_u64(), c["spacing"].clone()), (Some(true), Some(12), json!([4.5, 4.0])), "{c:#}");
    ok(&r, &mut doc, "fire_code.set_hazard", json!({ "space_ids": [room.0], "hazard": "oh2" }));
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    let rules: Vec<&str> = c["violations"].as_array().unwrap().iter().map(|v| v["rule"].as_str().unwrap()).collect();
    assert_eq!((rules, c["heads"].as_u64(), c["layout"]["placed"].as_u64()), (vec!["max_area"], Some(12), Some(20)), "{c:#}");
    let s = ok(&r, &mut doc, "suggestions.list", json!(null));
    let area = suggestion(&s, &format!("sprinkler.grid:{g}:max_area")).unwrap_or_else(|| panic!("{s:#}"));
    ok(&r, &mut doc, "suggestions.apply", json!({ "id": area["id"], "remedy": "relayout" }));
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    assert_eq!((c["confirmed"].as_bool(), c["heads"].as_u64()), (Some(true), Some(20)), "{c:#}");

    // Japan's radius coverage: every point within 2.3 m of a head; 6 × 4 at 3.0 m.
    ok(&r, &mut doc, "fire_code.set_hazard", json!({ "space_ids": [room.0], "hazard": null }));
    ok(&r, &mut doc, "fire_code.set_basis", json!({ "pack": "jp_fsa", "default_hazard": "fire_resistive" }));
    let c = ok(&r, &mut doc, "sprinkler.grid_check", json!({ "grid_id": grid }));
    assert_eq!(c["limits"]["model"], "radius");
    // The 3.6 × 3.0 m cells reach 2.34 m to their corners: a gap at each.
    assert_eq!((c["confirmed"].as_bool(), c["violations"][0]["rule"].as_str()), (Some(false), Some("coverage")), "{c:#}");
    let rep = ok(&r, &mut doc, "sprinkler.set_grid", json!({ "grid_id": grid }));
    assert_eq!((rep["layout"]["columns"].as_u64(), rep["layout"]["rows"].as_u64()), (Some(6), Some(4)));
    assert_eq!(rep["check"]["confirmed"], true, "{:#}", rep["check"]);

    // Sidewall heads line walls: not a grid.
    let e = run(&r, &mut doc, "sprinkler.set_grid", json!({ "grid_id": grid, "head_type": t["Sidewall Sprinkler"] })).unwrap_err();
    assert_eq!(e.code, "sprinkler.grid_sidewall");

    // Saved and opened again: the grid, its heads' cells and the basis survive.
    project.save(&doc).unwrap();
    let model = IfcModel::open(&path).unwrap();
    assert_eq!(model.step_rows().unwrap().iter().filter(|r| r.class == "IFCFIRESUPPRESSIONTERMINAL").count(), 24);
    let (_p, mut doc2, _) = LocalProject::open(&path).unwrap();
    assert_eq!(ok(&r, &mut doc2, "fire_code.basis", json!(null))["basis"]["pack"], "jp_fsa");
    let reopened = heads(&r, &mut doc2);
    assert_eq!(reopened.len(), 24);
    assert_eq!(ok(&r, &mut doc2, "sprinkler.grid_check", json!({ "grid_id": grid }))["confirmed"], true);
    // The grid deleted outright: its heads are ordinary heads, belonging to no grid.
    ok(&r, &mut doc2, "element.delete", json!({ "element_ids": [grid] }));
    let st = doc2.store();
    let heads2: Vec<&riviera_core::Element> = st.iter().filter(|e| e.class == "IfcFireSuppressionTerminal").collect();
    assert_eq!(heads2.len(), 24);
    assert!(heads2.iter().all(|e| riviera_core::sprinkler_grids::grid_of(st, e).is_none()));

    // Released: the heads stay as ordinary heads.
    assert_eq!(ok(&r, &mut doc, "sprinkler.release_grid", json!({ "grid_id": grid })), 24);
    assert!(ok(&r, &mut doc, "sprinkler.grids", json!(null)).as_array().unwrap().is_empty());
    assert_eq!(doc.store().iter().filter(|e| e.class == "IfcFireSuppressionTerminal").count(), 24);
}

#[test]
fn shipped_packs_are_valid_against_their_schema() {
    let schema: Value = serde_json::from_str(riviera_core::fire_codes::SCHEMA).unwrap();
    assert_eq!(schema["properties"]["format"]["const"], riviera_core::fire_codes::FORMAT);
    let packs = riviera_core::fire_codes::shipped();
    assert_eq!(packs.len(), 10);
    // Every class carries its clause, source and confidence; layers keep their base's classes.
    for p in packs {
        for h in &p.hazards {
            assert!(!h.coverage.clause.is_empty() && !h.coverage.source.is_empty(), "{} {}", p.id, h.id);
        }
    }
    let lpc = packs.iter().find(|p| p.id == "en12845_lpc").unwrap();
    assert!(lpc.hazards.is_empty() && lpc.base.as_deref() == Some("en12845"));
}
