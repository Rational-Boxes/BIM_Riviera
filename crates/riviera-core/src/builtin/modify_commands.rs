// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Modify, annotate and document commands moved out of [`crate::builtin`]:
//! the Ch 3 §3.12 modify tools (ARC-MOD-001 … 013) implemented with
//! `modify_command!`, the hand-written view/schedule/tag commands among them,
//! and the closing standards commands (`modify_command!`/`standards_command!`
//! sections). The code is verbatim from `builtin.rs`; shared helpers
//! (`NoParams`, `DeleteParams`, `one`) stay in the parent module.


use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::{ElementId, ElementRef};

use super::NoParams;

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(RoofCreate),
        registry.add(RoofEditFootprint),
        registry.add(RoofSetParams),
        registry.add(RoofSetEdge),
        registry.add(RoofSetEaves),
        registry.add(ClearanceSetRuleSet),
        registry.add(CodeGet),
        registry.add(CodeSet),
        registry.add(OpeningCreateVertical),
        registry.add(OpeningCreateByFace),
        registry.add(OpeningSetLoops),
        registry.add(StairHeadroomCheck),
        registry.add(StairCreateOpenings),
        registry.add(ViewSetVirtualVolumes),
        registry.add(ClearanceList),
        registry.add(OverlapAccept),
        registry.add(ClashRecordRun),
        registry.add(ClashSetStatus),
        registry.add(GeometryBoolean),
        registry.add(GeometryRemoveBoolean),
        registry.add(OverlapAccepted),
        registry.add(RoofCreateArched),
        registry.add(RoofSetArch),
        registry.add(RoofCreateDome),
        registry.add(RoofSetDome),
        registry.add(RoofSetGlazing),
        registry.add(RoofEaves),
        registry.add(RoofSetSlope),
        registry.add(RoofSetShape),
        registry.add(RoofAttachWalls),
        registry.add(DormerCreate),
        registry.add(DormerSet),
        registry.add(DormerMove),
        registry.add(SketchMoveCurve),
        registry.add(SketchMoveCorner),
        registry.add(StairCreate),
        registry.add(RailingCreate),
        registry.add(RailingTypeCreate),
        registry.add(DeckCreate),
        registry.add(DeckSetBoards),
        registry.add(DeckSetFraming),
        registry.add(DeckBoards),
        registry.add(DeckCutList),
        registry.add(RailingCreateOnEdges),
        registry.add(RailingCreateOnStair),
        registry.add(RailingAddOpening),
        registry.add(RailingAddGate),
        registry.add(RailingGateHardware),
        registry.add(RailingMoveFeature),
        registry.add(RailingRemoveFeature),
        registry.add(RailingFeatures),
        registry.add(StairSetParams),
        registry.add(WallAttach),
        registry.add(ScheduleCreate),
        registry.add(ScheduleCreateFfe),
        registry.add(CobieSetSettings),
        registry.add(ScheduleSetFields),
        registry.add(ScheduleSetSort),
        registry.add(ScheduleSetFilters),
        registry.add(ScheduleSetCell),
        registry.add(ScheduleFields),
        registry.add(SheetCreate),
        registry.add(SheetSet),
        registry.add(SheetDelete),
        registry.add(SheetPlaceView),
        registry.add(SheetPlaceSchedule),
        registry.add(ViewportMove),
        registry.add(ViewportRemove),
        registry.add(ViewCreateSection),
        registry.add(ViewCreateElevation),
        registry.add(SectionEdit),
        registry.add(RoomPlace),
        registry.add(RoomPlaceAutomatically),
        registry.add(RoomSet),
        registry.add(WallDetach),
        registry.add(ViewCreatePlan),
        registry.add(ViewSetViewRange),
        registry.add(ViewGetViewRange),
        registry.add(DimCreateAligned),
        registry.add(AnnoList),
        registry.add(TagCreate),
        registry.add(TagCreateRoom),
        registry.add(TagTagAll),
        registry.add(TagSetLeader),
        registry.add(TagSetType),
        registry.add(TagSetDefaultType),
        registry.add(TagList),
        registry.add(TextCreate),
        registry.add(SpotCreateElevation),
        registry.add(SpotCreateCoordinate),
        registry.add(SpotSet),
        registry.add(SpotPutSlope),
        registry.add(KeynoteCreate),
        registry.add(KeynoteSet),
        registry.add(KeynoteList),
        registry.add(ViewCreateKeynoteLegend),
        registry.add(ViewSetKeynoteLegend),
        registry.add(ViewCreateLegend),
        registry.add(LegendPlaceComponent),
        registry.add(LegendSetComponent),
        registry.add(ViewSetCrop),
        registry.add(ViewResetCrop),
        registry.add(ViewSetAnnotationCrop),
        registry.add(ViewSizeCrop),
        registry.add(TextSetContent),
        registry.add(TextSet),
        registry.add(TextAddLeader),
        registry.add(TextRemoveLeaders),
        registry.add(TextList),
        registry.add(LineWeightSet),
        registry.add(LineWeightAddScale),
        registry.add(LineWeightRemoveScale),
        registry.add(ObjectStyleSet),
        registry.add(ElementMove),
        registry.add(ElementCopy),
        registry.add(ElementRotate),
        registry.add(ElementRotate3d),
        registry.add(ElementMirror),
        registry.add(ElementOffset),
        registry.add(ElementSplit),
        registry.add(ElementSplitWithGap),
        registry.add(WallSplitHorizontal),
        registry.add(ElementTrimCorner),
        registry.add(ElementTrimExtend),
        registry.add(ElementAlign),
        registry.add(ElementPin),
        registry.add(ElementUnpin),
        registry.add(FloorCreate),
        registry.add(FloorEditBoundary),
        registry.add(FloorSetLevel),
        registry.add(CeilingCreate),
        registry.add(CeilingCreateAuto),
        registry.add(CeilingEditBoundary),
    ];
    for r in results {
        r.expect("modify commands are valid");
    }
}

// ---- Modify tools (Ch 3 §3.12, ARC-MOD-001 … 013) ----

use crate::modify;

macro_rules! modify_command {
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, $txn:literal, $params:ty, $out:ty, $f:expr) => {
        #[derive(Debug)]
        struct $ty;

        impl Command for $ty {
            type Params = $params;
            type Output = $out;
            const META: CommandMeta = CommandMeta {
                name: $name,
                version: 1,
                summary: $summary,
                description: $desc,
                effects: &[Effect::Edit],
                transaction_name: $txn,
            };

            fn run(&self, cx: &mut CommandContext<'_>, p: $params) -> Result<$out> {
                let f: fn(&mut crate::txn::Transaction<'_>, $params) -> Result<$out> = $f;
                f(cx.edit()?, p)
            }
        }
    };
}

modify_command!(
    ElementMove,
    "element.move",
    "Move elements",
    "Moves elements by a vector (metres): Riviera walls and grids in plan (their doors and windows go with \
     them); doors and windows along their host by the vector's component along the wall, and up or down by \
     its z. Pinned elements are refused.",
    "Move",
    modify::MoveParams,
    Vec<ElementId>,
    modify::move_
);
modify_command!(
    ElementCopy,
    "element.copy",
    "Copy elements",
    "Copies elements by each vector; returns one list of copies per vector. Copied walls take their doors \
     and windows; copied doors and windows stay in their wall; copied grids get the next name.",
    "Copy",
    modify::CopyParams,
    Vec<Vec<ElementId>>,
    modify::copy
);
modify_command!(
    ElementRotate,
    "element.rotate",
    "Rotate elements",
    "Rotates walls and grids about a plan point, counter-clockwise by `angle` (accepts \"30°\"); with \
     `copy`, rotates copies.",
    "Rotate",
    modify::RotateParams,
    Vec<ElementId>,
    modify::rotate
);
modify_command!(
    ElementRotate3d,
    "element.rotate_3d",
    "Rotate elements about an axis in 3D",
    "Rotates elements by `angle` (counter-clockwise looking down the axis; accepts \"30°\") about the \
     `x`, `y` or `z` axis through `center` (a 3D point); with `copy`, rotates copies. About `z` it \
     is `element.rotate` (any element turns in plan); about `x` or `y` it tilts placed components \
     (their insertion point goes round the centre and their tilt is kept with them, in IFC too), \
     masses and in-place elements (their forms' planes turn). Other elements, a component on a \
     wall face, and a form swept along a plan path are refused.",
    "Rotate",
    modify::Rotate3dParams,
    Vec<ElementId>,
    modify::rotate_3d
);
modify_command!(
    ElementMirror,
    "element.mirror",
    "Mirror elements",
    "Mirrors walls and grids about an axis: two plan points `{start, end}` or `{element}` (a wall's \
     location line or a grid). Copies by default; mirrored walls keep their exterior on the mirrored side \
     and their doors turn with them.",
    "Mirror",
    modify::MirrorParams,
    Vec<ElementId>,
    modify::mirror
);
modify_command!(
    ElementOffset,
    "element.offset",
    "Offset elements",
    "Offsets walls and grids by `distance` toward `side_point`, as copies by default.",
    "Offset",
    modify::OffsetParams,
    Vec<ElementId>,
    modify::offset
);
modify_command!(
    ElementSplit,
    "element.split",
    "Split a wall",
    "Splits a Riviera wall at a point into two walls of the same type; doors and windows go to the part \
     that contains them. Returns both walls.",
    "Split",
    modify::SplitParams,
    Vec<ElementId>,
    modify::split
);
modify_command!(
    ElementSplitWithGap,
    "element.split_with_gap",
    "Split a wall with a gap",
    "Splits a straight Riviera wall at a point and cuts out a gap of `gap` (1.6 mm to 305 mm) centred on \
     it (ARC-WALL-011); the new ends do not join. Returns both walls.",
    "Split with Gap",
    modify::SplitGapParams,
    Vec<ElementId>,
    modify::split_with_gap
);
modify_command!(
    WallSplitHorizontal,
    "wall.split_horizontal",
    "Split a wall horizontally",
    "Splits a Riviera wall at a height `z` or a level (ARC-WALL-011): the lower wall's top stops there \
     (at the level, or an unconnected height), the upper wall starts there (on the level, or a base \
     offset) and keeps the top. Doors and windows go to the part they are in; one crossing the height \
     is refused. Returns the lower and the upper wall.",
    "Split Horizontally",
    modify::SplitHorizontalParams,
    Vec<ElementId>,
    modify::split_horizontal
);
modify_command!(
    ElementTrimCorner,
    "element.trim_corner",
    "Trim/extend to corner",
    "Trims or extends two walls to their intersection, keeping the parts with the picked points, making \
     an L corner. Doors and windows left outside a wall are deleted with a warning.",
    "Trim/Extend to Corner",
    modify::TrimCornerParams,
    (),
    modify::trim_corner
);
modify_command!(
    ElementTrimExtend,
    "element.trim_extend",
    "Trim/extend to a boundary",
    "Trims or extends a wall to a boundary (a wall's location line or a grid), keeping the picked part.",
    "Trim/Extend",
    modify::TrimExtendParams,
    (),
    modify::trim_extend
);
modify_command!(
    ElementAlign,
    "element.align",
    "Align",
    "Moves elements so that each target line (a wall face or location line, a grid) lies on the parallel \
     reference line. References are as for dim.create_aligned.",
    "Align",
    modify::AlignParams,
    Vec<ElementId>,
    modify::align
);
modify_command!(
    ElementPin,
    "element.pin",
    "Pin elements",
    "Pins elements: they refuse moves, rotations, mirrors, flips and deletes until unpinned.",
    "Pin",
    modify::PinParams,
    (),
    |t, p| modify::pin(t, p, true)
);
modify_command!(
    ElementUnpin,
    "element.unpin",
    "Unpin elements",
    "Unpins elements.",
    "Unpin",
    modify::PinParams,
    (),
    |t, p| modify::pin(t, p, false)
);

// ---- Floors (Ch 3 ARC-FLR-001) ----

use crate::floors;

modify_command!(
    FloorCreate,
    "floor.create",
    "Create a floor",
    "Creates a floor from boundary curves (`loops`; each `{line, lock?}`): outer loops are the floor, \
     inner loops holes. Its top is `offset` above the level and it hangs down by its type's thickness. \
     Curves picked from walls are trimmed or extended to meet; with `lock: {element, sub}` they follow \
     the wall face. Invalid sketches are refused (sketch.open, sketch.intersect, ...) with the points.",
    "Floor",
    floors::CreateParams,
    ElementId,
    floors::create
);
modify_command!(
    FloorEditBoundary,
    "floor.edit_boundary",
    "Edit a floor's boundary",
    "Replaces a floor's boundary curves (as floor.create's loops).",
    "Edit Boundary",
    floors::EditBoundaryParams,
    (),
    floors::edit_boundary
);
modify_command!(
    FloorSetLevel,
    "floor.set_level",
    "Set floors' level and offset",
    "Sets floors' level and/or the height offset of their top above it (accepts units).",
    "Floor Level",
    floors::SetLevelParams,
    (),
    floors::set_level
);

modify_command!(
    CeilingCreate,
    "ceiling.create",
    "Create a ceiling",
    "Creates a sketched ceiling from boundary curves (as floor.create): its bottom is `offset` above the \
     level (default 2600 mm) and it builds up by its type's thickness.",
    "Ceiling",
    floors::CreateParams,
    ElementId,
    |t, p| floors::create_kind(t, floors::SlabKind::Ceiling, p)
);
modify_command!(
    CeilingCreateAuto,
    "ceiling.create_auto",
    "Create an automatic ceiling",
    "Creates a ceiling in the room around `point`: its boundary is the loop of wall faces around the point \
     at the ceiling's height, locked to those faces so the ceiling follows the walls.",
    "Ceiling",
    floors::CreateAutoParams,
    ElementId,
    floors::create_auto
);
modify_command!(
    CeilingEditBoundary,
    "ceiling.edit_boundary",
    "Edit a ceiling's boundary",
    "Replaces a ceiling's boundary curves (as floor.edit_boundary, with `ceiling_id`).",
    "Edit Boundary",
    floors::EditBoundaryParams,
    (),
    floors::edit_boundary
);

use crate::roofs;

modify_command!(
    CobieSetSettings,
    "cobie.set_settings",
    "Set the project's COBie settings",
    "Stores the COBie settings (DOC-OUT-015): contacts (the first creates the data set), the categories \
     exported as components, the room parameters giving zones and space types, and whether repeated names \
     are made unique.",
    "COBie Settings",
    crate::cobie::SetSettingsParams,
    (),
    crate::cobie::set_settings
);

modify_command!(
    ScheduleCreate,
    "schedule.create",
    "Create a schedule",
    "Creates a component schedule of a category (`cat.doors`, `cat.rooms`, …) with the given field keys, or \
     the category's usual fields, sorted by the first field; with `categories`, a multi-category schedule of \
     the elements of any of them. schedule.fields lists the field keys (`room`, the room an element stands \
     in, and `category` among them).",
    "New Schedule",
    crate::schedules::CreateParams,
    ElementId,
    crate::schedules::create
);
modify_command!(
    ScheduleCreateFfe,
    "schedule.create_ffe",
    "Create an FF&E schedule",
    "Creates an FF&E schedule (DOC-SCH-016): furniture (with gym, retail and checkout equipment), casework, \
     lighting fixtures and specialty equipment in one table, counted by room, category and type, with each \
     type's mark and description. Edit it as any schedule; export it as CSV or a report file.",
    "New FF&E Schedule",
    Option<crate::schedules::FfeParams>,
    ElementId,
    crate::schedules::create_ffe
);
modify_command!(
    ScheduleSetFields,
    "schedule.set_fields",
    "Set a schedule's fields",
    "Sets a schedule's columns (field keys in order); sort levels on removed fields are dropped.",
    "Schedule Fields",
    crate::schedules::SetFieldsParams,
    (),
    crate::schedules::set_fields
);
modify_command!(
    ScheduleSetSort,
    "schedule.set_sort",
    "Set a schedule's sorting",
    "Sets a schedule's sort levels (`Sort by`, then `Then by`, each ascending or descending), Itemize every \
     instance, and grand totals.",
    "Schedule Sorting",
    crate::schedules::SetSortParams,
    (),
    crate::schedules::set_sort
);
modify_command!(
    ScheduleSetFilters,
    "schedule.set_filters",
    "Set a schedule's filters",
    "Sets a schedule's filters: rows show only elements whose `field` (a field of the schedule's category) is equals, not_equals, contains, greater_than or less_than `value` (numbers by value, text ignoring case); every filter must pass. An empty list removes them.",
    "Schedule Filters",
    crate::schedules::SetFiltersParams,
    (),
    crate::schedules::set_filters
);
modify_command!(
    ScheduleSetCell,
    "schedule.set_cell",
    "Edit a schedule cell",
    "Writes a schedule cell: the field's parameter on the row's elements (text with units for measures). \
     Computed fields cannot be edited.",
    "Edit Schedule",
    crate::schedules::SetCellParams,
    (),
    crate::schedules::set_cell
);

#[derive(Debug)]
struct ScheduleFields;

impl Command for ScheduleFields {
    type Params = crate::schedules::FieldsParams;
    type Output = Vec<crate::schedules::FieldInfo>;
    const META: CommandMeta = CommandMeta {
        name: "schedule.fields",
        version: 1,
        summary: "The fields a category's schedules can show",
        description: "Lists the field keys and names a schedule of the category can show: computed fields \
                      (count, type, level, areas, sizes) and every parameter of the category.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::schedules::FieldsParams,
    ) -> Result<Vec<crate::schedules::FieldInfo>> {
        Ok(crate::schedules::fields(cx.store(), p))
    }
}

modify_command!(
    SheetCreate,
    "sheet.create",
    "Create a sheet",
    "Creates a sheet with Riviera's ISO title block (`A0` … `A4`, landscape; default `A1`). The number \
     defaults to the last sheet number incremented (A101 → A102).",
    "New Sheet",
    crate::sheets::CreateParams,
    ElementId,
    crate::sheets::create
);
modify_command!(
    SheetSet,
    "sheet.set_parameter",
    "Set a sheet's number, name, size or title-block values",
    "Sets a sheet's number (unique), name, paper size and title-block values (`Issue Date`, `Designed By`, \
     `Drawn By`, `Checked By`, `Approved By`; an empty text clears one).",
    "Sheet Properties",
    crate::sheets::SetParams,
    (),
    crate::sheets::set
);
modify_command!(
    SheetDelete,
    "sheet.delete",
    "Delete sheets",
    "Deletes sheets with their viewports and placed schedules; the views and schedules are kept.",
    "Delete Sheet",
    crate::sheets::DeleteParams,
    (),
    crate::sheets::delete
);
modify_command!(
    SheetPlaceView,
    "sheet.place_view",
    "Place a view on a sheet",
    "Places a plan, section or elevation on a sheet at its view scale, centred at `position` (paper \
     millimetres from the lower-left corner). A view can be on one sheet only. Returns the viewport id.",
    "Place View",
    crate::sheets::PlaceViewParams,
    u32,
    crate::sheets::place_view
);
modify_command!(
    SheetPlaceSchedule,
    "sheet.place_schedule",
    "Place a schedule on a sheet",
    "Places a schedule's table on a sheet with its top-left corner at `position` (paper millimetres). A \
     schedule may be placed on several sheets. Returns the placed schedule's id.",
    "Place Schedule",
    crate::sheets::PlaceScheduleParams,
    u32,
    crate::sheets::place_schedule
);
modify_command!(
    ViewportMove,
    "viewport.move",
    "Move a viewport on its sheet",
    "Moves a viewport (its centre) or a placed schedule (its top-left corner) to `position`, paper millimetres.",
    "Move Viewport",
    crate::sheets::MoveParams,
    (),
    crate::sheets::move_viewport
);
modify_command!(
    ViewportRemove,
    "viewport.remove",
    "Remove viewports from a sheet",
    "Removes viewports or placed schedules from a sheet; the views and schedules themselves are kept.",
    "Remove from Sheet",
    crate::sheets::RemoveParams,
    (),
    crate::sheets::remove_viewports
);
modify_command!(
    ViewCreateSection,
    "view.create_section",
    "Create a section view",
    "Creates a section view along the line `start`–`end` (plan, metres). The view looks to the line's \
     right-hand side and sees `far_offset` beyond it (default 30 m): what the line's plane cuts draws as cut, \
     what lies beyond in projection.",
    "Section",
    crate::sections::CreateSectionParams,
    ElementId,
    crate::sections::create_section
);
modify_command!(
    ViewCreateElevation,
    "view.create_elevation",
    "Create an elevation view",
    "Creates an elevation view whose view plane passes through `point` and looks along `look` (plan), \
     `width` wide (default 60 m) and seeing `far_offset` deep (default 120 m).",
    "Elevation",
    crate::sections::CreateElevationParams,
    ElementId,
    crate::sections::create_elevation
);
modify_command!(
    SectionEdit,
    "section.edit",
    "Move, deepen or flip a section or elevation",
    "Changes a section's or elevation's line (`start`, `end`), its far clip (`far_offset`), or turns it to \
     look the other way (`flip: true`).",
    "Edit Section",
    crate::sections::EditParams,
    (),
    crate::sections::edit
);

modify_command!(
    RoomPlace,
    "room.place",
    "Place a room",
    "Places a room in the region of wall faces around `point` on a level (ARC-ROOM-001). The room reaches \
     `limit_offset` (default 4000 mm) above its upper limit (default its own level). Number defaults to one \
     more than the highest in use, Name to \"Room\". A point inside a wall is refused; an open region gives \
     a Not Enclosed room with a warning, and a second room in a region a Redundant one.",
    "Room",
    crate::rooms::PlaceParams,
    ElementId,
    crate::rooms::place
);
modify_command!(
    RoomPlaceAutomatically,
    "room.place_automatically",
    "Place rooms in every enclosed region of a level",
    "Places a room in every region of a level enclosed by walls that has no room yet and is larger than \
     0.023 m², numbered in sequence. Returns the new rooms.",
    "Place Rooms Automatically",
    crate::rooms::PlaceAutoParams,
    Vec<ElementId>,
    crate::rooms::place_automatically
);
modify_command!(
    RoomSet,
    "room.set",
    "Set rooms' number, name and limits",
    "Sets rooms' Number (one room at a time), Name, upper limit level (`null`: the room's own level), limit \
     offset and base offset (lengths accept units).",
    "Room Properties",
    crate::rooms::SetParams,
    (),
    crate::rooms::set
);

modify_command!(
    WallAttach,
    "wall.attach",
    "Attach walls' tops to a roof",
    "Attaches the walls' tops (`end: top`) to a roof (`target_id`): each wall's top follows the roof's \
     underside over the wall, rising to the ridge. Walls the roof does not wholly cover are refused \
     (wall.attach_not_covered). Bases, floors, ceilings and reference planes come later.",
    "Attach Top/Base",
    crate::walls::attach::AttachParams,
    (),
    crate::walls::attach::attach
);
modify_command!(
    WallDetach,
    "wall.detach",
    "Detach walls' tops",
    "Detaches the walls' tops from the given targets (`target_ids`), or from all of them; each wall returns \
     to its own top constraint.",
    "Detach Top/Base",
    crate::walls::attach::DetachParams,
    (),
    crate::walls::attach::detach
);

modify_command!(
    RoofCreate,
    "roof.create_footprint",
    "Create a roof by footprint",
    "Creates a roof from a closed footprint of curves (each `{line, lock?, defines_slope?, slope?, \
     overhang?}`; curves are keyed 1, 2, ... in order). Slope-defining curves rise inward at their slope \
     (default the roof's `slope`, 30°); the others are gables. The plate is `base_offset` above the level; \
     overhangs reach past the curves and down their slope. An optional cutoff level ends the roof flat. \
     Footprints that cannot be roofed are refused with roof.cannot_generate.",
    "Roof",
    roofs::CreateParams,
    ElementId,
    roofs::create
);
modify_command!(
    RoofEditFootprint,
    "roof.edit_footprint",
    "Edit a roof's footprint",
    "Replaces a roof's footprint curves and their slope and overhang data (as roof.create_footprint's curves).",
    "Edit Footprint",
    roofs::EditFootprintParams,
    (),
    roofs::edit_footprint
);
modify_command!(
    RoofSetParams,
    "roof.set_params",
    "Set roofs' level, offset, slope and cutoff",
    "Sets roofs' base level, base offset (plate height above the level), slope (every slope-defining \
     curve; curves' own slopes are cleared) and cutoff level and offset (`cutoff_level_id: null` removes \
     the cutoff). Lengths and angles accept units.",
    "Roof Properties",
    roofs::SetParams,
    (),
    roofs::set_params
);
modify_command!(
    RoofSetSlope,
    "roof.set_slope",
    "Set a roof's slope",
    "Sets the slope of a roof (radians or text such as \"35°\"): of the curves `edge_keys` only, or of \
     every slope-defining curve when they are omitted.",
    "Roof Slope",
    roofs::SetSlopeParams,
    (),
    roofs::set_slope
);
modify_command!(
    RoofSetEdge,
    "roof.set_edge",
    "Set roof footprint curves' slope and overhang",
    "Sets footprint curves' Defines Slope, own Slope (`null` returns to the roof's) and Overhang, by curve \
     key.",
    "Roof Edge",
    roofs::SetEdgeParams,
    (),
    roofs::set_edge
);
modify_command!(
    RoofSetEaves,
    "roof.set_eaves",
    "Set a roof's eaves and wall bearing",
    "Sets eaves on footprint curves (`edges`; omitted, every slope-defining edge) (ARC-ROOF-010): the \
     `bearing` on the wall below (`exterior` face, `core` centre or `interior` face), a `heel` height, the \
     `overhang` from the wall's exterior face, the rafter `cut` (`plumb`, `square`, `two_cut`) with its \
     `fascia_depth`, a `fascia`, and the `soffit` (`boxed`, `sloped`, `open`) returning to the wall's face. \
     The perimeter walls under the roof are attached to it unless `attach_walls` is false. `remove` turns \
     the edges back into plain overhangs.",
    "Roof Eaves",
    roofs::eaves::SetEavesParams,
    (),
    roofs::eaves::set_eaves
);

modify_command!(
    RoofCreateArched,
    "roof.create_arched",
    "Create an arched roof",
    "Creates a smooth arched (barrel or segmental) roof over a four-sided footprint (ARC-ROOF-008), springing \
     from two opposite curves (`spring_edges`, default the longer pair) at the base offset. `rise` (default a \
     quarter of the span) or `radius` sets the arch at the first end; `profile` is `segment`, `semicircle`, \
     `elliptical` or `catenary`. Over a trapezoid the vault tapers: `taper` keeps the rise (`constant_rise`) \
     or scales it with the span (`constant_slope`). `overhang` continues the arch past the spring edges, \
     `end_overhang` past the ends.",
    "Arched Roof",
    roofs::curved::CreateArchedParams,
    ElementId,
    roofs::curved::create_arched
);
modify_command!(
    RoofSetArch,
    "roof.set_arch",
    "Set an arched roof's arch",
    "Makes a footprint roof arched, or changes its arch: spring edges, rise or radius, profile, taper and \
     overhangs (ARC-ROOF-008).",
    "Arch",
    roofs::curved::SetArchParams,
    (),
    roofs::curved::set_arch
);
modify_command!(
    RoofCreateDome,
    "roof.create_dome",
    "Create a dome",
    "Creates a dome (ARC-ROOF-009) at `center` over a `plan`: `{\"circle\": {\"radius\"}}`, \
     `{\"ellipse\": {\"radii\", \"rotation\"}}` or `{\"polygon\": {\"radius\", \"sides\", \"rotation\"}}` (a \
     cloister vault). `profile` is `hemisphere` (rise = radius), `segmental` (a lower `rise`), `pointed` (arcs \
     of `ratio` × the span, default 1) or `onion` (`rise`, bulge `ratio`, default 1.25). `oculus` leaves an \
     opening of that diameter at the crown; `faceted` makes flat facets.",
    "Dome",
    roofs::curved::CreateDomeParams,
    ElementId,
    roofs::curved::create_dome
);
modify_command!(
    RoofSetDome,
    "roof.set_dome",
    "Change a dome",
    "Changes a dome's centre, plan, rise, profile, ratio, oculus or faceting (ARC-ROOF-009).",
    "Dome",
    roofs::curved::SetDomeParams,
    (),
    roofs::curved::set_dome
);
modify_command!(
    RoofSetGlazing,
    "roof.set_glazing",
    "Divide a glazed vault or dome into panels",
    "Glazing on vaults and domes (ARC-GLZ-006): for an arched roof or dome of a Sloped Glazing type, \
     the panel grid on its surface: a vault's bays `grid_u` apart at most along it and `grid_v` \
     divisions round the arch; a dome's `grid_u` meridians and `grid_v` rings (each from the glazing \
     type's spacing when null). Four-cornered panels are split into two triangles by `triangulate`: \
     auto (only those not planar), always or never. Returns the panel, triangle and bar counts and the \
     largest warp.",
    "Roof Glazing",
    roofs::curved::SetGlazingParams,
    roofs::curved::GlazingInfo,
    roofs::curved::set_glazing
);

modify_command!(
    ClearanceSetRuleSet,
    "clearance.set_rule_set",
    "Set the accessibility rule set",
    "Sets the project's accessibility rule set (ARC-MOD-031): `none` (door swings only) or `ada_2010` \
     (adds door maneuvering clearances: 1525 mm deep on the pull side and 455 mm past the latch, 1220 mm on \
     the push side). The clearances are virtual volumes that `clearance.check` tests for intrusion.",
    "Accessibility Rules",
    crate::clearances::RuleSetParams,
    (),
    crate::clearances::set_rule_set
);
modify_command!(
    CodeSet,
    "code.set",
    "Set the model's building code",
    "Sets the building code the model follows by default (DM-CODE-001): `ibc`, `irc`, `uk_adk`, \
     `nbc_canada`, `ncc_australia`, `din_18065` or `custom`; the occupancy (`dwelling` or `other`, where the \
     code tells them apart); and the model's own stair headroom in place of the code's (`null` returns to \
     it). Tools use these values unless told to use another code.",
    "Building Code",
    crate::codes::SetParams,
    (),
    crate::codes::set
);

modify_command!(
    OpeningCreateVertical,
    "opening.create_vertical",
    "Cut a floor or ceiling plumb",
    "Cuts a Riviera floor or ceiling by closed loops in plan (ARC-OPEN-002), plumb through its whole \
     thickness; a loop partly outside notches its edge. The opening is an IfcOpeningElement voiding the \
     host; it moves with the host and goes with it. Returns the opening.",
    "Vertical Opening",
    crate::slab_openings::CreateParams,
    ElementId,
    crate::slab_openings::create
);

modify_command!(
    OpeningCreateByFace,
    "opening.create_by_face",
    "Cut an opening square to a face",
    "Cuts a Riviera floor, ceiling or footprint roof by closed loops sketched on its face (ARC-OPEN-001), \
     given as seen from above: the opening's sides are square to the face, so on a sloped roof they lean \
     with it. The opening is an IfcOpeningElement voiding the host, its body extruded along the face \
     normal; it moves with the host and goes with it. Returns the opening.",
    "Opening by Face",
    crate::slab_openings::CreateParams,
    ElementId,
    crate::slab_openings::create_by_face
);

modify_command!(
    OpeningSetLoops,
    "opening.set_loops",
    "Change a vertical opening's loops",
    "Gives a vertical opening new loops in plan (its grips drag corners and edges); they must still cut \
     its host.",
    "Edit Opening",
    crate::slab_openings::SetLoopsParams,
    (),
    crate::slab_openings::set_loops
);

modify_command!(
    StairCreateOpenings,
    "stair.create_openings",
    "Open the floors over a stair",
    "Opens every Riviera floor and ceiling over a stair that leaves less than the headroom (ARC-STAIR-007): \
     the model's building code by default (`code.get`), another `code`, or a `headroom` of its own. Each \
     opening covers the treads and landings short of headroom over the stair's full width and records the \
     stair, headroom and clause; an opening made for the stair before takes the new outline. Returns the \
     openings.",
    "Stair Openings",
    crate::slab_openings::HeadroomParams,
    Vec<ElementId>,
    crate::slab_openings::create_for_stair
);

#[derive(Debug)]
struct StairHeadroomCheck;

impl Command for StairHeadroomCheck {
    type Params = crate::slab_openings::HeadroomParams;
    type Output = crate::slab_openings::HeadroomReport;
    const META: CommandMeta = CommandMeta {
        name: "stair.headroom_check",
        version: 1,
        summary: "Check a stair's headroom",
        description: "The floors and ceilings over a stair that leave less than the headroom (ARC-STAIR-007), \
                      measured from the nosing line or a landing's floor: each one's least clearance, the \
                      region to open, the area it still covers, and any opening made for the stair. Uses the \
                      model's building code unless given another `code` or a `headroom`.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::slab_openings::HeadroomParams,
    ) -> Result<crate::slab_openings::HeadroomReport> {
        crate::slab_openings::check(cx.store(), p)
    }
}

#[derive(Debug)]
struct CodeGet;

impl Command for CodeGet {
    type Params = Option<Value>;
    type Output = crate::codes::CodeReport;
    const META: CommandMeta = CommandMeta {
        name: "code.get",
        version: 1,
        summary: "The model's building code",
        description: "The model's building code settings, the stair headroom in force with the clause it comes \
                      from, and every code Riviera knows with its headroom (DM-CODE-001).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        _: Option<Value>,
    ) -> Result<crate::codes::CodeReport> {
        Ok(crate::codes::report(cx.store()))
    }
}

modify_command!(
    ViewSetVirtualVolumes,
    "view.set_virtual_volumes",
    "Show or hide virtual volumes in a view",
    "Sets how a view shows virtual volumes (door swings, accessibility clearances; ARC-MOD-031): `hidden`, \
     `translucent` or `solid`.",
    "Virtual Volumes",
    crate::clearances::ViewModeParams,
    (),
    crate::clearances::set_view_mode
);

modify_command!(
    OverlapAccept,
    "overlap.accept",
    "Accept an overlap as intended",
    "Marks the overlap between `a` and `b` as intended (ARC-MOD-032): overlap checks leave the pair out. \
     It is kept on the project by GlobalId with who accepted it, when and an optional `note`. \
     `accepted: false` takes it back.",
    "Accept Overlap",
    crate::overlap_accept::AcceptParams,
    (),
    crate::overlap_accept::accept
);

modify_command!(
    ClashRecordRun,
    "clash.record_run",
    "Record a clash run",
    "Merges a clash run's results into the model's clash results (COL-CLASH-002), matched by their elements' \
     GlobalIds: first found are *new*, found again become *active* (reviewed and approved keep their status), \
     and results the run no longer finds become *resolved*. Also stores the test that ran. Used by \
     `clash.collect`.",
    "Clash Run",
    crate::clashes::RecordRunParams,
    crate::clashes::RunSummary,
    crate::clashes::record_run
);

modify_command!(
    ClashSetStatus,
    "clash.set_status",
    "Set clash results' status",
    "Sets the status of clash results (`new`, `active`, `reviewed`, `approved`, `resolved`) and adds an \
     optional comment to each, with who wrote it and when (COL-CLASH-002).",
    "Clash Status",
    crate::clashes::SetStatusParams,
    (),
    crate::clashes::set_status
);

modify_command!(
    GeometryBoolean,
    "geometry.boolean",
    "Boolean between elements",
    "Shapes `target_id` by `tool_ids` (ARC-MOD-028): `subtract` removes the tools' volume from the target, \
     `intersect` keeps only what they share, `union` fuses them into the target. The relation is kept and \
     re-applied whenever either element changes; the target keeps its category, type and parameters. A \
     union hides the tools' own bodies; otherwise `tools: hide` does.",
    "Boolean",
    crate::csg::BooleanParams,
    (),
    crate::csg::boolean
);
modify_command!(
    GeometryRemoveBoolean,
    "geometry.remove_boolean",
    "Remove a boolean",
    "Removes the target's booleans (with `tool_ids`, only those tools'); its own body returns.",
    "Remove Boolean",
    crate::csg::RemoveParams,
    (),
    crate::csg::remove
);

#[derive(Debug)]
struct OverlapAccepted;

impl Command for OverlapAccepted {
    type Params = Option<NoParams>;
    type Output = Vec<crate::overlap_accept::Accepted>;
    const META: CommandMeta = CommandMeta {
        name: "overlap.accepted",
        version: 1,
        summary: "List accepted overlaps",
        description: "The overlaps accepted as intended (ARC-MOD-032): each pair's GlobalIds, who accepted it, when \
                      and why.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        _: Option<NoParams>,
    ) -> Result<Vec<crate::overlap_accept::Accepted>> {
        Ok(crate::overlap_accept::accepted(cx.store()))
    }
}

#[derive(Debug)]
struct ClearanceList;

impl Command for ClearanceList {
    type Params = Option<crate::clearances::ListParams>;
    type Output = Vec<crate::clearances::ClearanceInfo>;
    const META: CommandMeta = CommandMeta {
        name: "clearance.list",
        version: 1,
        summary: "List virtual volumes",
        description: "Lists the virtual volumes (ARC-MOD-031), or those of `element_ids`: each one's element, kind \
                      (door swing, pull-side or push-side clearance), rule and box.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: Option<crate::clearances::ListParams>,
    ) -> Result<Vec<crate::clearances::ClearanceInfo>> {
        crate::clearances::list(cx.store(), p.unwrap_or_default())
    }
}

#[derive(Debug)]
struct RoofEaves;

impl Command for RoofEaves {
    type Params = roofs::eaves::EavesParams;
    type Output = Vec<roofs::eaves::EaveRow>;
    const META: CommandMeta = CommandMeta {
        name: "roof.eaves",
        version: 1,
        summary: "A roof's eaves",
        description: "Every eave of a roof: its footprint curve's key, its overhang from the wall's exterior \
                      face, and its bearing, heel, rafter cut, fascia and soffit.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: roofs::eaves::EavesParams,
    ) -> Result<Vec<roofs::eaves::EaveRow>> {
        roofs::eaves::eaves_of(cx.store(), p)
    }
}

use crate::plans::{self, CreatePlanParams, SetViewRangeParams, ViewRangeReport};

#[derive(Debug)]
struct ViewCreatePlan;

impl Command for ViewCreatePlan {
    type Params = CreatePlanParams;
    type Output = Vec<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "view.create_plan",
        version: 1,
        summary: "Create plan views",
        description: "Creates one floor plan per level, named after the level, with the default view range \
                      (cut 1200 mm above the level). Levels that already have a plan are skipped unless \
                      `allow_duplicates`.",
        effects: &[Effect::Edit],
        transaction_name: "New Plan",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: CreatePlanParams) -> Result<Vec<ElementId>> {
        plans::create_plan(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewSetViewRange;

impl Command for ViewSetViewRange {
    type Params = SetViewRangeParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.set_view_range",
        version: 1,
        summary: "Set a plan's view range",
        description: "Each plane is `{level_ref, offset}`; `level_ref` is `associated`, `above`, `below`, \
                      `unlimited` (top and view depth) or a level. Top ≥ Cut ≥ Bottom ≥ View Depth.",
        effects: &[Effect::Edit],
        transaction_name: "View Range",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: SetViewRangeParams) -> Result<()> {
        plans::set_view_range(cx.edit()?, p)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetViewRangeParams {
    pub view_id: ElementRef,
}

#[derive(Debug)]
struct ViewGetViewRange;

impl Command for ViewGetViewRange {
    type Params = GetViewRangeParams;
    type Output = ViewRangeReport;
    const META: CommandMeta = CommandMeta {
        name: "view.get_view_range",
        version: 1,
        summary: "A plan's view range",
        description: "The four planes and their resolved elevations in metres (null for unlimited).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: GetViewRangeParams) -> Result<ViewRangeReport> {
        plans::get_view_range(cx.store(), &p.view_id)
    }
}

use crate::annotations::{self, CreateAlignedParams, DimensionInfo, ListParams};

#[derive(Debug)]
struct DimCreateAligned;

impl Command for DimCreateAligned {
    type Params = CreateAlignedParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "dim.create_aligned",
        version: 1,
        summary: "Create an aligned dimension",
        description: "Dimensions two or more parallel references in a view: Riviera wall faces (`face:ext`, \
                      `face:int`) and location lines (`axis`), which follow the walls, or fixed `line`s. \
                      `line_point` places the dimension line.",
        effects: &[Effect::Edit],
        transaction_name: "Dimension",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: CreateAlignedParams) -> Result<ElementId> {
        annotations::create_aligned(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct AnnoList;

impl Command for AnnoList {
    type Params = ListParams;
    type Output = Vec<DimensionInfo>;
    const META: CommandMeta = CommandMeta {
        name: "anno.list",
        version: 1,
        summary: "List a view's annotation",
        description: "The dimensions of a view, with their references and current values (metres).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ListParams) -> Result<Vec<DimensionInfo>> {
        annotations::list(cx.store(), p)
    }
}

modify_command!(
    DeckCreate,
    "deck.create",
    "Create a deck",
    "Creates a deck (ARC-DECK-001): a floor `height` above the level (default 600 mm) over `outline` (loops of \
     curves, as for floors), with its boards laid out one by one (courses, joints on joists, staggered, \
     picture frame) and its framing (joists, beams, posts, footings). `settings` overrides the defaults: \
     boardWidth, boardThickness, gap, direction (radians), stockLengths, pictureFrame, balanceCourses, \
     stagger (longest|stair_step|random), minStagger, repeatAfter, seed, joistSpacing, joist, \
     beamSpacing, beam, postSpacing, post, footing.",
    "Deck",
    crate::decks::CreateParams,
    ElementId,
    crate::decks::create
);
modify_command!(
    DeckSetBoards,
    "deck.set_boards",
    "Change a deck's board layout",
    "Changes a deck's board settings (`settings`: the fields to change, as in deck.create); the boards are laid \
     out again.",
    "Deck Boards",
    crate::decks::SetParams,
    (),
    crate::decks::set
);
modify_command!(
    DeckSetFraming,
    "deck.set_framing",
    "Change a deck's framing",
    "Changes a deck's framing settings (joistSpacing, joist, beamSpacing, beam, postSpacing, post, footing); the \
     framing and the board joints follow.",
    "Deck Framing",
    crate::decks::SetParams,
    (),
    crate::decks::set
);

#[derive(Debug)]
struct DeckBoards;

impl Command for DeckBoards {
    type Params = crate::decks::QueryParams;
    type Output = Vec<crate::decks::Board>;
    const META: CommandMeta = CommandMeta {
        name: "deck.boards",
        version: 1,
        summary: "A deck's boards",
        description: "Every board of a deck: its key, course (none for frame boards), outline, length, width, the \
                      stock length it is cut from and the board whose offcut it uses.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::decks::QueryParams,
    ) -> Result<Vec<crate::decks::Board>> {
        crate::decks::boards(cx.store(), p)
    }
}

#[derive(Debug)]
struct DeckCutList;

impl Command for DeckCutList {
    type Params = crate::decks::QueryParams;
    type Output = crate::decks::CutList;
    const META: CommandMeta = CommandMeta {
        name: "deck.cut_list",
        version: 1,
        summary: "A deck's cut list and quantities",
        description: "The board count and total length, the stock lengths to buy, the area, the joists, beams, posts \
                      and footings, the screws, and any layout warnings.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::decks::QueryParams,
    ) -> Result<crate::decks::CutList> {
        crate::decks::cut_list(cx.store(), p)
    }
}

modify_command!(
    RailingCreate,
    "railing.create",
    "Create a railing along a path",
    "Creates a guard railing along `path` (plan points; `closed` joins the last to the first) at `base_level` \
     plus `base_offset`: a top and a bottom rail, posts at the ends and corners, and balusters at the type's \
     spacing (ARC-RAIL-001/002).",
    "Railing",
    crate::railings::CreateParams,
    ElementId,
    crate::railings::create
);
modify_command!(
    RailingTypeCreate,
    "railing_type.create",
    "Create a railing type",
    "Creates a railing type named `name`: its `height` (the top rail's top), the rails' sections, the bottom \
     rail's height (the gap under it), the balusters' section and spacing, and the posts; each value the \
     default type's unless given (a pool fence, for instance, 1.25 m high with 2 in under it and balusters \
     under 4 in apart).",
    "Railing Type",
    crate::railings::CreateTypeParams,
    ElementId,
    crate::railings::create_type
);
modify_command!(
    RailingCreateOnEdges,
    "railing.create_on_edges",
    "Railings along a floor's, deck's or flat roof's edges",
    "Creates railings along a host's footprint edges (`edges`: curve keys in order along one chain), set in by \
     `setback` (default 50 mm), on the host's top. Without `edges`, guards every open edge: one railing per \
     chain of edges with no wall along them. The railings follow the host's outline.",
    "Railing",
    crate::railings::CreateOnEdgesParams,
    Vec<ElementId>,
    crate::railings::create_on_edges
);
modify_command!(
    RailingCreateOnStair,
    "railing.create_on_stair",
    "Railings on a stair",
    "Creates railings on a stair's sides (`sides`: `left`, `right`, going up; default both), `inset` in from \
     its edges (default 50 mm). Each follows the nosing line at the type's height, crosses the landings at \
     their height (round the outside of a turn, straight across the inside) and follows the stair when it \
     changes. `stair.create` places them unless `railings` is false. `stair_id` may also be a ramp \
     (as `ramp.add_railings`).",
    "Railing",
    crate::railings::CreateOnStairParams,
    Vec<ElementId>,
    crate::railings::create_on_stair
);
modify_command!(
    RailingAddOpening,
    "railing.add_opening",
    "Add an opening to a railing",
    "Adds an opening to a laid-out railing (ARC-RAIL-003): its centre at `at` (a distance along the path) or \
     the nearest point of the path to `point`, `width` clear between the posts (default 900 mm). A post goes \
     each side and the rails and balusters stop there. The opening must lie within one straight run, clear of \
     the corner posts and other openings. Returns the opening's key.",
    "Railing Opening",
    crate::railings::AddOpeningParams,
    u32,
    crate::railings::add_opening
);
modify_command!(
    RailingAddGate,
    "railing.add_gate",
    "Add a gate to a railing",
    "Adds a gate to a laid-out railing (ARC-RAIL-003): an opening as `railing.add_opening` (default width 1 m, \
     or 1.2 m double) filled with one leaf or two (`leaves`), swinging in or out (`swing_out`), a single leaf \
     hinged at the start side or the end (`hinge_end`). The gate is its own `IfcDoor` (GATE) element, hosted \
     by the railing, that follows it. Returns the gate.",
    "Railing Gate",
    crate::railings::AddGateParams,
    ElementId,
    crate::railings::add_gate
);
modify_command!(
    RailingGateHardware,
    "railing.gate_hardware",
    "Set a gate's hardware",
    "Sets a railing gate's closing and latching hardware (ARC-POOL-016): `self_closing`, `self_latching`, \
     `lockable`, the latch's release `latch_height` above the ground, how it is released (`latch`: \
     `outside`, `key` for a key, card or combination, or `pool_side`), and `latch_mesh` (nothing within 18 in \
     of the latch opens more than ½ in). What is not given stays; a gate's first hardware is self-closing, \
     self-latching and lockable with a 54 in outside latch. `remove` takes it away. `pool.check` holds pool \
     gates to it. Returns the hardware.",
    "Gate Hardware",
    crate::railings::GateHardwareParams,
    Option<crate::railings::GateHardware>,
    crate::railings::set_hardware
);
modify_command!(
    RailingMoveFeature,
    "railing.move_feature",
    "Move or resize a railing opening or gate",
    "Moves an opening or gate (`key`) along its railing to `at` or `point`, and/or changes its `width`.",
    "Move Railing Opening",
    crate::railings::MoveFeatureParams,
    (),
    crate::railings::move_feature
);
modify_command!(
    RailingRemoveFeature,
    "railing.remove_feature",
    "Remove a railing opening or gate",
    "Removes an opening or gate (`key`) and the gate's element; the railing closes over it.",
    "Remove Railing Opening",
    crate::railings::FeatureParams,
    (),
    crate::railings::remove_feature
);

#[derive(Debug)]
struct RailingFeatures;

impl Command for RailingFeatures {
    type Params = crate::railings::FeaturesParams;
    type Output = Vec<crate::railings::RailFeature>;
    const META: CommandMeta = CommandMeta {
        name: "railing.features",
        version: 1,
        summary: "A railing's openings and gates",
        description: "Every opening and gate of a railing: its key, centre (distance along the path), clear \
                      width, and for a gate its leaves, swing, hinge side and gate element.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::railings::FeaturesParams,
    ) -> Result<Vec<crate::railings::RailFeature>> {
        crate::railings::features(cx.store(), p)
    }
}

modify_command!(
    StairCreate,
    "stair.create",
    "Create a stair",
    "Creates a cast-in-place stair of straight runs from `base_level` to `top` (a level, default the next \
     one up, or `{\"unconnected\": height}`). Each run goes from `start` (the middle of its first riser) \
     toward `end` and holds as many risers as its length allows at the tread depth (or `risers`); an \
     automatic landing joins each run to the next. The riser count is the fewest that keep each riser \
     at most the type's maximum (or `desired_risers`); the riser height is the height over that count.",
    "Stair",
    crate::stairs::CreateParams,
    ElementId,
    crate::stairs::create
);
modify_command!(
    StairSetParams,
    "stair.set_params",
    "Set stairs' levels, risers, tread depth and width",
    "Sets stairs' base and top (level or unconnected height) with offsets, the desired number of risers \
     (0 for the fewest allowed), the tread depth and the width of every run. When the riser count \
     changes, the last run takes the difference (unless `rebalance` is false).",
    "Stair Properties",
    crate::stairs::SetParams,
    (),
    crate::stairs::set_params
);
modify_command!(
    SketchMoveCurve,
    "sketch.move_curve",
    "Move a footprint curve",
    "Moves one curve of a roof's, floor's or ceiling's footprint across itself by `vector` (only the part \
     across the curve counts); its neighbours keep their directions and stretch or shorten to meet it. \
     The moved curve leaves the wall it was locked to. Keys are the curves' 1-based order.",
    "Move Footprint Edge",
    crate::sketch_edit::MoveCurveParams,
    (),
    crate::sketch_edit::move_curve_command
);
modify_command!(
    SketchMoveCorner,
    "sketch.move_corner",
    "Move a footprint corner",
    "Moves the corner of a roof's, floor's or ceiling's footprint at `from` to `to`; the curves ending \
     there follow and leave the walls they were locked to.",
    "Move Footprint Corner",
    crate::sketch_edit::MoveCornerParams,
    (),
    crate::sketch_edit::move_corner_command
);
modify_command!(
    DormerCreate,
    "dormer.create",
    "Add a dormer to a roof",
    "Places a dormer on a sloped face of a Riviera footprint roof, its front's middle at `point`, running up the \
     face (ARC-ROOF-007). Styles: `gable` (pitched, ridge into the roof), `hip`, `shed` (a flat lift \
     shallower than the roof) and `flat`. Makes the dormer roof and the front and cheek walls that fill \
     the gap down to the main roof (their tops attached to the dormer roof). Defaults: 1.8 m wide, eave \
     0.9 m above the roof, the main roof's slope (a shed a third of it), 300 mm overhang.",
    "Dormer",
    crate::dormers::CreateParams,
    ElementId,
    crate::dormers::create
);
modify_command!(
    DormerSet,
    "dormer.set",
    "Change a dormer",
    "Changes a dormer's style, width, front height, slope or overhang; its roof and walls are rebuilt.",
    "Dormer",
    crate::dormers::SetParams,
    (),
    crate::dormers::set
);
modify_command!(
    DormerMove,
    "dormer.move",
    "Move a dormer",
    "Moves a dormer to `point` (the middle of its front) on its roof; its roof and walls are rebuilt there.",
    "Move Dormer",
    crate::dormers::MoveParams,
    (),
    crate::dormers::move_dormer
);
modify_command!(
    RoofAttachWalls,
    "roof.attach_walls",
    "Attach the walls below a roof",
    "Attaches the tops of every Riviera wall the roof covers (and that starts below it) to the roof, so gable \
     walls rise to the ridge and the others meet the roof's underside. Returns the walls attached.",
    "Attach Walls",
    crate::walls::attach::AttachBelowParams,
    Vec<ElementId>,
    crate::walls::attach::attach_below
);
modify_command!(
    RoofSetShape,
    "roof.set_shape",
    "Set a roof's shape",
    "Sets which footprint curves slope from a shape: `hip` (all), `gable` (the curves along the longest one; \
     gables at the ends), `gable_rotated` (the curves across it), `shed` (the longest curve only), \
     `shed_reversed` (the curve opposite it) or `flat` (none). Slopes are kept; `overhang` sets every \
     curve's overhang.",
    "Roof Shape",
    crate::roofs::SetShapeParams,
    (),
    crate::roofs::set_shape
);
modify_command!(
    TagCreate,
    "tag.create",
    "Tag an element",
    "Tags an element in a plan with values read live from it (DOC-ANN-010): `Door Tag` and `Window Tag` show \
     the Mark, `Room Tag` the room's name and number (`Room Tag With Area` adds the area), `Wall Tag` the \
     type, and `Multi-Category Tag` the Mark of any element. The tag type defaults to the category's \
     (tag.set_default_type). The tag follows its host; `leader` draws a line to it.",
    "Tag",
    crate::notes::CreateTagParams,
    ElementId,
    crate::notes::create_tag
);
modify_command!(
    TagCreateRoom,
    "tag.create_room",
    "Tag a room",
    "Places a room tag (`Room Tag` or `Room Tag With Area`) in a plan, at the room's tag point unless a \
     position is given.",
    "Tag Room",
    crate::notes::CreateRoomTagParams,
    ElementId,
    crate::notes::create_room_tag
);
modify_command!(
    TagTagAll,
    "tag.tag_all",
    "Tag all not tagged",
    "Tags every element of the categories on the plan's level (scope `view`) or among `element_ids` \
     (scope `selection`) that has no tag of its category's default tag type in the view. Running it again \
     creates no duplicates. Returns the new tags.",
    "Tag All",
    crate::notes::TagAllParams,
    Vec<ElementId>,
    crate::notes::tag_all
);
modify_command!(
    TagSetLeader,
    "tag.set_leader",
    "Set a tag's leader",
    "Sets how a tag's leader ends: `none`, `attached` (at the host, following it) or `free` (at the last of \
     `points`).",
    "Tag Leader",
    crate::notes::SetLeaderParams,
    (),
    crate::notes::set_leader
);
modify_command!(
    TagSetType,
    "tag.set_type",
    "Change tags' type",
    "Changes the tag type (it must tag the hosts' category) and optionally the orientation of tags.",
    "Tag Type",
    crate::notes::SetTagTypeParams,
    (),
    crate::notes::set_tag_type
);
modify_command!(
    TagSetDefaultType,
    "tag.set_default_type",
    "Set a category's default tag",
    "Loaded Tags: the tag type that Tag by Category and Tag All use for a category.",
    "Loaded Tags",
    crate::notes::SetDefaultTypeParams,
    (),
    crate::notes::set_default_type
);

#[derive(Debug)]
struct TagList;

impl Command for TagList {
    type Params = crate::notes::ListParams;
    type Output = Vec<crate::notes::ResolvedTag>;
    const META: CommandMeta = CommandMeta {
        name: "tag.list",
        version: 1,
        summary: "List a view's tags",
        description: "The tags of a view with their host, type, current text and position, and whether they are \
                      orphaned (host deleted).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::notes::ListParams,
    ) -> Result<Vec<crate::notes::ResolvedTag>> {
        crate::notes::list_tags(cx.store(), p)
    }
}

modify_command!(
    TextCreate,
    "text.create",
    "Place a text note",
    "Places a text note in a plan with its top-left corner at `position` (DOC-ANN-009). Types: `Text 2.5 mm`, \
     `Text 3.5 mm`, `Text 5 mm` (text height on paper). `width` wraps the text (paper mm); `\\n` starts a \
     new line.",
    "Text",
    crate::notes::CreateTextParams,
    ElementId,
    crate::notes::create_text
);
modify_command!(
    SpotCreateElevation,
    "spot.create_elevation",
    "Place a spot elevation",
    "Places a spot elevation in a plan, section or elevation (DOC-ANN-006): the height of `point` (model \
     coordinates) on the element `ref`, measured from the project base point (`base: \"project\"`, the default), \
     the survey point (`\"survey\"`, shared height) or a level (`{\"level\": id}`). It follows the element's \
     surface as the model changes. `display`: `actual` (the point), `top`, `bottom` or `top_and_bottom` of the \
     element there. The text stands at `leader_point` (the view's 2D coordinates: plan x, y, or a section's x \
     and height).",
    "Spot Elevation",
    crate::spots::CreateSpotParams,
    ElementId,
    crate::spots::create_elevation
);
modify_command!(
    SpotCreateCoordinate,
    "spot.create_coordinate",
    "Place a spot coordinate",
    "Places a spot coordinate in a plan, section or elevation (DOC-ANN-007): north and east of `point` on the \
     element `ref`, from the project base point along project north (`base: \"project\"`, the default) or in \
     shared coordinates from the survey point (`\"survey\"`), turned with true north; `include_elevation` adds \
     its elevation.",
    "Spot Coordinate",
    crate::spots::CreateSpotParams,
    ElementId,
    crate::spots::create_coordinate
);
modify_command!(
    KeynoteCreate,
    "keynote.create",
    "Place a keynote",
    "Places a keynote tag in a plan, section or elevation (DOC-ANN-014): `mode` `element` (the default) shows \
     the keynote of `host_ref`'s type (`type.keynote`), read live; `user` shows `key` from the keynote table. \
     `style`: `boxed_number` (the key in a box, default), `number` or `text` (the keynote's text). It stands at \
     `position` (the view's 2D coordinates; default on the element), with a leader to the element when placed \
     off it. A key the table does not have shows `?`.",
    "Keynote",
    crate::keynote_tags::CreateParams,
    ElementId,
    crate::keynote_tags::create
);
modify_command!(
    ViewCreateKeynoteLegend,
    "view.create_keynote_legend",
    "Create a keynote legend",
    "Creates a keynote legend (DOC-VIEW-010): a schedule listing the keys the model's keynote tags show, \
     in natural order, with their text (`fields`: `key`, `text`, both by default). With `filter_by_sheet`, \
     each copy placed on a sheet lists only the keynotes of that sheet's views. Returns the schedule.",
    "Keynote Legend",
    crate::keynote_legend::CreateParams,
    ElementId,
    crate::keynote_legend::create
);
modify_command!(
    ViewSetCrop,
    "view.set_crop",
    "Crop a view",
    "Sets a plan's, section's or elevation's crop (DOC-GFX-015): `enabled` (Crop View: only what lies inside \
     the crop region is drawn), `visible` (Crop Region Visible) and `shape` (`{min, max}`, the rectangle in the \
     view's 2D coordinates: plan x and y, or a section's x and height). Turning the crop on without a shape fits \
     the model.",
    "Crop View",
    crate::crop::SetCropParams,
    (),
    crate::crop::set_crop
);
modify_command!(
    ViewResetCrop,
    "view.reset_crop",
    "Reset a view's crop region",
    "Fits a plan's, section's or elevation's crop region to the model as the view sees it, with a 1 m margin.",
    "Reset Crop",
    crate::crop::ResetCropParams,
    (),
    crate::crop::reset_crop
);
modify_command!(
    ViewSetAnnotationCrop,
    "view.set_annotation_crop",
    "Set a view's annotation crop",
    "Turns a cropped view's annotation crop on or off, with its `offsets` outside the crop region (left, right, \
     bottom, top; paper millimetres): annotation crossing it is clipped and annotation entirely outside it hidden.",
    "Annotation Crop",
    crate::crop::SetAnnotationCropParams,
    (),
    crate::crop::set_annotation_crop
);
modify_command!(
    ViewSizeCrop,
    "view.size_crop",
    "Size a view's crop",
    "Size Crop (DOC-GFX-015): resizes a plan's, section's or elevation's crop region about its centre to \
     `width` and `height` (metres in the model; either kept when absent), and sets the annotation crop's \
     `annotation_offsets` (left, right, bottom, top; paper millimetres), in one step. A view following a scope \
     box keeps the box's size.",
    "Size Crop",
    crate::crop::SizeCropParams,
    (),
    crate::crop::size_crop
);
modify_command!(
    ViewCreateLegend,
    "view.create_legend",
    "Create a legend view",
    "Creates a legend (DOC-VIEW-010): a drawing at `scale` (default 1 : 50) for legend components \
     (`legend.place_component`) and text notes. Returns the view.",
    "Legend",
    crate::legends::CreateLegendParams,
    ElementId,
    crate::legends::create_legend
);
modify_command!(
    LegendPlaceComponent,
    "legend.place_component",
    "Place a legend component",
    "Places a legend component in a legend (DOC-VIEW-010): the geometry of a wall, floor, door, window or \
     component type, drawn from a sample of the type alone, `direction` `plan` (cut at 1.2 m), `front`, \
     `back` or `section` (across the wall or floor), its drawing's lower-left corner at `point` (metres at \
     full size). `host_length` sets the sample's length (walls and floors, and the wall a door or window \
     sits in). It follows the type as it changes, and appears in no schedule or count.",
    "Legend Component",
    crate::legends::PlaceComponentParams,
    ElementId,
    crate::legends::place_component
);
modify_command!(
    LegendSetComponent,
    "legend.set_component",
    "Change legend components",
    "Sets legend components' direction and host length, or moves them to `point`.",
    "Legend Component",
    crate::legends::SetComponentParams,
    (),
    crate::legends::set_component
);
modify_command!(
    ViewSetKeynoteLegend,
    "view.set_keynote_legend",
    "Change a keynote legend",
    "Sets a keynote legend's Filter by sheet and its columns (`key`, `text`, or both).",
    "Keynote Legend",
    crate::keynote_legend::SetParams,
    (),
    crate::keynote_legend::set
);
modify_command!(
    KeynoteSet,
    "keynote.set",
    "Change keynote tags",
    "Sets keynote tags' style, a user keynote's key, the leader, or moves them to `position`.",
    "Keynote Properties",
    crate::keynote_tags::SetParams,
    (),
    crate::keynote_tags::set
);

#[derive(Debug)]
struct KeynoteList;

impl Command for KeynoteList {
    type Params = crate::keynote_tags::ListParams;
    type Output = Vec<crate::keynote_tags::Resolved>;
    const META: CommandMeta = CommandMeta {
        name: "keynote.list",
        version: 1,
        summary: "List keynote tags",
        description: "The keynote tags of a view (or of the model) as they read now: each one's key and text, and \
                      whether its key is missing (no key, or one the keynote table does not have; shown as `?`).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::keynote_tags::ListParams) -> Result<Vec<crate::keynote_tags::Resolved>> {
        crate::keynote_tags::list(cx.store(), p)
    }
}

modify_command!(
    SpotPutSlope,
    "spot.put_slope",
    "Store a spot slope as given",
    "Stores a spot slope at `point` on `ref` without checking the model's faces (DOC-ANN-008); \
     `spot.create_slope` checks that the face there has a slope first and is the command to use. \
     `representation`: `arrow` or `triangle` (sections and elevations); `slope_format`: `percent`, \
     `ratio` or `degrees`.",
    "Spot Slope",
    crate::spots::CreateSpotParams,
    ElementId,
    crate::spots::put_slope
);
modify_command!(
    SpotSet,
    "spot.set",
    "Change spots",
    "Sets spots' base, display (elevations), include_elevation (coordinates), prefix and suffix, or moves their \
     text to `leader_point`.",
    "Spot Properties",
    crate::spots::SetSpotParams,
    (),
    crate::spots::set
);
modify_command!(
    TextSetContent,
    "text.set_content",
    "Edit a text note",
    "Replaces a text note's text; a note left empty is deleted.",
    "Edit Text",
    crate::notes::SetContentParams,
    (),
    crate::notes::set_content
);
modify_command!(
    TextSet,
    "text.set",
    "Change text notes' type, width or rotation",
    "Sets the text type, the wrapping width (paper mm; 0 unwraps) and the rotation of text notes.",
    "Text Properties",
    crate::notes::SetTextParams,
    (),
    crate::notes::set_text
);
modify_command!(
    TextAddLeader,
    "text.add_leader",
    "Add a leader to a text note",
    "Adds a straight leader from the note's side (default: the side facing the end) through an optional \
     elbow to an arrow at the last point.",
    "Add Leader",
    crate::notes::AddLeaderParams,
    (),
    crate::notes::add_leader
);
modify_command!(
    TextRemoveLeaders,
    "text.remove_leaders",
    "Remove a text note's leaders",
    "Removes all leaders of a text note.",
    "Remove Leaders",
    crate::notes::RemoveLeadersParams,
    (),
    crate::notes::remove_leaders
);

#[derive(Debug)]
struct TextList;

impl Command for TextList {
    type Params = crate::notes::ListParams;
    type Output = Vec<crate::notes::TextInfo>;
    const META: CommandMeta = CommandMeta {
        name: "text.list",
        version: 1,
        summary: "List a view's text notes",
        description: "The text notes of a view with their text, type, position, width, rotation and leaders.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: crate::notes::ListParams,
    ) -> Result<Vec<crate::notes::TextInfo>> {
        crate::notes::list_texts(cx.store(), p)
    }
}

use crate::standards::{self, ScaleParams, SetLineWeightParams, SetObjectStyleParams};

macro_rules! standards_command {
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, $txn:literal, $params:ty, $f:path) => {
        #[derive(Debug)]
        struct $ty;

        impl Command for $ty {
            type Params = $params;
            type Output = ();
            const META: CommandMeta = CommandMeta {
                name: $name,
                version: 1,
                summary: $summary,
                description: $desc,
                effects: &[Effect::Edit],
                transaction_name: $txn,
            };

            fn run(&self, cx: &mut CommandContext<'_>, p: $params) -> Result<()> {
                $f(cx.edit()?, p)
            }
        }
    };
}

standards_command!(
    LineWeightSet,
    "lineweight.set",
    "Set a pen width",
    "Sets the paper width (mm) of a pen (1–16) in the model table (per scale column), the perspective \
     table or the annotation table.",
    "Line Weights",
    SetLineWeightParams,
    standards::set_line_weight
);
standards_command!(
    LineWeightAddScale,
    "lineweight.add_scale",
    "Add a scale column to the model pens",
    "Adds a view scale column to the model pen table, starting as a copy of the nearest column.",
    "Line Weights",
    ScaleParams,
    standards::add_scale
);
standards_command!(
    LineWeightRemoveScale,
    "lineweight.remove_scale",
    "Remove a scale column from the model pens",
    "Removes a view scale column; views at that scale use the nearest remaining column.",
    "Line Weights",
    ScaleParams,
    standards::remove_scale
);
standards_command!(
    ObjectStyleSet,
    "objectstyle.set",
    "Set a category's line weights",
    "Sets the projection and cut pens (1–16) of a category, for example `cat.walls`.",
    "Object Styles",
    SetObjectStyleParams,
    standards::set_object_style
);
