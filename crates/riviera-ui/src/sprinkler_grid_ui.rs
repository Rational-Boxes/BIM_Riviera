// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Sprinkler grids and the fire code basis (PARAMETRIC_MEP.md §3, §3.1): Systems › Sprinkler
//! Grid fills the selected ceiling, room or space (or typed corners) with heads spaced to the
//! model's fire code; Fire Code Basis chooses the code (never silently); Hazard Class sets a
//! space's own; Modify | Sprinkler Grids edits, empties cells of, checks or releases a grid.

use riviera_core::sprinkler_grids;
use riviera_core::{ElementId, GlobalId, Store};
use serde_json::{Value, json};
use wxdragon::prelude::*;

use super::{Gui, error};

fn info(frame: &Frame, message: &str) {
    let d = MessageDialog::builder(frame, message, "BIM Riviera").with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation).build();
    d.show_modal();
}

fn by_guid(store: &Store, guid: &str) -> Option<ElementId> {
    GlobalId::parse(guid).and_then(|g| store.find_by_guid(&g))
}

/// The grid an element belongs to: itself, or a head's grid while it exists.
fn grid_of(store: &Store, id: ElementId) -> Option<ElementId> {
    sprinkler_grids::grid_of(store, store.get(id)?)
}

impl Gui {
    /// The basis's hazard classes: (id, name), or none without a basis.
    fn fire_hazards(&mut self) -> Option<Vec<(String, String)>> {
        let b = self.run("fire_code.basis", json!(null)).ok()?;
        let pack = b["basis"]["pack"].as_str()?.to_owned();
        let p = self.run("fire_code.pack", json!({ "id": pack })).ok()?;
        Some(p["hazards"].as_array()?.iter().map(|h| (h["id"].as_str().unwrap_or_default().to_owned(), h["name"].as_str().unwrap_or_default().to_owned())).collect())
    }

    /// Manage › Fire Code Basis: the code, its edition and the model's default hazard class.
    /// True when a basis is set afterwards.
    pub(crate) fn fire_code_basis(&mut self) -> bool {
        let frame = self.frame;
        let packs = match self.run("fire_code.packs", json!(null)) {
            Ok(v) => v.as_array().cloned().unwrap_or_default(),
            Err(e) => {
                error(&frame, &e);
                return false;
            }
        };
        let current = self.run("fire_code.basis", json!(null)).unwrap_or_default();
        // Those for the model's location first.
        let mut order: Vec<&Value> = packs.iter().filter(|p| p["suggested"] == true).collect();
        order.extend(packs.iter().filter(|p| p["suggested"] != true));
        let mut labels: Vec<String> = order
            .iter()
            .map(|p| format!("{} — {}{}{}", p["standard"].as_str().unwrap_or_default(), p["title"].as_str().unwrap_or_default(), if p["suggested"] == true { " (this location)" } else { "" }, if p["project"] == true { " (kept with the model)" } else { "" }))
            .collect();
        // A project's own pack (a riviera.fire-codes-1 file), kept with the model.
        labels.push("Import a code pack from a file…".into());
        let at = order.iter().position(|p| p["id"] == current["basis"]["pack"]).unwrap_or(0);
        let f = super::reinforcement_ui::Form::new(&frame, "Fire Code Basis");
        let code = f.choice("Code", &labels, at);
        let ok = f.show("The code sprinkler grids are laid out and confirmed to. Its values come from authorities' restatements and secondary sources: each is marked verified, secondary or unconfirmed, and findings say which.", "Next");
        let k = code.get_selection().map_or(0, |k| k as usize);
        f.dialog.destroy();
        if !ok {
            return current["basis"].is_object();
        }
        let id = match order.get(k) {
            Some(p) => p["id"].as_str().unwrap_or_default().to_owned(),
            None => {
                let Some(path) = self.open_target("Import a Fire Code Pack", "Fire code packs (*.json)|*.json") else { return current["basis"].is_object() };
                match self.run("fire_code.import_pack", json!({ "path": path })) {
                    Ok(v) => v.as_str().unwrap_or_default().to_owned(),
                    Err(e) => {
                        error(&frame, &e);
                        return false;
                    }
                }
            }
        };
        let pack = match self.run("fire_code.pack", json!({ "id": id })) {
            Ok(v) => v,
            Err(e) => {
                error(&frame, &e);
                return false;
            }
        };
        let editions: Vec<String> = pack["editions"].as_array().map(|a| a.iter().filter_map(|e| e.as_str().map(str::to_owned)).collect()).unwrap_or_default();
        // Names in the choice (the dialog stays narrow); examples in the note.
        let hazards: Vec<(String, String)> = pack["hazards"].as_array().map(|a| a.iter().map(|h| (h["id"].as_str().unwrap_or_default().to_owned(), h["name"].as_str().unwrap_or_default().to_owned())).collect()).unwrap_or_default();
        let examples: Vec<String> = pack["hazards"].as_array().map(|a| a.iter().filter(|h| h["examples"].as_str().is_some_and(|e| !e.is_empty())).map(|h| format!("{}: {}", h["name"].as_str().unwrap_or_default(), h["examples"].as_str().unwrap_or_default())).collect()).unwrap_or_default();
        let same = current["basis"]["pack"] == pack["id"];
        let f = super::reinforcement_ui::Form::new(&frame, &format!("Fire Code Basis: {}", pack["standard"].as_str().unwrap_or_default()));
        let ed = f.choice("Edition", &editions, if same { editions.iter().position(|e| current["edition"] == *e).unwrap_or(0) } else { 0 });
        let names: Vec<String> = hazards.iter().map(|h| h.1.clone()).collect();
        let hz = f.choice("Default hazard class", &names, if same { hazards.iter().position(|h| current["basis"]["default_hazard"] == h.0).unwrap_or(0) } else { 0 });
        let note = format!("{}\n\nTypical uses — {}.\n\nThe default class is used by every room and space that sets none (Hazard Class sets a room's own). Grids are re-checked; their heads move only when you lay them out again.", pack["notes"].as_str().unwrap_or_default(), examples.join("; "));
        let ok = f.show(&note, "Set Basis");
        let (e, h) = (ed.get_selection().map_or(0, |k| k as usize), hz.get_selection().map_or(0, |k| k as usize));
        f.dialog.destroy();
        if !ok {
            return current["basis"].is_object();
        }
        let args = json!({ "pack": pack["id"], "edition": editions.get(e), "default_hazard": hazards.get(h).map(|h| h.0.clone()) });
        match self.run("fire_code.set_basis", args) {
            Ok(_) => {
                self.refresh_scene(&frame);
                frame.set_status_text(&format!("Fire code basis: {} {}", pack["standard"].as_str().unwrap_or_default(), editions.get(e).cloned().unwrap_or_default()), 0);
                true
            }
            Err(e) => {
                error(&frame, &e);
                false
            }
        }
    }

    /// A basis, asking for one when there is none (never a silent default).
    fn ensure_fire_basis(&mut self) -> bool {
        if self.fire_hazards().is_some() {
            return true;
        }
        info(&self.frame, "Sprinkler grids are laid out and confirmed to the model's fire code, which is not chosen yet. Choose it now.");
        self.fire_code_basis()
    }

    /// Systems › Hazard Class: the selected rooms' and spaces' own class.
    pub(crate) fn space_hazard(&mut self) {
        let frame = self.frame;
        let Some(store) = self.store_now() else { return };
        let spaces: Vec<ElementId> = self.selection().into_iter().filter(|id| store.get(*id).is_some_and(|e| e.class == "IfcSpace")).collect();
        if spaces.is_empty() {
            return error(&frame, "Select rooms or MEP spaces first.");
        }
        if !self.ensure_fire_basis() {
            return;
        }
        let Some(hazards) = self.fire_hazards() else { return };
        let mut names = vec!["The model's default".to_owned()];
        names.extend(hazards.iter().map(|h| h.1.clone()));
        let own = store.get(spaces[0]).and_then(riviera_core::fire_codes::space_hazard);
        let at = own.and_then(|o| hazards.iter().position(|h| h.0 == o)).map_or(0, |k| k + 1);
        let f = super::reinforcement_ui::Form::new(&frame, "Hazard Class");
        let c = f.choice("Hazard class", &names, at);
        let ok = f.show(&format!("For the {} selected room(s) or space(s), in the fire code basis's terms. Sprinkler grids in them are re-checked.", spaces.len()), "Set");
        let k = c.get_selection().map_or(0, |k| k as usize);
        f.dialog.destroy();
        if !ok {
            return;
        }
        let hazard = if k == 0 { Value::Null } else { json!(hazards[k - 1].0) };
        match self.run("fire_code.set_hazard", json!({ "space_ids": spaces.iter().map(|s| s.0).collect::<Vec<_>>(), "hazard": hazard })) {
            Ok(_) => {
                self.refresh_scene(&frame);
                frame.set_status_text(&format!("Hazard class set: {}", names[k]), 0);
            }
            Err(e) => error(&frame, &e),
        }
    }

    /// The form shared by Sprinkler Grid and Edit Grid: (args, or None when cancelled).
    fn grid_form(&mut self, title: &str, note: &str, current: Option<&sprinkler_grids::SprinklerGridRecipe>, typed_outline: bool) -> Option<Value> {
        let frame = self.frame;
        let store = self.store_now()?;
        let heads = |store: &Store| -> Vec<(ElementId, String)> {
            let mut v: Vec<(ElementId, String)> = store
                .iter()
                .filter(|e| riviera_core::mesh_objects::mesh_object_type(e).is_some_and(|t| t.category == riviera_core::mesh_objects::Category::Sprinkler) && riviera_core::mep_sprinklers::mounting(e) != riviera_core::mep_sprinklers::Mounting::Sidewall)
                .map(|e| (e.id(), e.name.clone().unwrap_or_default()))
                .collect();
            v.sort_by(|a, b| a.1.cmp(&b.1));
            v
        };
        let mut types = heads(&store);
        if types.is_empty() {
            if let Err(e) = self.run("mep_type.load_starters", json!({ "names": ["Pendent Sprinkler", "Upright Sprinkler", "Sidewall Sprinkler"] })) {
                error(&frame, &e);
                return None;
            }
            types = heads(&self.store_now()?);
        }
        let hazards = self.fire_hazards()?;
        let mut hazard_names = vec!["From the room or space, else the model's".to_owned()];
        hazard_names.extend(hazards.iter().map(|h| h.1.clone()));
        let type_at = current.and_then(|r| by_guid(&store, &r.head_type)).and_then(|t| types.iter().position(|x| x.0 == t)).unwrap_or(0);
        let hazard_at = current.and_then(|r| r.hazard.clone()).and_then(|h| hazards.iter().position(|x| x.0 == h)).map_or(0, |k| k + 1);
        let pitch = current.and_then(|r| r.pitch);
        let (along_text, across_text) = match pitch {
            Some(p) => (self.format_length(p[0]), self.format_length(p[1])),
            None => (String::new(), String::new()),
        };
        let angle = current.map_or(0.0, |r| r.angle.to_degrees());
        let mut problem = String::new();
        loop {
            let f = super::reinforcement_ui::Form::new(&frame, title);
            let ty = f.choice("Head type", &types.iter().map(|t| t.1.clone()).collect::<Vec<_>>(), type_at);
            let hz = f.choice("Hazard class", &hazard_names, hazard_at);
            let along = f.text("Spacing along", &along_text, "Blank: the code's (the fewest heads, evenly spaced)");
            let across = f.text("Spacing across", &across_text, "Blank: the code's");
            let ang = f.text("Grid angle (°)", &format!("{angle:.1}"), "The columns' direction, counter-clockwise from x");
            let outline = typed_outline.then(|| f.text("Outline corners", "", "x, y; x, y; … in project units (no ceiling, room or space was selected)"));
            let ok = f.show(&format!("{note}{problem}"), "OK");
            let k = ty.get_selection().map_or(0, |k| k as usize);
            let h = hz.get_selection().map_or(0, |k| k as usize);
            let (a, c, g) = (along.get_value(), across.get_value(), ang.get_value());
            let o = outline.map(|t| t.get_value());
            f.dialog.destroy();
            if !ok {
                return None;
            }
            let mut args = json!({ "head_type": types.get(k)?.0 .0 });
            if h > 0 {
                args["hazard"] = json!(hazards[h - 1].0);
            }
            let result = (|| -> Result<Value, String> {
                match (a.trim().is_empty(), c.trim().is_empty()) {
                    (true, true) => {}
                    (false, false) => {
                        let u = self.parse_length_text(a.trim()).filter(|v| *v > 0.0).ok_or_else(|| format!("“{a}” is not a spacing"))?;
                        let v = self.parse_length_text(c.trim()).filter(|v| *v > 0.0).ok_or_else(|| format!("“{c}” is not a spacing"))?;
                        args["pitch"] = json!([u, v]);
                    }
                    _ => return Err("Give both spacings, or neither for the code's".into()),
                }
                let deg: f64 = g.trim().replace(',', ".").parse().map_err(|_| format!("“{g}” is not an angle"))?;
                args["angle"] = json!(deg.to_radians());
                if let Some(o) = &o {
                    let mut points = Vec::new();
                    for p in o.split(';').map(str::trim).filter(|p| !p.is_empty()) {
                        let (x, y) = p.split_once(',').ok_or_else(|| format!("“{p}” is not a point x, y"))?;
                        let x = self.parse_length_text(x.trim()).ok_or_else(|| format!("“{x}” is not a length"))?;
                        let y = self.parse_length_text(y.trim()).ok_or_else(|| format!("“{y}” is not a length"))?;
                        points.push([x, y]);
                    }
                    if points.len() < 3 {
                        return Err("The outline needs three corners or more".into());
                    }
                    args["region"] = json!({ "points": points });
                }
                Ok(args.clone())
            })();
            match result {
                Ok(v) => return Some(v),
                Err(p) => problem = format!("\n\n⚠ {p}"),
            }
        }
    }

    fn report_grid(&mut self, v: &Value, what: &str) {
        let frame = self.frame;
        self.refresh_scene(&frame);
        let c = &v["check"];
        let verdict = if c["confirmed"] == true {
            format!("confirmed against {} {}", c["limits"]["standard"].as_str().unwrap_or_default(), c["limits"]["hazard_name"].as_str().unwrap_or_default())
        } else {
            format!("{} code violation(s): see the suggestions banner", c["violations"].as_array().map_or(0, |a| a.len()))
        };
        let l = &v["layout"];
        frame.set_status_text(&format!("{what}: {} heads, {} × {} spacing; {verdict}", l["placed"], self.format_length(l["pitch"][0].as_f64().unwrap_or(0.0)), self.format_length(l["pitch"][1].as_f64().unwrap_or(0.0))), 0);
    }

    /// Systems › Sprinkler Grid: the selected ceiling, room or space (or typed corners) filled
    /// with heads spaced to the fire code.
    pub(crate) fn sprinkler_grid(&mut self) {
        let frame = self.frame;
        let Some(store) = self.store_now() else {
            return frame.set_status_text("Open or create a project first (File > New)", 0);
        };
        if !self.ensure_fire_basis() {
            return;
        }
        let is_ceiling = |e: &riviera_core::Element| riviera_core::floors::slab_recipe(e).is_some_and(|(k, _)| k == riviera_core::floors::SlabKind::Ceiling);
        let host = self.selection().into_iter().find(|id| store.get(*id).is_some_and(|e| e.class == "IfcSpace" || is_ceiling(e)));
        let level_guid = host.and_then(|h| {
            let e = store.get(h)?;
            riviera_core::floors::slab_recipe(e).map(|(_, r)| r.level).or_else(|| riviera_core::rooms::room_recipe(e).map(|r| r.level)).or_else(|| riviera_core::mep_spaces::space_recipe(e).map(|r| r.level))
        });
        let level = level_guid.and_then(|g| by_guid(&store, &g)).or_else(|| self.active_view().and_then(|v| v.plan.as_ref()).map(|p| p.level)).or_else(|| riviera_core::levels::list(&store).first().map(|l| l.id));
        let Some(level) = level else { return error(&frame, "The model has no level.") };
        let note = match host {
            Some(h) => format!("Fill {} with heads spaced to the fire code basis: each axis gets the fewest heads, evenly spaced with half a space at each wall, within the class's spacing, wall distance and area per head. The heads hang from the ceiling and the grid follows the outline.", store.get(h).and_then(|e| e.name.clone()).unwrap_or_else(|| "the selection".into())),
            None => "No ceiling, room or space is selected: type the outline's corners (or Cancel, select one, and start again).".into(),
        };
        let Some(mut args) = self.grid_form("Sprinkler Grid", &note, None, host.is_none()) else { return };
        if let Some(h) = host {
            args["region"] = json!({ "host": h.0 });
        }
        args["level"] = json!(level.0);
        match self.run("sprinkler.grid", args) {
            Ok(v) => {
                self.report_grid(&v, "Sprinkler grid made");
                if let Some(g) = v["grid_id"].as_u64() {
                    let ids: Vec<ElementId> = self.store_now().map(|s| s.iter().filter(|e| sprinkler_grids::head_of(e).is_some_and(|h| by_guid(&s, &h.grid) == Some(ElementId(g)))).map(|e| e.id()).collect()).unwrap_or_default();
                    self.select_ids(&ids, super::select::Combine::Replace);
                }
            }
            Err(e) => error(&frame, &format!("The grid was not made:\n{e}")),
        }
    }

    fn selected_grid(&mut self) -> Option<(ElementId, sprinkler_grids::SprinklerGridRecipe)> {
        let store = self.store_now()?;
        let g = self.selection().into_iter().find_map(|id| grid_of(&store, id))?;
        Some((g, sprinkler_grids::recipe(store.get(g)?)?))
    }

    /// Modify | Sprinkler Grids › Edit Grid.
    pub(crate) fn edit_sprinkler_grid(&mut self) {
        let frame = self.frame;
        let Some((g, r)) = self.selected_grid() else {
            return error(&frame, "Select a sprinkler grid's head first (Sprinkler Grid makes one).");
        };
        if !self.ensure_fire_basis() {
            return;
        }
        let Some(mut args) = self.grid_form("Edit Sprinkler Grid", "Laid out again to the current basis; each remaining cell keeps its head.", Some(&r), false) else { return };
        args["grid_id"] = json!(g.0);
        if args.get("pitch").is_none() {
            args["clear_pitch"] = json!(true);
        }
        if args.get("hazard").is_none() {
            args["clear_hazard"] = json!(true);
        }
        match self.run("sprinkler.set_grid", args) {
            Ok(v) => self.report_grid(&v, "Sprinkler grid laid out again"),
            Err(e) => error(&frame, &e),
        }
    }

    /// Modify | Sprinkler Grids › Empty Cells: the selected heads' cells left empty.
    pub(crate) fn exclude_sprinkler_cells(&mut self) {
        let frame = self.frame;
        let Some(store) = self.store_now() else { return };
        let mut by_grid: std::collections::BTreeMap<ElementId, Vec<[u32; 2]>> = std::collections::BTreeMap::new();
        for id in self.selection() {
            if let Some(e) = store.get(id)
                && let Some(h) = sprinkler_grids::head_of(e)
                && let Some(g) = sprinkler_grids::grid_of(&store, e)
            {
                by_grid.entry(g).or_default().push(h.cell);
            }
        }
        if by_grid.is_empty() {
            return error(&frame, "Select heads of a sprinkler grid first.");
        }
        for (g, cells) in by_grid {
            match self.run("sprinkler.set_grid", json!({ "grid_id": g.0, "exclude": cells })) {
                Ok(v) => self.report_grid(&v, "Cells emptied"),
                Err(e) => return error(&frame, &e),
            }
        }
    }

    /// Modify | Sprinkler Grids › Check: the grid's confirmation, in words.
    pub(crate) fn check_sprinkler_grid(&mut self) {
        let frame = self.frame;
        let Some((g, _)) = self.selected_grid() else {
            return error(&frame, "Select a sprinkler grid's head first.");
        };
        match self.run("sprinkler.grid_check", json!({ "grid_id": g.0 })) {
            Ok(c) => {
                let l = &c["limits"];
                let conf = match l["confidence"].as_str() {
                    Some("V") => "verified in an authority's restatement",
                    Some("S") => "from secondary sources",
                    _ => "unconfirmed: check against the standard",
                };
                let mut text = format!(
                    "{} heads, checked against {} {} ({}; {}; {conf}).\n\nMaximum spacing {}, wall distance {}{}.\n\n",
                    c["heads"],
                    l["standard"].as_str().unwrap_or_default(),
                    l["hazard_name"].as_str().unwrap_or_default(),
                    l["clause"].as_str().unwrap_or_default(),
                    l["source"].as_str().unwrap_or_default(),
                    self.format_length(l["max_spacing"].as_f64().unwrap_or(0.0)),
                    self.format_length(l["max_wall"].as_f64().unwrap_or(0.0)),
                    l["max_area"].as_f64().map(|a| format!(", {a:.1} m² a head")).unwrap_or_default()
                );
                if c["confirmed"] == true {
                    text.push_str("Confirmed: every part of the outline is covered and every limit is met.");
                } else {
                    for v in c["violations"].as_array().into_iter().flatten() {
                        text.push_str(&format!("• {}\n", v["message"].as_str().unwrap_or_default()));
                    }
                }
                if c["stale"] == true {
                    text.push_str("\n\nThe heads were laid out to another basis or hazard class: Edit Grid › OK lays them out to this one.");
                }
                text.push_str("\n\nObstructions, deflector distances and hydraulics are not checked yet.");
                info(&frame, &text);
            }
            Err(e) => error(&frame, &e),
        }
    }

    /// Modify | Sprinkler Grids › Release: the heads become ordinary heads.
    pub(crate) fn release_sprinkler_grid(&mut self) {
        let frame = self.frame;
        let Some((g, _)) = self.selected_grid() else {
            return error(&frame, "Select a sprinkler grid's head first.");
        };
        match self.run("sprinkler.release_grid", json!({ "grid_id": g.0 })) {
            Ok(n) => {
                self.refresh_scene(&frame);
                frame.set_status_text(&format!("Grid released: {n} heads are ordinary heads now"), 0);
            }
            Err(e) => error(&frame, &e),
        }
    }
}
