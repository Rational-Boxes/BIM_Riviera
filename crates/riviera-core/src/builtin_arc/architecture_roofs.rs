// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Roof and circulation-edge commands: roofs, geodesic domes, skylights, vaults, curtain walls, atriums, ramps and stair marks. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(RoofCreateGeodesic),
        registry.add(RoofSetGeodesic),
        registry.add(RoofGeodesic),
        registry.add(CurtainCreate),
        registry.add(CurtainSet),
        registry.add(CeilingSetShape),
        registry.add(RampCreate),
        registry.add(RampSet),
        registry.add(SkylightCreate),
        registry.add(SkylightSet),
        registry.add(RoofCreateExtrusion),
        registry.add(RoofSetExtrusion),
        registry.add(RoofSetSlopeArrow),
        registry.add(RoofRemoveSlopeArrow),
        registry.add(RoofJoin),
        registry.add(RoofUnjoin),
        registry.add(CurtainAddGrid),
        registry.add(CurtainSetGridSegments),
        registry.add(CurtainMoveGrid),
        registry.add(CurtainDeleteGrid),
        registry.add(CurtainSetPanelType),
        registry.add(CurtainSetLayout),
        registry.add(RoofCreateGlazingType),
        registry.add(StairNumberTreads),
        registry.add(AtriumCreate),
        registry.add(AtriumCheck),
        registry.add(RoofSetGlazingType),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    CurtainCreate,
    "curtain.create",
    "Make a curtain wall",
    "Makes a curtain wall (ARC-CW-001/002) along a straight base line, from a base level and offset to a \
     top level and offset or a height, of a curtain wall type (the default Storefront when omitted: \
     vertical grid lines at most 1.5 m apart, a transom at 2.4 m, 50 × 150 mm mullions, glazed panels). \
     Drawn along a basic wall, it cuts its opening through it (ARC-WALL-013). IFC: an IfcCurtainWall \
     aggregating IfcPlate panels and IfcMember mullions. Returns the curtain wall.",
    "Curtain Wall",
    crate::curtain::CreateParams,
    ElementId,
    crate::curtain::create
);

edit_command!(
    CurtainSet,
    "curtain.set",
    "Change curtain walls",
    "Changes curtain walls' base line, base and top, and the justification (`beginning`, `center`, \
     `end`) and offset of their vertical (`u_*`) and horizontal (`v_*`) grid layouts; omitted values are \
     kept. The type's layout rules, mullions and panels are type parameters (`type.set_param`).",
    "Edit Curtain Wall",
    crate::curtain::SetParams,
    (),
    crate::curtain::set
);

edit_command!(
    CeilingSetShape,
    "ceiling.set_shape",
    "Make ceilings flat or follow the roof",
    "Makes ceilings `flat`, or `follow_roof`: shaped to the underside of the roof over them (vaulted under \
     a pitched roof, curved under an arched roof or a dome), piece by piece under its faces; what the roof \
     does not cover stays flat. The roof is `roof_id`, or by default the roof over each ceiling.",
    "Ceiling Shape",
    crate::vaults::SetShapeParams,
    (),
    crate::vaults::set_shape
);

edit_command!(
    RampCreate,
    "ramp.create",
    "Make a ramp",
    "Makes a ramp (ARC-RAMP-001) along a centreline `path` (from the bottom up; each segment a run, a \
     square landing at each corner), `width` wide (1.2 m by default), from a base level and offset to a \
     top level and offset or a height, of a ramp type (the default 1:12, 9 m maximum incline, 150 mm \
     thick). Runs longer than the maximum incline length get landings as deep as the ramp is wide. A \
     ramp steeper than its type allows is made, with a warning. A ramp rising more than 150 mm gets \
     railings on both sides following its flights and landings (ADA 405.8; `railings` overrides, \
     `railing_type_id` picks their type). Returns the ramp.",
    "Ramp",
    crate::ramps::CreateParams,
    ElementId,
    crate::ramps::create
);

edit_command!(
    RampSet,
    "ramp.set",
    "Change ramps",
    "Changes ramps' path, width, base and top; omitted values are kept. The slope limit, maximum incline \
     length, thickness and shape (thick, solid) are type parameters (`type.set_param`).",
    "Edit Ramp",
    crate::ramps::SetParams,
    (),
    crate::ramps::set
);

edit_command!(
    SkylightCreate,
    "skylight.create",
    "Place a skylight in a roof",
    "Places a skylight in a Riviera footprint roof at plan `point`, cutting its own opening: a `roof_window` \
     in a pitched roof (in the slope; `width` across it, `length` up it), or on a flat roof on a `curb` \
     a `flat` glass sheet, a `pyramid`, or a `ridge_lantern` (two glass slopes at `pitch` to a ridge along \
     its `length`, `rotation` from the x axis), whose panes are re-mapped from its length so none is wider \
     than `max_pane`. Returns the skylight (an IfcWindow, SKYLIGHT).",
    "Skylight",
    crate::skylights::CreateParams,
    ElementId,
    crate::skylights::create
);

edit_command!(
    SkylightSet,
    "skylight.set",
    "Change skylights",
    "Changes skylights' centre, style, size, rotation, curb, pitch or largest pane; omitted values are kept.",
    "Edit Skylight",
    crate::skylights::SetParams,
    (),
    crate::skylights::set
);

edit_command!(
    RoofCreateGeodesic,
    "roof.create_geodesic",
    "Make a glazed geodesic dome",
    "A geodesic dome (ARC-GLZ-006) on a level: an icosahedron's faces divided `frequency` times (class I) \
     onto a sphere of `radius` centred over `center`, cut at the hub ring nearest `truncation` (the share \
     of the diameter kept: 0.5, \"3/8\", \"5/8\"), standing at `base_offset`; triangular panels of the \
     `glazing` on struts of the `frame_system` (library names). Defaults 3V, 5 m, 5/8.",
    "Geodesic Dome",
    crate::geodesic::CreateParams,
    crate::id::ElementId,
    crate::geodesic::create
);

edit_command!(
    RoofSetGeodesic,
    "roof.set_geodesic",
    "Change a geodesic dome",
    "Changes a geodesic dome's centre, radius, frequency, truncation, base offset, rotation, glazing or \
     frame system; its panels and struts follow.",
    "Geodesic Dome",
    crate::geodesic::SetParams,
    (),
    crate::geodesic::set
);

read_command!(
    RoofGeodesic,
    "roof.geodesic",
    "Report a geodesic dome",
    "A geodesic dome's fabrication report: its height, base radius and whether the base is level; the \
     hubs, panels and struts, the struts by length class (A, B, C … from the shortest) with their counts; \
     the glass and floor areas.",
    crate::geodesic::InfoParams,
    crate::geodesic::Info,
    crate::geodesic::info
);

edit_command!(
    RoofCreateExtrusion,
    "roof.create_extrusion",
    "Create a roof by extrusion",
    "Creates a roof by extrusion (ARC-ROOF-002): an open `profile` of lines and arcs (`through` points) \
     on a vertical work plane (`grid`, `ref_plane` or `plane`), in plane coordinates (along the plane; up \
     from the Reference Level `ref_level`, the highest by default, plus `level_offset`). The profile is \
     the roof's top; the roof's thickness hangs below it, extruded across the plane from `start` to \
     `end` (by default over the walls under the profile, else 0 to 6 m). One straight segment is a \
     shed roof, two a gable, arcs a barrel roof. Returns the roof.",
    "Roof by Extrusion",
    crate::roofs::extrusion::CreateParams,
    ElementId,
    crate::roofs::extrusion::create
);

edit_command!(
    RoofSetExtrusion,
    "roof.set_extrusion",
    "Change a roof by extrusion",
    "Changes a roof by extrusion's profile, Extrusion Start and End, or level offset; omitted values \
     are kept.",
    "Edit Roof",
    crate::roofs::extrusion::SetParams,
    (),
    crate::roofs::extrusion::set
);

edit_command!(
    RoofSetSlopeArrow,
    "roof.set_slope_arrow",
    "Put a slope arrow on a roof edge",
    "Slopes a footprint roof's gable edge with a slope arrow (ARC-ROOF-005): its `tail` on footprint \
     curve `key` (a gable edge: one that does not define slope) and its `head` inside the footprint. `specify` \
     is `slope` (the `slope` along the arrow; the roof's by default) or `height_at_tail` (the \
     `head_offset` above the plate). The edge's plane rises from the plate across the edge, at the \
     arrow's rise over its run square to the edge: an arrow from a gable to the ridge makes a hip.",
    "Slope Arrow",
    crate::roofs::SlopeArrowParams,
    (),
    crate::roofs::set_slope_arrow
);

edit_command!(
    RoofRemoveSlopeArrow,
    "roof.remove_slope_arrow",
    "Remove a slope arrow",
    "Removes the slope arrow of footprint curve `key`; the edge is a gable again.",
    "Remove Slope Arrow",
    crate::roofs::RemoveArrowParams,
    (),
    crate::roofs::remove_slope_arrow
);

edit_command!(
    RoofJoin,
    "roof.join",
    "Join a roof to a wall or roof",
    "Extends a footprint roof's edge (footprint curve `key`) to a wall parallel to it, ending at the \
     wall's nearer face, or to another roof, ending on that roof's top surface (ARC-ROOF-006). The \
     join follows the target. Not for dormers.",
    "Join Roof",
    crate::roofs::JoinParams,
    (),
    crate::roofs::join
);

edit_command!(
    RoofUnjoin,
    "roof.unjoin",
    "Unjoin a roof",
    "Returns a joined roof edge (or all of them) to its own end.",
    "Unjoin Roof",
    crate::roofs::UnjoinParams,
    (),
    crate::roofs::unjoin
);

edit_command!(
    CurtainAddGrid,
    "curtain.add_grid",
    "Add a curtain grid line",
    "A manual grid line on a curtain wall (ARC-CW-004): `direction` u (vertical, at `position` along \
     the wall from its start) or v (horizontal, `position` above its base); `mode` all segments, one \
     (`segments[0]`) or all_except (`segments`). Returns its key.",
    "Curtain Grid",
    crate::curtain::AddGridParams,
    u32,
    crate::curtain::add_grid
);

edit_command!(
    CurtainSetGridSegments,
    "curtain.set_grid_segments",
    "Add or remove grid line segments",
    "Sets which segments of a curtain wall's grid line (by `direction` and `position`, a type's or a \
     manual line) are on (ARC-CW-004): removing one merges the panels on either side into one; \
     restoring it splits them again.",
    "Add/Remove Segments",
    crate::curtain::SegmentsParams,
    (),
    crate::curtain::set_grid_segments
);

edit_command!(
    CurtainMoveGrid,
    "curtain.move_grid",
    "Move a curtain grid line",
    "Moves a manual grid line to `position` (ARC-CW-004).",
    "Move Grid Line",
    crate::curtain::MoveGridParams,
    (),
    crate::curtain::move_grid
);

edit_command!(
    CurtainDeleteGrid,
    "curtain.delete_grid",
    "Delete a curtain grid line",
    "Deletes a manual grid line (ARC-CW-004).",
    "Delete Grid Line",
    crate::curtain::DeleteGridParams,
    (),
    crate::curtain::delete_grid
);

edit_command!(
    AtriumCreate,
    "atrium.create",
    "Create an atrium",
    "An atrium (ARC-GLZ-018): a void (`outline`) through the floors above `base_level` up to and including `top_level`'s, guards 42 in high (`guard_height`) 0.1 m back from each opened floor's edge, and a glazed roof on the top level (`form` flat, ridge, pyramid or barrel; `slope`, `rise`, `roof_offset`) over the void grown by `overhang` (0.3 m) or over `roof_outline` when it reaches past the void, of `glazing_type` (default Atrium glazing). Returns the atrium (an IfcSpace), its shaft, roof and guards, and the levels it opens.",
    "Atrium",
    crate::atriums::CreateParams,
    crate::atriums::Created,
    crate::atriums::create
);

read_command!(
    AtriumCheck,
    "atrium.check",
    "Check atriums",
    "For each atrium (or one): the storeys open to it, its height, area and volume, IBC 404's requirements (smoke control over two storeys, sprinklers and the 55 ft ceiling exception, three open storeys, Class B finishes, 200 ft travel), and the NFPA 92B (1991) steady axisymmetric plume for a design `fire` (default 5,000 kW): the smoke layer held `clearance` (6 ft) above the highest walkway open to it, the plume's mass flow and temperature there, the exhaust that holds it, and the time to fill to it with no exhaust.",
    [Effect::Read],
    crate::atriums::CheckParams,
    Vec<crate::atriums::Report>,
    |store, p| crate::atriums::check(store, Some(p))
);

edit_command!(
    StairNumberTreads,
    "stair.number_treads",
    "Number a stair's treads",
    "Tread numbers for a stair in a view (ARC-STAIR-006), from `start_number` (default 1) by each \
     tread's place along the stair, so they stay when the stair moves.",
    "Number Treads",
    crate::stair_marks::NumberParams,
    crate::id::ElementId,
    crate::stair_marks::number_treads
);

edit_command!(
    RoofCreateGlazingType,
    "roof.create_glazing_type",
    "Create a sloped glazing type",
    "A Sloped Glazing roof type (ARC-CW-008): a roof given it with `element.set_type` becomes glazed \
     planes, keeping its sketch. `grid1` lays out lines parallel to the eaves, measured up the slope \
     (default Fixed Distance 1.5 m); `grid2` lines up the slope (default Maximum Spacing 1.2 m); \
     mullions and panel as for curtain walls.",
    "Sloped Glazing Type",
    crate::roofs::glazing::CreateTypeParams,
    crate::id::ElementId,
    crate::roofs::glazing::create_type
);

edit_command!(
    RoofSetGlazingType,
    "roof.set_glazing_type",
    "Change a sloped glazing type",
    "Changes a Sloped Glazing type's Grid 1 and Grid 2 rules (`{layout, spacing, number}`), mullion \
     width and depth, or panel (ARC-CW-008).",
    "Sloped Glazing Type",
    crate::roofs::glazing::SetTypeParams,
    (),
    crate::roofs::glazing::set_type
);

edit_command!(
    CurtainSetLayout,
    "curtain.set_layout",
    "Set a curtain wall's grid edits",
    "Replaces a curtain wall's manual grid lines (`{key, dir, at}`), removed segments \
     (`{dir, at, segment}`) and swapped panels (`{cell, panel}`) in one step (ARC-CW-004/006).",
    "Edit Grid",
    crate::curtain::SetLayoutParams,
    (),
    crate::curtain::set_layout
);

edit_command!(
    CurtainSetPanelType,
    "curtain.set_panel_type",
    "Swap curtain panels",
    "Swaps the panels of curtain wall cells (ARC-CW-006): `cells` as [column, row] from the start and \
     base; `panel` glazed, solid, empty or door (a curtain-wall door, an IfcDoor in the curtain \
     wall); null returns to the type's panel. Cells merged by removed segments share one panel.",
    "Swap Panel",
    crate::curtain::SetPanelParams,
    (),
    crate::curtain::set_panel_type
);
