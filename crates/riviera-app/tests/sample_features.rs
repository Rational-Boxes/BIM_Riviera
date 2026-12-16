// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! The ribbon tabs' showcase samples (`test-data/samples`) show what they say, from their saved
//! files: the annotated plan keeps its dimensions, tags, notes, schedules and sheet; the massing
//! and site sample its mass floors, cut and fill, sub-divisions and property line; the views
//! sample its views with their section boxes, slices, scope box and virtual-volume mode; the
//! steel sample its cuts and connections; the managed project its globals, classification,
//! keynotes, selections and location; the concrete sample its bars and precast pieces; the editing
//! tools sample its path array, pin and parts; the fire protection sample its heads, systems,
//! damper and alarm circuit. Their overlap-free state is checked by `samples.rs`.

use std::path::{Path, PathBuf};

use riviera_app::{App, AppConfig};
use riviera_core::{Caller, Element, ElementId};
use serde_json::{Value, json};

fn ok(app: &mut App, name: &str, args: Value) -> Value {
    app.execute(name, args, &Caller::user()).unwrap_or_else(|e| panic!("{name}: {e:?}")).result
}

fn samples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data/samples")
}

/// A fresh copy of a sample opened in its own app.
fn open(work: &Path, name: &str) -> App {
    let mut app = App::new(AppConfig { live: None, untitled_dir: work.join(format!("u-{name}")) });
    let copy = work.join(format!("{name}.ifc"));
    std::fs::copy(samples().join(format!("{name}.ifc")), &copy).unwrap();
    ok(&mut app, "file.open", json!({ "path": copy }));
    app
}

fn store(app: &App) -> riviera_core::Store {
    app.document(app.active().unwrap()).unwrap().doc.store().clone()
}

/// The element named `name` that `pick` accepts.
fn named(store: &riviera_core::Store, name: &str, pick: impl Fn(&Element) -> bool) -> ElementId {
    store
        .iter()
        .find(|e| e.name.as_deref() == Some(name) && pick(e))
        .unwrap_or_else(|| panic!("no element {name}"))
        .id()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v}"))
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// The views of `app` by name, with their kinds.
fn views(app: &mut App) -> Vec<(String, String, u64)> {
    ok(app, "view.list", json!({}))
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["name"].as_str().unwrap().to_owned(), v["kind"].as_str().unwrap().to_owned(), v["id"].as_u64().unwrap()))
        .collect()
}

fn view_id(app: &mut App, name: &str, kind: &str) -> u64 {
    views(app).into_iter().find(|(n, k, _)| n == name && k == kind).unwrap_or_else(|| panic!("no {kind} {name}")).2
}

#[test]
fn the_annotated_plan_keeps_its_documentation() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "annotated_plan");
    let kinds: Vec<String> = views(&mut app).into_iter().map(|(_, k, _)| k).collect();
    // The plan, the section, the elevation and the types legend.
    assert_eq!(kinds.len(), 4, "{kinds:?}");
    assert!(kinds.iter().any(|k| k == "view.legend"));
    let plan = view_id(&mut app, "Level 1", "view.plan");

    let dims = ok(&mut app, "anno.list", json!({ "view_id": plan }));
    let dims = dims.as_array().unwrap();
    assert_eq!(dims.len(), 4, "{dims:#?}");
    let mut totals: Vec<f64> = dims.iter().map(|d| d["measured"]["values"].as_array().unwrap().iter().map(f).sum()).collect();
    totals.sort_by(f64::total_cmp);
    for (got, want) in totals.iter().zip([5.8, 6.2, 10.2, 10.2]) {
        assert!(near(*got, want, 1e-6), "dimension strings {totals:?}");
    }

    let tags = ok(&mut app, "tag.list", json!({ "view_id": plan }));
    assert_eq!(tags.as_array().unwrap().len(), 11, "3 doors, 5 windows, 3 rooms: {tags:#}");
    let notes = ok(&mut app, "text.list", json!({ "view_id": plan }));
    let notes = notes.as_array().unwrap();
    assert_eq!(notes.len(), 2);
    assert!(notes.iter().any(|n| n["data"]["leaders"].as_array().is_some_and(|l| l.len() == 1)), "a note with a leader");

    let s = store(&app);
    let schedules: Vec<ElementId> = s.iter().filter(|e| riviera_core::schedules::is_schedule(e)).map(|e| e.id()).collect();
    assert_eq!(schedules.len(), 2);
    for id in schedules {
        let t = ok(&mut app, "schedule.get_table", json!({ "schedule_id": id.0 }));
        assert_eq!(t["rows"].as_array().unwrap().len(), 3, "{t:#}");
    }
    let sheets: Vec<_> = s.iter().filter_map(riviera_core::sheets::sheet_data).collect();
    assert_eq!(sheets.len(), 1);
    assert_eq!((sheets[0].number.as_str(), sheets[0].size.as_str()), ("A101", "A2"));
    assert_eq!((sheets[0].viewports.len(), sheets[0].schedules.len()), (4, 2), "plan, section, elevation, legend and both schedules");
}

#[test]
fn the_massing_and_site_sample_keeps_its_masses_and_ground() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "massing_site");
    let s = store(&app);
    let any = |_: &Element| true;

    let podium = named(&s, "Podium", any);
    let floors = ok(&mut app, "mass.floors", json!({ "mass_id": podium.0 }));
    let floors = floors.as_array().unwrap();
    assert_eq!(floors.len(), 2, "{floors:#?}");
    assert!(floors.iter().all(|m| near(f(&m["area"]), 336.0, 1e-6)));
    let tower = named(&s, "Tower", any);
    let floors = ok(&mut app, "mass.floors", json!({ "mass_id": tower.0 }));
    assert_eq!(floors.as_array().unwrap().len(), 4, "{floors:#}");

    let graded = named(&s, "Graded Region", any);
    let cf = ok(&mut app, "toposolid.cut_fill", json!({ "toposolid_id": graded.0 }));
    assert!(f(&cf["fill"]) > f(&cf["cut"]) && f(&cf["cut"]) > 0.0, "the pad is mostly fill: {cf}");

    let line = s.iter().find(|e| e.class.contains("PropertyLine") || e.name.as_deref() == Some("Property Line")).expect("a property line").id();
    let area = ok(&mut app, "propertyline.area", json!({ "element_id": line.0 }));
    assert!(near(f(&area), 2128.0, 0.5), "{area}");
}

#[test]
fn the_views_sample_keeps_its_views_and_their_inspection_state() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "views_inspection");
    let all = views(&mut app);
    let count = |k: &str| all.iter().filter(|(_, kind, _)| kind == k).count();
    assert_eq!(
        [count("view.plan"), count("view.ceiling_plan"), count("view.section"), count("view.elevation"), count("view.3d")],
        // Level 1, Level 2, the scope-boxed East Half and the cropped plan.
        [4, 2, 2, 4, 11],
        "{all:#?}"
    );
    let boxes = ok(&mut app, "scopebox.list", json!({}));
    assert_eq!(boxes.as_array().unwrap().len(), 1);

    // Read back with `view.get`.
    let mut get = |name: &str, kind: &str| {
        let id = all.iter().find(|(n, k, _)| n == name && k == kind).unwrap_or_else(|| panic!("no {kind} {name}")).2;
        ok(&mut app, "view.get", json!({ "view_id": id }))
    };
    let b = get("Section Box - Kitchen", "view.3d")["sectionBox"].clone();
    assert!(b["enabled"] == true && near(f(&b["min"][0]), 4.9, 1e-6) && near(f(&b["max"][2]), 2.0, 1e-6), "{b}");
    let h = get("Horizontal Slice", "view.3d")["slicePlanes"].clone();
    assert_eq!(h.as_array().unwrap().len(), 1);
    assert!(near(f(&h[0]["origin"][2]), 1.5, 1e-9) && near(f(&h[0]["normal"][2]), -1.0, 1e-9), "{h}");
    let v = get("Vertical Slice", "view.3d")["slicePlanes"].clone();
    assert!(v.as_array().unwrap().len() == 1 && near(f(&v[0]["normal"][1]), 1.0, 1e-9), "{v}");
    assert_eq!(get("Virtual Volumes", "view.3d")["virtualVolumes"], "translucent");
    let scope = boxes[0]["guid"].clone();
    let east = get("Level 1 - East Half", "view.plan");
    assert!(east["scopeBox"].is_string() && (scope.is_null() || east["scopeBox"] == scope), "{east} {boxes}");
    assert_eq!(get("Level 1", "view.plan")["kind"], "view.plan");
    // Hide and isolate applied to their views are saved with them: the roof hidden, and in
    // Isolate Partition everything but the partition.
    let roof_view = all.iter().find(|(n, _, _)| n == "Hide Roof").unwrap().2;
    let partition = all.iter().find(|(n, _, _)| n == "Isolate Partition").unwrap().2;
    let s = store(&app);
    let roofs: Vec<ElementId> = s.iter().filter(|e| e.class == "IfcRoof" || e.class == "IfcSlab" && riviera_core::roofs::roof_recipe(e).is_some()).map(|e| e.id()).collect();
    let hidden = riviera_core::view_hiding::hidden_in(&s, Some(ElementId(roof_view)));
    assert!(!roofs.is_empty() && roofs.iter().all(|r| hidden.contains(r)), "{roofs:?} {hidden:?}");
    let hidden = riviera_core::view_hiding::hidden_in(&s, Some(ElementId(partition)));
    let walls = s.iter().filter(|e| riviera_core::walls::wall_recipe(e).is_some()).count();
    assert!(hidden.len() >= walls - 1, "all but the partition: {} of {walls} walls and more", hidden.len());
    // Ghosting and translucency are kept as transparency overrides.
    for name in ["Isolate South Wall", "Translucent Walls"] {
        let v = all.iter().find(|(n, _, _)| n == name).unwrap().2;
        assert!(!riviera_core::view_overrides::resolved_in(&s, Some(ElementId(v))).is_empty(), "{name}");
    }
}

#[test]
fn the_steel_connections_sample_keeps_its_cuts_and_connections() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "steel_connections");
    let cuts = ok(&mut app, "steel_cut.list", json!({}));
    let cuts = cuts.as_array().unwrap();
    let kinds = |k: &str| cuts.iter().filter(|c| c["cut"]["kind"] == k).count();
    assert_eq!(cuts.len(), 11, "{cuts:#?}");
    assert_eq!((kinds("cope"), kinds("miter")), (2, 2), "{cuts:#?}");
    let numbers = ok(&mut app, "steel_numbering.preview", json!({}));
    assert!(numbers["parts"].as_array().unwrap().len() >= 20 && numbers["assemblies"].as_array().unwrap().len() >= 16, "{numbers:#}");
    // A custom connection type placed twice, its exposed plate thickness set to 12 mm.
    let custom = ok(&mut app, "custom_connection.list", json!({}));
    assert_eq!(custom[0]["instances"].as_array().map_or(0, Vec::len), 2, "{custom:#}");
    assert!(near(f(&custom[0]["exposed"][0]["value"]), 0.012, 1e-9), "{custom:#}");
    let text = std::fs::read_to_string(samples().join("steel_connections.ifc")).unwrap();
    assert_eq!(text.matches("'STRUCTURAL_CONNECTION'").count(), 18, "two custom connections, their end plates and fourteen automated");
}

#[test]
fn the_managed_project_keeps_its_project_settings() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "managed_project");
    let globals = ok(&mut app, "global.list", json!({}));
    let globals = globals.as_array().or_else(|| globals["result"].as_array()).unwrap().clone();
    let global = |n: &str| globals.iter().find(|g| g["name"] == n).unwrap_or_else(|| panic!("no global {n}: {globals:#?}")).clone();
    assert!(near(f(&global("StoreWidth")["value"]), 3.6, 1e-9));
    assert!(near(f(&global("OfficeWidth")["value"]), 8.4, 1e-6), "a reporting parameter");
    assert!(near(f(&global("OfficeArea")["value"]), 67.2, 1e-6), "a formula");
    assert_eq!(global("SillHeight")["uses"], 4);

    let systems = ok(&mut app, "classification.list", json!({}));
    let systems = systems.as_array().unwrap();
    assert_eq!(systems.len(), 1);
    assert_eq!(systems[0]["used_by"], 11, "{systems:#?}");
    let keynotes = ok(&mut app, "keynotes.list", json!({}));
    assert_eq!(keynotes["entries"].as_array().unwrap().len(), 5);
    let sets = ok(&mut app, "selectionset.list", json!({}));
    let counts: Vec<u64> = sets.as_array().unwrap().iter().map(|s| s["count"].as_u64().unwrap()).collect();
    assert_eq!(counts.iter().sum::<u64>(), 10, "{sets:#}");
    let loc = ok(&mut app, "location.get", json!({}));
    assert!(near(f(&loc["latitude"]), 45.52, 1e-9) && near(f(&loc["true_north"]), 12.0, 1e-9), "{loc:#}");
    assert_eq!(loc["crs"], "EPSG:32610");
}

/// The IFC entities of `class` (exactly, by name) in a saved sample.
fn ifc_count(name: &str, class: &str) -> usize {
    let text = std::fs::read_to_string(samples().join(format!("{name}.ifc"))).unwrap();
    text.matches(&format!("={}(", class.to_uppercase())).count()
}

#[test]
fn the_concrete_sample_keeps_its_reinforcement_and_precast_pieces() {
    assert_eq!(ifc_count("concrete_reinforcement", "IfcReinforcingBar"), 32);
    assert_eq!(ifc_count("concrete_reinforcement", "IfcReinforcingMesh"), 6);
    assert_eq!(ifc_count("concrete_reinforcement", "IfcMechanicalFastener"), 4, "lifting anchors");
    // Bars are swept disks, not faceted tubes: the file stays small (it was 16 MB with tubes).
    assert!(ifc_count("concrete_reinforcement", "IfcSweptDiskSolid") > 0);
    let size = std::fs::metadata(samples().join("concrete_reinforcement.ifc")).unwrap().len();
    assert!(size < 3_000_000, "{size} bytes");
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "concrete_reinforcement");
    let s = store(&app);
    let pieces: Vec<u64> = s.iter().filter(|e| riviera_core::precast::assembly_recipe(e).is_some()).map(|e| e.id().0).collect();
    let info = ok(&mut app, "precast.info", json!({ "assembly_ids": pieces }));
    let mut marks: Vec<&str> = info.as_array().unwrap().iter().map(|a| a["mark"].as_str().unwrap()).collect();
    marks.sort();
    assert_eq!(marks, ["S1-1", "S1-2", "W1-1", "W1-2"], "{info:#}");
}

#[test]
fn the_editing_tools_sample_keeps_its_array_pin_and_parts() {
    assert_eq!(ifc_count("modify_tools", "IfcBuildingElementPart"), 12);
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "modify_tools");
    let s = store(&app);
    let pinned: Vec<_> = s.iter().filter(|e| riviera_core::modify::is_pinned(e)).collect();
    assert_eq!(pinned.len(), 1, "one wall pinned");
    let arc = named(&s, "Arc colonnade", |_| true);
    // Five columns, the middle one left out: four members, index 2 missing.
    let members = ok(&mut app, "array.members", json!({ "array_id": arc.0 }));
    let idx: Vec<u64> = members.as_array().unwrap().iter().map(|m| m["index"].as_u64().unwrap()).collect();
    assert_eq!(idx, [0, 1, 3, 4], "{members:#}");
    let grids = ok(&mut app, "grid.list", json!({}));
    assert_eq!(grids.as_array().unwrap().len(), 3);
}

#[test]
fn the_fire_protection_sample_keeps_its_systems_and_alarm_circuit() {
    assert_eq!(ifc_count("mep_fire", "IfcDamper"), 1, "a fire damper in the corridor wall");
    assert_eq!(ifc_count("mep_fire", "IfcValve"), 4, "two on each riser");
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "mep_fire");
    let systems = ok(&mut app, "system.list", json!({}));
    let mut kinds: Vec<&str> = systems.as_array().unwrap().iter().filter_map(|s| s["classification"].as_str()).collect();
    kinds.sort();
    assert_eq!(kinds, ["fire_protection_dry", "fire_protection_wet"], "{systems:#}");
    let circuits = ok(&mut app, "circuit.list", json!({}));
    let alarm: Vec<&Value> = circuits.as_array().unwrap().iter().filter(|c| c["name"] == "FACP-1").collect();
    assert_eq!(alarm.len(), 1, "{circuits:#}");
    assert_eq!(alarm[0]["kind"], "fire_alarm");
    // The office's pendent heads are a sprinkler grid on NFPA 13 Light Hazard, confirmed, and
    // all on the wet system.
    assert_eq!(ok(&mut app, "fire_code.basis", json!(null))["basis"]["pack"], "nfpa13");
    let grids = ok(&mut app, "sprinkler.grids", json!(null));
    let g = &grids.as_array().unwrap()[0];
    assert_eq!((g["name"].as_str(), g["check"]["confirmed"].as_bool(), g["check"]["limits"]["hazard"].as_str()), (Some("Office sprinklers"), Some(true), Some("lh")), "{g:#}");
    let n = g["heads"].as_array().unwrap().len();
    assert_eq!(ifc_count("mep_fire", "IfcFireSuppressionTerminal"), n + 6, "grid heads, 2 sidewall, 4 upright");
}

#[test]
fn the_fire_code_basis_change_sample_moves_codes() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "fire_code_basis_change");
    // It ends on Japan's rules, the project pack kept with the model.
    let b = ok(&mut app, "fire_code.basis", json!(null));
    assert_eq!((b["basis"]["pack"].as_str(), b["basis"]["default_hazard"].as_str()), (Some("jp_fsa"), Some("other")), "{b:#}");
    let packs = ok(&mut app, "fire_code.packs", json!(null));
    let project = packs.as_array().unwrap().iter().find(|p| p["id"] == "en12845_combustible_walls").expect("the project pack is kept");
    assert_eq!(project["project"], true, "{project:#}");
    // 6 × 4 heads laid out for combustible walls (1.5 m), confirmed to the radius rule and no
    // longer marked as laid out to another code.
    let grids = ok(&mut app, "sprinkler.grids", json!(null));
    let c = &grids.as_array().unwrap()[0]["check"];
    assert_eq!((c["heads"].as_u64(), c["confirmed"].as_bool(), c["stale"].as_bool()), (Some(24), Some(true), Some(false)), "{c:#}");
    let s = ok(&mut app, "suggestions.list", json!(null));
    assert_eq!(s, json!([]), "nothing left to review");
}

/// The annotated plan's notes, tags and dimensions float in a 3D view (DOC-ANN-025), each class
/// shown or hidden on its own, the view keeping its choice.
#[test]
fn the_annotated_plan_floats_its_annotation_in_3d() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "annotated_plan");
    let view = ok(&mut app, "view.create_3d", json!({}));
    let info = ok(&mut app, "view.annotations_3d", json!({ "view_id": view }));
    let count = |info: &Value, c: &str| info["classes"].as_array().unwrap().iter().find(|x| x["class"] == c).map(|x| (x["count"].as_u64().unwrap(), x["visible"].as_bool().unwrap()));
    assert_eq!((info["shown"].as_bool(), info["occlude"].as_bool()), (Some(true), Some(true)), "labels behind the model left out unless set");
    // Counted over the plans, the section and the elevation (each with a note, two dimensions and
    // a tag).
    assert_eq!(count(&info, "text"), Some((4, true)));
    assert_eq!(count(&info, "dimensions"), Some((17, false)), "dimensions hidden unless chosen");
    assert_eq!(count(&info, "tags:Doors"), Some((4, true)));
    assert_eq!(count(&info, "tags:Windows"), Some((6, true)));
    assert_eq!(count(&info, "tags:Rooms"), Some((3, true)));
    let shown = |app: &App| {
        let s = store(app);
        riviera_core::annotations_3d::shown(&s, s.get(ElementId(view.as_u64().unwrap())).unwrap()).len()
    };
    assert_eq!(shown(&app), 15, "notes, tags and the plan's two spots");
    // Door tags off, dimensions on; then everything off; undo brings the classes back.
    ok(&mut app, "view.set_3d_annotations", json!({ "view_id": view, "classes": { "tags:Doors": false, "dimensions": true } }));
    assert_eq!(shown(&app), 12 + 13);
    ok(&mut app, "view.set_3d_annotations", json!({ "view_id": view, "shown": false }));
    assert_eq!(shown(&app), 0);
    ok(&mut app, "edit.undo", json!({}));
    assert_eq!(shown(&app), 25);
    // Labels attach to their elements: a room's 1.2 m above its floor, a door's at its centre
    // (half its height up, on its wall), a window's at the middle of its opening.
    let s = store(&app);
    let tips = riviera_core::annotations_3d::tips(&s);
    let living = tips.iter().find(|t| t.lines.first().map(String::as_str) == Some("Living")).unwrap();
    assert!((living.anchor[2] - 1.2).abs() < 1e-9, "{living:?}");
    for (class, kind) in [("tags:Doors", riviera_core::inserts::Kind::Door), ("tags:Windows", riviera_core::inserts::Kind::Window)] {
        for t in tips.iter().filter(|t| t.class == class) {
            let host = riviera_core::GlobalId::parse(t.host.as_deref().unwrap()).and_then(|g| s.find_by_guid(&g)).unwrap();
            let p = riviera_core::inserts::placed(&s).into_iter().find(|p| p.id == host).unwrap();
            assert_eq!(p.kind, kind);
            let z = p.cut().z;
            assert!((t.anchor[2] - (z[0] + z[1]) / 2.0).abs() < 1e-9, "{class} {t:?} opening {z:?}");
            let c = p.world([0.0, 0.0, 0.0]);
            assert!((t.anchor[0] - c[0]).hypot(t.anchor[1] - c[1]) < 1e-9, "{class} at its insert in plan: {t:?}");
        }
    }
    // Each names the view it is drawn in, which double-clicking its label opens: a plan, or the
    // section or elevation.
    for t in &tips {
        let owner = riviera_core::GlobalId::parse(&t.view).and_then(|g| s.find_by_guid(&g)).unwrap_or_else(|| panic!("{t:?}"));
        let kind = riviera_core::views::view_data(s.get(owner).unwrap()).unwrap().kind;
        let expected = match t.source.as_str() {
            "plans" => riviera_core::plans::is_plan(&kind),
            "sections" => kind == riviera_core::sections::KIND_SECTION,
            _ => kind == riviera_core::sections::KIND_ELEVATION,
        };
        assert!(expected, "{t:?} in {kind}");
    }
    assert!(app.execute("view.set_3d_annotations", json!({ "view_id": view, "classes": { "nonsense": true } }), &Caller::user()).is_err());
    ok(&mut app, "view.set_3d_annotations", json!({ "view_id": view, "occlude": false }));
    assert_eq!(ok(&mut app, "view.annotations_3d", json!({ "view_id": view }))["occlude"], false);
}

#[test]
fn the_annotated_plan_floats_its_section_and_elevation_annotation() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "annotated_plan");
    let (sec, elev) = (view_id(&mut app, "Section A", "view.section"), view_id(&mut app, "South", "view.elevation"));
    // The section and elevation hold their own dimensions, measured in their frames: the wall's
    // and partition's 3 m height above Level 1, the overall width between the end walls' outer
    // faces and the living room's clear width.
    let values = |app: &mut App, view: u64| -> Vec<f64> {
        let list = ok(app, "anno.list", json!({ "view_id": view }));
        let mut v: Vec<f64> = list.as_array().unwrap().iter().flat_map(|d| d["measured"]["values"].as_array().unwrap().iter().map(f)).collect();
        v.sort_by(f64::total_cmp);
        v
    };
    let ev = values(&mut app, elev);
    assert_eq!(ev.len(), 2, "{ev:?}");
    assert!(near(ev[0], 3.0, 1e-6) && ev[1] > 10.0 && ev[1] < 10.6, "{ev:?}");
    let sv = values(&mut app, sec);
    assert_eq!(sv.len(), 2, "{sv:?}");
    assert!(near(sv[0], 3.0, 1e-6) && sv[1] > 5.4 && sv[1] < 6.0, "{sv:?}");
    // Their tags and notes are drawn with them, for output too.
    let doc = app.active().unwrap();
    let drawing = app.section_drawing(doc, ElementId(sec)).unwrap();
    assert!(drawing.labels.iter().any(|l| l.text == "BEDROOM"), "the section's note");
    let drawing = app.section_drawing(doc, ElementId(elev)).unwrap();
    assert!(drawing.labels.iter().any(|l| l.text == "RENDERED BLOCKWORK"), "the elevation's note");
    // Tag All in the section tags what it shows: the kitchen door, 3 m beyond the cut (the
    // bedroom door has its tag; the front door is behind the section).
    let tagged = ok(&mut app, "tag.tag_all", json!({ "view_id": sec, "categories": ["cat.doors"] }));
    assert_eq!(tagged.as_array().unwrap().len(), 1, "{tagged}");
    ok(&mut app, "edit.undo", json!({}));

    // In 3D, the sections' and elevations' annotation shows when chosen.
    let view = ok(&mut app, "view.create_3d", json!({}));
    let info = ok(&mut app, "view.annotations_3d", json!({ "view_id": view }));
    let from: Vec<(String, u64, bool)> = info["sources"].as_array().unwrap().iter().map(|s| (s["source"].as_str().unwrap().to_owned(), s["count"].as_u64().unwrap(), s["visible"].as_bool().unwrap())).collect();
    assert_eq!(from, vec![("plans".to_owned(), 28, true), ("sections".to_owned(), 4, false), ("elevations".to_owned(), 5, false)]);
    let shown = |app: &App| {
        let s = store(app);
        riviera_core::annotations_3d::shown(&s, s.get(ElementId(view.as_u64().unwrap())).unwrap())
    };
    assert_eq!(shown(&app).len(), 15, "the plans' notes, tags and spots, as before");
    ok(&mut app, "view.set_3d_annotations", json!({ "view_id": view, "sources": { "sections": true, "elevations": true } }));
    // Their two notes and the elevation's spot; their tags' hosts are tagged in the plan
    // already, so labelled once.
    assert_eq!(shown(&app).len(), 18);
    ok(&mut app, "view.set_3d_annotations", json!({ "view_id": view, "classes": { "dimensions": true } }));
    assert_eq!(shown(&app).len(), 18 + 13 + 4);
    ok(&mut app, "view.set_3d_annotations", json!({ "view_id": view, "sources": { "plans": false } }));
    let tips = shown(&app);
    // Without the plans, the section's and elevation's tags show, at their hosts.
    assert_eq!(tips.len(), 9, "{tips:?}");
    assert!(tips.iter().all(|t| t.source != "plans"));
    assert_eq!(tips.iter().filter(|t| t.class.starts_with("tags:")).count(), 2);
    assert!(app.execute("view.set_3d_annotations", json!({ "view_id": view, "sources": { "sheets": true } }), &Caller::user()).is_err());

    // The section's note stands on its plane (y = 1.5 m); the elevation's is moved back along its
    // view onto the south wall's outer face, by the ray the window casts.
    let s = store(&app);
    let note = |text: &str| tips.iter().find(|t| t.lines == [text]).unwrap_or_else(|| panic!("{text}: {tips:?}")).clone();
    let bedroom = note("BEDROOM");
    assert!(near(bedroom.anchor[1], 1.5, 1e-6) && bedroom.probe.is_none(), "{bedroom:?}");
    assert_eq!(bedroom.view, s.get(ElementId(sec)).unwrap().guid().to_string(), "double-clicking it opens the section");
    let render = note("RENDERED BLOCKWORK");
    assert!(near(render.anchor[0], 5.0, 1e-6) && near(render.anchor[1], -5.0, 1e-6) && near(render.anchor[2], 2.8, 1e-6), "{render:?}");
    let probe = render.probe.expect("an elevation's label finds the model");
    let scene = app.render_scene(doc).unwrap();
    let bvh = riviera_render::bvh::Bvh::build(&scene);
    let v3 = |p: [f64; 3]| glam::Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
    let (mesh, t) = bvh.nearest(v3(render.anchor), v3(probe), 1.0, &|_, _| true).expect("the facade");
    let on = v3(render.anchor) + v3(probe) * t;
    let wall = scene.meshes[mesh].element.and_then(|e| s.get(e)).expect("a model element");
    assert!(riviera_core::walls::wall_recipe(wall).is_some(), "{}", wall.class);
    assert!(on.y > -0.3 && on.y < 0.0, "on the south wall's outer face: {on}");
}

#[test]
fn the_annotated_plan_reads_its_spots_from_the_model() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "annotated_plan");
    let (plan, elev) = (view_id(&mut app, "Level 1", "view.plan"), view_id(&mut app, "South", "view.elevation"));
    let spots = |app: &mut App, view: u64| ok(app, "spot.list", json!({ "view_id": view })).as_array().unwrap().clone();
    let lines = |s: &Value| s["lines"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    // In the plan: the north wall's top at 3 m, and the north-east corner's coordinates, from the
    // project base point (millimetres).
    let p = spots(&mut app, plan);
    assert_eq!(p.len(), 2, "{p:?}");
    let elevation = p.iter().find(|s| s["data"]["spotKind"] == "elevation").unwrap();
    assert_eq!(lines(elevation), ["+3000"]);
    let coordinate = p.iter().find(|s| s["data"]["spotKind"] == "coordinate").unwrap();
    assert_eq!(lines(coordinate), ["N 6000", "E 10000"]);
    // In the elevation: the wall's top and bottom where its face was found along the view.
    let e = spots(&mut app, elev);
    assert_eq!(lines(&e[0]), ["T +3000", "B ±0"], "{e:?}");
    assert!(f(&e[0]["point"][1]) > -0.3 && f(&e[0]["point"][1]) < 0.0, "on the wall's outer face: {}", e[0]["point"]);
    // Drawn with the plan and printed.
    let doc = app.active().unwrap();
    let drawing = app.plan_drawing(doc, ElementId(plan)).unwrap();
    assert!(drawing.labels.iter().any(|l| l.text == "+3000") && drawing.labels.iter().any(|l| l.text == "E 10000"));
    // They follow the model: a taller north wall reads higher; relative to the survey point, the
    // shared height.
    let s = store(&app);
    let north = s.iter().find(|w| riviera_core::walls::wall_recipe(w).is_some_and(|r| near(r.curve.start[1], 6.0, 1e-9) && near(r.curve.end[1], 6.0, 1e-9))).unwrap().id();
    ok(&mut app, "wall.set_constraints", json!({ "wall_id": north, "top_constraint": { "unconnected": 3.5 } }));
    let p = spots(&mut app, plan);
    let elevation = p.iter().find(|s| s["data"]["spotKind"] == "elevation").unwrap().clone();
    assert_eq!(lines(&elevation), ["+3500"]);
    ok(&mut app, "coordinates.set_survey_point", json!({ "point": [0.0, 0.0, 0.0], "shared_coords": [500000.0, 200000.0, 45.0] }));
    ok(&mut app, "spot.set", json!({ "annotation_ids": [elevation["id"]], "base": "survey" }));
    let p = spots(&mut app, plan);
    let elevation = p.iter().find(|s| s["data"]["spotKind"] == "elevation").unwrap().clone();
    assert_eq!(lines(&elevation), ["+48500"]);
    // A spot whose element is no longer under it keeps its place and is orphaned.
    ok(&mut app, "element.move", json!({ "element_ids": [north], "vector": [0.0, 2.0, 0.0] }));
    let p = spots(&mut app, plan);
    let elevation = p.iter().find(|s| s["data"]["spotKind"] == "elevation").unwrap();
    assert_eq!(elevation["orphaned"], true, "{elevation}");
    // Only in plans, sections and elevations, and on model elements.
    let view = ok(&mut app, "view.create_3d", json!({}));
    assert!(app.execute("spot.create_elevation", json!({ "view_id": view, "point": [0, 0, 0] }), &Caller::user()).is_err());
    assert!(app.execute("spot.create_elevation", json!({ "view_id": plan, "ref": plan, "point": [0, 0, 0] }), &Caller::user()).is_err());
    // In 3D, at the point they read.
    let s = store(&app);
    let tips = riviera_core::annotations_3d::tips(&s);
    assert_eq!(tips.iter().filter(|t| t.class == "spots").count(), 3);
}

#[test]
fn the_house_reads_its_roof_slope() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "house");
    let plan = view_id(&mut app, "Level 2", "view.plan");
    let spots = |app: &mut App, view: u64| ok(app, "spot.list", json!({ "view_id": view })).as_array().unwrap().clone();
    // The east hip of the 30° roof, from the plan: 57.7 %, downhill to the east.
    let s = spots(&mut app, plan);
    assert_eq!(s.len(), 1, "{s:?}");
    assert_eq!(s[0]["lines"], json!(["57.7 %"]));
    assert!(near(f(&s[0]["downhill"][0]), 1.0, 1e-6) && near(f(&s[0]["downhill"][1]), 0.0, 1e-6), "{}", s[0]["downhill"]);
    ok(&mut app, "spot.set", json!({ "annotation_ids": [s[0]["id"]], "slope_format": "degrees" }));
    assert_eq!(spots(&mut app, plan)[0]["lines"], json!(["30°"]));
    ok(&mut app, "spot.set", json!({ "annotation_ids": [s[0]["id"]], "slope_format": "ratio" }));
    assert_eq!(spots(&mut app, plan)[0]["lines"], json!(["1 : 1.7"]));
    // The triangle is for sections and elevations.
    assert!(app.execute("spot.set", json!({ "annotation_ids": [s[0]["id"]], "representation": "triangle" }), &Caller::user()).is_err());
    // In a section across the house, looking south, the roof's cut profile reads the same
    // slope as a triangle; downhill (east) is to the viewer's left, and down.
    let top = s[0]["point"].as_array().unwrap().iter().map(f).collect::<Vec<_>>();
    let section = ok(&mut app, "view.create_section", json!({ "start": [-2.0, 3.5], "end": [12.0, 3.5] }));
    let roof = s[0]["data"]["element"].as_str().unwrap().to_owned();
    ok(&mut app, "spot.create_slope", json!({ "view_id": section, "ref": roof, "point": [top[0], 3.5, top[2]], "representation": "triangle" }));
    let cut = spots(&mut app, section.as_u64().unwrap());
    assert_eq!(cut[0]["lines"], json!(["57.7 %"]), "{cut:?}");
    assert!(f(&cut[0]["downhill"][0]) < 0.0 && f(&cut[0]["downhill"][1]) < 0.0, "{}", cut[0]["downhill"]);
    // A wall's cut face is vertical: refused.
    let st = store(&app);
    let west = st.iter().find(|w| riviera_core::walls::wall_recipe(w).is_some_and(|r| near(r.curve.start[0], 0.0, 1e-9) && near(r.curve.end[0], 0.0, 1e-9))).unwrap().id();
    let err = app.execute("spot.create_slope", json!({ "view_id": section, "ref": west, "point": [0.0, 3.5, 1.5] }), &Caller::user()).unwrap_err();
    assert!(format!("{err:?}").contains("spot.vertical"), "{err:?}");
    // It follows the roof: a 45° roof reads 100 %.
    ok(&mut app, "roof.set_slope", json!({ "roof_id": roof, "slope": "45°" }));
    assert_eq!(spots(&mut app, plan)[0]["lines"], json!(["1 : 1"]));
}

#[test]
fn the_managed_project_keynotes_its_door_window_and_partition() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "managed_project");
    let plan = view_id(&mut app, "Level 1", "view.plan");
    let list = |app: &mut App| ok(app, "keynote.list", json!({ "view_id": plan })).as_array().unwrap().clone();
    let by_key = |l: &[Value], key: &str| l.iter().find(|k| k["key"] == key).cloned().unwrap_or_else(|| panic!("{key}: {l:?}"));
    let k = list(&mut app);
    assert_eq!(k.len(), 3, "{k:?}");
    // The door's and window's from their types; the partition's picked from the table.
    let door = by_key(&k, "08 11 13");
    assert_eq!((door["lines"].clone(), door["text"].clone(), door["missing"].clone()), (json!(["08 11 13"]), json!("Hollow metal doors and frames"), json!(false)));
    assert_eq!(door["frame"], "box");
    assert_eq!(by_key(&k, "08 51 13")["lines"], json!(["08 51 13"]));
    let user = by_key(&k, "09 21 16");
    assert_eq!((user["data"]["mode"].clone(), user["frame"].clone()), (json!("user"), json!("none")));
    // Drawn with the plan, a leader to each element.
    let doc = app.active().unwrap();
    let drawing = app.plan_drawing(doc, ElementId(plan)).unwrap();
    assert!(drawing.labels.iter().any(|l| l.text == "08 11 13") && drawing.labels.iter().any(|l| l.text == "09 21 16"));
    // Live: the door type's keynote changes, and the text style reads the table, which edits
    // and reloads.
    let host = door["host"].as_u64().unwrap();
    ok(&mut app, "param.set", json!({ "element_ids": [host], "param_ref": "type.keynote", "value": "09 21 16" }));
    ok(&mut app, "keynote.set", json!({ "annotation_ids": [door["id"]], "style": "text" }));
    let k = list(&mut app);
    let door = k.iter().find(|x| x["id"] == door["id"]).unwrap();
    assert_eq!(door["lines"], json!(["Gypsum board assemblies"]));
    // A key the table does not have reads "?" and is listed as missing.
    ok(&mut app, "keynote.set", json!({ "annotation_ids": [user["id"]], "key": "99 99 99" }));
    let user = list(&mut app).into_iter().find(|x| x["id"] == user["id"]).unwrap();
    assert_eq!((user["lines"].clone(), user["missing"].clone()), (json!(["?"]), json!(true)));
    // An element keynote needs its element; a user keynote its key.
    assert!(app.execute("keynote.create", json!({ "view_id": plan, "position": [0, 0] }), &Caller::user()).is_err());
    assert!(app.execute("keynote.create", json!({ "view_id": plan, "mode": "user", "host_ref": host, "position": [0, 0] }), &Caller::user()).is_err());
    // In 3D, key and text at their elements.
    let s = store(&app);
    let tips: Vec<_> = riviera_core::annotations_3d::tips(&s).into_iter().filter(|t| t.class == "keynotes").collect();
    assert_eq!(tips.len(), 3);
    assert!(tips.iter().any(|t| t.lines == ["08 51 13 Aluminium windows"]), "{tips:?}");
}

#[test]
fn the_managed_project_lists_its_keynotes_per_sheet() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "managed_project");
    let s = store(&app);
    let legend = s.iter().find(|e| e.name.as_deref() == Some("Keynote Legend")).expect("the legend").id();
    let sheet = s.iter().find(|e| e.name.as_deref() == Some("Plan and Keynotes")).expect("the sheet").id();
    let rows = |app: &mut App, sheet: Option<ElementId>| {
        let mut args = json!({ "schedule_id": legend });
        if let Some(s) = sheet {
            args["sheet_id"] = json!(s);
        }
        let t = ok(app, "schedule.get_table", args);
        t["rows"].as_array().unwrap().iter().map(|r| r["cells"].as_array().unwrap().iter().map(|c| c["text"].as_str().unwrap().to_owned()).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    // Every key the plan's keynotes show, in order, with its text.
    let all = rows(&mut app, None);
    assert_eq!(all, vec![
        vec!["08 11 13".to_owned(), "Hollow metal doors and frames".to_owned()],
        vec!["08 51 13".to_owned(), "Aluminium windows".to_owned()],
        vec!["09 21 16".to_owned(), "Gypsum board assemblies".to_owned()],
    ]);
    assert_eq!(rows(&mut app, Some(sheet)), all, "the sheet has the plan");
    // A second sheet with a section and its own keynote lists only that one.
    let plan = view_id(&mut app, "Level 1", "view.plan");
    let section = ok(&mut app, "view.create_section", json!({ "start": [-1.0, 4.0], "end": [13.0, 4.0] }));
    let st = store(&app);
    let partition = st.iter().find(|w| riviera_core::walls::wall_recipe(w).is_some_and(|r| near(r.curve.start[1], 0.0, 1e-9) && near(r.curve.end[1], 8.0, 1e-9))).unwrap().id();
    ok(&mut app, "keynote.create", json!({ "view_id": section, "mode": "user", "key": "09", "host_ref": partition, "position": [9.0, 2.0] }));
    let other = ok(&mut app, "sheet.create", json!({ "name": "Section", "size": "A3" }));
    ok(&mut app, "sheet.place_view", json!({ "sheet_id": other, "view_id": section, "position": [200, 150] }));
    ok(&mut app, "sheet.place_schedule", json!({ "sheet_id": other, "schedule_id": legend, "position": [320, 250] }));
    assert_eq!(rows(&mut app, Some(ElementId(other.as_u64().unwrap()))), vec![vec!["09".to_owned(), "Finishes".to_owned()]]);
    assert_eq!(rows(&mut app, Some(sheet)).len(), 3, "the first sheet's are unchanged");
    assert_eq!(rows(&mut app, None).len(), 4, "on its own it lists them all");
    // Not filtering by sheet, every copy lists them all; its columns are its own.
    ok(&mut app, "view.set_keynote_legend", json!({ "schedule_id": legend, "filter_by_sheet": false }));
    assert_eq!(rows(&mut app, Some(ElementId(other.as_u64().unwrap()))).len(), 4);
    let err = app.execute("schedule.set_fields", json!({ "schedule_id": legend, "fields": ["type"] }), &Caller::user()).unwrap_err();
    assert!(format!("{err:?}").contains("schedule.keynote_legend"), "{err:?}");
    let _ = plan;
}

#[test]
fn the_annotated_plan_legend_draws_its_types() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "annotated_plan");
    let legend = view_id(&mut app, "Types Legend", "view.legend");
    let items = |app: &mut App| {
        let l = ok(app, "legend.list", json!({ "view_id": legend }));
        assert_eq!(l["failed"], json!([]), "{l}");
        l["items"].as_array().unwrap().iter().map(|i| {
            let (lo, hi) = (&i["lo"], &i["hi"]);
            (i["id"].as_u64().unwrap(), f(&hi[0]) - f(&lo[0]), f(&hi[1]) - f(&lo[1]))
        }).collect::<Vec<_>>()
    };
    let i = items(&mut app);
    assert_eq!(i.len(), 5, "{i:?}");
    let s = store(&app);
    let wall_type = s.iter().find(|e| e.class == "IfcWallType").unwrap().id();
    let width = riviera_core::walls::regenerate(&s, s.iter().find(|w| riviera_core::walls::wall_recipe(w).is_some()).unwrap()).unwrap().width;
    // The wall in plan: 1.5 m long, as wide as the type; in section: as wide, 3 m high.
    let (_, pw, ph) = i[0];
    assert!(near(pw, 1.5, 0.02) && near(ph, width, 0.02), "plan {pw} × {ph}, the wall {width} wide");
    let (_, sw, sh) = i[1];
    assert!(near(sw, width, 0.02) && near(sh, 3.0, 0.02), "section {sw} × {sh}");
    // The door in plan shows its swing (deeper than the wall); from the front its wall, 3 m high.
    let (_, _, dh) = i[2];
    assert!(dh > width + 0.5, "the swing: {dh}");
    let (_, fw, fh) = i[3];
    assert!(near(fh, 3.0, 0.02) && fw > 1.5, "door front {fw} × {fh}");
    // Drawn on the sheet and in PDF output, and it can go on a second sheet too.
    let doc = app.active().unwrap();
    let drawing = riviera_app::legends::legend_drawing(&s, s.get(ElementId(legend)).unwrap()).unwrap();
    assert!(drawing.drawing.labels.iter().any(|l| l.text == "WALL, DOOR AND WINDOW TYPES"));
    assert!(drawing.drawing.graphics.lines.iter().map(|l| l.segments.len()).sum::<usize>() > 20);
    let other = ok(&mut app, "sheet.create", json!({ "name": "Legends", "size": "A3" }));
    ok(&mut app, "sheet.place_view", json!({ "sheet_id": other, "view_id": legend }));
    assert!(app.sheet_drawing(doc, ElementId(other.as_u64().unwrap())).is_ok());
    // A thicker wall type draws thicker: the type, not a model element.
    ok(&mut app, "compound.set_layers", json!({ "type_id": wall_type, "layers": [
        { "function": "finish1", "thickness": "20 mm" }, { "function": "structure", "thickness": "200 mm" }, { "function": "finish1", "thickness": "20 mm" }] }));
    let (_, pw2, ph2) = items(&mut app)[0];
    assert!(near(pw2, 1.5, 0.02) && near(ph2, 0.24, 0.01), "after layering: {pw2} × {ph2}");
    // Legend components only in legends, of types a legend can draw.
    let plan = view_id(&mut app, "Level 1", "view.plan");
    assert!(app.execute("legend.place_component", json!({ "view_id": plan, "type_id": wall_type, "point": [0, 0] }), &Caller::user()).is_err());
    let level = s.iter().find(|e| e.class == "IfcBuildingStorey").unwrap().id();
    assert!(app.execute("legend.place_component", json!({ "view_id": legend, "type_id": level, "point": [0, 0] }), &Caller::user()).is_err());
}

#[test]
fn cropped_views_draw_only_their_crop_region() {
    let work = tempfile::tempdir().unwrap();
    // The views sample's cropped plan: nothing drawn east of x = 5 m.
    let mut app = open(work.path(), "views_inspection");
    let doc = app.active().unwrap();
    let cropped = view_id(&mut app, "Level 1 - Cropped", "view.plan");
    let d = app.plan_drawing(doc, ElementId(cropped)).unwrap();
    let xs: Vec<f32> = d.graphics.lines.iter().flat_map(|l| l.segments.iter().flat_map(|s| [s[0][0], s[1][0]])).collect();
    assert!(!xs.is_empty() && xs.iter().all(|x| *x >= -1.0 - 1e-4 && *x <= 5.0 + 1e-4), "{:?}", xs.iter().cloned().fold(f32::MIN, f32::max));
    let level1 = view_id(&mut app, "Level 1", "view.plan");
    let whole = app.plan_drawing(doc, ElementId(level1)).unwrap();
    let wx = whole.graphics.lines.iter().flat_map(|l| l.segments.iter().flat_map(|s| [s[0][0], s[1][0]])).fold(f32::MIN, f32::max);
    assert!(wx > 9.0, "the uncropped plan runs east: {wx}");
    // The crop region is drawn (visible), its fills clipped too.
    assert!(d.graphics.poche.iter().flat_map(|m| &m.positions).all(|p| p[0] <= 5.0 + 1e-4));

    // The annotated plan cropped to its living room (0..6 × 0..6): the kitchen's and bedroom's
    // tags go with their rooms; the annotation crop (5 mm at 1 : 100) hides the title note below
    // the plan and the dimension values outside it, and cuts the dimension lines.
    let mut app = open(work.path(), "annotated_plan");
    let doc = app.active().unwrap();
    let plan = view_id(&mut app, "Level 1", "view.plan");
    ok(&mut app, "view.set_crop", json!({ "view_id": plan, "shape": { "min": [0.0, 0.0], "max": [6.0, 6.0] }, "visible": false }));
    let d = app.plan_drawing(doc, ElementId(plan)).unwrap();
    let texts: Vec<&str> = d.labels.iter().map(|l| l.text.as_str()).collect();
    assert!(texts.contains(&"LIVING") || texts.contains(&"Living"), "{texts:?}");
    assert!(!texts.iter().any(|t| t.eq_ignore_ascii_case("kitchen") || t.eq_ignore_ascii_case("bedroom")), "{texts:?}");
    ok(&mut app, "view.set_annotation_crop", json!({ "view_id": plan, "enabled": true, "offsets": [5, 5, 5, 5] }));
    let d = app.plan_drawing(doc, ElementId(plan)).unwrap();
    let texts: Vec<&str> = d.labels.iter().map(|l| l.text.as_str()).collect();
    assert!(!texts.iter().any(|t| t.contains("GROUND FLOOR PLAN")), "the title note is outside: {texts:?}");
    let ys: Vec<f32> = d.annotation.iter().flat_map(|l| l.segments.iter().flat_map(|s| [s[0][1], s[1][1]])).collect();
    assert!(ys.iter().all(|y| *y >= -0.5 - 1e-4 && *y <= 6.5 + 1e-4), "annotation inside the annotation crop");
    // Off again: everything back.
    ok(&mut app, "view.set_crop", json!({ "view_id": plan, "enabled": false }));
    let d = app.plan_drawing(doc, ElementId(plan)).unwrap();
    assert!(d.labels.iter().any(|l| l.text.contains("GROUND FLOOR PLAN")));
    // Reset fits the model; 3D views cannot be cropped.
    ok(&mut app, "view.reset_crop", json!({ "view_id": plan }));
    let s = store(&app);
    let c = riviera_core::crop::crop_of(s.get(ElementId(plan)).unwrap()).unwrap();
    assert!(c.min[0] < -0.5 && c.max[0] > 10.5 && c.max[1] > 6.5, "{c:?}");
    // Size Crop: about the centre, one step, with the annotation crop's offsets.
    let centre = [(c.min[0] + c.max[0]) / 2.0, (c.min[1] + c.max[1]) / 2.0];
    ok(&mut app, "view.size_crop", json!({ "view_id": plan, "width": 4.0, "height": 3.0, "annotation_offsets": [2, 3, 4, 5] }));
    let s = store(&app);
    let e = s.get(ElementId(plan)).unwrap();
    let sized = riviera_core::crop::crop_of(e).unwrap();
    for (i, c) in centre.iter().enumerate() {
        assert!(((sized.min[i] + sized.max[i]) / 2.0 - c).abs() < 1e-9, "{sized:?}");
    }
    assert!((sized.max[0] - sized.min[0] - 4.0).abs() < 1e-9 && (sized.max[1] - sized.min[1] - 3.0).abs() < 1e-9);
    assert_eq!(riviera_core::crop::annotation_crop_of(e).offsets, [2.0, 3.0, 4.0, 5.0]);
    assert!(app.execute("view.size_crop", json!({ "view_id": plan, "width": 0.0 }), &Caller::user()).is_err());
    ok(&mut app, "edit.undo", json!({}));
    assert_eq!(riviera_core::crop::crop_of(store(&app).get(ElementId(plan)).unwrap()).unwrap(), c, "one undo step");
    let v3 = ok(&mut app, "view.create_3d", json!({}));
    assert!(app.execute("view.set_crop", json!({ "view_id": v3, "enabled": true }), &Caller::user()).is_err());
}

#[test]
fn a_plan_assigned_to_a_scope_box_is_cropped_to_it() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "views_inspection");
    let doc = app.active().unwrap();
    // The East Half box runs from x = 4.6 to 11 m (y −1 to 8): its plan draws only there.
    let east = view_id(&mut app, "Level 1 - East Half", "view.plan");
    let xs = |app: &App| {
        let d = app.plan_drawing(doc, ElementId(east)).unwrap();
        d.graphics.lines.iter().flat_map(|l| l.segments.iter().flat_map(|s| [s[0][0], s[1][0]])).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)))
    };
    let (lo, hi) = xs(&app);
    assert!(lo >= 4.6 - 1e-3 && hi <= 11.0 + 1e-3, "{lo} .. {hi}");
    // Its region cannot be set by hand; switching the crop off shows the whole plan.
    let err = app.execute("view.set_crop", json!({ "view_id": east, "shape": { "min": [0, 0], "max": [3, 3] } }), &Caller::user()).unwrap_err();
    assert!(format!("{err:?}").contains("view.crop_follows_scope_box"), "{err:?}");
    ok(&mut app, "view.set_crop", json!({ "view_id": east, "enabled": false }));
    let (lo, _) = xs(&app);
    assert!(lo < 1.0, "the whole plan: from {lo}");
    // On again, and the box moved west: the crop follows it.
    ok(&mut app, "view.set_crop", json!({ "view_id": east, "enabled": true }));
    let s = store(&app);
    let b = s.iter().find(|e| e.name.as_deref() == Some("East Half")).unwrap().id();
    ok(&mut app, "element.move", json!({ "element_ids": [b], "vector": [-2.0, 0.0, 0.0] }));
    let (lo, hi) = xs(&app);
    assert!(lo >= 2.6 - 1e-3 && hi <= 9.0 + 1e-3 && lo < 4.0, "{lo} .. {hi}");

    // An elevation assigned to the box is cropped to it seen from the side: the South elevation
    // (looking north, x to the east) shows only the box's width, from its bottom to its top.
    let south = view_id(&mut app, "South", "view.elevation");
    let whole = app.section_drawing(doc, ElementId(south)).unwrap();
    let span = |d: &riviera_app::output::PlanDrawing| d.graphics.lines.iter().flat_map(|l| l.segments.iter().flat_map(|s| [s[0][0], s[1][0]])).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let (wlo, whi) = span(&whole);
    ok(&mut app, "view.assign_scope_box", json!({ "view_ids": [south], "scope_box_id": b }));
    let s = store(&app);
    let e = s.get(ElementId(south)).unwrap();
    assert!(riviera_core::crop::follows_scope_box(&s, e));
    let c = riviera_core::crop::effective(&s, e).unwrap();
    assert!((c.max[0] - c.min[0] - 6.4).abs() < 1e-6, "the box's width: {c:?}");
    let sb = riviera_core::scope_boxes::recipe(s.get(b).unwrap()).unwrap();
    assert!((c.min[1] - sb.bottom).abs() < 1e-6 && (c.max[1] - sb.bottom - sb.height).abs() < 1e-6, "{c:?} {sb:?}");
    let (lo, hi) = span(&app.section_drawing(doc, ElementId(south)).unwrap());
    assert!(lo >= c.min[0] as f32 - 1e-3 && hi <= c.max[0] as f32 + 1e-3, "{lo} .. {hi} in {c:?}");
    assert!(hi - lo < whi - wlo - 1.0, "narrower than the whole elevation ({wlo} .. {whi})");
}

#[test]
fn hide_in_view_is_saved_with_the_view_and_printed_so() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "views_inspection");
    let doc = app.active().unwrap();
    let plan = view_id(&mut app, "Level 1", "view.plan");
    let s = store(&app);
    let walls: Vec<ElementId> = s.iter().filter(|e| riviera_core::walls::wall_recipe(e).is_some()).map(|e| e.id()).collect();
    let doors: Vec<ElementId> = s.iter().filter(|e| riviera_core::inserts::kind_of(e) == Some(riviera_core::inserts::Kind::Door)).map(|e| e.id()).collect();
    assert!(walls.len() > 2 && !doors.is_empty());
    let segments = |app: &App| app.plan_drawing(doc, ElementId(plan)).unwrap().graphics.lines.iter().map(|l| l.segments.len()).sum::<usize>();
    let whole = segments(&app);

    // One wall hidden: the printed plan loses its lines; the view lists it.
    ok(&mut app, "view.hide", json!({ "view_id": plan, "element_ids": [walls[0]] }));
    let one = segments(&app);
    assert!(one < whole, "{one} < {whole}");
    let listed = ok(&mut app, "view.hidden", json!({ "view_id": plan }));
    assert_eq!(listed["count"], 1, "{listed}");
    assert_eq!(listed["elements"][0]["id"], json!(walls[0]));
    // Other views are not touched.
    let level2 = view_id(&mut app, "Level 2", "view.plan");
    assert!(riviera_core::view_hiding::hidden_in(&store(&app), Some(ElementId(level2))).is_empty());

    // The doors' category: every door goes.
    ok(&mut app, "view.hide", json!({ "view_id": plan, "element_ids": [doors[0]], "by_category": true }));
    let hidden = riviera_core::view_hiding::hidden_in(&store(&app), Some(ElementId(plan)));
    assert!(doors.iter().all(|d| hidden.contains(d)) && hidden.contains(&walls[0]));
    assert!(app.execute("view.hide", json!({ "view_id": plan, "categories": ["cat.nonsense"] }), &Caller::user()).is_err());

    // Undo is one step each; Unhide All shows everything.
    ok(&mut app, "edit.undo", json!({}));
    assert_eq!(riviera_core::view_hiding::hidden_in(&store(&app), Some(ElementId(plan))).len(), 1);
    ok(&mut app, "view.unhide", json!({ "view_id": plan, "all": true }));
    assert_eq!(segments(&app), whole);

    // Apply Hide/Isolate to View: a temporary hide becomes Hide in View and the temporary state
    // clears; an isolation hides everything else that has geometry.
    ok(&mut app, "view.temp_hide", json!({ "view_id": plan, "element_ids": [walls[1]] }));
    let applied = ok(&mut app, "view.temp_apply", json!({ "view_id": plan }));
    assert_eq!(applied["hidden"], 1, "{applied}");
    assert!(app.temp_state(doc, Some(ElementId(plan))).is_empty());
    assert!(riviera_core::view_hiding::hidden_in(&store(&app), Some(ElementId(plan))).contains(&walls[1]));
    ok(&mut app, "view.temp_isolate", json!({ "view_id": plan, "element_ids": [walls[2]] }));
    let applied = ok(&mut app, "view.temp_apply", json!({ "view_id": plan }));
    let hidden = riviera_core::view_hiding::hidden_in(&store(&app), Some(ElementId(plan)));
    assert!(!hidden.contains(&walls[2]) && walls.iter().filter(|w| **w != walls[2]).all(|w| hidden.contains(w)), "{applied}");
    assert!(app.execute("view.temp_apply", json!({ "view_id": plan }), &Caller::user()).is_err(), "nothing left to apply");

    // Saved with the view: it comes back on reopen.
    let path = work.path().join("hidden.ifc");
    ok(&mut app, "file.save_as", json!({ "path": path }));
    let mut again = App::new(AppConfig { live: None, untitled_dir: work.path().join("u-again") });
    ok(&mut again, "file.open", json!({ "path": path }));
    let reopened = store(&again);
    let plan = reopened.iter().find(|e| e.name.as_deref() == Some("Level 1") && riviera_core::views::view_data(e).is_some_and(|d| d.kind == "view.plan")).unwrap().id();
    let guids = |s: &riviera_core::Store, ids: &std::collections::HashSet<ElementId>| ids.iter().map(|i| s.get(*i).unwrap().guid().to_string()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(guids(&reopened, &riviera_core::view_hiding::hidden_in(&reopened, Some(plan))), guids(&store(&app), &hidden));
}

#[test]
fn graphic_overrides_are_saved_with_the_view_and_printed_so() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "views_inspection");
    let doc = app.active().unwrap();
    let plan = view_id(&mut app, "Level 1", "view.plan");
    let s = store(&app);
    let walls: Vec<ElementId> = s.iter().filter(|e| riviera_core::walls::wall_recipe(e).is_some()).map(|e| e.id()).collect();
    // The colours the printed plan draws lines in (a faded one for a halftone element).
    let drawing = |app: &App| {
        let g = app.plan_drawing(doc, ElementId(plan)).unwrap().graphics;
        g.lines.iter().filter(|l| !l.segments.is_empty()).map(|l| l.color.map(|c| (c * 1000.0).round() as i32)).collect::<std::collections::BTreeSet<_>>()
    };
    let before = drawing(&app);

    // Halftone on one wall: the printed plan draws its lines fainter; nothing else changes.
    ok(&mut app, "view.override_elements", json!({ "view_id": plan, "element_ids": [walls[0]], "override": { "halftone": true } }));
    let r = riviera_core::view_overrides::resolved_in(&store(&app), Some(ElementId(plan)));
    assert_eq!(r.len(), 1);
    assert!((r[&walls[0]].line_strength() - 0.5).abs() < 1e-6);
    let faded = drawing(&app);
    assert!(faded.difference(&before).next().is_some(), "the halftone wall prints fainter: {faded:?} vs {before:?}");
    // A category override reaches every wall; the wall's own transparency wins over it.
    ok(&mut app, "view.set_category_override", json!({ "view_id": plan, "category": "cat.walls", "override": { "transparency": 40 } }));
    ok(&mut app, "view.override_elements", json!({ "view_id": plan, "element_ids": [walls[0]], "override": { "transparency": 90 } }));
    let r = riviera_core::view_overrides::resolved_in(&store(&app), Some(ElementId(plan)));
    assert!(walls.iter().all(|w| r.contains_key(w)));
    assert!((r[&walls[0]].opacity - 0.1).abs() < 1e-6 && r[&walls[0]].halftone);
    assert!((r[&walls[1]].opacity - 0.6).abs() < 1e-6 && !r[&walls[1]].halftone);
    assert!(app.execute("view.override_elements", json!({ "view_id": plan, "element_ids": [walls[0]], "override": { "transparency": 140 } }), &Caller::user()).is_err());
    let listed = ok(&mut app, "view.overrides", json!({ "view_id": plan }));
    assert_eq!(listed["elements"].as_array().unwrap().len(), 1, "{listed}");
    ok(&mut app, "view.clear_category_override", json!({ "view_id": plan, "category": "cat.walls" }));
    ok(&mut app, "view.clear_element_overrides", json!({ "view_id": plan, "all": true }));
    assert_eq!(drawing(&app), before);

    // Apply Hide/Isolate to View keeps translucency and ghosting as transparency overrides.
    ok(&mut app, "view.temp_translucent", json!({ "view_id": plan, "element_ids": [walls[1]] }));
    let applied = ok(&mut app, "view.temp_apply", json!({ "view_id": plan }));
    assert_eq!(applied["overridden"], 1, "{applied}");
    let r = riviera_core::view_overrides::resolved_in(&store(&app), Some(ElementId(plan)));
    assert!((r[&walls[1]].opacity - riviera_app::inspect::TRANSLUCENT).abs() < 0.01, "{r:?}");
    ok(&mut app, "view.temp_isolate", json!({ "view_id": plan, "element_ids": [walls[2]], "ghost_others": true }));
    ok(&mut app, "view.temp_apply", json!({ "view_id": plan }));
    let r = riviera_core::view_overrides::resolved_in(&store(&app), Some(ElementId(plan)));
    assert!(!r.contains_key(&walls[2]) && r.contains_key(&walls[3]), "the others ghosted for good");
    assert!(app.temp_state(doc, Some(ElementId(plan))).is_empty());
}

#[test]
fn hiding_an_element_in_a_view_hides_its_tags_there() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "annotated_plan");
    let plan = view_id(&mut app, "Level 1", "view.plan");
    let s = store(&app);
    let view = s.get(ElementId(plan)).unwrap().clone();
    let tagged = |s: &riviera_core::Store| riviera_app::notes::view_notes(s, &view, 100.0, 0.0, None).into_iter().filter_map(|n| n.host).collect::<Vec<_>>();
    let before = tagged(&s);
    let door = *before.iter().find(|h| riviera_core::inserts::kind_of(s.get(**h).unwrap()) == Some(riviera_core::inserts::Kind::Door)).expect("a tagged door");
    ok(&mut app, "view.hide", json!({ "view_id": plan, "element_ids": [door] }));
    let after = tagged(&store(&app));
    assert!(!after.contains(&door), "the door's tag goes with it");
    assert_eq!(after.len(), before.iter().filter(|h| **h != door).count(), "the other tags stay");
    // Another view's tags of it are not touched.
    let other = store(&app).iter().filter(|e| riviera_core::views::is_view(e) && e.id() != ElementId(plan)).map(|e| e.id()).collect::<Vec<_>>();
    assert!(other.iter().all(|v| riviera_core::view_hiding::hidden_in(&store(&app), Some(*v)).is_empty()));
}

#[test]
fn the_greenhouses_sample_keeps_its_enclosures() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "greenhouses");
    let s = store(&app);
    let enclosures: Vec<_> = s.iter().filter_map(|e| riviera_core::enclosures::recipe(e).map(|r| (e.id(), r))).collect();
    assert_eq!(enclosures.len(), 6);
    let mut seen = Vec::new();
    for (id, r) in &enclosures {
        let info = ok(&mut app, "enclosure.get", json!({ "enclosure_id": id }));
        let n = |k: &str| info[k].as_array().map_or(0, Vec::len);
        seen.push((r.form, n("roofs"), n("curtain_walls"), n("walls"), n("gutters"), n("posts") + n("beams")));
        // Every part is still there and names its enclosure.
        assert_eq!(n("roofs") + n("curtain_walls") + n("walls") + n("gutters") + n("posts") + n("beams") + n("doors") + n("screens"), r.parts.len(), "{info}");
    }
    seen.sort_by_key(|s| (s.1, s.5, format!("{:?}", s.0)));
    use riviera_core::enclosures::Form;
    // Posts at every bay line and a gutter beam on each line: the hobby house's 6 m in 1.2 m bays
    // on its two eaves (6 × 2 + 2), the multispan's 16 m in 4 m bays on 4 lines (5 × 4 + 4), the
    // Venlo's 24 m on 3 lines (7 × 3 + 3), the sawtooth's 8 m on 4 lines (3 × 4 + 4). The tunnels: one roof each, four glass walls, no
    // gutters or frame.
    assert_eq!(
        seen,
        vec![
            (Form::Gothic, 1, 4, 0, 0, 0),
            (Form::Hoop, 1, 4, 0, 0, 0),
            (Form::Gable, 1, 4, 0, 2, 14),
            (Form::Sawtooth, 3, 6, 0, 3, 16),
            (Form::Multispan, 3, 4, 0, 4, 24),
            (Form::Venlo, 5, 4, 5, 5, 24),
        ]
    );
    // Five growing layouts, each with its pieces; the Venlo's NFT runs are 12 m at most.
    let layouts: Vec<_> = s.iter().filter_map(|e| riviera_core::growing::recipe(e).map(|r| (e.id(), r))).collect();
    assert_eq!(layouts.len(), 5);
    for (id, r) in &layouts {
        let sum = ok(&mut app, "growing.summary", json!({ "layout_id": id }));
        // High-wire gutters' growing surface is the narrow gutters, not the rows of crop.
        let least = if r.system == riviera_core::growing::System::HighWire { 10.0 } else { 20.0 };
        assert!(sum["pieces"].as_u64().unwrap() > 0 && sum["share"].as_f64().unwrap() > least, "{:?}: {sum}", r.system);
        if r.system == riviera_core::growing::System::Nft {
            assert!(sum["longest_run"].as_f64().unwrap() <= 12.0 + 1e-9, "{sum}");
        }
    }
    // Lettuce in the Venlo and tomatoes in the sawtooth, each lit to its target in every month.
    let lit: Vec<_> = enclosures.iter().filter(|(id, _)| s.get(*id).and_then(riviera_core::hothouse::climate).is_some()).collect();
    assert_eq!(lit.len(), 2);
    for (id, _) in lit {
        let l = ok(&mut app, "enclosure.crop_light", json!({ "enclosure_id": id }));
        assert_eq!(l["darkest_month"], 12, "{l}");
        assert!(l["lamp_ppfd"].as_f64().unwrap() > 100.0 && l["months"].as_array().unwrap().iter().all(|m| m["meets_target"] == true), "{l}");
    }
    assert_eq!(s.iter().filter(|e| riviera_core::hothouse::lights_recipe(e).is_some()).count(), 2);
    // The Venlo's energy and shade screens, a sheet per span (5 roofs: 2 trusses of 2 and 1).
    let venlo_rec = &enclosures.iter().find(|(_, r)| r.form == riviera_core::enclosures::Form::Venlo).unwrap().1;
    let sheets = s.iter().filter(|e| riviera_core::hothouse::screen_recipe(e).is_some()).count();
    assert_eq!(sheets, 2 * venlo_rec.spans as usize);
    let venlo_id = enclosures.iter().find(|(_, r)| r.form == riviera_core::enclosures::Form::Venlo).unwrap().0;
    let h = ok(&mut app, "enclosure.heat_loss", json!({ "enclosure_id": venlo_id, "outside": -7.0 }));
    assert!(h["with_screen"].as_f64().unwrap() < h["total"].as_f64().unwrap(), "{h}");
    // The geodesic dome: 3V at 5/8, three strut lengths.
    let dome = s.iter().find(|e| riviera_core::geodesic::recipe(e).is_some()).expect("a dome");
    let d = ok(&mut app, "roof.geodesic", json!({ "roof_id": dome.id() }));
    assert_eq!(d["strut_classes"].as_array().unwrap().len(), 3, "{d}");
    // The Venlo's end walls rise into its gables.
    let venlo = enclosures.iter().find(|(_, r)| r.form == Form::Venlo).unwrap();
    let ends: Vec<_> = s.iter().filter(|e| riviera_core::curtain::curtain_recipe(e).is_some_and(|c| !c.attach_top.is_empty())).filter(|e| riviera_core::enclosures::enclosure_of(e) == Some(s.get(venlo.0).unwrap().guid().as_str())).collect();
    assert_eq!(ends.len(), 2);
    let g = riviera_core::curtain::regenerate(&s, ends[0]).unwrap();
    // Up under the ridges (5.5 m + 2 m × tan 22°), short of them by the roof's glazing bars.
    assert!(g.z[1] > venlo.1.ridge() - 0.1 && g.z[1] < venlo.1.ridge(), "{:?} vs ridge {}", g.z, venlo.1.ridge());
}

#[test]
fn the_bathrooms_sample_keeps_its_rooms() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "bathrooms");
    let s = store(&app);
    // The fixtures by kind: two layouts' worth, the roll-in shower, the hot tub and the heater.
    let mut kinds: Vec<String> = riviera_core::bath_rules::fixtures(&s).iter().map(|f| f.kind.label().to_owned()).collect();
    kinds.sort();
    assert_eq!(kinds, ["bath", "hot tub", "lavatory", "lavatory", "sauna heater", "shower", "shower", "steam head", "water closet", "water closet"]);
    // The shower room's drain, and its floor warped to fall to it.
    let drain = s.iter().find(|e| e.param(riviera_core::bath_rules::DRAIN_KEY).is_some()).expect("a drain");
    let floor = drain.param(riviera_core::bath_rules::DRAIN_KEY).unwrap()["floor"].as_str().unwrap().to_owned();
    let floor = s.iter().find(|e| e.guid().to_string() == floor).unwrap();
    assert!(riviera_core::shape_edit::shape_of(floor).is_some(), "the floor falls");
    // The sauna: eight bench modules and an 8 kW heater.
    let benches = s.iter().filter(|e| e.param("@ObjectType").and_then(Value::as_str) == Some("Sauna Bench")).count();
    assert_eq!(benches, 8);
    let heater = s.iter().find(|e| e.param("@ObjectType").and_then(Value::as_str) == Some("Sauna Heater")).unwrap();
    assert!(near(riviera_core::bath_rules::product_number(&s, heater, riviera_core::bath_rules::HEATER_POWER).unwrap(), 8000.0, 1e-6));
    // Its door's vent, and no notice in a house.
    let count = |t: &str| s.iter().filter(|e| e.param("@ObjectType").and_then(Value::as_str) == Some(t)).count();
    assert_eq!((count("Sauna Door Vent"), count("Sauna Notice")), (1, 0));
    // The steam room's generator outside it.
    assert_eq!(s.iter().filter(|e| riviera_core::bath_rules::is_steam_generator(e)).count(), 1);
    // The steam room's ceiling slopes 2 in per ft.
    let head = riviera_core::bath_rules::fixtures(&s).into_iter().find(|f| f.kind == riviera_core::bath_rules::FixtureKind::SteamHead).unwrap();
    let room = riviera_core::bath_rules::room_around(&s, &head).unwrap();
    let n = room.outline.len() as f64;
    let middle = [room.outline.iter().map(|q| q[0]).sum::<f64>() / n, room.outline.iter().map(|q| q[1]).sum::<f64>() / n];
    let (_, slope) = riviera_core::bath_rules::ceiling_over(&s, &head.level, middle).expect("a ceiling");
    assert!(near(slope, 0.1667, 1e-3), "{slope}");
    // Check Bathrooms finds only the hot tub's pad note; the waterproofing is scheduled.
    let found = ok(&mut app, "bath.check", json!({}));
    let found: Vec<(String, String)> = found.as_array().unwrap().iter().map(|f| (f["severity"].as_str().unwrap().to_owned(), f["kind"].as_str().unwrap().to_owned())).collect();
    assert_eq!(found, [("note".to_owned(), "load".to_owned())]);
    let w = ok(&mut app, "bath.waterproofing", json!({}));
    assert!(f(&w["wall_area"]) > 5.0 && f(&w["floor_area"]) > 1.0, "{w}");
    // The full bath's four interior elevations, and two sheets: the elevations and the schedules.
    let elevations = views(&mut app).into_iter().filter(|(n, k, _)| n.starts_with("Full bath - ") && k == "view.elevation").count();
    assert_eq!(elevations, 4);
    let sheets: Vec<_> = s.iter().filter_map(riviera_core::sheets::sheet_data).collect();
    assert_eq!(sheets.iter().map(|d| (d.viewports.len(), d.schedules.len())).collect::<Vec<_>>(), [(4, 0), (0, 2)]);
}

#[test]
fn the_elevators_sample_keeps_its_cars_and_hoistways() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "elevators");
    let list = ok(&mut app, "elevator.list", json!({}));
    let list = list.as_array().unwrap();
    // Two 3500 lb cars serving five levels, and a 2000 lb hydraulic car serving two.
    let mut cars: Vec<(f64, usize, String)> = list.iter().map(|e| (f(&e["load"]), e["levels"].as_array().unwrap().len(), e["drive"].as_str().unwrap().to_owned())).collect();
    cars.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(cars, [(907.0, 2, "hydraulic".to_owned()), (1588.0, 5, "mrl_traction".to_owned()), (1588.0, 5, "mrl_traction".to_owned())]);
    // Each member is still there after the round trip: 4 walls and an entrance per level.
    let s = store(&app);
    for e in list {
        let el = riviera_core::elevators::elevator(s.get(riviera_core::ElementId(e["elevator"].as_u64().unwrap())).unwrap()).unwrap();
        assert_eq!((el.walls.len(), el.entrances.len()), (4, el.levels.len()));
    }
    // Controllers in closets at the top for the pair, pump unit and controller in a pump room for
    // the hydraulic car; the schedule's three rows give each motor's estimated power.
    let mut equipment: Vec<usize> = list.iter().map(|e| e["equipment"].as_array().map_or(0, Vec::len)).collect();
    equipment.sort();
    assert_eq!(equipment, [1, 1, 2]);
    let sched = s.iter().find(|e| e.name.as_deref() == Some("Elevator Schedule")).expect("the schedule").id();
    let t = ok(&mut app, "schedule.get_table", json!({ "schedule_id": sched.0 }));
    assert_eq!(t["rows"].as_array().map(Vec::len), Some(3), "{t:#}");
    assert!(t.to_string().contains("12.2 kW"), "{t:#}");
    // Nothing in the hoistways, landings or machine spaces, nothing overlapping, nothing to report.
    assert_eq!(ok(&mut app, "elevator.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
}

#[test]
fn the_lifts_sample_keeps_each_kind() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "lifts");
    let list = ok(&mut app, "elevator.list", json!({}));
    let mut kinds: Vec<(String, f64, usize)> = list.as_array().unwrap().iter().map(|e| (e["kind"].as_str().unwrap().to_owned(), f(&e["load"]), e["entrances"].as_array().unwrap().len())).collect();
    kinds.sort_by(|a, b| a.0.cmp(&b.0));
    let want = [("dumbwaiter", 227.0, 3), ("freight", 1134.0, 2), ("hospital", 2268.0, 4), ("lula", 635.0, 2), ("platform_lift", 340.0, 2), ("residence", 454.0, 2), ("vehicle", 3629.0, 2)];
    assert_eq!(kinds, want.map(|(k, l, n)| (k.to_owned(), l, n)));
    // The one finding: the hospital car's area, a note.
    let found = ok(&mut app, "elevator.check", json!({}));
    let found: Vec<(&str, &str)> = found.as_array().unwrap().iter().map(|x| (x["kind"].as_str().unwrap(), x["severity"].as_str().unwrap())).collect();
    assert_eq!(found, [("car_area", "note")]);
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
}

#[test]
fn the_panoramic_sample_keeps_its_glass_cars_and_hoistways() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "panoramic");
    let list = ok(&mut app, "elevator.list", json!({}));
    let mut cars: Vec<(String, String, bool)> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["drive"].as_str().unwrap().to_owned(), e["glazing"]["glass"].as_str().unwrap().to_owned(), e["hoistway_enclosure"] == "glass"))
        .collect();
    cars.sort();
    assert_eq!(cars, [("hydraulic".to_owned(), "rear_sides".to_owned(), true), ("mrl_traction".to_owned(), "rear".to_owned(), false), ("mrl_traction".to_owned(), "rear_sides".to_owned(), true)]);
    // Two glass hoistways of three curtain walls each survive the round trip as members.
    let s = store(&app);
    let curtains = s.iter().filter(|e| riviera_core::curtain::curtain_recipe(e).is_some()).count();
    assert_eq!(curtains, 6);
    // One note: the four-level glass hoistway's fire-rated glazing; nothing in the way.
    let f = ok(&mut app, "elevator.check", json!({}));
    assert_eq!(f.as_array().unwrap().iter().map(|x| (x["kind"].as_str().unwrap(), x["severity"].as_str().unwrap())).collect::<Vec<_>>(), [("glass", "note")]);
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
}

#[test]
fn the_traffic_sample_has_a_slow_bank_and_a_fast_one() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "traffic");
    // Two groups by speed: four cars at 1.0 m/s and six at 2.5 m/s, both over ten floors.
    let groups = ok(&mut app, "elevator.traffic", json!({}));
    let mut seen: Vec<(u64, f64)> = groups.as_array().unwrap().iter().map(|g| (g["cars"].as_u64().unwrap(), f(&g["speed"]))).collect();
    seen.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(seen, [(4, 1.0), (6, 2.5)]);
    // Sharing floors, both need 120 % of 12 %; the slow bank's interval is over 30 s.
    let slow = groups.as_array().unwrap().iter().find(|g| g["cars"] == 4).unwrap();
    assert!(f(&slow["interval"]) > 30.0 && (f(&slow["target_handling"]) - 0.144).abs() < 1e-9, "{slow:#}");
    // The fast bank alone, for 1,200 people, meets the office targets.
    let fast: Vec<Value> = groups.as_array().unwrap().iter().find(|g| g["cars"] == 6).unwrap()["elevators"].as_array().unwrap().clone();
    let b = ok(&mut app, "elevator.traffic", json!({ "elevators": fast, "population": 1200 }));
    assert_eq!(b[0]["meets"], true, "{b:#}");
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
}

#[test]
fn the_station_sample_keeps_its_transit_pair_and_run_off() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "station");
    let list = ok(&mut app, "escalator.list", json!({}));
    let units: Vec<(String, f64)> = list.as_array().unwrap().iter().map(|e| (e["context"].as_str().unwrap().to_owned(), f(&e["speed"]))).collect();
    assert_eq!(units, [("transit".to_owned(), 0.65), ("transit".to_owned(), 0.65)]);
    let zones = ok(&mut app, "clearance.list", json!({}));
    assert_eq!(zones.as_array().unwrap().iter().filter(|z| z["kind"] == "escalator_run_off").count(), 4);
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
    // The NFPA 130 way out, drawn in both plans: platform to escalator, escalator to exit.
    let paths = ok(&mut app, "path_of_travel.list", json!({}));
    assert_eq!(paths.as_array().unwrap().len(), 2, "{paths:#}");
    // Its platform clears within NFPA 130's 4 and 6 minutes.
    let levels = ok(&mut app, "level.list", json!({}));
    let (platform, concourse) = (levels[0]["id"].clone(), levels[1]["id"].clone());
    let c = ok(&mut app, "egress.platform_clearing", json!({ "level": platform, "load": 500, "remote": [64.0, 4.0], "safety": { "point": [64.0, 20.0], "level": concourse } }));
    println!("platform {:.2} min, walking {:.2} + waiting {:.2} = {:.2} min", f(&c["platform_time"]), f(&c["walking_time"]), f(&c["wait"]), f(&c["safety_time"]));
    assert_eq!((c["meets_platform"].clone(), c["meets_safety"].clone()), (json!(true), json!(true)), "{c:#}");
    // Worked out from the trains, the same 500; at a dense station's area figure, the slab governs.
    let dense = ok(&mut app, "egress.platform_clearing", json!({ "level": platform, "occupancy": { "trains": [350], "entraining": 150, "area_per_person": 0.65 }, "remote": [64.0, 4.0], "safety": { "point": [64.0, 20.0], "level": concourse } }));
    println!("dense: {:.0} m², {:.0} people, {:.1} min", f(&dense["load_basis"]["area"]), f(&dense["load"]), f(&dense["platform_time"]));
    assert_eq!((dense["load_basis"]["from"].as_str(), dense["meets_platform"].as_bool()), (Some("area"), Some(false)));
    // Two evacuation elevators and one for fire service: one lift counts.
    let lifted = ok(&mut app, "egress.platform_clearing", json!({ "level": platform, "load": 500, "remote": [64.0, 4.0], "safety": { "point": [64.0, 20.0], "level": concourse }, "lifts": true }));
    println!("lifts: {:.1} of {:.1} a minute, {:.2} min", f(&lifted["lifts_counted"]), f(&lifted["lifts"]), f(&lifted["platform_time"]));
    assert_eq!(lifted["exits"].as_array().unwrap().iter().filter(|x| x["kind"] == "lift").count(), 2);
    assert!(f(&lifted["lifts_counted"]) > 0.0 && f(&lifted["platform_time"]) < f(&c["platform_time"]));
    // The standing area where a 60 m train stands, less the stair, escalators, shafts and run-offs.
    let standing = ok(&mut app, "egress.platform_clearing", json!({ "level": platform, "occupancy": { "trains": [350], "entraining": 150, "area_per_person": 1.39, "train": [[5.0, 2.0], [65.0, 2.0]] }, "remote": [64.0, 4.0], "safety": { "point": [64.0, 20.0], "level": concourse } }));
    println!("standing: {:.0} m², {:.0} people, {:.1} min", f(&standing["load_basis"]["area"]), f(&standing["load"]), f(&standing["platform_time"]));
    assert!(f(&standing["load_basis"]["area"]) < 1440.0 && f(&standing["load_basis"]["area"]) > 1000.0, "{standing:#}");
    // The way out passes the fare line; with 1,500 on the concourse it waits there.
    let gated = ok(&mut app, "egress.platform_clearing", json!({ "level": platform, "load": 500, "remote": [64.0, 4.0], "safety": { "point": [64.0, 20.0], "level": concourse }, "concourse_load": 1500 }));
    println!("fare line: {:.2} min to pass, waiting {:.2} min; to safety {:.2} min (without the wait {:.2})", f(&gated["fare_lines"][0]["flow_time"]), f(&gated["fare_wait"]), f(&gated["safety_time"]), f(&c["safety_time"]));
    assert_eq!(gated["fare_lines"].as_array().unwrap().len(), 1, "{gated:#}");
    assert!((f(&gated["fare_wait"]) - (2000.0 / 552.0 - 500.0 / 166.5)).abs() < 1e-6 && gated["meets_safety"] == true);
    assert_eq!(ok(&mut app, "fare_line.list", json!({})).as_array().unwrap().len(), 1);
}

#[test]
fn the_evacuation_lifts_sample_keeps_its_evacuation_elevator() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "evacuation_lifts");
    let lifts = ok(&mut app, "elevator.list", json!({}));
    assert_eq!(lifts[0]["egress_role"], "occupant_evacuation", "{lifts:#}");
    let levels = ok(&mut app, "level.list", json!({}));
    let (ground, top) = (levels[0]["id"].clone(), levels[5]["id"].clone());
    let args = |lifts: bool| json!({ "start": { "point": [28.0, 3.0], "level": top }, "end": { "point": [28.0, 3.0], "level": ground }, "lifts": lifts });
    let (by_lift, by_stairs) = (ok(&mut app, "egress.route", args(true)), ok(&mut app, "egress.route", args(false)));
    println!("by the stairs {:.0} s, by the lift {:.0} s", f(&by_stairs["time"]), f(&by_lift["time"]));
    assert_eq!((by_lift["links"][0]["kind"].as_str(), by_stairs["links"].as_array().unwrap().len()), (Some("lift"), 5));
    assert_eq!(ok(&mut app, "path_of_travel.list", json!({})).as_array().unwrap().len(), 2);
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
    // A lobby on the top floor only, large enough but far from the stairs.
    let lobbies = ok(&mut app, "elevator.check_lobbies", json!({}));
    let top = lobbies.as_array().unwrap().iter().find(|l| l["level"] == top).unwrap().clone();
    println!("top lobby: {:.1} m² for {:.1} m²; nearest stair {:.1} m away", f(&top["area"]), f(&top["required"]), f(&top["stair_distance"]));
    assert!(top["room"].is_number() && f(&top["area"]) > f(&top["required"]) && top["stair_access"] == false, "{top:#}");
    assert_eq!(lobbies.as_array().unwrap().iter().filter(|l| l["room"].is_null()).count(), 5);
}

#[test]
fn the_deep_station_sample_waits_only_briefly_on_its_concourse() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "deep_station");
    let levels = ok(&mut app, "level.list", json!({}));
    let (platform, street) = (levels[0]["id"].clone(), levels[2]["id"].clone());
    let c = ok(&mut app, "egress.platform_clearing", json!({ "level": platform, "load": 400, "remote": [58.0, 6.0], "safety": { "point": [56.0, 9.0], "level": street } }));
    println!("deep station: off the platform {:.2} min, up {:.2} min, waiting {:.2}; to safety {:.2} min", f(&c["platform_time"]), f(&c["level_exits"][0]["flow_time"]), f(&c["exit_wait"]), f(&c["safety_time"]));
    // Its two stairs up to the street: 133 a minute, 3.00 minutes, 1.20 waiting.
    assert!((f(&c["level_exits"][0]["capacity"]) - 2.0 * 1200.0 * 0.0555).abs() < 1e-9, "{c:#}");
    assert!((f(&c["exit_wait"]) - (400.0 / 133.2 - 400.0 / 222.0)).abs() < 1e-9 && c["meets_safety"] == true);
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
}

#[test]
fn the_alignment_drive_sample_keeps_its_curves_and_profile() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "alignment_drive");
    let list = ok(&mut app, "alignment.list", json!({}));
    let a = &list[0];
    assert_eq!((a["name"].as_str(), a["curves"].as_array().unwrap().len()), (Some("Drive"), 2), "{list:#}");
    assert!((f(&a["start_station"]) - 1000.0).abs() < 1e-9 && (f(&a["length"]) - 187.91).abs() < 0.01);
    let z = ok(&mut app, "alignment.point_at", json!({ "alignment_id": a["alignment"], "station": 1040.0 }));
    assert!((f(&z["elevation"]) - 2.4).abs() < 1e-9, "{z:#}");
    assert_eq!((list[1]["name"].as_str(), f(&list[1]["curves"][0]["spiral"])), (Some("Bypass"), 30.0));
}

#[test]
fn the_inclined_elevator_sample_keeps_its_car_and_track() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "inclined_elevator");
    let list = ok(&mut app, "inclined_elevator.list", json!({}));
    let lift = &list[0];
    assert_eq!((lift["size"].as_str(), lift["drive"].as_str(), lift["accessible"].as_bool()), (Some("ada"), Some("wdd"), Some(true)), "{list:#}");
    assert!((f(&lift["length"]) - 30.0f64.hypot(12.0)).abs() < 1e-9 && (f(&lift["angle"]) - 21.8).abs() < 0.01);
    assert_eq!(ok(&mut app, "inclined_elevator.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "alignment.list", json!({})).as_array().unwrap().len(), 1);
}

#[test]
fn the_funicular_sample_keeps_its_loop_and_capacity() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "funicular");
    let list = ok(&mut app, "funicular.list", json!({}));
    let fun = &list[0];
    println!("funicular: {:.1} m rising {:.1} m, steepest {:.2} %, {:.0} s a trip, {:.0} an hour each way", f(&fun["length"]), f(&fun["rise"]), f(&fun["max_grade"]), f(&fun["trip"]), f(&fun["capacity"]));
    assert_eq!((fun["layout"].as_str(), fun["walkway"].as_bool()), (Some("abt_loop"), Some(true)), "{list:#}");
    assert!((f(&fun["max_grade"]) - 43.75).abs() < 0.01 && f(&fun["capacity"]) > 600.0);
    assert_eq!(ok(&mut app, "funicular.check", json!({ "demand": 600.0 })), json!([]));
    assert_eq!(ok(&mut app, "alignment.list", json!({}))[0]["name"], "Funicular line");
    // In IFC 4.3 it is a railway facility in the site, and stays one after another save.
    ok(&mut app, "file.save", json!({}));
    let rows = riviera_ifc::IfcModel::open(&work.path().join("funicular.ifc")).unwrap().step_rows().unwrap();
    assert_eq!(rows.iter().filter(|r| r.class == "IFCRAILWAY" && r.attributes.contains("'Funicular'")).count(), 1);
}

#[test]
fn the_apm_sample_keeps_its_stations_and_capacity() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "apm");
    let list = ok(&mut app, "apm.list", json!({}));
    let names: Vec<&str> = list[0]["stations"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Landside", "Concourse A", "Concourse B"], "{list:#}");
    let c = ok(&mut app, "apm.check", json!({ "headway": 120.0, "cars": 2, "passengers": 60.0, "demand": 3000.0 }));
    assert_eq!((f(&c["capacity"]), c["findings"].as_array().unwrap().len()), (3600.0, 0), "{c:#}");
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
    let rows = riviera_ifc::IfcModel::open(&work.path().join("apm.ifc")).unwrap().step_rows().unwrap();
    assert_eq!(rows.iter().filter(|r| r.class == "IFCFACILITY" && r.attributes.contains("'AutomatedPeopleMover'")).count(), 1);
}

#[test]
fn the_ropeway_sample_keeps_its_towers_and_spans() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "ropeway");
    let list = ok(&mut app, "ropeway.list", json!({}));
    let r = &list[0];
    for (k, sp) in r["spans"].as_array().unwrap().iter().enumerate() {
        println!("span {}: {:.1} m, sag {:.1}, clearance {:.1} (needs {:.1}), highest {:.1}", k + 1, f(&sp["length"]), f(&sp["sag"]), f(&sp["clearance"]), f(&sp["required"]), f(&sp["highest"]));
    }
    for x in ok(&mut app, "ropeway.check", json!({ "demand": 2000.0 })).as_array().unwrap() {
        println!("{} {}: {}", x["severity"].as_str().unwrap(), x["rule"].as_str().unwrap(), x["message"].as_str().unwrap());
    }
    assert_eq!(r["supports"].as_array().unwrap().iter().filter(|s| s["kind"] == "tower").count(), 7, "{list:#}");
    assert_eq!(f(&r["capacity"]), 2400.0);
    assert!(r["spans"].as_array().unwrap().iter().all(|s| f(&s["clearance"]) >= f(&s["required"])));
}

#[test]
fn the_escalators_sample_keeps_its_units_and_openings() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "escalators");
    let list = ok(&mut app, "escalator.list", json!({}));
    let mut units: Vec<(String, f64, usize)> = list.as_array().unwrap().iter().map(|e| (e["kind"].as_str().unwrap().to_owned(), (f(&e["inclination"]) * 10.0).round() / 10.0, e["openings"].as_array().unwrap().len())).collect();
    units.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(units, [("escalator".to_owned(), 30.0, 2), ("escalator".to_owned(), 30.0, 2), ("escalator".to_owned(), 30.0, 2), ("moving_walk".to_owned(), 0.0, 0), ("moving_walk".to_owned(), 12.0, 2)]);
    // The pair's capacity, and nothing in the way of any of them.
    let cap: Vec<f64> = list.as_array().unwrap().iter().filter(|e| e["kind"] == "escalator").map(|e| f(&e["capacity"])).collect();
    assert_eq!(cap, [6000.0; 3]);
    assert_eq!(ok(&mut app, "escalator.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
}

#[test]
fn the_stairlifts_sample_keeps_its_lifts_on_their_stairs() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "stairlifts");
    let list = ok(&mut app, "stairlift.list", json!({}));
    let mut lifts: Vec<(String, String, Value)> = list.as_array().unwrap().iter().map(|e| (e["kind"].as_str().unwrap().to_owned(), e["family"].as_str().unwrap_or("").to_owned(), e["platform"].clone())).collect();
    lifts.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    assert_eq!(lifts, [("platform".to_owned(), "curved".to_owned(), json!([0.8, 1.22])), ("platform".to_owned(), "straight".to_owned(), json!([0.8, 1.25])), ("seated".to_owned(), String::new(), Value::Null)]);
    // Each follows its stair, the stairs keep their widths, and the head boxes clear Level 2.
    assert_eq!(ok(&mut app, "stairlift.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
    // The house's lift is on a dwelling's stair, where 20 in beside the folded seat is enough.
    let seated = list.as_array().unwrap().iter().find(|e| e["kind"] == "seated").unwrap();
    assert_eq!(seated["stair_use"], "dwelling");
}

#[test]
fn the_washrooms_sample_keeps_its_core_and_lockers() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "washrooms");
    let s = store(&app);
    let kinds = |k: riviera_core::bath_rules::FixtureKind| riviera_core::bath_rules::fixtures(&s).iter().filter(|f| f.kind == k).count();
    use riviera_core::bath_rules::FixtureKind as K;
    // The men's core (counted for 75 men: an accessible and a standard compartment, a urinal for
    // the third WC, two lavatories), the single-user toilet, and the locker room.
    assert_eq!((kinds(K::WaterCloset), kinds(K::Urinal), kinds(K::Lavatory)), (3, 1, 3));
    assert_eq!((kinds(K::Locker), kinds(K::Shower)), (20, 6));
    // The standard compartment's door is marked not accessible: it keeps only its swing.
    let doors: Vec<&Element> = s.iter().filter(|e| e.class == "IfcDoor").collect();
    assert_eq!(doors.len(), 2);
    assert_eq!(doors.iter().filter(|e| e.param(riviera_core::bath_rules::ACCESSIBLE_KEY) == Some(&json!(false))).count(), 1);
    // Grab bars at both accessible WCs; Check Bathrooms finds nothing.
    assert_eq!(s.iter().filter(|e| riviera_core::grab_bars::recipe(e).is_some()).count(), 4);
    assert_eq!(ok(&mut app, "bath.check", json!({})), json!([]));
}

#[test]
fn the_wet_room_sample_falls_and_is_tanked() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "wet_room");
    let s = store(&app);
    // England's packs: Approved Document M and BS 7671 Section 701.
    let packs = ok(&mut app, "bath.rule_packs", json!({}));
    let in_use: Vec<&str> = packs.as_array().unwrap().iter().filter(|p| p["in_use"] == true).map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(in_use, ["england_adm", "uk_bs7671"]);
    // The family bathroom's bath has its electrical zones 0, 1 and 2.
    let bath = riviera_core::bath_rules::fixtures(&s).into_iter().find(|f| f.kind == riviera_core::bath_rules::FixtureKind::Bath).unwrap();
    let zones = ok(&mut app, "clearance.list", json!({ "element_ids": [bath.element] }));
    let n = zones.as_array().unwrap().iter().filter(|c| c["kind"] == "electrical_zone").count();
    assert_eq!(n, 3, "{zones:#}");
    // The wet room: a drain with its floor falling within 1:80–1:40, the whole floor tanked.
    let shower = riviera_core::bath_rules::fixtures(&s).into_iter().find(|f| riviera_core::bath_rules::level_access(&s, f)).unwrap();
    let area = riviera_core::bath_rules::shower_area(&s, &shower);
    let floor = riviera_core::bath_rules::floor_under(&s, &shower.level, area[0]).unwrap();
    let (least, steepest) = riviera_core::bath_rules::falls_in(&s, floor, &area).unwrap();
    assert!(least >= 0.0125 - 1e-4 && steepest <= 0.025 + 1e-4, "{least} {steepest}");
    let w = ok(&mut app, "bath.waterproofing", json!({}));
    assert!(near(f(&w["floor_area"]), 2.6 * 2.4, 0.01), "{w}");
    // Two tile layouts: the shower's wall to 1.8 m and the floor, each with full and cut tiles.
    let t = ok(&mut app, "tile.summary", json!({}));
    let rows = t.as_array().unwrap();
    assert_eq!(rows.len(), 2, "{t:#}");
    assert!(rows.iter().all(|r| r["full"].as_u64().unwrap() > 0 && r["to_order"].as_u64().unwrap() >= r["full"].as_u64().unwrap() + r["cut"].as_u64().unwrap()), "{t:#}");
    // Nothing for Check Bathrooms.
    assert_eq!(ok(&mut app, "bath.check", json!({})), json!([]));
}

/// Opened and saved again, no sample gives a type more than one `IfcRelDefinesByType` (IFC
/// inverse `Types`, SET [0:1]): path arrays and stacked walls join the type's existing one. No
/// door or window opening outlives its insert, and no member is typed by a beam type (rule
/// CorrectTypeAssigned).
#[test]
fn every_sample_keeps_ifc_invariants() {
    let work = tempfile::tempdir().unwrap();
    let mut names: Vec<String> = std::fs::read_dir(samples())
        .unwrap()
        .filter_map(|e| e.ok()?.path().file_stem()?.to_str().map(str::to_owned).filter(|_| true))
        .filter(|n| samples().join(format!("{n}.ifc")).exists())
        .collect();
    names.sort();
    names.dedup();
    for name in names {
        let mut app = open(work.path(), &name);
        ok(&mut app, "file.save", json!({}));
        let ifc = riviera_ifc::IfcModel::open(&work.path().join(format!("{name}.ifc"))).unwrap();
        let mut seen = std::collections::HashMap::new();
        for rel in ifc.entities_of_type("IfcRelDefinesByType").unwrap() {
            *seen.entry(format!("{:?}", ifc.attribute(rel.id, "RelatingType").unwrap())).or_insert(0) += 1;
        }
        assert!(seen.values().all(|n| *n == 1), "{name}: {:?}", seen.iter().filter(|(_, n)| **n > 1).collect::<Vec<_>>());
        let s = store(&app);
        for e in s.iter() {
            if let Some(insert) = riviera_core::inserts::opening_of(e) {
                assert!(riviera_core::GlobalId::parse(&insert).and_then(|g| s.find_by_guid(&g)).is_some(), "{name}: opening {} outlives its insert", e.id());
            }
            if e.class == "IfcMember"
                && let Some(t) = e.param("@type").and_then(|v| v.as_str()).and_then(riviera_core::GlobalId::parse).and_then(|g| s.find_by_guid(&g)).and_then(|t| s.get(t))
            {
                assert_ne!(t.class, "IfcBeamType", "{name}: member {} typed by beam type {:?}", e.id(), t.name);
            }
        }
    }
}

#[test]
fn the_guest_room_sample_keeps_its_bed_spaces_clear() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "guest_room");
    let packs = ok(&mut app, "rules.packs", json!({ "domain": "interiors" }));
    let used: Vec<&str> = packs.as_array().unwrap().iter().filter(|p| p["in_use"] == true).map(|p| p["id"].as_str().unwrap()).collect();
    assert_eq!(used, ["ada_2010_interiors", "practice_interiors"], "{packs:#}");
    // The bed: an ADA clear space along each side and the practice zone at its foot.
    let zones = ok(&mut app, "clearance.list", json!({}));
    let mut rules: Vec<&str> = zones.as_array().unwrap().iter().filter(|z| z["kind"] == "use_zone").map(|z| z["rule"].as_str().unwrap()).collect();
    rules.sort();
    assert_eq!(rules, ["ADA 2010 806.2.3 left", "ADA 2010 806.2.3 right", "Bed foot", "Dresser front"]);
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    // Its FF&E schedule: each type in the guest room counted (DOC-SCH-016).
    let s = store(&app).iter().find(|e| e.name.as_deref() == Some("FF&E Schedule")).map(|e| e.id().0).expect("the FF&E schedule");
    let table = ok(&mut app, "schedule.get_table", json!({ "schedule_id": s }));
    let col = |n: &str| table["fields"].as_array().unwrap().iter().position(|f| f == n).unwrap();
    let rows: Vec<(String, String)> = table["rows"].as_array().unwrap().iter().map(|r| (r["cells"][col("type")]["text"].as_str().unwrap().to_owned(), r["cells"][col("count")]["text"].as_str().unwrap().to_owned())).collect();
    assert_eq!(rows.len(), 5, "{rows:?}");
    assert!(rows.contains(&("Nightstand".to_owned(), "2".to_owned())), "{rows:?}");
    assert!(table["rows"].as_array().unwrap().iter().all(|r| r["cells"][col("room")]["text"].as_str().unwrap().ends_with("Guest room")), "{table:#}");
    // Its check, kept as a report file (DOC-OUT-016).
    let page = work.path().join("guest-room-check.html");
    let w = ok(&mut app, "report.write", json!({ "command": "rules.check", "path": page, "title": "Guest room check" }));
    assert_eq!(w["rows"], 0);
    let text = std::fs::read_to_string(&page).unwrap();
    assert!(text.contains("<dd>guest_room</dd>") && text.contains("Nothing to report."), "{text}");
}

#[test]
fn the_furnished_apartment_sample_keeps_its_layouts_clear() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "furnished_apartment");
    // Every piece's clear spaces are free, and nothing intrudes in any clearance.
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "clearance.check", json!({})), json!([]));
    // The four rooms' pieces, counted by room in the FF&E schedule.
    let s = store(&app).iter().find(|e| e.name.as_deref() == Some("FF&E Schedule")).map(|e| e.id().0).expect("the FF&E schedule");
    let table = ok(&mut app, "schedule.get_table", json!({ "schedule_id": s }));
    let col = |n: &str| table["fields"].as_array().unwrap().iter().position(|f| f == n).unwrap();
    let mut by_room: std::collections::BTreeMap<String, u64> = Default::default();
    for r in table["rows"].as_array().unwrap() {
        let room = r["cells"][col("room")]["text"].as_str().unwrap().to_owned();
        *by_room.entry(room.split_once(' ').map_or(room.clone(), |(_, n)| n.to_owned())).or_default() += r["cells"][col("count")]["text"].as_str().unwrap().parse::<u64>().unwrap();
    }
    // The bedroom's two sconces and the dining room's chandelier are counted with the furniture.
    assert_eq!(by_room.get("Bedroom"), Some(&6), "{by_room:?}");
    assert_eq!(by_room.get("Living room"), Some(&5), "{by_room:?}");
    assert_eq!(by_room.get("Dining room"), Some(&6), "{by_room:?}");
    assert_eq!(by_room.get("Office"), Some(&3), "{by_room:?}");
}

#[test]
fn the_galley_kitchen_sample_runs_its_cabinets_clear() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "galley_kitchen");
    // Four runs survive the round trip: two base, one wall, one tall.
    let runs = ok(&mut app, "cabinet.runs", json!({}));
    let mut kinds: Vec<&str> = runs.as_array().unwrap().iter().map(|r| r["kind"].as_str().unwrap()).collect();
    kinds.sort_unstable();
    assert_eq!(kinds, ["base", "base", "tall", "wall"], "{runs:#}");
    // Nothing overlaps, and both countertops are there, 25 in deep, their tops at 36 in.
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let s = store(&app);
    let tops: Vec<_> = s.iter().filter(|e| e.class == "IfcSystemFurnitureElement").collect();
    assert_eq!(tops.len(), 2);
    for t in tops {
        let it = riviera_core::rules::item(&s, t).unwrap();
        assert!((it.z[1] - 36.0 * 0.0254).abs() < 1e-6 && (it.back - it.front - 25.0 * 0.0254).abs() < 1e-6, "{it:?}");
    }
    // The units are casework, each facing into the room: the north ones' centres south of y = 2.6.
    let units: Vec<_> = s.iter().filter(|e| riviera_core::categories::category_of(e).map(|c| c.key) == Some("cat.casework") && e.class == "IfcFurniture").collect();
    assert!(units.len() >= 12, "{}", units.len());
    for u in units {
        let o = riviera_core::mesh_objects::regenerate(&s, u).unwrap().placement.origin;
        assert!(o[1] > 0.1 && o[1] < 2.6, "{o:?}");
    }
}

#[test]
fn the_service_counters_sample_keeps_its_accessible_portions() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "service_counters");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    // The two portions survive the round trip, typed for the packs: 36 in high, 36 and 30 in long.
    let s = store(&app);
    let sel = |ot: &str| riviera_core::rules::Selector { object_types: vec![ot.into()], ..Default::default() };
    for (ot, len) in [("AccessibleCounterParallel", 36.0), ("AccessibleCounterForward", 30.0)] {
        let tops: Vec<_> = s.iter().filter(|e| e.class == "IfcSystemFurnitureElement" && sel(ot).selects_element(&s, e)).collect();
        assert_eq!(tops.len(), 1, "{ot}");
        let it = riviera_core::rules::item(&s, tops[0]).unwrap();
        assert!((it.z[1] - it.floor - 36.0 * 0.0254).abs() < 1e-6 && (it.x[1] - it.x[0] - len * 0.0254).abs() < 1e-6, "{ot}: {it:?}");
    }
    // Raised to 38 in, the parallel portion is reported against §904.4.1.
    let p = s.iter().find(|e| sel("AccessibleCounterParallel").selects_element(&s, e)).unwrap().id().0;
    ok(&mut app, "mesh_object.set", json!({ "element_ids": [p], "offset": 38.0 * 0.0254 - 1.5 * 0.0254 }));
    let found = ok(&mut app, "rules.check", json!({}));
    assert_eq!(found.as_array().unwrap().len(), 1, "{found:#}");
    assert_eq!((found[0]["kind"].as_str(), found[0]["rule"].as_str()), (Some("surface_height"), Some("ADA 2010 904.4.1 surface")));
}

#[test]
fn the_closets_sample_keeps_its_accessible_closet_within_reach() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "closets");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    // Four rods (one, two, one) and three shelves; the accessible ones at 42 and 46 in.
    let s = store(&app);
    let sel = |ot: &str| riviera_core::rules::Selector { object_types: vec![ot.into()], ..Default::default() };
    let tops = |ot: &str| -> Vec<f64> { s.iter().filter(|e| sel(ot).selects_element(&s, e)).map(|e| riviera_core::rules::item(&s, e).unwrap().z[1] / 0.0254).collect() };
    assert_eq!((tops("ClosetRod").len(), tops("ClosetShelf").len()), (3, 2));
    let (rod, shelf) = (tops("AccessibleClosetRod"), tops("AccessibleClosetShelf"));
    assert!(rod.len() == 1 && (rod[0] - 42.0).abs() < 1e-4 && shelf.len() == 1 && (shelf[0] - 46.0).abs() < 1e-4, "{rod:?} {shelf:?}");
    // Raised 2 in, the accessible shelf is out of reach (§308.3.2).
    let id = s.iter().find(|e| sel("AccessibleClosetShelf").selects_element(&s, e)).unwrap().id().0;
    ok(&mut app, "mesh_object.set", json!({ "element_ids": [id], "offset": 47.25 * 0.0254 }));
    let found = ok(&mut app, "rules.check", json!({}));
    assert_eq!((found.as_array().unwrap().len(), found[0]["rule"].as_str()), (1, Some("ADA 2010 308.3.2")), "{found:#}");
}

#[test]
fn the_hotel_floor_sample_meets_the_room_counts() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "hotel_floor");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    // Six guest rooms in two classes: one mobility room, three with communication features (two
    // counted), and the counts met.
    let m = ok(&mut app, "hotel.room_matrix", json!({}));
    assert_eq!((m["placed"].as_u64(), m["classes"].as_array().unwrap().len()), (Some(6), 2), "{m:#}");
    assert_eq!((m["ada"]["without_roll_in"].as_u64(), m["ada"]["communication_counted"].as_u64()), (Some(1), Some(2)), "{m:#}");
    assert_eq!(m["findings"], json!([]));
    // Without its communication features the accessible room fails §224.5.
    let acc = ok(&mut app, "hotel.rooms", json!({})).as_array().unwrap().iter().find(|r| r["mobility"] == "mobility").unwrap()["room"].clone();
    ok(&mut app, "hotel.set_room", json!({ "room_ids": [acc], "communication": false }));
    let m = ok(&mut app, "hotel.room_matrix", json!({}));
    assert_eq!(m["findings"][0]["rule"], "ADA 2010 224.5", "{m:#}");
}

#[test]
fn the_store_aisles_sample_keeps_its_aisles_clear() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "store_aisles");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    // A wall run of six sections and three islands of four sections and two end caps.
    let runs = ok(&mut app, "retail.runs", json!({}));
    let sizes: Vec<(String, usize)> = runs.as_array().unwrap().iter().map(|r| (r["kind"].as_str().unwrap().to_owned(), r["fixtures"].as_array().unwrap().len())).collect();
    assert_eq!(sizes, vec![("wall".into(), 6), ("island".into(), 6), ("island".into(), 6), ("island".into(), 6)]);
    // The middle island moved 1.2 m north leaves 0.8 m: below every pack's width.
    let ids = runs[2]["fixtures"].clone();
    ok(&mut app, "element.move", json!({ "element_ids": ids, "vector": [0.0, 1.2, 0.0] }));
    let mut rules: Vec<String> = ok(&mut app, "rules.check", json!({})).as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap().to_owned()).collect();
    rules.sort();
    rules.dedup();
    assert_eq!(rules, vec!["ADA 2010 403.5.1", "Cart aisle", "IBC 1018.3"]);
    // The store: 31 occupants on the sales floor, the shelving clear of the sprinklers and within
    // its unanchored heights.
    let c = ok(&mut app, "retail.check", json!({}));
    assert_eq!((c["occupants"].as_u64(), c["findings"].as_array().unwrap().len()), (Some(31), 0), "{c:#}");
}

#[test]
fn the_store_front_sample_meets_table_227_2() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "store_front");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    // Three functions: nine staffed lanes with three accessible, five express with two, and the
    // self-checkout bank on its own with one.
    let c = ok(&mut app, "checkout.check", json!({}));
    let mut f: Vec<(String, u64, u64)> = c["functions"].as_array().unwrap().iter().map(|f| (f["function"].as_str().unwrap().split(' ').next().unwrap().to_owned(), f["lanes"].as_u64().unwrap(), f["accessible"].as_u64().unwrap())).collect();
    f.sort();
    assert_eq!(f, vec![("checkout".into(), 9, 3), ("express".into(), 5, 2), ("self_checkout".into(), 4, 1)], "{c:#}");
    assert_eq!(c["findings"], json!([]));
    // Marking an accessible staffed lane not accessible leaves the table one short.
    let s = store(&app);
    let lane = s.iter().find(|e| e.param(riviera_core::checkouts::LANE_KEY).is_some_and(|t| t["function"] == "checkout" && t["accessible"] == true)).unwrap().id().0;
    ok(&mut app, "rules.set_accessible", json!({ "element_ids": [lane], "accessible": false }));
    assert_eq!(ok(&mut app, "checkout.check", json!({}))["findings"][0]["short"], 1);
}

#[test]
fn the_sco_pods_sample_meets_the_profile() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "sco_pods");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    // Two pods, each with its attendant and its accessible units meeting the profile: two of six
    // pedestals, one of four lanes.
    let c = ok(&mut app, "sco.check", json!({}));
    let mut p: Vec<(u64, u64, u64)> = c["pods"].as_array().unwrap().iter().map(|p| (p["units"].as_u64().unwrap(), p["attendants"].as_u64().unwrap(), p["meeting_profile"].as_u64().unwrap())).collect();
    p.sort();
    assert_eq!((p, c["findings"].clone()), (vec![(4, 1, 1), (6, 1, 2)], json!([])), "{c:#}");
    assert_eq!(ok(&mut app, "checkout.check", json!({}))["functions"].as_array().unwrap().len(), 2);
}

#[test]
fn the_gym_floor_sample_passes() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "gym_floor");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]));
    // Ten types of exercise equipment, each with an accessible unit and its clear space (the
    // dumbbell rack is storage), in three rooms: the fitness room, the cycling studio and the
    // circuit room laid out by gym.layout.
    let c = ok(&mut app, "gym.check", json!({}));
    let types = c["types"].as_array().unwrap();
    assert_eq!((types.len(), c["findings"].clone()), (10, json!([])), "{c:#}");
    assert!(types.iter().all(|t| t["with_space"].as_u64() > Some(0)), "{c:#}");
    let rooms: Vec<(String, u64)> = c["rooms"].as_array().unwrap().iter().map(|r| (r["name"].as_str().unwrap().to_owned(), r["pieces"].as_u64().unwrap())).collect();
    assert_eq!(rooms.len(), 3, "{c:#}");
    assert!(rooms.iter().any(|(n, p)| n == "Cycle studio" && *p >= 10) && rooms.iter().any(|(n, p)| n == "Circuit" && *p == 8), "{rooms:?}");
}

#[test]
fn the_pool_hall_sample_has_its_two_pools() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "pool_hall");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let pools = ok(&mut app, "pool.list", json!({}));
    let mut names: Vec<(String, String)> = pools.as_array().unwrap().iter().map(|p| (p["name"].as_str().unwrap().to_owned(), p["template"].as_str().unwrap_or_default().to_owned())).collect();
    names.sort();
    assert_eq!(names, vec![("Main pool".to_owned(), "competition_25m".to_owned()), ("Teaching pool".to_owned(), "teaching".to_owned())]);
    let teach = pools.as_array().unwrap().iter().find(|p| p["name"] == "Teaching pool").unwrap()["id"].clone();
    let i = ok(&mut app, "pool.info", json!({ "pool_id": teach }));
    assert_eq!((i["segments"][0]["ratio"].as_str(), i["shallowest"].as_f64(), i["deepest"].as_f64()), (Some("1:40.0"), Some(0.6), Some(0.9)), "{i:#}");
    // Its stairs at each end and its sloped entry; the main pool's four ladders and two drains.
    assert_eq!(i["entries"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect::<Vec<_>>(), vec!["stairs", "sloped_entry", "stairs"]);
    let c = ok(&mut app, "pool.check", json!({}));
    let report = |name: &str| c["pools"].as_array().unwrap().iter().find(|p| p["name"] == name).cloned().unwrap();
    let (main, teaching) = (report("Main pool"), report("Teaching pool"));
    assert_eq!((main["class"].as_str(), main["entries"].as_u64(), main["drains"].as_u64()), (Some("competition"), Some(4), Some(2)), "{c:#}");
    assert_eq!(teaching["entries"].as_u64(), Some(2), "{c:#}");
    assert!(c["packs"].as_array().unwrap().contains(&json!("world_aquatics")), "{c:#}");
    let main_id = main["pool"].clone();
    let lanes = ok(&mut app, "pool.info", json!({ "pool_id": main_id }))["lanes"].clone();
    assert_eq!((lanes["widths"].as_array().unwrap().len(), lanes["fittings"]["ropes"].as_array().unwrap().len()), (6, 5), "{lanes:#}");
    // The hall's air: the main pool's conditions kept, 200 spectators' outdoor air included.
    let n = ok(&mut app, "pool.natatorium", json!({ "pool_id": main_id }))[0].clone();
    assert_eq!((n["conditions"]["water"].as_f64(), n["conditions"]["spectators"].as_u64(), n["conditions"]["activity"].as_f64()), (Some(27.0), Some(200), Some(0.65)), "{n:#}");
    assert!(n["outdoor_air"].as_f64().unwrap() > 3.8 * 200.0, "{n:#}");
    let t = ok(&mut app, "pool.treatment", json!({ "pool_id": main_id }))[0].clone();
    assert_eq!((t["turnover"].as_f64(), t["main_drains"].as_u64()), (Some(6.0), Some(2)), "{t:#}");
    assert!(c["findings"].as_array().unwrap().iter().all(|f| f["severity"] != "error"), "{c:#}");
    // Its plant in the plant room: a balance tank and two chemical tanks, two pumps, two filters.
    let st = store(&app);
    assert_eq!(["IfcTank", "IfcPump", "IfcFilter"].map(|k| st.iter().filter(|e| e.class == k).count()), [3, 2, 2]);
    // The six starting platforms, the lift and the lifeguard chair are typed library items.
    let s = store(&app);
    let kind = |k: &str| s.iter().filter(|e| riviera_core::mesh_objects::type_of(&s, e).and_then(|(t, _)| s.get(t)).and_then(|t| t.param("@ElementType")).and_then(Value::as_str) == Some(k)).count();
    assert_eq!((kind("Starting Platform"), kind("Pool Lift"), kind("Lifeguard Chair")), (6, 1, 1));
}

#[test]
fn the_diving_well_sample_meets_its_table() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "diving_well");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let c = ok(&mut app, "pool.check", json!({}));
    assert!(c["findings"].as_array().unwrap().iter().all(|f| f["severity"] != "error"), "{c:#}");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]), "4 ft of deck beside and behind each board");
    // Shallower: the table's depths fail at both boards.
    let id = c["pools"][0]["pool"].clone();
    ok(&mut app, "pool.set", json!({ "pool_id": id, "profile": [{ "at": 0.0, "depth": 3.0 }] }));
    let c = ok(&mut app, "pool.check", json!({}));
    let h = c["findings"].as_array().unwrap().iter().filter(|f| f["rule"] == "MAHC 2024 Table 4.8.2.3" && f["message"].as_str().unwrap().contains("H (the depth at the plummet)")).count();
    assert_eq!(h, 2, "{c:#}");
}

#[test]
fn the_community_pool_sample_meets_the_uk_guidance() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "community_pool");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let c = ok(&mut app, "pool.check", json!({}));
    assert_eq!(c["packs"], json!(["uk_sport_england", "uk_hsg179", "world_aquatics"]), "{c:#}");
    assert_eq!(c["findings"], json!([]), "{c:#}");
    let id = c["pools"][0]["pool"].clone();
    let i = ok(&mut app, "pool.info", json!({ "pool_id": id }));
    assert_eq!((i["lanes"]["widths"].as_array().unwrap().len(), i["entries"][0]["risers"].as_u64()), (6, Some(9)), "{i:#}");
}

#[test]
fn the_backyard_pool_sample_is_a_residential_pool() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "backyard_pool");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let c = ok(&mut app, "pool.check", json!({}));
    assert_eq!(c["pools"][0]["class"], "residential", "{c:#}");
    assert_eq!(c["findings"], json!([]), "residential rules only, and it meets them");
    let id = c["pools"][0]["pool"].clone();
    let i = ok(&mut app, "pool.info", json!({ "pool_id": id }));
    let e = i["entries"].as_array().unwrap();
    assert_eq!((e[0]["kind"].as_str(), e[0]["risers"].as_u64(), e[1]["kind"].as_str()), (Some("stairs"), Some(5), Some("bench")), "{i:#}");
    // NEC 680: the patio receptacle on GFCI, the light deep enough, a dwelling's receptacle there.
    let b = ok(&mut app, "pool.bonding", json!({}))[0].clone();
    let rules: Vec<&str> = b["findings"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap()).collect();
    assert_eq!(rules, vec!["receptacle_gfci"], "{b:#}");
    assert!(!b["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("none is modelled")), "{b:#}");
    // The ISPSC's barrier: the patio fence encloses it, its gate swinging away from the pool.
    let e = ok(&mut app, "pool.barriers", json!({}))[0].clone();
    assert!(e["enclosed"] == true && e["gates"].as_array().unwrap().len() == 1 && e["gates"][0]["swings_out"] == true, "{e:#}");
}

#[test]
fn the_rooftop_pool_sample_weighs_its_pool_and_checks_its_electrics() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "rooftop_pool");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let s = ok(&mut app, "pool.structure", json!({}))[0].clone();
    assert!(s["elevated"] == true && s["finishes"].as_f64().unwrap() > 0.0 && s["wall_line_load"].as_f64().unwrap() > 0.0, "{s:#}");
    let p = s["point_loads"].as_array().unwrap();
    assert!(p.iter().any(|x| x["object_type"] == "Pool Lift") && p.iter().any(|x| x["object_type"] == "Pool Ladder"), "{s:#}");
    // The script put two area loads on the panel.
    assert_eq!(store(&app).iter().filter(|e| e.class == "IfcStructuralPlanarAction").count(), 2);
    let b = ok(&mut app, "pool.bonding", json!({}))[0].clone();
    assert_eq!(b["basis"], "nec");
    let rules: Vec<&str> = b["findings"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap()).collect();
    assert_eq!(rules.iter().filter(|r| **r == "receptacle_gfci").count(), 2, "{b:#}");
    assert!(b["findings"].as_array().unwrap().iter().all(|f| f["severity"] == "note"), "{b:#}");
    let what: Vec<&str> = b["bond"].as_array().unwrap().iter().map(|x| x["what"].as_str().unwrap()).collect();
    assert!(what.contains(&"Pool Lift") && what.contains(&"Pool Ladder") && what.iter().filter(|w| **w == "Underwater Light").count() == 2, "{b:#}");
}

#[test]
fn the_resort_pool_sample_has_handrails_recessed_steps_and_a_beach() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "resort_pool");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]));
    let c = ok(&mut app, "pool.check", json!({}));
    assert!(c["findings"].as_array().unwrap().iter().all(|f| f["severity"] != "error"), "{c:#}");
    assert_eq!((c["pools"][0]["entries"].as_u64(), c["pools"][0]["accessible_entries"].as_u64()), (Some(4), Some(1)), "{c:#}");
    let id = c["pools"][0]["pool"].clone();
    let i = ok(&mut app, "pool.info", json!({ "pool_id": id }));
    let kinds: Vec<&str> = i["entries"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, vec!["beach", "stairs", "sloped_entry", "recessed_steps", "swimout"], "{i:#}");
    let e = &i["entries"];
    assert!(e[0]["waterline"].as_f64().is_some_and(|w| (w - 1.8).abs() < 1e-9) && e[1]["handrails"] == 3 && e[3]["risers"] == 4 && e[3]["handrails"] == 2, "{i:#}");
    // The handrails are the pool's parts in the file: the enclosure is the only railing element.
    assert_eq!(store(&app).iter().filter(|e| e.class == "IfcRailing").count(), 1);
}

#[test]
fn the_pool_rules_sample_passes_its_packs() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "pool_rules");
    assert_eq!(ok(&mut app, "overlap.find", json!({}))["overlaps"], json!([]), "the ladders and drains stand in the water");
    let c = ok(&mut app, "pool.check", json!({}));
    assert_eq!(c["packs"], json!(["us_mahc_2024", "us_vgb", "ada_2010_pools"]), "{c:#}");
    let p = &c["pools"][0];
    assert_eq!((p["entries"].as_u64(), p["accessible_entries"].as_u64(), p["drains"].as_u64()), (Some(4), Some(2), Some(2)), "{p:#}");
    assert_eq!(p["entries"].as_u64(), Some(4), "two ladders, the stairs and the sloped entry");
    assert_eq!(p["loads"][0]["bathers"].as_u64(), Some(107), "{p:#}");
    assert!(c["findings"].as_array().unwrap().iter().all(|f| f["severity"] != "error"), "{c:#}");
    assert_eq!(ok(&mut app, "rules.check", json!({})), json!([]), "the lift's clear deck is clear");
}

#[test]
fn the_hotel_sample_has_its_units_atrium_and_roof_pool() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "hotel");
    // 88 guest rooms from two unit types, every eighth on each floor accessible, numbered by floor.
    let units = ok(&mut app, "unit.list", json!({}));
    let units = units.as_array().unwrap();
    assert_eq!(units.len(), 88);
    assert_eq!(units.iter().filter(|u| u["unit_type"] == "Accessible king").count(), 16);
    let numbers: Vec<&str> = units.iter().map(|u| u["number"].as_str().unwrap()).collect();
    for n in ["201", "211", "251", "261", "501", "561"] {
        assert!(numbers.contains(&n), "{n}: {numbers:?}");
    }
    // Every room merged with the building and its diffuser connected to its corridor's main; its
    // bathroom's water and drainage connectors (no more than 8) wait for the plumbing mains.
    assert!(units.iter().all(|u| u["unmerged"].as_array().unwrap().is_empty() && u["open_connectors"].as_u64().unwrap() <= 8), "{units:#?}");
    let st = store(&app);
    let building: Vec<String> = st.iter().filter(|e| riviera_core::walls::wall_recipe(e).is_some() && riviera_core::groups::instance_of(e).is_none()).map(|e| e.guid().to_string()).collect();
    let windows: Vec<_> = st.iter().filter(|e| e.class == "IfcWindow").filter_map(riviera_core::inserts::insert_recipe).collect();
    assert!(windows.len() >= 88 && windows.iter().all(|w| building.contains(&w.host)), "every room's window is in the façade");
    // And eight more down the ends of each of the five floors.
    let ends: Vec<String> = st.iter().filter(|e| riviera_core::walls::wall_recipe(e).is_some_and(|r| (r.curve.start[0] - r.curve.end[0]).abs() < 1e-9 && (r.curve.start[0].abs() < 1e-9 || (r.curve.start[0] - 60.0).abs() < 1e-9))).map(|e| e.guid().to_string()).collect();
    assert_eq!(windows.iter().filter(|w| ends.contains(&w.host)).count(), 5 * 8);
    // Each room's bathroom: at least three fixtures a room, every one on a wall that is there.
    let fixtures: Vec<_> = st.iter().filter(|e| e.class == "IfcSanitaryTerminal" && riviera_core::groups::instance_of(e).is_some()).filter_map(riviera_core::mesh_objects::mesh_object_recipe).collect();
    assert!(fixtures.len() >= 88 * 3, "{}", fixtures.len());
    for f in &fixtures {
        let host = f.face.as_ref().map(|h| h.wall.clone());
        assert!(host.is_none_or(|h| st.iter().any(|w| w.guid().to_string() == h)), "{f:?}");
    }
    // The public restrooms either side of the lobby, and the exit stairs: one a storey in each
    // of two shafts from the basement to the roof.
    // (Rooms by number: G07 and G08 the restrooms, G09 and G10 the exit passages, G11 the
    // kitchen, 1 and 2 the stairs.)
    let numbers: Vec<String> = st.iter().filter(|e| e.class == "IfcSpace").filter_map(|e| e.name.clone()).collect();
    for n in ["G07", "G08", "G09", "G10", "G11", "1", "2"] {
        assert!(numbers.iter().any(|x| x == n), "{n}: {numbers:?}");
    }
    assert!(st.iter().filter(|e| e.class == "IfcSanitaryTerminal" && riviera_core::groups::instance_of(e).is_none()).count() >= 4 + 3 + 2 + 3 + 3);
    assert_eq!(st.iter().filter(|e| e.class == "IfcStair").count(), 2 * 6 + 1, "two exit stairs of six storeys, and the pool podium's");
    // The kitchen: its equipment under a Type I hood over the cook line and a Type II over the
    // dish machine, and no errors.
    let k = ok(&mut app, "foodservice.check", json!({}));
    let mut hoods: Vec<&str> = k["hoods"].as_array().unwrap().iter().map(|h| h["hood_type"].as_str().unwrap()).collect();
    hoods.sort_unstable();
    assert_eq!(hoods, vec!["I", "II"], "{k:#}");
    assert!(k["pieces"].as_u64().unwrap() >= 23 && k["findings"].as_array().unwrap().iter().all(|f| f["severity"] != "error"), "{k:#}");
    // The atrium's glazed roof closed in by four curtain walls.
    assert_eq!(st.iter().filter(|e| e.class == "IfcCurtainWall").count(), 4);
    // The atrium through six storeys under its glazed roof.
    let a = ok(&mut app, "atrium.check", json!({}))[0].clone();
    assert_eq!((a["storeys"].as_u64(), a["levels"].as_array().unwrap().len()), (Some(6), 6), "{a:#}");
    // The roof pool on its podium, and the baffles keeping its direct sun under a quarter.
    let pool = ok(&mut app, "pool.list", json!({}))[0]["id"].clone();
    let sun = ok(&mut app, "shading.sun_check", json!({ "elements": [pool] }));
    assert!(sun["areas"][0]["passes"] == true, "{sun:#}");
    assert_eq!(st.iter().filter(|e| riviera_core::sun_control::recipe(e).is_some()).count(), 1);
    // The ground floor's set-ups: the ballroom's rounds and the restaurant's four-tops (fewer
    // since the corridors to the corner lifts were taken from the ballroom and conference rooms).
    assert!(st.iter().filter(|e| e.param("rxd:seating").is_some()).count() > 350);
    // Six lifts: four guest lifts in the corners and two service lifts.
    assert_eq!(st.iter().filter(|e| e.class == "IfcTransportElement").count(), 6);
    // The basement: concrete on strip and pad footings, and its sump with two pumps.
    assert_eq!(st.iter().filter(|e| e.class == "IfcFooting").count(), 4 + 6);
    assert_eq!(riviera_core::sumps::all(&st).len(), 1);
    assert_eq!(st.iter().filter(|e| e.class == "IfcPump" && e.param("rxd:sump").is_some()).count(), 2);
    // The roof's solar panels and the site's drive.
    let pv: Vec<_> = st.iter().filter_map(riviera_core::pv_arrays::recipe).collect();
    assert!(pv.len() == 1 && pv[0].modules.len() > 200, "{}", pv.len());
    assert_eq!(ok(&mut app, "alignment.list", json!({})).as_array().unwrap().len(), 1);
    // Its layouts can be made again (Edit Layout): every layout tool it ran tagged its pieces.
    let made_by = |cmd: &str| st.iter().find(|e| e.param("rxd:made_by").and_then(|v| v["command"].as_str()) == Some(cmd)).map(|e| e.id());
    for cmd in ["foodservice.lineup", "atrium.create", "seating.layout", "shading.baffles"] {
        let piece = made_by(cmd).unwrap_or_else(|| panic!("nothing in the hotel was made by {cmd}"));
        let l = ok(&mut app, "layout.get", json!({ "element_id": piece }));
        assert_eq!(l["command"], cmd, "{l:#}");
    }
    // The atrium made again under a barrel vault, in one step.
    let roof = made_by("atrium.create").unwrap();
    let r = ok(&mut app, "layout.redo", json!({ "element_id": roof, "params": { "form": "barrel" } }));
    assert!(r["removed"].as_u64().unwrap() > 6, "{r:#}");
    assert_eq!(ok(&mut app, "atrium.check", json!({}))[0]["storeys"], 6);
}

#[test]
fn the_cabins_sample_follows_its_arc() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "cabins_on_a_curve");
    // Ten cabins along the 46.4 m arc from 0.5 m every 4.5 m, every other one mirrored but 104,
    // set unmirrored by hand.
    let units = ok(&mut app, "unit.list", json!({}));
    let hands: Vec<(&str, bool)> = units.as_array().unwrap().iter().map(|u| (u["number"].as_str().unwrap(), u["mirrored"].as_bool().unwrap())).collect();
    assert_eq!(hands.len(), 10, "{hands:?}");
    for (n, m) in &hands {
        let k: u32 = n.parse::<u32>().unwrap() - 101;
        assert_eq!(*m, k % 2 == 1 && *n != "104", "{hands:?}");
    }
    // The array follows the arc: its copies sit on a circle 1.5 m outside the path's.
    let st = store(&app);
    let a = st.iter().find(|e| riviera_core::modular_units::array_recipe(e).is_some()).unwrap();
    assert!(riviera_core::modular_units::array_recipe(a).unwrap().follow.is_some());
    let r: Vec<f64> = st.iter().filter(|e| riviera_core::modular_units::copy_info(e).is_some()).filter_map(riviera_core::groups::recipe).map(|g| (g.origin[0] - 20.0).hypot(g.origin[1] + 15.0)).collect();
    assert!(r.iter().all(|r| (r - 26.5).abs() < 0.1), "{r:?}");
    // The fit accepted: a 4.65 m pitch, nothing left over to flag.
    assert!((riviera_core::modular_units::array_recipe(a).unwrap().pitch.unwrap() - 4.65).abs() < 1e-6);
    let s = ok(&mut app, "suggestions.list", json!(null));
    assert!(s.as_array().unwrap().iter().all(|s| !s["id"].as_str().unwrap().starts_with("unit.fit:")), "{s:#}");
}

#[test]
fn the_office_lighting_grid_fills_its_ceiling() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "office_lighting_grid");
    let st = store(&app);
    let a = st.iter().find(|e| riviera_core::planar_arrays::recipe(e).is_some()).unwrap().id();
    let m = ok(&mut app, "array.planar_members", json!({ "array_id": a }));
    let lay = &m["layout"];
    // 7 columns × 4 rows of 0.6 m luminaires every 2.4 m, centred 1.2 m in; two over the void
    // left out, two reaching into it dropped.
    assert_eq!((lay["columns"].as_u64(), lay["rows"].as_u64()), (Some(7), Some(4)), "{lay:#}");
    // The skylight's cell (column 1, row 0) left out by hand: 23.
    assert_eq!((lay["outside"].as_u64(), lay["dropped"].as_u64(), lay["excluded"].as_u64(), lay["placed"].as_u64()), (Some(2), Some(2), Some(1), Some(23)), "{lay:#}");
    assert!(m["members"].as_array().unwrap().iter().all(|m| m["cell"] != json!([1, 0])));
    // They hang under the 25 mm ceiling at 2.7 m: tops at its underside.
    let ceiling = st.iter().find(|e| riviera_core::floors::slab_recipe(e).is_some_and(|(k, _)| k == riviera_core::floors::SlabKind::Ceiling)).unwrap();
    let g = riviera_core::floors::regenerate(&st, ceiling).unwrap();
    let top = riviera_core::path_arrays::mesh_top(&st, m["members"][0]["type"].as_str().unwrap());
    let z = m["members"][0]["z"].as_f64().unwrap();
    assert!((z + top - (g.top - g.thickness)).abs() < 1e-9, "{z} {top} {}", g.top - g.thickness);
    // The 2.4 m pitch leaves 0.6 m over across the columns and 1.8 m across the rows: two fit
    // warnings, the columns' remedy a 2.5 m pitch.
    let s = ok(&mut app, "suggestions.list", json!(null));
    let s = s.as_array().unwrap();
    assert_eq!(s.len(), 2, "{s:#?}");
    assert!(s.iter().all(|s| s["severity"] == "fit_warning"));
    let cols = s.iter().find(|s| s["id"].as_str().unwrap().ends_with(":0")).unwrap();
    assert!(cols["remedies"].as_array().unwrap().iter().any(|r| r["id"] == "pitch:0:2.5"), "{cols:#}");
}

#[test]
fn the_office_sprinkler_grids_meet_nfpa_13() {
    let work = tempfile::tempdir().unwrap();
    let mut app = open(work.path(), "office_sprinkler_grid");
    assert_eq!(ok(&mut app, "fire_code.basis", json!(null))["basis"]["pack"], "nfpa13");
    let grids = ok(&mut app, "sprinkler.grids", json!(null));
    let grids = grids.as_array().unwrap();
    let by = |name: &str| grids.iter().find(|g| g["name"] == name).unwrap_or_else(|| panic!("{name}: {grids:#?}"));
    // The office, Light Hazard: 3 × 3 heads at 3.67 × 4.0 m.
    let o = &by("Office sprinklers")["check"];
    assert_eq!((o["limits"]["hazard"].as_str(), o["heads"].as_u64(), o["confirmed"].as_bool()), (Some("lh"), Some(9), Some(true)), "{o:#}");
    // The store, its room's Ordinary Hazard Group 2: 2 × 4 at 3.4 × 3.0 m, laid out to the code
    // again after the fixed spacing broke its 12.1 m² a head.
    let s = by("Store sprinklers");
    let c = &s["check"];
    assert_eq!((c["limits"]["hazard"].as_str(), c["heads"].as_u64(), c["confirmed"].as_bool()), (Some("oh2"), Some(8), Some(true)), "{c:#}");
    assert!(s["recipe"].get("pitch").is_none());
    assert!((c["layout"]["pitch"][0].as_f64().unwrap() - 3.4).abs() < 1e-9 && (c["layout"]["pitch"][1].as_f64().unwrap() - 3.0).abs() < 1e-9);
    // Nothing left to review.
    let st = ok(&mut app, "suggestions.list", json!(null));
    assert!(st.as_array().unwrap().iter().all(|s| !s["id"].as_str().unwrap().starts_with("sprinkler.")), "{st:#}");
}
