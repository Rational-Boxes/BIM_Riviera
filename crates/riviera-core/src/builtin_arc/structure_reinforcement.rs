// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Reinforcement and precast commands: rebar placement, systems, annotation and precast production. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(RebarPlace),
        registry.add(RebarSetLayout),
        registry.add(RebarSet),
        registry.add(RebarRehost),
        registry.add(RebarInfoCmd),
        registry.add(RebarCanHost),
        registry.add(RebarBarTypeList),
        registry.add(RebarBarTypeCreate),
        registry.add(RebarHookTypeList),
        registry.add(RebarHookTypeCreate),
        registry.add(RebarShapeList),
        registry.add(ReinforcementSettingsGet),
        registry.add(ReinforcementSettingsSet),
        registry.add(RebarCoverTypeCreate),
        registry.add(RebarCoverTypeSet),
        registry.add(RebarCoverTypeDelete),
        registry.add(RebarCoverAssign),
        registry.add(AreaReinforcementCreate),
        registry.add(AreaReinforcementSet),
        registry.add(AreaReinforcementRemoveSystem),
        registry.add(PathReinforcementCreate),
        registry.add(PathReinforcementSet),
        registry.add(FabricAreaCreate),
        registry.add(FabricAreaSet),
        registry.add(FabricSheetPlace),
        registry.add(FabricWireTypeList),
        registry.add(FabricWireTypeCreate),
        registry.add(FabricSheetTypeList),
        registry.add(FabricSheetTypeCreate),
        registry.add(ReinforcementSystemInfo),
        registry.add(RebarSetViewVisibility),
        registry.add(RebarSetPresentation),
        registry.add(RebarViewStates),
        registry.add(RebarSetPartition),
        registry.add(ReinforcementNumberingList),
        registry.add(ReinforcementNumberingRenumber),
        registry.add(ReinforcementNumberingSet),
        registry.add(ReinforcementNumberingApply),
        registry.add(RebarTagPlace),
        registry.add(MultiRebarAnnotationPlace),
        registry.add(BendingDetailPlace),
        registry.add(RebarAnnotationList),
        registry.add(RebarScheduleCreate),
        registry.add(RebarSetSegmentLength),
        registry.add(RebarMoveBar),
        registry.add(RebarRemoveBar),
        registry.add(RebarResetBars),
        registry.add(RebarSplitSet),
        registry.add(RebarConvertToVarying),
        registry.add(RebarSketch),
        registry.add(PrecastConfigGet),
        registry.add(PrecastConfigSet),
        registry.add(PrecastConfigApply),
        registry.add(PrecastConfigExport),
        registry.add(PrecastConfigImport),
        registry.add(PrecastConfigAffected),
        registry.add(PrecastSplit),
        registry.add(PrecastResplit),
        registry.add(PrecastSetAutoUpdate),
        registry.add(PrecastInfo),
        registry.add(PrecastReinforce),
        registry.add(PrecastCustomFabric),
        registry.add(PrecastMountingParts),
        registry.add(PrecastShopDrawings),
        registry.add(PrecastCamExport),
        registry.add(CamWriterList),
        registry.add(MountingPartPlace),
        registry.add(PrecastReinforcementTypes),
        registry.add(RebarPlaceFreeForm),
        registry.add(RebarDistributeAlongPath),
        registry.add(RebarDistributeMorphed),
        registry.add(RebarConstrain),
        registry.add(RebarResetConstraints),
        registry.add(RebarConstraints),
        registry.add(RebarConvertToStandard),
        registry.add(RebarPropagate),
        registry.add(RebarPickNewHost),
        registry.add(RebarSplice),
        registry.add(RebarCouplerPlace),
        registry.add(RebarCouplerInfo),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    RebarPlace,
    "rebar.place",
    "Place a rebar set",
    "Places a rebar set in a concrete host by Expand to Host (STR-RBR-004): `placement` is \
     `{kind: section}` for closed links (shape 51) in a column or beam's section spread along it, \
     `{kind: face, face: top|bottom|left|right}` for straight, L or U bars (00, 11, 21) along a \
     member at a face, or `{kind: layer, face, angle, vertical, offset}` for straight bars in a \
     floor's top or bottom layer or a wall's exterior or interior face, each clipped to the \
     outline less the edge cover, or `{kind: through, along}` for straight bars through a wall's \
     thickness `along` metres from its start, spread up it. `varying` (STR-RBR-005) fits each bar \
     to the host at its own place (bars through a slanted or tapered wall); a standard set's bars \
     all take the first one's length. `layout` (STR-RBR-008): `rule` single, fixed_number (n), \
     maximum_spacing (spacing), number_with_spacing (n, spacing), minimum_clear_spacing (clear) or \
     custom (formula like `3x100; ?x200; 5x100` or `1400@100; 900@300`, mm). Bars keep inside the \
     host faces' covers; a shape that cannot fit is refused naming the dimension. Returns the set.",
    "Place Rebar",
    crate::rebar::PlaceParams,
    ElementId,
    crate::rebar::place
);

edit_command!(
    RebarSetLayout,
    "rebar.set_layout",
    "Change rebar sets' layout",
    "Changes the layout rule of rebar sets (STR-RBR-008): `rule` with `n`, `spacing` (m), `clear` \
     (m) or `formula` as `rebar.place` takes them. A layout that does not fit is refused.",
    "Rebar Layout",
    crate::rebar::LayoutParams,
    (),
    crate::rebar::set_layout
);

edit_command!(
    RebarSet,
    "rebar.set",
    "Change rebar sets",
    "Changes rebar sets' bar type, shape code or placement (STR-RBR-004); the bars are worked out \
     again from the host, and a change that does not fit is refused.",
    "Modify Rebar",
    crate::rebar::SetParams,
    (),
    crate::rebar::set
);

edit_command!(
    RebarRehost,
    "rebar.rehost",
    "Move rebar sets to another host",
    "Moves rebar sets to another host that can hold rebar (STR-RBR-001), working their bars out \
     again in it; an orphaned set is put back in order this way.",
    "Rehost Rebar",
    crate::rebar::RehostParams,
    (),
    crate::rebar::rehost
);

read_command!(
    RebarInfoCmd,
    "rebar.info",
    "Rebar sets",
    "Each rebar set (STR-RBR-004): host, whether it is orphaned and why, shape, bar type and \
     diameter, bar count, layout, the length the bars spread over, each bar's exact and rounded \
     length (STR-RBR-002), the first as Properties show it (`exact [rounded]`, mm), total length \
     and mass, the shape's dimensions, role (main or ligature) and centrelines.",
    crate::rebar::InfoParams,
    Vec<crate::rebar::RebarInfo>,
    crate::rebar::info
);

read_command!(
    RebarConstraints,
    "rebar.constraints",
    "A sketched set's handles and constraints",
    "A sketched set's handles (STR-RBR-007): `start`, `segment:N` and `end`, each with where it is, \
     its direction, its constraint and where its reference plane is; and the host's faces a handle \
     can reference.",
    crate::rebar_sketch::ResetParams,
    crate::rebar_sketch::ConstraintsInfo,
    crate::rebar_sketch::constraints
);

read_command!(
    RebarCanHost,
    "rebar.can_host",
    "Whether an element can host rebar",
    "Whether an element can hold rebar (STR-RBR-001): structural concrete columns and beams, \
     structural floors and walls with a concrete layer. With its host kind, the reason when it \
     cannot, and each face's cover type.",
    crate::rebar::CanHostParams,
    crate::rebar::CanHost,
    crate::rebar::can_host
);

read_command!(
    RebarBarTypeList,
    "rebar_bar_type.list",
    "Rebar bar types",
    "The region's bar catalogue (ASTM A615 #3–#18, or 6–50 mm bars) and the project's own bar types \
     (STR-RBR-003), with diameters, material and inside bend diameters for standard bends, hooks \
     and stirrups.",
    Option<serde_json::Value>,
    Vec<crate::rebar::BarType>,
    |s, _| Ok(crate::rebar::bar_types(s))
);

edit_command!(
    RebarBarTypeCreate,
    "rebar_bar_type.create",
    "Make a rebar bar type",
    "Makes a project bar type (STR-RBR-003): name, diameter (m), material and inside bend diameter \
     (default by the region's rule). Returns its id.",
    "New Bar Type",
    crate::rebar::BarTypeParams,
    String,
    crate::rebar::bar_type_create
);

read_command!(
    RebarHookTypeList,
    "rebar_hook_type.list",
    "Rebar hook types",
    "The region's standard hooks (90°, 180°, 135° stirrup or tie) and the project's own (STR-RBR-003): \
     angle and extension as a multiple of the bar diameter with a minimum length.",
    Option<serde_json::Value>,
    Vec<crate::rebar::HookType>,
    |s, _| Ok(crate::rebar::all_hook_types(s))
);

edit_command!(
    RebarHookTypeCreate,
    "rebar_hook_type.create",
    "Make a rebar hook type",
    "Makes a project hook type (STR-RBR-003): name, angle (degrees), extension multiplier of the bar \
     diameter and minimum extension (m). Returns its id.",
    "New Hook Type",
    crate::rebar::HookTypeParams,
    String,
    crate::rebar::hook_type_create
);

read_command!(
    RebarShapeList,
    "rebar_shape.list",
    "Rebar shapes",
    "The rebar shape catalogue (STR-RBR-003): each shape code with its name, dimensions, style \
     (standard or stirrup/tie) and bend count.",
    Option<serde_json::Value>,
    crate::rebar::ShapeCatalogue,
    |_, _| Ok(crate::rebar::shapes())
);

read_command!(
    ReinforcementSettingsGet,
    "reinforcement_settings.get",
    "Reinforcement settings",
    "The project's reinforcement settings (STR-RBR-002): rounding (on, method, bar and segment \
     increments), hooks in shape definitions, area and path rebar, cover types with their uses, \
     the project's bar and hook types, and which settings are locked and why.",
    Option<serde_json::Value>,
    crate::rebar::SettingsInfo,
    |s, _| Ok(crate::rebar::settings_info(s))
);

edit_command!(
    ReinforcementSettingsSet,
    "reinforcement_settings.set",
    "Change a reinforcement setting",
    "Changes a reinforcement setting (STR-RBR-002): `rounding.on`, `rounding.method` (nearest, up, \
     down), `rounding.bar_length` or `rounding.segment_length` (m, at most 0.1), `hooks_in_shape` \
     (locked once rebar is placed) or `area_path_rebar`.",
    "Reinforcement Settings",
    crate::rebar::SetSettingParams,
    (),
    crate::rebar::set_setting
);

edit_command!(
    RebarCoverTypeCreate,
    "rebar_cover_type.create",
    "Make a rebar cover type",
    "Makes a named rebar cover type with its offset (m, 0 to 0.5) (STR-RBR-009). Returns its id.",
    "New Cover Type",
    crate::rebar::CoverTypeParams,
    String,
    crate::rebar::cover_type_create
);

edit_command!(
    RebarCoverTypeSet,
    "rebar_cover_type.set",
    "Change a rebar cover type",
    "Renames a cover type or changes its offset (STR-RBR-009); bars on faces using it follow.",
    "Modify Cover Type",
    crate::rebar::CoverTypeSetParams,
    (),
    crate::rebar::cover_type_set
);

edit_command!(
    RebarCoverTypeDelete,
    "rebar_cover_type.delete",
    "Delete a rebar cover type",
    "Deletes a cover type (STR-RBR-009). When host faces use it a `replacement` is required, else \
     it is refused with the count; returns the faces moved.",
    "Delete Cover Type",
    crate::rebar::CoverTypeDeleteParams,
    usize,
    crate::rebar::cover_type_delete
);

edit_command!(
    RebarCoverAssign,
    "rebar_cover.assign",
    "Assign rebar cover to host faces",
    "Gives hosts' faces a cover type (STR-RBR-009): `face` top, bottom, exterior, interior or other \
     (every face when omitted). Their rebar follows.",
    "Rebar Cover",
    crate::rebar::AssignParams,
    (),
    crate::rebar::assign
);

edit_command!(
    AreaReinforcementCreate,
    "area_reinforcement.create",
    "Lay area reinforcement",
    "Lays area reinforcement in a structural floor or wall (STR-RBR-010): `boundary` a closed loop \
     of [x, y] points in the host's plane (plan for floors; along the wall and up from its base for \
     walls) or `whole_host`; `major_edge` the loop's edge the major bars follow; `layers` each with \
     `face` (top, bottom; exterior, interior), `direction` (major, minor), `on`, `bar_type`, \
     `hook`, `hook_flip`, `spacing` or `n`; `layout_rule` maximum_spacing or fixed_number; \
     `additional_top` and `additional_bottom` offsets (m). Openings and the boundary cut the bars. \
     Returns the system (IfcElementAssembly REINFORCEMENT_UNIT).",
    "Area Reinforcement",
    crate::rebar_systems::AreaCreateParams,
    ElementId,
    crate::rebar_systems::area_create
);

edit_command!(
    AreaReinforcementSet,
    "area_reinforcement.set",
    "Change area reinforcement",
    "Changes area systems' layers, layout rule, boundary, major edge or additional offsets \
     (STR-RBR-010); refused when the bars would not fit.",
    "Modify Area Reinforcement",
    crate::rebar_systems::AreaSetParams,
    (),
    crate::rebar_systems::area_set
);

edit_command!(
    AreaReinforcementRemoveSystem,
    "area_reinforcement.remove_system",
    "Remove an area system, keeping its bars",
    "Removes an area system and keeps its layers as ordinary rebar sets, returned (STR-RBR-010). \
     Needs area and path reinforcement as real rebar (`reinforcement_settings.set` \
     `area_path_rebar`).",
    "Remove Area System",
    crate::rebar_systems::RemoveSystemParams,
    Vec<ElementId>,
    crate::rebar_systems::area_remove_system
);

edit_command!(
    PathReinforcementCreate,
    "path_reinforcement.create",
    "Lay path reinforcement",
    "Lays bars square to an open `path` ([x, y] points in the host's plane) in a structural floor \
     or wall (STR-RBR-011), on its left (or right with `flip`), at `face`, spaced along it by \
     `spacing` or `count` (both: number with spacing). `primary` and optional `alternating` bars \
     each have `bar_type`, `length`, `legs` (segments into the host at both ends), `start_hook`, \
     `end_hook` and `offset` (where they start from the path). Returns the system.",
    "Path Reinforcement",
    crate::rebar_systems::PathCreateParams,
    ElementId,
    crate::rebar_systems::path_create
);

edit_command!(
    PathReinforcementSet,
    "path_reinforcement.set",
    "Change path reinforcement",
    "Changes path systems' `path`, side (`flip`), `layout`, `primary` or `alternating` bars \
     (`null` removes them) (STR-RBR-011).",
    "Modify Path Reinforcement",
    crate::rebar_systems::PathSetParams,
    (),
    crate::rebar_systems::path_set
);

edit_command!(
    FabricAreaCreate,
    "fabric_area.create",
    "Lay a fabric area",
    "Lays fabric sheets over a `boundary` (or `whole_host`) of a structural floor or wall \
     (STR-RBR-012) from its `major_edge`, the sheets' length along it: `sheet_type_id`, \
     `lap_position` (aligned, staggered: every second row's end laps half a sheet along), \
     `major_lap` and `minor_lap` (m), `face`, `offset`. Sheets are cut by the boundary, the host's \
     openings and its cover. Returns the system.",
    "Fabric Area",
    crate::rebar_systems::FabricAreaParams,
    ElementId,
    crate::rebar_systems::fabric_area_create
);

edit_command!(
    FabricAreaSet,
    "fabric_area.set",
    "Change fabric areas",
    "Changes fabric areas' sheet type, lap position, laps, major edge or boundary (STR-RBR-012).",
    "Modify Fabric Area",
    crate::rebar_systems::FabricAreaSetParams,
    (),
    crate::rebar_systems::fabric_area_set
);

edit_command!(
    FabricSheetPlace,
    "fabric_sheet.place",
    "Place a fabric sheet",
    "Places one fabric sheet (IfcReinforcingMesh) in a structural floor or wall (STR-RBR-012): its \
     first corner `point` in the host's plane, `rotation` (degrees), `cut_by_cover` to clip it to \
     the host less the cover, `face`, `offset`.",
    "Fabric Sheet",
    crate::rebar_systems::FabricSheetParams,
    ElementId,
    crate::rebar_systems::fabric_sheet_place
);

read_command!(
    FabricWireTypeList,
    "fabric_wire_type.list",
    "Fabric wire types",
    "Fabric wire types (STR-RBR-012): the region's catalogue (BS 4483 or WRI) and the project's own, \
     with diameter and material.",
    Option<serde_json::Value>,
    Vec<crate::rebar_systems::WireType>,
    |s, _| Ok(crate::rebar_systems::wire_types(s))
);

edit_command!(
    FabricWireTypeCreate,
    "fabric_wire_type.create",
    "Make a fabric wire type",
    "Makes a project fabric wire type: `name`, `diameter` (m), `material` (STR-RBR-012).",
    "New Wire Type",
    crate::rebar_systems::WireTypeParams,
    String,
    crate::rebar_systems::wire_type_create
);

read_command!(
    FabricSheetTypeList,
    "fabric_sheet_type.list",
    "Fabric sheet types",
    "Fabric sheet types (STR-RBR-012): major and minor wire types and spacings, length, width, \
     overhangs and mass per square metre.",
    Option<serde_json::Value>,
    Vec<crate::rebar_systems::SheetTypeInfo>,
    |s, _| Ok(crate::rebar_systems::sheet_type_list(s))
);

edit_command!(
    FabricSheetTypeCreate,
    "fabric_sheet_type.create",
    "Make a fabric sheet type",
    "Makes a project fabric sheet type: `name`, `major_wire`, `minor_wire`, `major_spacing`, \
     `minor_spacing`, `length`, `width` (m), optional overhangs (STR-RBR-012).",
    "New Sheet Type",
    crate::rebar_systems::SheetTypeParams,
    String,
    crate::rebar_systems::sheet_type_create
);

read_command!(
    ReinforcementSystemInfo,
    "reinforcement_system.info",
    "Area, path and fabric reinforcement",
    "Each area, path or fabric system (STR-RBR-010 … 012): kind, host, whether orphaned and why, \
     whether its bars are real rebar, bar groups (area layers; primary and alternating path bars) \
     with counts, lengths and mass, fabric sheets with corners, wires, cuts and mass, totals and \
     the steel's volume.",
    crate::rebar_systems::InfoParams,
    Vec<crate::rebar_systems::SystemInfo>,
    crate::rebar_systems::info
);

edit_command!(
    RebarSetViewVisibility,
    "rebar.set_view_visibility",
    "Set rebar's view visibility states",
    "Sets whether rebar sets or area, path or fabric systems show unobscured (through their host) \
     and as solid (3D views only; tubes at Fine detail, centrelines otherwise) in a view \
     (STR-RBR-017). View data: nothing is written to the rebar.",
    "View Visibility States",
    crate::rebar_views::VisibilityParams,
    (),
    crate::rebar_views::set_view_visibility
);

edit_command!(
    RebarSetPresentation,
    "rebar.set_presentation",
    "Set rebar sets' presentation in a view",
    "Which bars of rebar sets a view draws (STR-RBR-017): `mode` all, first_last, middle or select \
     (with `selected_indices`, from 0). First/Last and Middle add the set's extent line. Counts, \
     schedules and the export keep every bar.",
    "Rebar Presentation",
    crate::rebar_views::PresentationParams,
    (),
    crate::rebar_views::set_presentation
);

read_command!(
    RebarViewStates,
    "rebar.view_states",
    "A rebar element's view states",
    "A rebar set's or system's states in every view (STR-RBR-017): unobscured, solid, presentation \
     and selected bars, with whether the view is 3D (only 3D views take solid).",
    crate::rebar_views::ViewStatesParams,
    Vec<crate::rebar_views::ViewState>,
    crate::rebar_views::view_states
);

edit_command!(
    RebarSetPartition,
    "rebar.set_partition",
    "Put rebar in a partition",
    "Puts rebar sets, fabric sheets and fabric areas in a partition (free text; empty for none) \
     (STR-RBR-016). Identical elements share a number within their partition.",
    "Rebar Partition",
    crate::rebar_numbers::PartitionParams,
    (),
    crate::rebar_numbers::set_partition
);

read_command!(
    ReinforcementNumberingList,
    "reinforcement_numbering.list",
    "Reinforcement numbers",
    "The rebar and fabric number sequences per partition (STR-RBR-016): start number and each \
     number in use with its identity, summary, count, elements and lock.",
    crate::rebar_numbers::ListParams,
    Vec<crate::rebar_numbers::SequenceInfo>,
    |s, p| Ok(crate::rebar_numbers::list(s, p))
);

edit_command!(
    ReinforcementNumberingRenumber,
    "reinforcement_numbering.renumber",
    "Renumber reinforcement",
    "Numbers a partition's rebar or fabric sequence again (STR-RBR-016): in creation order, or \
     with `remove_gaps` closing the gaps in number order; `start` sets the first number. Locked \
     numbers stay and are skipped.",
    "Renumber Reinforcement",
    crate::rebar_numbers::RenumberParams,
    (),
    crate::rebar_numbers::renumber
);

edit_command!(
    ReinforcementNumberingSet,
    "reinforcement_numbering.set",
    "Set a reinforcement number",
    "Gives an identity in a partition's sequence a number, or locks or unlocks it (STR-RBR-016). \
     A number another identity in use has is refused (`reinforcement_numbering.taken`, naming it).",
    "Reinforcement Number",
    crate::rebar_numbers::SetNumberParams,
    (),
    crate::rebar_numbers::set_number
);

edit_command!(
    ReinforcementNumberingApply,
    "reinforcement_numbering.apply",
    "Apply reinforcement number edits",
    "The Reinforcement Numbers dialog's edits as one step (STR-RBR-016): `rows` with an identity's \
     new `number` or `locked`, then `start`, then `remove_gaps` or `renumber`.",
    "Reinforcement Numbers",
    crate::rebar_numbers::ApplyParams,
    (),
    crate::rebar_numbers::apply
);

edit_command!(
    RebarTagPlace,
    "rebar_tag.place",
    "Tag a rebar set",
    "Tags a rebar set in a plan (STR-RBR-018) with the Rebar Tag (its number and \"15 Ø12 @ 150\") \
     or another tag type: `point` the tag's centre (with a leader), else on the middle bar.",
    "Rebar Tag",
    crate::rebar_docs::TagParams,
    ElementId,
    crate::rebar_docs::place_tag
);

edit_command!(
    MultiRebarAnnotationPlace,
    "multi_rebar_annotation.place",
    "Place a multi-rebar annotation",
    "Places a dimension across one or more parallel rebar sets in a plan (STR-RBR-018), measuring \
     from their first bar to their last, reading quantity, size and spacing: `kind` aligned \
     (square to the bars) or linear (along x or y), `line` a point on the dimension line. Sets \
     that are not parallel are refused. It follows the sets and goes with the last of them.",
    "Multi-Rebar Annotation",
    crate::rebar_docs::MultiParams,
    ElementId,
    crate::rebar_docs::place_multi
);

edit_command!(
    BendingDetailPlace,
    "bending_detail.place",
    "Place a bending detail",
    "Places a set's bending detail in a plan (STR-RBR-018): its bar flattened in its own plane at \
     `point`, `scale` (drawn over real size, default 0.25) and `rotation` (degrees), with the shape \
     code and the segment values after rounding. It updates with the set.",
    "Bending Detail",
    crate::rebar_docs::BendingParams,
    ElementId,
    crate::rebar_docs::place_bending
);

read_command!(
    RebarAnnotationList,
    "rebar_annotation.list",
    "Rebar annotations of a plan",
    "The multi-rebar annotations and bending details of a plan as drawn now (STR-RBR-018): their \
     points, extent and text, or their segments and lines.",
    crate::rebar_docs::InfoParams,
    Vec<crate::rebar_docs::Drawn>,
    crate::rebar_docs::list
);

edit_command!(
    RebarScheduleCreate,
    "rebar_schedule.create",
    "Make a bar bending schedule",
    "Makes a rebar schedule (STR-RBR-018) grouped by partition and rebar number: shape code, bar \
     type, segments A–E, quantity, bar length, total length and mass (kg, from the bar's nominal \
     mass per metre). Returns the schedule.",
    "Bar Bending Schedule",
    crate::rebar_docs::ScheduleParams,
    ElementId,
    crate::rebar_docs::create_schedule
);

edit_command!(
    RebarSetSegmentLength,
    "rebar.set_segment_length",
    "Set a rebar segment",
    "Sets one segment (A, B, …; outside dimension in metres, rounded to the segment increment) of a \
     set's shape (STR-RBR-006); `null` resets it. Refused past what the host's cover leaves room for.",
    "Segment Length",
    crate::rebar_edit::SegmentParams,
    (),
    crate::rebar_edit::set_segment_length
);

edit_command!(
    RebarMoveBar,
    "rebar.move_bar_in_set",
    "Move a bar in its set",
    "Moves one bar of a set (its layout position, from 0) along the set's array by `delta` metres \
     (STR-RBR-006).",
    "Move Rebar in Set",
    crate::rebar_edit::MoveBarParams,
    (),
    crate::rebar_edit::move_bar
);

edit_command!(
    RebarRemoveBar,
    "rebar.remove_bar",
    "Remove a bar from its set",
    "Removes one bar (its layout position) from a set (STR-RBR-006); the quantity drops.",
    "Remove Bar",
    crate::rebar_edit::BarParams,
    (),
    crate::rebar_edit::remove_bar
);

edit_command!(
    RebarResetBars,
    "rebar.reset_bars",
    "Reset a set's bars",
    "Brings back a set's removed and moved bars (STR-RBR-006).",
    "Reset Bars",
    crate::rebar_edit::ResetParams,
    (),
    crate::rebar_edit::reset_bars
);

read_command!(
    PrecastConfigGet,
    "precast_config.get",
    "A precast configuration value",
    "A value of the precast configuration (STR-PRE-001) by its dotted path, for example \
     `wall.solid.segmentation.max_length`; the whole configuration for an empty path. Lengths in \
     metres, weights in tonnes, the density in t/m³.",
    crate::precast::GetParams,
    serde_json::Value,
    crate::precast::get
);

edit_command!(
    PrecastConfigSet,
    "precast_config.set",
    "Set a precast configuration value",
    "Sets one value of the precast configuration (STR-PRE-001) by its dotted path. Refused, naming \
     the rule, when it breaks one (minimum above maximum, gaps outside 0–100 mm, weights not above \
     0, an unknown filename placeholder, a data folder that is not there). Raises the version and \
     returns it.",
    "Precast Configuration",
    crate::precast::SetParams,
    u32,
    crate::precast::set
);

edit_command!(
    PrecastConfigApply,
    "precast_config.apply",
    "Replace the precast configuration",
    "Replaces the whole precast configuration (STR-PRE-001) as one step, as the Configuration \
     dialog's OK does; refused naming the first broken rule. Returns the new version.",
    "Precast Configuration",
    crate::precast::ApplyParams,
    u32,
    crate::precast::apply
);

read_command!(
    PrecastConfigExport,
    "precast_config.export",
    "Export the precast configuration",
    "Writes the precast configuration (STR-PRE-001) to a JSON file with its schema version, to \
     share between projects.",
    crate::precast::FileParams,
    (),
    crate::precast::export
);

edit_command!(
    PrecastConfigImport,
    "precast_config.import",
    "Import a precast configuration",
    "Replaces the precast configuration (STR-PRE-001) with a file's, after checking its rules; \
     returns the new version and the components it names that the project does not have.",
    "Import Precast Configuration",
    crate::precast::ImportFileParams,
    crate::precast::Imported,
    crate::precast::import
);

read_command!(
    PrecastConfigAffected,
    "precast_config.affected",
    "Assemblies made with older precast rules",
    "The precast configuration's version and the precast assemblies made with an older one \
     (STR-PRE-001), to re-split.",
    crate::precast::AffectedParams,
    crate::precast::Affected,
    crate::precast::affected_cmd
);

edit_command!(
    PrecastSplit,
    "precast.split",
    "Split walls and floors into precast pieces",
    "Splits straight walls and floors into precast pieces (STR-PRE-002) by the configuration's \
     rules: the fewest pieces within the maximum length (width for floors), height and weight \
     (volume × density), joints the configured gap wide and none nearer an opening than the \
     minimum distance, pieces as even as that allows (hollow-core: standard widths and the rest). \
     `slab_kind` solid, hollow_core or lattice_girder for floors; solid or double for walls. The \
     element's parts are divided (made first if it has none) and each piece's parts go in an \
     IfcElementAssembly (PRECAST_ASSEMBLY) with a piece mark (W1-1, W1-2A, S1-3 …). An element \
     already split is refused, naming its assemblies. Returns the assemblies.",
    "Split",
    crate::precast::SplitParams,
    Vec<ElementId>,
    crate::precast::split
);

edit_command!(
    PrecastResplit,
    "precast.resplit",
    "Split precast assemblies' sources again",
    "Removes the pieces and assemblies a split made of the assemblies' sources and splits them \
     again with the current configuration (STR-PRE-002). Returns the new assemblies.",
    "Re-split",
    crate::precast::ResplitParams,
    Vec<ElementId>,
    crate::precast::resplit
);

edit_command!(
    PrecastSetAutoUpdate,
    "precast.set_auto_update",
    "Turn precast automatic updates on or off",
    "Whether pieces' reinforcement and mounting parts are made again when pieces change \
     (STR-PRE-002). Returns the configuration's new version.",
    "Automatic Updates",
    crate::precast::AutoUpdateParams,
    u32,
    crate::precast::set_auto_update
);

edit_command!(
    PrecastReinforce,
    "precast.reinforce",
    "Reinforce precast pieces",
    "Reinforces precast assemblies of one kind (STR-PRE-003) with the configuration's types: \
     `area_type_id` area bars (walls: vertical and horizontal at both faces; slabs: both ways at \
     top and bottom), clipped to the piece less the edge cover and cut round openings with the \
     cover; walls also `edge_type_id` U-bars round each opening side and free edge. A type whose \
     thickness range does not hold a piece is refused, as are pieces of different kinds. Sets are \
     hosted by the element split, carry the piece mark as their partition and belong to the \
     assembly. Running again removes the generated sets that are as made and keeps those edited \
     since and any added by hand. Returns a report per assembly.",
    "Auto Reinforce",
    crate::precast_rebar::ReinforceParams,
    crate::precast_rebar::Report,
    crate::precast_rebar::reinforce
);

read_command!(
    PrecastCamExport,
    "precast.cam_export",
    "Export precast pieces for production",
    "Writes one file per precast piece (STR-PRE-007; every assembly when `assembly_ids` is empty) \
     with a CAM writer (`cam_writer.list`): the built-in neutral JSON or CSV piece model (outline, \
     openings, lifting anchors, bars by set with shape and bar, fabric wires, marks; millimetres in \
     the piece's production system: origin at the lower-left of its front face, X along, Y up or \
     across, Z in), or an external writer. Files go in `folder`, named by `filename_rule` (else the \
     configuration's): `{Var:Length:MinLength:Pad:Align}` fields of Name, ProdNo, Date, Time and \
     Mark, checked before anything is written (the error gives the position); colliding names get \
     a number. Pieces without reinforcement or mounting parts are warned about. The model is not \
     changed. Returns the files, renames and warnings.",
    crate::precast_cam::ExportParams,
    crate::precast_cam::ExportReport,
    crate::precast_cam::export
);

read_command!(
    CamWriterList,
    "cam_writer.list",
    "CAM writers",
    "The CAM writers there are (STR-PRE-007): the built-in neutral JSON and CSV writers, and the \
     external ones whose manifests (id, name, version, SPDX licence, extension, command) are in the \
     precast data folder's `cam_writers`; each with its format and version.",
    crate::precast_cam::ListParams,
    Vec<crate::precast_cam::WriterInfo>,
    crate::precast_cam::list
);

edit_command!(
    PrecastShopDrawings,
    "precast.shop_drawings",
    "Shop drawings for precast pieces",
    "Makes an A3 shop-drawing sheet per precast piece, or per group of identical pieces with \
     `group_identical` (default; same kind, outline, openings, reinforcement, sheets and anchors to \
     the millimetre) (STR-PRE-006). Each sheet carries a shop drawing drawn from the model whenever \
     shown or printed: the front view at the largest standard scale that fits with chain dimensions \
     of the ends, openings and anchors and the height, opening sizes, the centre-of-gravity symbol \
     with its distances, a section through the thickness, a bill of materials (concrete, rebar by \
     number, fabric, mounting parts) and the piece marks. Sheets made before for the same pieces \
     are replaced. `template_id`: only the built-in `default`. Returns the sheets.",
    "Shop Drawings",
    crate::precast_shop::ShopParams,
    Vec<ElementId>,
    crate::precast_shop::shop_drawings
);

edit_command!(
    PrecastMountingParts,
    "precast.place_mounting_parts",
    "Place mounting parts on precast pieces",
    "Places lifting anchors on precast pieces by the kind's mounting rules (STR-PRE-005): the weight \
     band holding the piece's weight (its parts' volume × density) gives the count; a piece heavier \
     than the last band gets none and is reported. Anchors go on a wall's top edge or a slab's top \
     face, symmetric about the piece's centre of gravity, the edge distance from its ends and the \
     opening distance from openings; when no symmetric places keep those, the nearest valid places \
     with a warning. IfcMechanicalFastener (LIFTING_ANCHOR) held by the assembly, which gets the \
     piece's NetWeight. Running again replaces parts as placed and keeps moved and hand-placed ones. \
     Returns a report per assembly.",
    "Mounting Parts",
    crate::precast_parts::PlaceParams,
    Vec<crate::precast_parts::PartsReport>,
    crate::precast_parts::place
);

edit_command!(
    MountingPartPlace,
    "mounting_part.place",
    "Place a mounting part by hand",
    "Places a lifting anchor on a precast piece by hand at `point` (its head; it runs down into the \
     piece), held by the assembly; later rule runs keep it (STR-PRE-005). Returns the part.",
    "Place Mounting Part",
    crate::precast_parts::HandParams,
    ElementId,
    crate::precast_parts::place_by_hand
);

edit_command!(
    PrecastCustomFabric,
    "precast.generate_custom_fabric",
    "Custom fabric sheets for precast pieces",
    "Makes welded fabric sheets shaped to each precast piece (STR-PRE-004) by a custom fabric rule \
     of the precast configuration (`rule_id`, the first by default): wires of the rule's types and \
     spacings, ending at the edge distance from the piece's outer edges and joints and at the \
     clearance round openings; wires shorter than the minimum left out and counted; a piece larger \
     than the largest sheet split square to the main wires (and across when too wide) into lapped \
     sheets; at the outer, inner or both faces. Sheets are IfcReinforcingMesh, numbered like fabric \
     (identical sheets share a number), partitioned by piece mark and held by the assembly. Running \
     again replaces sheets as made and keeps edited ones. Returns a report per assembly.",
    "Custom Fabric Sheets",
    crate::precast_fabric::GenerateParams,
    Vec<crate::precast_fabric::SheetReport>,
    crate::precast_fabric::generate
);

read_command!(
    PrecastReinforcementTypes,
    "precast.reinforcement_types",
    "Reinforcement types for precast pieces",
    "The area and edge reinforcement types (STR-PRE-003) whose thickness range holds every \
     selected precast assembly's piece, and the pieces' thickness range.",
    crate::precast_rebar::TypesParams,
    crate::precast_rebar::OfferedTypes,
    crate::precast_rebar::offered
);

read_command!(
    PrecastInfo,
    "precast.info",
    "Precast assemblies",
    "Precast assemblies (STR-PRE-002): piece mark, kind, source, parts, volume (m³) and weight \
     (t), the configuration version they were made with, and their place along and up.",
    crate::precast::InfoParams,
    Vec<crate::precast::AssemblyInfo>,
    crate::precast::info
);

edit_command!(
    RebarSketch,
    "rebar.sketch",
    "Sketch a rebar set",
    "Sketches a bar's centreline in a plane inside a concrete host (STR-RBR-007): `curves` are lines \
     `{line: {start, end}}` and arcs `{arc: {start, end, through}}` end to end, in the plane's \
     coordinates (metres); `plane` `{origin, x, normal}` defaults to the host's own (a floor's or \
     wall's middle, a beam's or column's long section through its axis). The shape is matched to \
     00, 11, 21 or 51, else 99 (special); corners are bent at the bar type's bend diameter. \
     `style` standard or stirrup_tie; `hook_start`, `hook_end` hook types. The set spreads along the \
     plane's normal to the far face's cover by `layout` (a single bar by default). Returns the set.",
    "Sketch Rebar",
    crate::rebar_sketch::SketchParams,
    ElementId,
    crate::rebar_sketch::sketch
);

edit_command!(
    RebarPlaceFreeForm,
    "rebar.place_free_form",
    "Place free-form rebar",
    "Places a free-form set (STR-RBR-013). `kind` surface: bars on a concrete roof's shell (dome, \
     vault or pitched), at the `face` bottom or top cover, where planes interpolated from \
     `start_plane` to `end_plane` ({origin, normal}) cut it (or `direction` x or y: planes square \
     to it across the roof), trimmed by the edge cover. `kind` aligned: closed links with 135° \
     hooks where planes square to a `path` (points, or `path_ref` axis for beams and columns, \
     along or up for walls) cut the host's body, each side inset by its own face's cover, so links \
     follow a varying section. `layout` spaces the bars between the planes or along the path. \
     Free-form sets are varying: each rounded length takes its own number. Returns the set.",
    "Free Form Rebar",
    crate::rebar_free::PlaceParams,
    ElementId,
    crate::rebar_free::place
);

edit_command!(
    RebarDistributeAlongPath,
    "rebar.distribute_along_path",
    "Distribute a bar along a path",
    "Carries a main set's first bar along a 3D path (STR-RBR-014): `path` points, or `path_ref` a \
     named path of its host (axis, along, up); `range` [from, to] metres along it; `layout` spaces \
     the bars. The main bar must lie square to the path where it starts; every bar's plane is \
     square to the path's tangent where it lies, its frame carried without extra twist. The set \
     follows the main set and goes with it. Returns the set.",
    "Path Distribution",
    crate::rebar_paths::PathParams,
    ElementId,
    crate::rebar_paths::along_path
);

edit_command!(
    RebarDistributeMorphed,
    "rebar.distribute_morphed",
    "Morph longitudinal bars through stirrups",
    "Longitudinal bars through a set of closed stirrups (STR-RBR-014): `count` bars spread round \
     each stirrup (or `spacing` along the first), each moved in to touch it, joined from the first \
     stirrup to the last. They follow the stirrups' shape, size and bar type, and go with them. \
     Returns the set.",
    "Morphed Distribution",
    crate::rebar_paths::MorphedParams,
    ElementId,
    crate::rebar_paths::morphed
);

edit_command!(
    RebarConstrain,
    "rebar.constrain",
    "Constrain a rebar handle",
    "Constrains a sketched set's handle (STR-RBR-007): `handle_id` `segment:N`, `start` or `end`; \
     `target_kind` cover (a host face's cover), surface (a host face) or bar (another set, \
     `bar_index`), or none to remove it; `target_ref` the face (`top`, `bottom`, `left`, `right`, \
     `start`, `end`, `exterior`, `interior`, `edge:N`) or the set; `offset` further in (metres; \
     defaults to 0 from a cover, else where the handle is). The reference must be within 6° of \
     parallel to a segment, or of square to an end. Constrained handles follow the host.",
    "Constrain Rebar",
    crate::rebar_sketch::ConstrainParams,
    (),
    crate::rebar_sketch::constrain
);

edit_command!(
    RebarResetConstraints,
    "rebar.reset_constraints",
    "Remove a set's constraints",
    "Removes a sketched set's constraints (STR-RBR-007); its handles stay where they are.",
    "Reset Constraints",
    crate::rebar_sketch::ResetParams,
    (),
    crate::rebar_sketch::reset_constraints
);

edit_command!(
    RebarConvertToVarying,
    "rebar.convert_to_varying",
    "Make rebar sets varying",
    "Makes sets varying (STR-RBR-005): each bar fitted to the host at its own place, so bars through \
     a tapered wall follow the taper. Each distinct rounded length takes its own rebar number. Only \
     bars through a wall's thickness vary yet.",
    "Convert to Varying",
    crate::rebar::ConvertParams,
    (),
    crate::rebar::convert_to_varying
);

edit_command!(
    RebarConvertToStandard,
    "rebar.convert_to_standard",
    "Make varying rebar sets standard",
    "Makes varying sets standard (STR-RBR-005), every bar the first one's length; refused while the \
     bars have more than one rounded length, naming how many.",
    "Convert to Standard",
    crate::rebar::ConvertParams,
    (),
    crate::rebar::convert_to_standard
);

edit_command!(
    RebarSplitSet,
    "rebar.split_set",
    "Split a rebar set",
    "Splits a set at one of its bars (from 0) (STR-RBR-006): it keeps the bars before, a new set of \
     the same type and shape takes the rest. Returns the new set.",
    "Split Set",
    crate::rebar_edit::SplitParams,
    ElementId,
    crate::rebar_edit::split_set
);

edit_command!(
    RebarPropagate,
    "rebar.propagate",
    "Propagate rebar to other hosts",
    "Copies sets to other hosts of the same kind (STR-RBR-006), each worked out in its own host: \
     `mode` host (each host's frame) or face (bars at a face moved to `face_ref`). Returns the new \
     sets and the hosts where a set does not fit, with why.",
    "Propagate Rebar",
    crate::rebar_edit::PropagateParams,
    crate::rebar_edit::PropagateOut,
    crate::rebar_edit::propagate
);

edit_command!(
    RebarPickNewHost,
    "rebar.pick_new_host",
    "Move rebar sets to a new host",
    "Moves rebar sets to another host that can hold rebar (STR-RBR-006; as `rebar.rehost`).",
    "Pick New Host",
    crate::rebar::RehostParams,
    (),
    crate::rebar::rehost
);

edit_command!(
    RebarSplice,
    "rebar.splice",
    "Splice a rebar set",
    "Splices a set of straight bars (STR-RBR-015) by `length` from their start or where a plan \
     `line` crosses them: the set keeps the first part, a new set takes the second, overlapping by \
     `lap` (default 50 diameters); `stagger` moves every second bar's splice. The two change \
     together. Returns both.",
    "Splice",
    crate::rebar_edit::SpliceParams,
    Vec<ElementId>,
    crate::rebar_edit::splice
);

edit_command!(
    RebarCouplerPlace,
    "rebar_coupler.place",
    "Place a rebar coupler",
    "Places a coupler (IfcMechanicalFastener, COUPLER) on one bar end or between two (STR-RBR-015): \
     `bar_end_refs` each a set, bar (from 0) and end (start, end). Two ends must be the same size, \
     at most 10 diameters apart and 3 off line. Sized to the bar; deleted with its bars.",
    "Coupler",
    crate::rebar_edit::CouplerParams,
    ElementId,
    crate::rebar_edit::place_coupler
);

read_command!(
    RebarCouplerInfo,
    "rebar_coupler.info",
    "Rebar couplers",
    "Each coupler's sets, diameter, length and axis (STR-RBR-015).",
    crate::rebar_edit::CouplerInfoParams,
    Vec<crate::rebar_edit::CouplerInfo>,
    crate::rebar_edit::coupler_info
);
