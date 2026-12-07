// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Wall and opening commands: walls, wall openings and sweeps, compound layers, slab openings and edges, shape editing. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(OpeningCreateWall),
        registry.add(OpeningEditWall),
        registry.add(OpeningCreateShaft),
        registry.add(OpeningEditShaft),
        registry.add(CompoundGet),
        registry.add(CompoundSetLayers),
        registry.add(SlabEdgeCreate),
        registry.add(SlabEdgeSet),
        registry.add(HostSweepAddSegments),
        registry.add(HostSweepRemoveSegments),
        registry.add(HostSweepFlip),
        registry.add(ShapeAddPoint),
        registry.add(ShapeAddSplitLine),
        registry.add(ShapeMove),
        registry.add(ShapeSetElevation),
        registry.add(ShapeReset),
        registry.add(ShapeGet),
        registry.add(WallSetCrossSection),
        registry.add(StackedWallSetRows),
        registry.add(StackedWallCreateType),
        registry.add(WallBreakUp),
        registry.add(WallEditProfile),
        registry.add(WallSweepCreate),
        registry.add(CompoundSetExtendable),
        registry.add(CompoundSplitRegion),
        registry.add(CompoundSetRegions),
        registry.add(CompoundMergeRegions),
        registry.add(CompoundSetRegionAnchor),
        registry.add(CompoundAssignLayer),
        registry.add(CompoundSetWrapping),
        registry.add(WallSetExtension),
        registry.add(WallSetEndWrap),
        registry.add(WallSetLocationLine),
        registry.add(WallCreateBySegment),
        registry.add(WallCreateByRoom),
        registry.add(WallSetHost),
        registry.add(WallRemoveHost),
        registry.add(WallSelectMainHost),
        registry.add(GeometryJoin),
        registry.add(GeometryUnjoin),
        registry.add(WallRevealCreate),
        registry.add(WallSweepAddWalls),
        registry.add(WallSweepRemoveWalls),
        registry.add(WallSweepSet),
        registry.add(WallResetProfile),
        registry.add(WallGetProfile),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    OpeningCreateWall,
    "opening.create_wall",
    "Cut a rectangular opening through a wall",
    "Cuts a plain rectangular opening through a Riviera wall, straight or curved (ARC-WALL-012, \
     ARC-OPEN-003): from `u0` to `u1` along its location curve from its start, from its base level (the \
     wall's by default) and offset to a top level and offset or a height (2.1 m by default). It goes \
     through the whole thickness, square to the curve; it follows its levels, slides along the wall, \
     moves and is copied with the wall, and goes with it. It may not overlap the wall's doors, windows or \
     other openings. Written as an IfcOpeningElement voiding the wall. Returns the opening.",
    "Wall Opening",
    crate::wall_openings::CreateParams,
    ElementId,
    crate::wall_openings::create
);

edit_command!(
    OpeningEditWall,
    "opening.edit_wall",
    "Change a wall opening",
    "Changes a wall opening's span along its wall (`u0`, `u1`) or its extent (base level and offset, top \
     constraint and offset); omitted values are kept.",
    "Edit Wall Opening",
    crate::wall_openings::EditParams,
    (),
    crate::wall_openings::edit
);

edit_command!(
    OpeningCreateShaft,
    "opening.create_shaft",
    "Make a shaft through several levels",
    "Makes a shaft (ARC-OPEN-004): closed `loops` in plan (corners), or sketch `curves`, from a base level \
     and offset to a top level and offset or a height. It cuts every Riviera floor, ceiling and footprint \
     roof its extent reaches into, plumb, including ones added later; walls are not cut. In IFC it is an \
     IfcBuildingElementProxy (PROVISIONFORVOID) with each host voided by its own IfcOpeningElement. \
     Returns the shaft.",
    "Shaft Opening",
    crate::slab_openings::CreateShaftParams,
    ElementId,
    crate::slab_openings::create_shaft
);

edit_command!(
    OpeningEditShaft,
    "opening.edit_shaft",
    "Change a shaft",
    "Changes a shaft's loops or extent (base level and offset, top constraint and offset); omitted values \
     are kept.",
    "Edit Shaft",
    crate::slab_openings::EditShaftParams,
    (),
    crate::slab_openings::edit_shaft
);

#[derive(Debug)]
struct CompoundGet;

impl Command for CompoundGet {
    type Params = crate::compound::GetParams;
    type Output = crate::compound::CompoundReport;
    const META: CommandMeta = CommandMeta {
        name: "compound.get",
        version: 1,
        summary: "A wall type's layers",
        description: "A wall type's compound structure (ARC-CMPD-001): its layers, exterior first (function, \
                      priority, material, thickness, wraps), its core and its total thickness. A type without \
                      layers of its own reads as one Structure layer of its width.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::compound::GetParams,
    ) -> Result<crate::compound::CompoundReport> {
        crate::compound::get(cx.store(), p)
    }
}

edit_command!(
    CompoundSetLayers,
    "compound.set_layers",
    "Set a wall type's layers",
    "Gives a wall type its layers (ARC-CMPD-001), exterior first: each a `function` (structure, substrate, \
     thermal_air, finish1, finish2, membrane), an optional `priority` (1 highest … 9; the function's \
     default), a `material` name, a `thickness` (accepts units), and `wraps`, `structural_material` and \
     `variable` flags; and the core `core_start..core_end` (by default the Structure layers). They are \
     validated (thicknesses, priorities not rising away from the core, one variable and one structural \
     layer at most). The type's width becomes their total and its walls regenerate; IFC gets an \
     IfcMaterialLayerSet.",
    "Edit Assembly",
    crate::compound::SetLayersParams,
    (),
    crate::compound::set_layers
);

edit_command!(
    SlabEdgeCreate,
    "slabedge.create",
    "Create a slab edge",
    "Sweeps a rectangular profile (`width` away from the slab × `depth` down; 0.3 × 0.45 m by default, \
     moved by `horizontal_offset` and `vertical_offset`) along a Riviera floor's outline curves (`keys`, \
     consecutive; the whole outline by default, a closed mitred run) (ARC-SLED-001). Written as an \
     IfcSlab (USERDEFINED, ObjectType SLABEDGE). It follows its floor. Returns the slab edge.",
    "Slab Edge",
    crate::slab_edges::CreateParams,
    ElementId,
    crate::slab_edges::create
);

edit_command!(
    SlabEdgeSet,
    "slabedge.set",
    "Change a slab edge",
    "Changes a slab edge's curves, profile size or offsets; omitted values are kept.",
    "Edit Slab Edge",
    crate::slab_edges::SetParams,
    (),
    crate::slab_edges::set
);

edit_command!(
    HostSweepAddSegments,
    "hostsweep.add_segments",
    "Add segments to a slab edge",
    "Adds its floor's outline curves (keys) to a slab edge's run; the run must stay one chain.",
    "Add Segments",
    crate::slab_edges::SegmentsParams,
    (),
    crate::slab_edges::add_segments
);

edit_command!(
    HostSweepRemoveSegments,
    "hostsweep.remove_segments",
    "Remove segments from a slab edge",
    "Removes outline curves (keys) from a slab edge's run; at least one stays.",
    "Remove Segments",
    crate::slab_edges::SegmentsParams,
    (),
    crate::slab_edges::remove_segments
);

edit_command!(
    HostSweepFlip,
    "hostsweep.flip",
    "Flip a slab edge's profile",
    "Mirrors a slab edge's profile `Horizontal`ly (into the slab) or `Vertical`ly (up from the top).",
    "Flip",
    crate::slab_edges::FlipParams,
    (),
    crate::slab_edges::flip
);

edit_command!(
    ShapeAddPoint,
    "shape.add_point",
    "Add a shape point",
    "Adds a point to a floor's top (ARC-SHAPE-001) at `xy`, `along_surface` (the surface's height \
     there plus `offset`, e.g. -0.05 for a drain) or `absolute` (`z`). The top is triangulated through \
     its corners, points and split lines, and the slab follows it. Returns the point's key (`p…`).",
    "Add Point",
    crate::shape_edit::AddPointParams,
    String,
    crate::shape_edit::add_point
);

edit_command!(
    ShapeAddSplitLine,
    "shape.add_split_line",
    "Add a split line",
    "Adds a split line through `points` on a floor's top, `along_surface` or `absolute`; it stays an \
     edge of the triangulation. Returns its key (`l…`).",
    "Add Split Line",
    crate::shape_edit::AddLineParams,
    String,
    crate::shape_edit::add_split_line
);

edit_command!(
    ShapeMove,
    "shape.move",
    "Raise or lower shape modifiers",
    "Raises (or lowers, negative `dz`) a floor's shape points (`p…`), split lines (`l…`) or outline \
     corners (`v1`… in outline order).",
    "Modify Sub Elements",
    crate::shape_edit::MoveParams,
    (),
    crate::shape_edit::move_keys
);

edit_command!(
    ShapeSetElevation,
    "shape.set_elevation",
    "Set shape modifiers' elevation",
    "Sets shape points, split lines or outline corners to an absolute elevation `z`.",
    "Modify Sub Elements",
    crate::shape_edit::ElevationParams,
    (),
    crate::shape_edit::set_elevation
);

edit_command!(
    ShapeReset,
    "shape.reset",
    "Reset Shape",
    "Removes every shape modifier of a floor: it is flat again.",
    "Reset Shape",
    crate::shape_edit::ElementParams,
    (),
    crate::shape_edit::reset
);

read_command!(
    ShapeGet,
    "shape.get",
    "Get a floor's shape modifiers",
    "A floor's shape modifiers: outline corner offsets, points and split lines (heights relative to its top).",
    crate::shape_edit::ElementParams,
    crate::shape_edit::Shape,
    crate::shape_edit::get
);

edit_command!(
    WallCreateBySegment,
    "wall.create_by_segment",
    "Line a wall",
    "A lining wall against `target_id`'s face on `side` (exterior or interior), as long as the face \
     after joins, with the target's base and top (ARC-WALL-014). `hosted` makes it follow the \
     target (ARC-WALL-016); `auto_join` (off, join, join_and_lock) joins its geometry to the target \
     so doors and windows cut both, and locks the faces together.",
    "Wall by Segment",
    crate::walls::linings::BySegmentParams,
    Vec<crate::id::ElementId>,
    crate::walls::linings::by_segment
);

edit_command!(
    WallCreateByRoom,
    "wall.create_by_room",
    "Line a room",
    "Lining walls round `room_id`'s boundary, one per straight segment, inside the room and joined \
     at the corners, as high as the room unless `height` is given (ARC-WALL-014). Their exterior \
     faces the walls unless `flip`. `hosted` hosts each on the wall it lines; `auto_join` as for \
     `wall.create_by_segment`.",
    "Walls by Room",
    crate::walls::linings::ByRoomParams,
    Vec<crate::id::ElementId>,
    crate::walls::linings::by_room
);

edit_command!(
    WallSetHost,
    "wall.set_host",
    "Host a wall on another",
    "The wall follows `host_wall_id` from now on (ARC-WALL-016): kept against the host's face on \
     `side` at `offset` (≥ 0; omitted, as now), its ends as far past the host's ends as now. It \
     must be straight and parallel to the host; cycles are refused.",
    "Pick New Host",
    crate::walls::linings::SetHostParams,
    (),
    crate::walls::linings::set_host
);

edit_command!(
    WallRemoveHost,
    "wall.remove_host",
    "Remove hosted relationships",
    "The walls stay where they are and no longer follow their hosts (ARC-WALL-016).",
    "Remove Hosted Relationship",
    crate::walls::linings::WallIdsParams,
    (),
    crate::walls::linings::remove_host
);

read_command!(
    WallSelectMainHost,
    "wall.select_main_host",
    "A hosted wall's host",
    "The wall a hosted wall follows (ARC-WALL-016), or null.",
    [Effect::Read],
    crate::walls::linings::MainHostParams,
    Option<crate::id::ElementId>,
    |store, p| crate::walls::linings::main_host(store, p)
);

edit_command!(
    GeometryJoin,
    "geometry.join",
    "Join geometry",
    "Joins two walls that touch face to face (ARC-WALL-015): doors, windows and openings in either \
     cut both. `lock` also locks the touching faces together.",
    "Join Geometry",
    crate::walls::linings::JoinParams,
    (),
    crate::walls::linings::join
);

edit_command!(
    GeometryUnjoin,
    "geometry.unjoin",
    "Unjoin geometry",
    "Removes Join Geometry between the given walls, or all of one wall's joins.",
    "Unjoin Geometry",
    crate::walls::linings::UnjoinParams,
    (),
    crate::walls::linings::unjoin
);

edit_command!(
    CompoundSetExtendable,
    "compound.set_extendable",
    "Unlock a layer's edges",
    "Unlocks (true) or locks a wall type's layer `index` (0 the exterior layer) at its `top` or \
     `base` (ARC-CMPD-004): unlocked edges move by walls' Top and Base Extension Distances. The \
     unlocked layers at each end must be adjacent.",
    "Extendable Layer",
    crate::compound::SetExtendableParams,
    (),
    crate::compound::set_extendable
);

edit_command!(
    CompoundSplitRegion,
    "compound.split_region",
    "Split a layer into a region",
    "Splits wall type layer `layer`'s column (ARC-CMPD-003): the part within `distance` of the \
     wall's base or top (`from`) becomes a region in its own `material`; on a shorter wall it is \
     clipped. Returns the region's index.",
    "Split Region",
    crate::compound::SplitRegionParams,
    usize,
    crate::compound::split_region
);

edit_command!(
    CompoundSetRegions,
    "compound.set_regions",
    "Set a wall type's regions",
    "Replaces a wall type's regions (ARC-CMPD-003): each `{layer, from: base|top, distance, \
     material, row?}`.",
    "Regions",
    crate::compound::SetRegionsParams,
    (),
    crate::compound::set_regions
);

edit_command!(
    CompoundMergeRegions,
    "compound.merge_regions",
    "Merge a region back",
    "Merges a wall type's region back into its layer (ARC-CMPD-003).",
    "Merge Regions",
    crate::compound::RegionParams,
    (),
    crate::compound::merge_regions
);

edit_command!(
    CompoundSetRegionAnchor,
    "compound.set_region_anchor",
    "Anchor a region",
    "Sets a region's height: `distance` from the wall's base or top (ARC-CMPD-003).",
    "Region Anchor",
    crate::compound::RegionAnchorParams,
    (),
    crate::compound::set_region_anchor
);

edit_command!(
    CompoundAssignLayer,
    "compound.assign_layer",
    "Assign a layer row to regions",
    "The regions take layer row `layer_index`'s material (ARC-CMPD-003).",
    "Assign Layers",
    crate::compound::AssignLayerParams,
    (),
    crate::compound::assign_layer
);

edit_command!(
    CompoundSetWrapping,
    "compound.set_wrapping",
    "Set a wall type's wrapping",
    "Wrapping at Inserts (none, exterior, interior, both) and at Ends (none, exterior, interior) \
     for a wall type (ARC-WRAP-001): its layers with Wraps line openings' jambs back to the core, \
     and turn round free ends.",
    "Wrapping",
    crate::compound::SetWrappingParams,
    (),
    crate::compound::set_wrapping
);

edit_command!(
    WallSetExtension,
    "wall.set_extension",
    "Extend walls' layers",
    "Sets walls' Top and Base Extension Distances (ARC-CMPD-004): the layers whose edges are \
     unlocked in the type run that far past the top (positive up) or base (negative down). Not \
     while the top is attached.",
    "Layer Extension",
    crate::walls::layered::SetExtensionParams,
    (),
    crate::walls::layered::set_extension
);

edit_command!(
    WallSetLocationLine,
    "wall.set_location_line",
    "Change walls' location line",
    "Sets walls' Location Line (wall_centerline, core_centerline, finish_face_exterior, \
     finish_face_interior, core_face_exterior, core_face_interior; ARC-WALL-002): the bodies stay \
     where they are and the location curves move to the new line, which then stays put through \
     type changes and flips about.",
    "Location Line",
    crate::walls::SetLocationLineParams,
    (),
    crate::walls::set_location_line
);

edit_command!(
    WallSetEndWrap,
    "wall.set_end_wrap",
    "Set a wall end's wrapping",
    "Overrides the type's Wrapping at Ends at one end of a wall (ARC-WRAP-001): by_type, \
     exterior, interior or none.",
    "End Wrapping",
    crate::walls::layered::SetEndWrapParams,
    (),
    crate::walls::layered::set_end_wrap
);

edit_command!(
    WallSweepCreate,
    "wallsweep.create",
    "Add a wall sweep",
    "A profile run along walls' faces (ARC-WALL-010): a cornice or skirting. `orientation` horizontal \
     (at `offset_from_level` above the first wall's base level, continuing around the walls joined \
     end to end with it unless `chain` is false, mitred at corners) or vertical (at \
     `distance_along` the first wall, base to top); `side` exterior or interior; a rectangular \
     profile `width` out from the face by `height`, or `profile` points (x out from the face, y up \
     or along); `cuts_wall` also cuts the walls where it overlaps. An IfcCovering (MOLDING).",
    "Wall Sweep",
    crate::wall_sweeps::CreateParams,
    crate::id::ElementId,
    crate::wall_sweeps::create_sweep
);

edit_command!(
    WallRevealCreate,
    "wallreveal.create",
    "Add a wall reveal",
    "A groove cut along walls' faces (ARC-WALL-010), as `wallsweep.create`: the rectangular profile \
     is `width` into the wall by `height`. It cuts every layer it reaches; an IfcOpeningElement \
     (RECESS). Not on slanted walls.",
    "Wall Reveal",
    crate::wall_sweeps::CreateParams,
    crate::id::ElementId,
    crate::wall_sweeps::create_reveal
);

edit_command!(
    WallSweepAddWalls,
    "wallsweep.add_walls",
    "Add walls to a sweep",
    "Runs a wall sweep or reveal along more walls (ARC-WALL-010).",
    "Add Walls",
    crate::wall_sweeps::WallsParams,
    (),
    crate::wall_sweeps::add_walls
);

edit_command!(
    WallSweepRemoveWalls,
    "wallsweep.remove_walls",
    "Remove walls from a sweep",
    "Stops a wall sweep or reveal running along walls (ARC-WALL-010); one left with no walls is \
     deleted.",
    "Remove Walls",
    crate::wall_sweeps::WallsParams,
    (),
    crate::wall_sweeps::remove_walls
);

edit_command!(
    WallSweepSet,
    "wallsweep.set",
    "Change a wall sweep",
    "Changes a wall sweep's or reveal's height above its level, distance along its wall \
     (vertical), offset from the face, side, profile points, Cuts Wall or material (ARC-WALL-010).",
    "Wall Sweep",
    crate::wall_sweeps::SetParams,
    (),
    crate::wall_sweeps::set
);

edit_command!(
    WallEditProfile,
    "wall.edit_profile",
    "Edit a wall's profile",
    "Changes a straight wall's elevation outline (ARC-WALL-009): `loops` is the outer loop then any \
     holes, as points `[u, z]` with `u` along the wall from its start and `z` above its base \
     (metres). Each point keeps to the nearer end and the nearer of base and top, so the top line \
     follows the wall's top and a notch keeps its size. Doors and windows still cut the body.",
    "Edit Profile",
    crate::walls::profile::EditParams,
    (),
    crate::walls::profile::edit
);

edit_command!(
    WallResetProfile,
    "wall.reset_profile",
    "Reset walls' profiles",
    "Restores the rectangular elevation outline of walls whose profile was edited (ARC-WALL-009).",
    "Reset Profile",
    crate::walls::profile::ResetParams,
    (),
    crate::walls::profile::reset
);

read_command!(
    WallGetProfile,
    "wall.get_profile",
    "Get a wall's profile",
    "A straight wall's elevation outline now, as loops of `[u, z]` points (along from the start, \
     above the base; metres): the outer loop then holes; the rectangle when not edited.",
    [Effect::Read],
    crate::walls::profile::GetParams,
    Vec<Vec<[f64; 2]>>,
    |store, p| crate::walls::profile::get(store, p)
);

edit_command!(
    StackedWallSetRows,
    "stackedwall.set_rows",
    "Set a stacked wall type's rows",
    "Makes a wall type a stacked wall type (ARC-STKW-001): `rows` from top to bottom, each a basic wall \
     type with a `height` (exactly one row omits it: the Variable row, which takes the rest of the \
     wall's height), an `offset` from the `offset_reference` (wall_centerline, core_centerline, \
     finish_face_exterior, finish_face_interior, core_face_exterior, core_face_interior; positive \
     toward the exterior) and a `flip`. Every wall of the type must stay taller than its fixed rows.",
    "Edit Stack",
    crate::walls::stacked::SetRowsParams,
    (),
    crate::walls::stacked::set_rows
);

edit_command!(
    StackedWallCreateType,
    "stackedwall.create_type",
    "Create a stacked wall type",
    "A new stacked wall type named `name` with `rows` as for `stackedwall.set_rows`; draw it with \
     `wall.create` and its `type_id`.",
    "New Stacked Wall Type",
    crate::walls::stacked::CreateTypeParams,
    crate::id::ElementId,
    crate::walls::stacked::create_type
);

edit_command!(
    WallBreakUp,
    "wall.break_up",
    "Break up stacked walls",
    "Turns stacked walls into their sub-walls as basic walls, which keep the sub-walls' GlobalIds, \
     positions and heights; doors and windows go to the sub-wall their centre is in.",
    "Break Up",
    crate::walls::stacked::BreakUpParams,
    Vec<crate::id::ElementId>,
    crate::walls::stacked::break_up
);

edit_command!(
    WallSetCrossSection,
    "wall.set_cross_section",
    "Slant or taper walls",
    "Sets straight walls' cross-section (ARC-WALL-005): `vertical`; `slanted` by `angle` from vertical \
     (a positive angle leans the top to the right of the drawing direction, the interior when not \
     flipped); or `tapered`, its exterior and interior faces leaning inward by `exterior_angle` and \
     `interior_angle`, which needs a variable layer in the type that stays thicker than zero at the top. \
     Written to IFC as a B-rep.",
    "Cross-Section",
    crate::walls::cross_section::SetParams,
    (),
    crate::walls::cross_section::set
);
