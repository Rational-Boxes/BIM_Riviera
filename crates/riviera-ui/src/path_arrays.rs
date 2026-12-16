// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Array along Path in the window (ARC-MOD-033): the tool, a selected array's Properties and
//! Unarray.
//!
//! Select a component (a placed custom object), or pick one up in the Component Library, and
//! choose Modify › Array along Path (AP). Then either click a wall, a grid line or a floor
//! (ceiling, deck) to follow its line or its edges, or click points in a plan to draw a path and
//! press Enter (Properties: polyline, spline or arc; closed). The distribution, corners and
//! orientation are in Properties while the tool runs and on the array afterwards; every change
//! regenerates the copies.
//!
//! Array over Region (`array.planar`, AG) uses the same tool: click a floor, ceiling or deck to
//! fill its boundary, or click the region's corners and press Enter (Coordinates (XY) types
//! them). A form then asks each axis's spacing, justification (chosen per array, no default) and
//! edge inset, the grid's angle, what copies partly outside do, stagger and handing; Edit Planar
//! Array shows it again for a selected array.

use riviera_core::ElementId;
use riviera_core::path_arrays::{self, Corners, Mode, Orientation, PathSpec, Shape};
use riviera_render::RenderBackend;
use riviera_render::plan::Lines;
use serde_json::{Value, json};
use wxdragon::prelude::*;

use super::components::Source;
use super::{Gui, error};

const PREVIEW: [f32; 4] = [0.05, 0.35, 0.95, 1.0];

const MODES: [(Mode, &str); 4] = [
    (Mode::Number, "Number"),
    (Mode::Fixed, "Fixed Distance"),
    (Mode::Max, "Maximum Spacing"),
    (Mode::Min, "Minimum Spacing"),
];
const CORNERS: [(Corners, &str); 3] = [
    (Corners::Through, "Spaced through corners"),
    (Corners::EveryCorner, "At every corner"),
    (Corners::Skip, "Corners left empty"),
];
const ORIENTATIONS: [(Orientation, &str); 4] = [
    (Orientation::Follow, "Follow path"),
    (Orientation::Fixed, "Same for all"),
    (Orientation::Outward, "Face outward"),
    (Orientation::Inward, "Face inward"),
];
const SHAPES: [(Shape, &str); 3] = [
    (Shape::Polyline, "Polyline"),
    (Shape::Spline, "Spline"),
    (Shape::Arc, "Arc (3 points)"),
];

/// The Array along Path tool.
#[derive(Debug, Clone)]
pub struct ArrayTool {
    /// What to repeat: `{type_id}` or `{library, item}`.
    source: Value,
    name: String,
    level: Option<ElementId>,
    points: Vec<[f64; 2]>,
    cursor: Option<[f64; 2]>,
    shape: Shape,
    closed: bool,
    mode: Mode,
    value: f64,
    counts: Vec<u32>,
    corners: Corners,
    orientation: Orientation,
    /// Array over Region (`array.planar`): the drawn points or the clicked host are a region.
    planar: bool,
}

fn label<T: PartialEq + Copy>(table: &[(T, &'static str)], v: T) -> i32 {
    table.iter().position(|x| x.0 == v).unwrap_or(0) as i32
}

fn from_label<T: Copy>(table: &[(T, &'static str)], text: &str) -> Option<T> {
    table.iter().find(|x| x.1 == text).map(|x| x.0)
}

fn choices<T>(table: &[(T, &'static str)]) -> Vec<(String, i32)> {
    table
        .iter()
        .enumerate()
        .map(|(i, x)| (x.1.to_owned(), i as i32))
        .collect()
}

/// Indices from 0 shown as numbers from 1, comma-separated.
fn numbers(indices: &[usize]) -> String {
    indices.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(", ")
}

fn parse_counts(text: &str) -> Vec<u32> {
    text.split([',', ' ', ';'])
        .filter_map(|t| t.trim().parse().ok())
        .collect()
}

impl Gui {
    /// Modify › Array along Path.
    pub(crate) fn start_array_tool(&mut self) {
        self.start_array_tool_as(false);
    }

    /// Modify › Array over Region.
    pub(crate) fn start_planar_array_tool(&mut self) {
        self.start_array_tool_as(true);
    }

    fn start_array_tool_as(&mut self, planar: bool) {
        let frame = self.frame;
        if self.doc.is_none() {
            return frame.set_status_text("Open or create a project first (File > New)", 0);
        }
        let store = self.store_now();
        // The selected custom object's type, else what Place Component holds.
        let picked = self.selection().into_iter().find_map(|id| {
            let s = store.as_ref()?;
            let (t, _) = riviera_core::mesh_objects::type_of(s, s.get(id)?)?;
            Some((
                json!({ "type_id": t }),
                s.get(t)?.name.clone().unwrap_or_default(),
            ))
        });
        let held = self.place_tool.as_ref().and_then(|t| {
            let source = match &t.source {
                Source::Type(ty) => json!({ "type_id": ty }),
                Source::Item { library, item } => json!({ "library": library, "item": item }),
                // Path arrays of fragments are not built yet.
                Source::Fragment { .. } => return None,
            };
            Some((source, t.name.clone()))
        });
        let Some((source, name)) = picked.or(held) else {
            return error(
                &frame,
                &format!("Select a placed component (a custom object), or pick one in the Component Library, then {}.", if planar { "Array over Region" } else { "Array along Path" }),
            );
        };
        let level = self
            .active_view()
            .and_then(|v| v.plan.as_ref())
            .map(|p| p.level)
            .or_else(|| {
                store
                    .as_ref()
                    .and_then(|s| riviera_core::levels::list(s).first().map(|l| l.id))
            });
        self.end_tool(&frame);
        self.end_insert_tool();
        self.end_modify();
        self.clear_selection();
        self.array_tool = Some(ArrayTool {
            source,
            name: name.clone(),
            level,
            points: Vec::new(),
            cursor: None,
            shape: Shape::Polyline,
            closed: planar,
            mode: Mode::Number,
            value: 6.0,
            counts: Vec::new(),
            corners: Corners::Through,
            orientation: Orientation::Follow,
            planar,
        });
        self.properties_stale = true;
        if planar {
            return frame.set_status_text(
                &format!("Array {name} over Region: click a floor, ceiling or deck to fill it, or click the region's corners (Enter finishes; Coordinates (XY) types them). Esc cancels."),
                0,
            );
        }
        frame.set_status_text(
            &format!(
                "Array {name} along Path: click a wall, grid line or floor to follow it, or click points to draw a path (Enter finishes). Esc cancels."
            ),
            0,
        );
    }

    pub(crate) fn end_array_tool(&mut self) -> bool {
        if self.array_tool.take().is_none() {
            return false;
        }
        if let Some(v) = self.viewport() {
            v.set_overlay_lines(&[]);
        }
        self.properties_stale = true;
        true
    }

    /// A path point: snapped in a plan; in 3D on the surface under the cursor (or the ground).
    fn array_point(&self, x: i32, y: i32) -> Option<[f64; 2]> {
        self.place_at(x, y).map(|(p, _, _)| p)
    }

    pub(crate) fn array_motion(&mut self, x: i32, y: i32) {
        let p = self.array_point(x, y);
        let z = self
            .active_view()
            .and_then(|v| v.plan.as_ref())
            .map_or(0.0, |pl| pl.range.cut)
            + 0.004;
        let Some(t) = &mut self.array_tool else {
            return;
        };
        t.cursor = p;
        let mut pts = t.points.clone();
        if let Some(c) = p {
            pts.push(c);
        }
        if t.closed && pts.len() > 2 {
            pts.push(pts[0]);
        }
        let segments = pts
            .windows(2)
            .map(|w| {
                [
                    [w[0][0] as f32, w[0][1] as f32, z as f32],
                    [w[1][0] as f32, w[1][1] as f32, z as f32],
                ]
            })
            .collect();
        if let Some(v) = self.viewport() {
            v.set_overlay_lines(&[Lines {
                color: PREVIEW,
                width: 0.5,
                segments,
            }]);
        }
    }

    pub(crate) fn array_click(&mut self, x: i32, y: i32, panel: &Panel) {
        let frame = self.frame;
        let Some(t) = &self.array_tool else { return };
        // Array over Region: the first click on a floor, ceiling or deck fills it.
        if t.planar
            && t.points.is_empty()
            && let Some(hit) = self.element_at(x, y, panel)
            && self.store_now().and_then(|s| s.get(hit).and_then(riviera_core::sketch::sketch_of)).is_some()
        {
            return self.make_planar(json!({ "host": hit }), None);
        }
        // The first click on a wall, grid line or floor follows it.
        if !t.planar
            && t.points.is_empty()
            && let Some(hit) = self.element_at(x, y, panel)
            && let Some(store) = self.store_now()
            && let Some(e) = store.get(hit)
        {
            let path = if riviera_core::walls::wall_recipe(e).is_some()
                || riviera_core::grids::grid_data(e).is_some()
            {
                Some(json!({ "element": hit }))
            } else if riviera_core::sketch::sketch_of(e).is_some()
                && riviera_core::floors::slab_recipe(e).is_some()
            {
                Some(json!({ "host_edges": hit }))
            } else {
                None
            };
            if let Some(path) = path {
                return self.make_array(path);
            }
        }
        let Some(p) = self.array_point(x, y) else {
            return frame.set_status_text(
                "Array along Path: click points for the path, or click a wall, grid or floor",
                0,
            );
        };
        let Some(t) = &mut self.array_tool else {
            return;
        };
        t.points.push(p);
        let n = t.points.len();
        let shape = t.shape;
        let what = if t.planar { "Array over Region" } else { "Array along Path" };
        if shape == Shape::Arc && n == 3 && !t.planar {
            return self.finish_array_path();
        }
        frame.set_status_text(
            &format!(
                "{what}: {n} point{} — click more, Enter finishes",
                if n == 1 { "" } else { "s" }
            ),
            0,
        );
        self.array_motion(x, y);
    }

    /// Enter: makes the array along the drawn points.
    pub(crate) fn array_key(&mut self, key: i32) -> bool {
        if self.array_tool.is_none() || !matches!(key, WXK_RETURN | WXK_NUMPAD_ENTER) {
            return false;
        }
        self.finish_array_path();
        true
    }

    fn finish_array_path(&mut self) {
        let Some(t) = &self.array_tool else { return };
        if t.planar {
            if t.points.len() < 3 {
                return self.frame.set_status_text("Array over Region: click three corners or more first", 0);
            }
            let points = t.points.clone();
            return self.make_planar(json!({ "points": points }), None);
        }
        if t.points.len() < 2 {
            return self
                .frame
                .set_status_text("Array along Path: click two points or more first", 0);
        }
        let path = json!({ "points": t.points, "shape": t.shape, "closed": t.closed });
        self.make_array(path);
    }

    fn make_array(&mut self, path: Value) {
        let frame = self.frame;
        let Some(t) = self.array_tool.clone() else {
            return;
        };
        let Some(level) = t.level else { return };
        let mut distribution = json!({ "mode": t.mode, "value": t.value });
        if !t.counts.is_empty() {
            distribution["counts"] = json!(t.counts);
        }
        let args = json!({
            "sources": [t.source], "path": path, "level": level, "distribution": distribution,
            "corners": t.corners, "orientation": t.orientation,
            "name": format!("{} Array", t.name),
        });
        match self.run("array.along_path", args) {
            Ok(v) => {
                self.end_array_tool();
                self.refresh_scene(&frame);
                if let Some(id) = v.as_u64() {
                    self.select_ids(&[ElementId(id)], super::select::Combine::Replace);
                }
                frame.set_status_text(
                    "Array made: change its count, spacing and corners in Properties",
                    0,
                );
            }
            Err(e) => error(&frame, &format!("The array was not made:\n{e}")),
        }
    }

    /// The palette while the tool runs.
    pub(crate) fn array_tool_properties(&mut self, grid: &PropertyGrid) -> bool {
        let Some(t) = self.array_tool.clone() else {
            return false;
        };
        if t.planar {
            grid.append(Property::category("Array over Region", "c_arrtool"));
            grid.append(Property::string("Component", "at_name", t.name.clone()));
            grid.set_property_read_only("at_name", true);
            return true;
        }
        grid.append(Property::category("Array along Path", "c_arrtool"));
        grid.append(Property::string("Component", "at_name", t.name.clone()));
        grid.set_property_read_only("at_name", true);
        grid.append(Property::enumeration(
            "Path Shape",
            "at_shape",
            choices(&SHAPES),
            label(&SHAPES, t.shape),
        ));
        grid.append(Property::boolean("Closed", "at_closed", t.closed));
        distribution_rows(
            grid,
            "at",
            t.mode,
            t.value,
            &t.counts,
            t.corners,
            t.orientation,
        );
        true
    }

    /// The rows of a selected path array; `false` if `id` is not one.
    pub(crate) fn path_array_rows(&mut self, grid: &PropertyGrid, id: ElementId) -> bool {
        let Some(store) = self.store_now() else {
            return false;
        };
        let Some(r) = store.get(id).and_then(path_arrays::path_array_recipe) else {
            return false;
        };
        let members = path_arrays::members(&store, &r)
            .map(|m| m.len())
            .unwrap_or(0);
        grid.append(Property::category("Array along Path", "c_pa"));
        grid.append(Property::string("Copies", "pa_copies", members.to_string()));
        grid.set_property_read_only("pa_copies", true);
        let path = match &r.path {
            PathSpec::Drawn {
                points,
                shape,
                closed,
            } => format!(
                "Drawn {} of {} points{}",
                SHAPES
                    .iter()
                    .find(|x| x.0 == *shape)
                    .map_or("path", |x| x.1)
                    .to_lowercase(),
                points.len(),
                if *closed { ", closed" } else { "" }
            ),
            PathSpec::Element { .. } => "Follows a wall or grid line".to_owned(),
            PathSpec::HostEdges { .. } => "Follows a host's edges".to_owned(),
        };
        grid.append(Property::string("Path", "pa_path", path));
        grid.set_property_read_only("pa_path", true);
        distribution_rows(
            grid,
            "pa",
            r.distribution.mode,
            r.distribution.value,
            &r.distribution.counts,
            r.corners,
            r.orientation,
        );
        grid.append(Property::boolean(
            "Include Start",
            "pa_include_start",
            r.include_start,
        ));
        grid.append(Property::boolean(
            "Include End",
            "pa_include_end",
            r.include_end,
        ));
        let off = self.format_length(r.offset);
        grid.append(Property::string("Offset", "pa_offset", off));
        grid.append(Property::string(
            "Rotation Offset",
            "pa_rotation_offset",
            format!("{:.1}°", r.rotation_offset.to_degrees()),
        ));
        grid.append(Property::category("Variation", "c_pa_var"));
        let range = |v: Option<[f64; 2]>, f: &dyn Fn(f64) -> String| {
            v.map_or(String::new(), |[a, b]| format!("{} to {}", f(a), f(b)))
        };
        grid.append(Property::string(
            "Random Turn",
            "pa_var_rotation",
            range(r.variation.rotation, &|v| format!("{:.0}°", v.to_degrees())),
        ));
        grid.set_help_string("pa_var_rotation", "Empty for none; for example 0 to 360");
        grid.append(Property::string(
            "Random Scale",
            "pa_var_scale",
            range(r.variation.scale, &|v| format!("{v}")),
        ));
        grid.set_help_string("pa_var_scale", "Empty for none; for example 0.85 to 1.15");
        grid.append(Property::boolean("Reseed", "pa_reseed", false));
        grid.set_help_string("pa_reseed", "Tick for a new random arrangement");
        grid.append(Property::string(
            "Left Out",
            "pa_excluded",
            numbers(&r.excluded),
        ));
        grid.set_help_string(
            "pa_excluded",
            "Members left out, numbered from 1 along the path (for example 3, 5); empty restores them all",
        );
        true
    }

    /// An edit of the tool's or a selected array's row; `false` if `property` is not one.
    pub(crate) fn path_array_edit(&mut self, property: &str, text: Option<String>) -> bool {
        let text = text.unwrap_or_default();
        if let Some(row) = property.strip_prefix("at_") {
            let Some(t) = &mut self.array_tool else {
                return true;
            };
            match row {
                "shape" => t.shape = from_label(&SHAPES, &text).unwrap_or(t.shape),
                "closed" => t.closed = text == "true" || text == "1",
                "mode" => t.mode = from_label(&MODES, &text).unwrap_or(t.mode),
                "value" => t.value = text.trim().parse().unwrap_or(t.value),
                "counts" => t.counts = parse_counts(&text),
                "corners" => t.corners = from_label(&CORNERS, &text).unwrap_or(t.corners),
                "orientation" => {
                    t.orientation = from_label(&ORIENTATIONS, &text).unwrap_or(t.orientation)
                }
                _ => {}
            }
            self.properties_stale = true;
            return true;
        }
        let Some(row) = property.strip_prefix("pa_") else {
            return false;
        };
        let frame = self.frame;
        let Some(id) = self.selection().first().copied() else {
            return true;
        };
        let Some(r) = self
            .store_now()
            .and_then(|s| s.get(id).and_then(path_arrays::path_array_recipe))
        else {
            return true;
        };
        let mut a = json!({ "array_id": id });
        let mut d = r.distribution.clone();
        let parse_range = |t: &str, angle: bool| -> Option<[f64; 2]> {
            let nums: Vec<f64> = t
                .replace("to", " ")
                .split([' ', ',', '–', '-'])
                .filter_map(|x| x.trim().trim_end_matches('°').parse().ok())
                .collect();
            match nums.as_slice() {
                [lo, hi] => Some(if angle {
                    [lo.to_radians(), hi.to_radians()]
                } else {
                    [*lo, *hi]
                }),
                _ => None,
            }
        };
        match row {
            "mode" => {
                d.mode = from_label(&MODES, &text).unwrap_or(d.mode);
                a["distribution"] = json!(d);
            }
            "value" => {
                d.value = text.trim().parse().unwrap_or(d.value);
                a["distribution"] = json!(d);
            }
            "counts" => {
                d.counts = parse_counts(&text);
                a["distribution"] = json!(d);
            }
            "corners" => a["corners"] = json!(from_label(&CORNERS, &text).unwrap_or(r.corners)),
            "orientation" => {
                a["orientation"] = json!(from_label(&ORIENTATIONS, &text).unwrap_or(r.orientation))
            }
            "include_start" => a["include_start"] = json!(text == "true" || text == "1"),
            "include_end" => a["include_end"] = json!(text == "true" || text == "1"),
            "offset" => a["offset"] = json!(text),
            "rotation_offset" => {
                a["rotation_offset"] = json!(if text.trim().ends_with('°') {
                    text.clone()
                } else {
                    format!("{}°", text.trim())
                })
            }
            "var_rotation" | "var_scale" => {
                let mut v = r.variation.clone();
                let range = parse_range(&text, row == "var_rotation");
                if row == "var_rotation" {
                    v.rotation = range
                } else {
                    v.scale = range
                }
                a["variation"] = json!(v);
            }
            "reseed" => a["reseed"] = json!(true),
            "excluded" => {
                // Numbered from 1 for people; indices from 0 in the commands.
                let want: Vec<usize> = parse_counts(&text).into_iter().filter(|n| *n > 0).map(|n| n as usize - 1).collect();
                let mut failed = None;
                for i in r.excluded.iter().filter(|i| !want.contains(i)) {
                    failed = failed.or(self.run("array.restore_member", json!({ "array_id": id, "index": i })).err());
                }
                for i in want.iter().filter(|i| !r.excluded.contains(i)) {
                    failed = failed.or(self.run("array.exclude_member", json!({ "array_id": id, "index": i })).err());
                }
                if let Some(e) = failed {
                    error(&frame, &format!("The change was not made:\n{e}"));
                }
                self.properties_stale = true;
                self.refresh_scene(&frame);
                return true;
            }
            _ => return true,
        }
        if let Err(e) = self.run("array.set", a) {
            error(&frame, &format!("The change was not made:\n{e}"));
        }
        self.properties_stale = true;
        self.refresh_scene(&frame);
        true
    }

    /// Modify › Unarray: the selected arrays' members become independent objects.
    pub(crate) fn unarray_selection(&mut self) {
        let frame = self.frame;
        let Some(store) = self.store_now() else {
            return;
        };
        let arrays: Vec<ElementId> = self
            .selection()
            .into_iter()
            .filter(|i| {
                store.get(*i).is_some_and(path_arrays::is_array)
            })
            .collect();
        if arrays.is_empty() {
            return frame.set_status_text("Unarray: select a path or planar array first", 0);
        }
        let mut made = 0;
        for a in arrays {
            match self.run("array.unarray", json!({ "array_id": a })) {
                Ok(v) => made += v.as_array().map_or(0, Vec::len),
                Err(e) => return error(&frame, &e),
            }
        }
        self.clear_selection();
        self.refresh_scene(&frame);
        frame.set_status_text(&format!("Unarrayed: {made} independent objects"), 0);
    }
}

fn distribution_rows(
    grid: &PropertyGrid,
    p: &str,
    mode: Mode,
    value: f64,
    counts: &[u32],
    corners: Corners,
    orientation: Orientation,
) {
    grid.append(Property::enumeration(
        "Distribution",
        format!("{p}_mode"),
        choices(&MODES),
        label(&MODES, mode),
    ));
    let (label_v, help) = match mode {
        Mode::Number => ("Number", "How many copies (per side with corners)"),
        _ => ("Spacing", "Metres"),
    };
    grid.append(Property::string(
        label_v,
        format!("{p}_value"),
        format!("{value}"),
    ));
    grid.set_help_string(format!("{p}_value"), help);
    let counts = counts
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    grid.append(Property::string(
        "Counts per Side",
        format!("{p}_counts"),
        counts,
    ));
    grid.set_help_string(
        format!("{p}_counts"),
        "With corners: a number for each side in turn, for example 8, 17",
    );
    grid.append(Property::enumeration(
        "Corners",
        format!("{p}_corners"),
        choices(&CORNERS),
        label(&CORNERS, corners),
    ));
    grid.append(Property::enumeration(
        "Orientation",
        format!("{p}_orientation"),
        choices(&ORIENTATIONS),
        label(&ORIENTATIONS, orientation),
    ));
}

// ---- Array over Region (`array.planar`, DUPLICATION_ENGINE.md §4) ----

const PLANAR_MODES: [&str; 4] = ["Fixed Distance", "Number", "Maximum Spacing", "Minimum Spacing"];
const JUSTIFY: [&str; 4] = ["— choose —", "Start", "Centre", "End"];
const PARTIAL: [&str; 4] = [
    "Flag them for review",
    "Drop them",
    "Keep them (overhanging)",
    "Even the spacing (flush with the insets)",
];
const STAGGER: [&str; 3] = ["None", "Rows", "Columns"];

fn mode_key(label: &str) -> &'static str {
    match label {
        "Number" => "number",
        "Maximum Spacing" => "max",
        "Minimum Spacing" => "min",
        _ => "fixed",
    }
}

fn mode_label(m: Mode) -> &'static str {
    match m {
        Mode::Number => "Number",
        Mode::Max => "Maximum Spacing",
        Mode::Min => "Minimum Spacing",
        Mode::Fixed => "Fixed Distance",
    }
}

fn justify_label(j: riviera_core::duplication::Justify) -> &'static str {
    match j {
        riviera_core::duplication::Justify::Start => "Start",
        riviera_core::duplication::Justify::Centre => "Centre",
        riviera_core::duplication::Justify::End => "End",
    }
}

impl Gui {
    /// The Array over Region form: per axis its distribution, justification (chosen, no
    /// default) and edge inset; the grid's angle; what partial copies do; stagger and handing;
    /// and a drawn region's corners, editable as typed coordinates. The arguments for
    /// `array.planar` or `array.set_planar` (region left out for a host), or `None` if cancelled.
    fn planar_form(&mut self, title: &str, message: &str, current: serde_json::Map<String, Value>, drawn: bool) -> Option<Value> {
        let field = |key: &str, label: &str, kind: &str, choices: &[&str], help: &str| {
            json!({ "key": key, "label": label, "type": kind, "choices": choices, "help": help })
        };
        let mut fields = Vec::new();
        if drawn {
            fields.push(field("region", "Region corners", "text", &[], "x, y; x, y; … in project units"));
        }
        fields.extend([
            field("angle", "Grid angle (°)", "number", &[], "The columns' direction, counter-clockwise from x"),
            field("u_mode", "Columns: spacing", "choice", &PLANAR_MODES, "A fixed distance, a number of columns, or the fewest (maximum) or most (minimum) equal spaces"),
            field("u_value", "Columns: distance or number", "text", &[], ""),
            field("u_justify", "Columns: justification", "choice", &JUSTIFY, "Where a fixed distance's remainder goes; choose for this array"),
            field("u_inset", "Columns: edge inset", "text", &[], "Kept clear at both sides; the copies' footprints stay inside it"),
            field("v_mode", "Rows: spacing", "choice", &PLANAR_MODES, ""),
            field("v_value", "Rows: distance or number", "text", &[], ""),
            field("v_justify", "Rows: justification", "choice", &JUSTIFY, "Where a fixed distance's remainder goes; choose for this array"),
            field("v_inset", "Rows: edge inset", "text", &[], ""),
            field("partial", "Copies partly outside", "choice", &PARTIAL, "Copies whose footprint reaches past the region or over a hole"),
            field("stagger", "Stagger", "choice", &STAGGER, "Shift every other row (or column) by half a pitch"),
            field("handing", "Mirror every other row", "bool", &[], ""),
        ]);
        let form: riviera_lua::Form = serde_json::from_value(json!({ "title": title, "message": message, "fields": fields })).expect("a form");
        let units = self.script_units.borrow().clone();
        let mut current = current;
        let mut problem: Option<String> = None;
        loop {
            let answers = super::scripts::form_dialog(&self.frame, &form, &current, problem.as_deref(), &units)?;
            current = answers.clone();
            match self.planar_args(&answers, drawn) {
                Ok(v) => return Some(v),
                Err(p) => problem = Some(p),
            }
        }
    }

    fn planar_args(&mut self, a: &serde_json::Map<String, Value>, drawn: bool) -> Result<Value, String> {
        let text = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let mut out = json!({});
        if drawn {
            let mut points = Vec::new();
            for p in text("region").split(';').map(str::trim).filter(|p| !p.is_empty()) {
                let (x, y) = p.split_once(',').ok_or_else(|| format!("“{p}” is not a point x, y"))?;
                let x = self.parse_length_text(x.trim()).ok_or_else(|| format!("“{x}” is not a length"))?;
                let y = self.parse_length_text(y.trim()).ok_or_else(|| format!("“{y}” is not a length"))?;
                points.push([x, y]);
            }
            if points.len() < 3 {
                return Err("The region needs three corners or more".into());
            }
            out["region"] = json!({ "points": points });
        }
        let angle: f64 = text("angle").trim().parse().map_err(|_| "The grid angle is a number of degrees".to_owned())?;
        out["angle"] = json!(angle.to_radians());
        for (k, name) in [("u", "columns"), ("v", "rows")] {
            let mode = mode_key(&text(&format!("{k}_mode")));
            let raw = text(&format!("{k}_value"));
            let value = if mode == "number" {
                raw.trim().parse::<f64>().ok().filter(|n| *n >= 1.0).ok_or_else(|| format!("The number of {name} is 1 or more"))?
            } else {
                self.parse_length_text(&raw).filter(|v| *v > 0.0).ok_or_else(|| format!("The {name}' distance is a length above zero"))?
            };
            let justify = match text(&format!("{k}_justify")).as_str() {
                "Start" => "start",
                "Centre" => "centre",
                "End" => "end",
                _ => return Err(format!("Choose the {name}' justification: where a remainder goes")),
            };
            let inset = self.parse_length_text(&text(&format!("{k}_inset"))).filter(|v| *v >= 0.0).ok_or_else(|| format!("The {name}' edge inset is a length of zero or more"))?;
            out[k] = json!({ "mode": mode, "value": value, "justify": justify, "inset_start": inset, "inset_end": inset });
        }
        match PARTIAL.iter().position(|p| *p == text("partial")).unwrap_or(0) {
            0 => out["clear_partial"] = json!(true),
            1 => out["partial"] = json!("drop"),
            2 => out["partial"] = json!("keep"),
            _ => out["partial"] = json!("resize"),
        }
        out["stagger"] = json!(text("stagger").to_lowercase());
        out["handing"] = json!(if a.get("handing").and_then(Value::as_bool).unwrap_or(false) { "alternate" } else { "none" });
        Ok(out)
    }

    /// Ends the tool by asking for the array's choices, then makes it over `region`.
    fn make_planar(&mut self, region: Value, _: Option<()>) {
        let frame = self.frame;
        let Some(t) = self.array_tool.clone() else { return };
        let Some(level) = t.level else { return };
        let drawn = region.get("points").is_some();
        let mut current = serde_json::Map::new();
        if let Some(points) = region["points"].as_array() {
            let shown: Vec<String> = points.iter().map(|p| format!("{}, {}", self.format_length(p[0].as_f64().unwrap_or(0.0)), self.format_length(p[1].as_f64().unwrap_or(0.0)))).collect();
            current.insert("region".into(), json!(shown.join("; ")));
        }
        let one = self.format_length(1.2);
        let zero = self.format_length(0.0);
        for (k, v) in [("angle", json!("0")), ("u_mode", json!("Fixed Distance")), ("u_value", json!(one)), ("u_justify", json!(JUSTIFY[0])), ("u_inset", json!(zero)), ("v_mode", json!("Fixed Distance")), ("v_value", json!(one)), ("v_justify", json!(JUSTIFY[0])), ("v_inset", json!(zero)), ("partial", json!(PARTIAL[0])), ("stagger", json!("None")), ("handing", json!(false))] {
            current.insert(k.into(), v);
        }
        let message = format!("Repeat {} over {}. Copies whose point falls outside the region or over a hole are left out.", t.name, if drawn { "the drawn region" } else { "the host's boundary (its openings are holes)" });
        let Some(mut args) = self.planar_form("Array over Region", &message, current, drawn) else {
            return frame.set_status_text("Array over Region: cancelled; click a host or the region's corners again, or Esc", 0);
        };
        if !drawn {
            args["region"] = region;
        }
        if args.get("clear_partial").is_some() {
            args.as_object_mut().expect("an object").remove("clear_partial");
        }
        args["source"] = t.source.clone();
        args["level"] = json!(level);
        args["name"] = json!(format!("{} Grid", t.name));
        match self.run("array.planar", args) {
            Ok(v) => {
                self.end_array_tool();
                self.refresh_scene(&frame);
                if let Some(id) = v["array_id"].as_u64() {
                    self.select_ids(&[ElementId(id)], super::select::Combine::Replace);
                }
                let l = &v["layout"];
                frame.set_status_text(&format!("Array made: {} copies; {} left out (outside or over holes), {} partly outside", l["placed"], l["outside"], l["partial"]), 0);
            }
            Err(e) => error(&frame, &format!("The array was not made:\n{e}")),
        }
    }

    /// Modify | Planar Arrays › Edit Array: the form again, prefilled, for the selected array.
    pub(crate) fn edit_planar_array(&mut self) {
        let frame = self.frame;
        let Some(store) = self.store_now() else { return };
        let Some((id, r)) = self.selection().into_iter().find_map(|id| Some((id, riviera_core::planar_arrays::recipe(store.get(id)?)?))) else {
            return error(&frame, "Select a planar array first (Array over Region makes one).");
        };
        let drawn = matches!(r.region, riviera_core::planar_arrays::RegionSpec::Drawn { .. });
        let mut current = serde_json::Map::new();
        if let riviera_core::planar_arrays::RegionSpec::Drawn { points } = &r.region {
            let shown: Vec<String> = points.iter().map(|p| format!("{}, {}", self.format_length(p[0]), self.format_length(p[1]))).collect();
            current.insert("region".into(), json!(shown.join("; ")));
        }
        current.insert("angle".into(), json!(format!("{}", (r.angle.to_degrees() * 1e6).round() / 1e6)));
        for (k, a) in [("u", &r.u), ("v", &r.v)] {
            current.insert(format!("{k}_mode"), json!(mode_label(a.mode)));
            let value = if a.mode == Mode::Number { format!("{}", a.value) } else { self.format_length(a.value) };
            current.insert(format!("{k}_value"), json!(value));
            current.insert(format!("{k}_justify"), json!(justify_label(a.justify)));
            current.insert(format!("{k}_inset"), json!(self.format_length(a.inset_start)));
        }
        let partial = match r.partial {
            None => PARTIAL[0],
            Some(riviera_core::planar_arrays::Partial::Drop) => PARTIAL[1],
            Some(riviera_core::planar_arrays::Partial::Keep) => PARTIAL[2],
            Some(riviera_core::planar_arrays::Partial::Resize) => PARTIAL[3],
        };
        current.insert("partial".into(), json!(partial));
        current.insert("stagger".into(), json!(match r.stagger {
            riviera_core::planar_arrays::Stagger::None => "None",
            riviera_core::planar_arrays::Stagger::Rows => "Rows",
            riviera_core::planar_arrays::Stagger::Columns => "Columns",
        }));
        current.insert("handing".into(), json!(r.handing == riviera_core::duplication::Handing::Alternate));
        let name = store.get(id).and_then(|e| e.name.clone()).unwrap_or_default();
        let Some(mut args) = self.planar_form("Edit Planar Array", &format!("{name}: change its layout; the copies follow."), current, drawn) else { return };
        args["array_id"] = json!(id);
        match self.run("array.set_planar", args) {
            Ok(v) => {
                self.refresh_scene(&frame);
                self.properties_stale = true;
                let l = &v["layout"];
                frame.set_status_text(&format!("{name}: {} copies; {} left out, {} partly outside", l["placed"], l["outside"], l["partial"]), 0);
            }
            Err(e) => error(&frame, &format!("The array was not changed:\n{e}")),
        }
    }

    /// The rows of a selected planar array; `false` if `id` is not one.
    pub(crate) fn planar_array_rows(&mut self, grid: &PropertyGrid, id: ElementId) -> bool {
        let Some(store) = self.store_now() else { return false };
        let Some(r) = store.get(id).and_then(riviera_core::planar_arrays::recipe) else { return false };
        grid.append(Property::category("Array over Region", "c_pl"));
        let (copies, detail) = match riviera_core::planar_arrays::layout(&store, &r) {
            Ok((_, l)) => (l.placed.to_string(), format!("{} columns × {} rows; {} outside or over holes, {} partly outside, {} excluded", l.columns, l.rows, l.outside, l.partial, l.excluded)),
            Err(e) => ("0".into(), e.to_string()),
        };
        let region = match &r.region {
            riviera_core::planar_arrays::RegionSpec::Drawn { points } => format!("Drawn, {} corners", points.len()),
            riviera_core::planar_arrays::RegionSpec::Host { .. } => "Fills a host's boundary".into(),
        };
        let u = format!("{} {}", mode_label(r.u.mode), if r.u.mode == Mode::Number { format!("{}", r.u.value) } else { self.format_length(r.u.value) });
        let v = format!("{} {}", mode_label(r.v.mode), if r.v.mode == Mode::Number { format!("{}", r.v.value) } else { self.format_length(r.v.value) });
        for (label, key, value) in [("Copies", "pl_copies", copies), ("Layout", "pl_layout", detail), ("Region", "pl_region", region), ("Columns", "pl_u", u), ("Rows", "pl_v", v)] {
            grid.append(Property::string(label, key, value));
            grid.set_property_read_only(key, true);
        }
        grid.set_help_string("pl_u", "Change it with Edit Planar Array");
        // Cells left out by hand, numbered from 1 (column, row) from the region's first corner.
        let cells: Vec<String> = r.excluded.iter().map(|c| format!("{},{}", c[0] + 1, c[1] + 1)).collect();
        grid.append(Property::string("Left Out", "pl_excluded", cells.join("; ")));
        grid.set_help_string("pl_excluded", "Cells left out, each column,row numbered from 1 (for example 2,1; 4,3); empty restores them all");
        true
    }

    /// An edit of a selected planar array's row; `false` if `property` is not one.
    pub(crate) fn planar_array_edit(&mut self, property: &str, text: Option<String>) -> bool {
        if property != "pl_excluded" {
            return false;
        }
        let frame = self.frame;
        let Some(id) = self.selection().first().copied() else { return true };
        let mut cells = Vec::new();
        for part in text.unwrap_or_default().split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let n: Vec<u32> = part.split([',', ' ']).filter_map(|x| x.trim().parse().ok()).collect();
            match n.as_slice() {
                [c, r] if *c > 0 && *r > 0 => cells.push([c - 1, r - 1]),
                _ => {
                    error(&frame, &format!("\"{part}\" is not a cell: give column,row, numbered from 1"));
                    self.properties_stale = true;
                    return true;
                }
            }
        }
        if let Err(e) = self.run("array.set_planar", json!({ "array_id": id, "excluded": cells })) {
            error(&frame, &format!("The change was not made:\n{e}"));
        }
        self.properties_stale = true;
        self.refresh_scene(&frame);
        true
    }
}
