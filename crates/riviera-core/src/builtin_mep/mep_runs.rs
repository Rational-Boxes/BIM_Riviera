// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! MEP run-routing commands: duct/pipe runs, sizing, slopes, flex, coverings, placeholders, penetrations and renumbering. Thin registration shims over the domain modules; see `crate::builtin_mep` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(DuctCreate),
        registry.add(PipeCreate),
        registry.add(DuctSetSize),
        registry.add(PipeSetSize),
        registry.add(DuctCapOpenEnds),
        registry.add(PipeCapOpenEnds),
        registry.add(MepSegmentTypeCreate),
        registry.add(MepSegmentTypeList),
        registry.add(RoutingPreferencesGet),
        registry.add(RoutingPreferencesSet),
        registry.add(MepRunReapplyType),
        registry.add(MepSize),
        registry.add(MepRunSetSlope),
        registry.add(PipeFittingPlace),
        registry.add(PipeAccessoryPlace),
        registry.add(MepFittingTeeToCross),
        registry.add(PipeCreateParallel),
        registry.add(MepSettingsSetSlopes),
        registry.add(MepSettingsSlopes),
        registry.add(DuctAccessoryPlace),
        registry.add(MepSegmentHeal),
        registry.add(MepCoveringTypeCreate),
        registry.add(MepInsulationAdd),
        registry.add(MepInsulationSet),
        registry.add(MepInsulationRemove),
        registry.add(DuctLiningAdd),
        registry.add(DuctLiningSet),
        registry.add(DuctLiningRemove),
        registry.add(MepCoveringList),
        registry.add(FlexDuctCreate),
        registry.add(DuctConvertToFlex),
        registry.add(MepRunJustify),
        registry.add(DuctPlaceholderCreate),
        registry.add(PipePlaceholderCreate),
        registry.add(PlaceholderConvert),
        registry.add(MepColorLegendPlace),
        registry.add(CircuitRenumber),
        registry.add(CircuitRenumberPreview),
        registry.add(CircuitSetLocked),
        registry.add(MepRunCreateRiser),
        registry.add(MepRunBindRiser),
        registry.add(MepPenetrations),
        registry.add(MepSetPenetrationRule),
        registry.add(MepRunLockSize),
        registry.add(FixtureUnitMethodSet),
        registry.add(FixtureUnitMethodEvaluate),
        registry.add(CableTrayCreate),
        registry.add(ConduitCreate),
        registry.add(CableTraySplit),
        registry.add(ConduitSplit),
        registry.add(CableTrayFittingPlace),
        registry.add(ConduitFittingPlace),
        registry.add(MepFittingUpgrade),
        registry.add(MepFittingDowngrade),
        registry.add(ConduitCreateParallel),
        registry.add(CableTraySetSize),
        registry.add(ConduitSetSize),
    ];
    for r in results {
        r.expect("MEP commands are valid");
    }
}


edit_command!(
    DuctCreate,
    "duct.create",
    "Draw a duct run",
    "Draws a duct run (MEP-DUCT-001) along `points` ([x, y] at `middle_elevation` above `level`, 2.7 m by default, or [x, y, z] with z above the level) of a `shape` (rectangular, round, oval; the type's) and size (`width` × `height`, or `diameter`), of `type_id` (the built-in Rectangular, Round or Oval Duct when omitted), carrying `system_type_id`. An elbow goes at each corner by the type's routing preferences (a change of height is a riser between two elbows), and a tee or tap where the run ends or starts on an existing duct's side (square to it); where no routing row fits, nothing is inserted and a warning names the role and size. Its ends connect to the connectors they meet, and it joins the system of what it connects to. Returns the segments, fittings, what it connected to and the system.",
    "Duct",
    crate::mep_runs::CreateParams,
    crate::mep_runs::RunReport,
    crate::mep_runs::create_duct
);

edit_command!(
    PipeCreate,
    "pipe.create",
    "Draw a pipe run",
    "Draws a pipe run (MEP-PIPE-001) as `duct.create` does a duct run, round only (`diameter`), at 2.4 m by default, of `type_id` (the built-in Standard Pipe when omitted); `slope` makes level legs fall (rise over run, 0.01 for 1 %) from the first point.",
    "Pipe",
    crate::mep_runs::CreateParams,
    crate::mep_runs::RunReport,
    crate::mep_runs::create_pipe
);

edit_command!(
    DuctSetSize,
    "duct.set_size",
    "Resize ducts",
    "Gives duct segments a new size (`width`, `height`, `diameter`); the legs of the fittings joined to them follow. Refused on size-locked segments (\"Element is size-locked\").",
    "Duct Size",
    crate::mep_runs::SetSizeParams,
    (),
    crate::mep_runs::set_size
);

edit_command!(
    PipeSetSize,
    "pipe.set_size",
    "Resize pipes",
    "Gives pipe segments a new `diameter`; the legs of the fittings joined to them follow. Refused on size-locked segments (\"Element is size-locked\").",
    "Pipe Size",
    crate::mep_runs::SetSizeParams,
    (),
    crate::mep_runs::set_size
);

edit_command!(
    DuctCapOpenEnds,
    "duct.cap_open_ends",
    "Cap open duct ends",
    "Caps the open ends of the given ducts and duct fittings (all when empty) with the routing preferences' cap; returns the caps.",
    "Cap Open Ends",
    crate::mep_runs::CapParams,
    Vec<ElementId>,
    crate::mep_runs::cap_open_ends
);

edit_command!(
    PipeCapOpenEnds,
    "pipe.cap_open_ends",
    "Cap open pipe ends",
    "Caps the open ends of the given pipes and pipe fittings (all when empty) with the routing preferences' cap; returns the caps.",
    "Cap Open Ends",
    crate::mep_runs::CapParams,
    Vec<ElementId>,
    crate::mep_runs::cap_open_ends
);

edit_command!(
    MepSegmentTypeCreate,
    "mep_segment_type.create",
    "Make a duct, pipe, cable tray or conduit type",
    "Makes a segment type (`domain` duct, pipe, cable_tray or conduit; `shape` round, rectangular, oval; pipes and conduit round, tray rectangular) named `name` with `routing` preferences (MEP-DUCT-002: rows {part, min, max} per role elbow, junction (tee, tap), cross, transition, cap, union (coupling), and `preferred_junction` tee or tap; one row of each by default, a coupling union for conduit), `material` and `roughness`. Tray and conduit: `with_fittings` (default true; without, bends are curved segments and fittings cannot be placed), `bend_radius_multiplier` (bend radius over width or diameter; 1 for tray, 6 for conduit by default), tray `tray_kind` (ladder, channel, solid_bottom, trough) and conduit `standard` (a conduit standard's id: iec_61386, emt, or one made with conduit_standard.create). Duct: `flexible` makes a flex duct type (MEP-DUCT-005, drawn with flex_duct.create; its `bend_radius_multiplier` is the minimum bend radius over the diameter, default 1) with a `loss_multiplier` for compressed flex (1 to 10, default 1). Returns the type.",
    "Segment Type",
    crate::mep_runs::CreateTypeParams,
    ElementId,
    crate::mep_runs::create_type
);

read_command!(
    MepSegmentTypeList,
    "mep_segment_type.list",
    "The duct and pipe types",
    "Every duct and pipe type (or those of `domain`) with its shape, routing preferences, material and roughness.",
    crate::mep_runs::ListTypesParams,
    Vec<crate::mep_runs::TypeInfo>,
    crate::mep_runs::list_types
);

read_command!(
    RoutingPreferencesGet,
    "routing_preferences.get",
    "A type's routing preferences",
    "The routing preferences of a duct or pipe type (MEP-DUCT-002).",
    crate::mep_runs::RoutingGetParams,
    crate::mep_runs::Routing,
    crate::mep_runs::routing_get
);

edit_command!(
    RoutingPreferencesSet,
    "routing_preferences.set",
    "Set a type's routing preferences",
    "Replaces a duct or pipe type's routing preferences (MEP-DUCT-002); runs drawn from now on use them, and `mep_run.reapply_type` refits existing fittings.",
    "Routing Preferences",
    crate::mep_runs::RoutingSetParams,
    (),
    crate::mep_runs::routing_set
);

edit_command!(
    MepRunReapplyType,
    "mep_run.reapply_type",
    "Refit fittings by routing preferences",
    "Re-chooses fittings (or those joined to the given segments; all when empty) by their segments' types' routing preferences (MEP-DUCT-002): a fitting whose part changes is remade; one whose role has no row that fits is removed with a warning, its ends left open. Returns what was replaced and removed.",
    "Reapply Type",
    crate::mep_runs::ReapplyParams,
    crate::mep_runs::ReapplyReport,
    crate::mep_runs::reapply_type
);

edit_command!(
    CableTrayCreate,
    "cable_tray.create",
    "Draw a cable tray run",
    "Draws a cable tray run (MEP-ELEC-016) along `points` ([x, y] at `middle_elevation` above `level`, 3.0 m by default, or [x, y, z]), `width` × `height`, of `type_id` (the built-in Ladder Cable Tray when omitted). Bends go at corners with a radius of the width × the type's multiplier (or `bend_radius`; below half the width is refused): fittings, or for a type without fittings curved segments; a change of height is a riser between two bends; a tee where the run ends on a tray's side. Returns the segments, fittings and what it connected to.",
    "Cable Tray",
    crate::mep_runs::CreateParams,
    crate::mep_runs::RunReport,
    crate::mep_runs::create_tray
);

edit_command!(
    ConduitCreate,
    "conduit.create",
    "Draw a conduit run",
    "Draws a conduit run (MEP-ELEC-017) along `points` ([x, y] at `middle_elevation`, 2.8 m by default, or [x, y, z]) of `diameter` (one of the type's standard's sizes; others are refused), of `type_id` (the built-in Conduit, IEC 61386, when omitted). Bends take the standard's radius for the diameter, else the diameter × the type's multiplier (or `bend_radius`): fittings, or for a type without fittings curved segments. Returns the segments, fittings and what it connected to.",
    "Conduit",
    crate::mep_runs::CreateParams,
    crate::mep_runs::RunReport,
    crate::mep_runs::create_conduit
);

edit_command!(
    CableTraySplit,
    "cable_tray.split",
    "Split a cable tray",
    "Cuts a straight tray segment (`id`) at `point` ([x, y] in plan, or [x, y, z]; the middle when omitted) into two connected segments, with a coupling where the type's routing has a union row. Returns the segments and coupling.",
    "Split",
    crate::mep_runs::SplitParams,
    crate::mep_runs::SplitReport,
    crate::mep_runs::split
);

edit_command!(
    ConduitSplit,
    "conduit.split",
    "Split a conduit",
    "Cuts a straight conduit (`id`) at `point` into two connected lengths, with a coupling where the type's routing has one (the built-in conduit type does). Returns the segments and coupling.",
    "Split",
    crate::mep_runs::SplitParams,
    crate::mep_runs::SplitReport,
    crate::mep_runs::split
);

edit_command!(
    CableTrayFittingPlace,
    "cable_tray_fitting.place",
    "Place a cable tray fitting",
    "Places a tray fitting (MEP-ELEC-016) of `part` (elbow, tee, cross, coupling, cap) at `point` ([x, y] in plan or [x, y, z]) or on `host_id`: on an open end it takes the end's size and connects (an elbow turns `angle` degrees, 90 by default, towards `direction`, level left by default, with the type's bend radius or `bend_radius`); along a tray a tee, cross or coupling splits it and keeps both parts connected (a tee's branch towards `direction`). Refused on types without fittings, naming the type. Returns the fitting and the new part of a split tray.",
    "Cable Tray Fitting",
    crate::mep_runs::PlaceFittingParams,
    crate::mep_runs::PlaceReport,
    crate::mep_runs::place_tray_fitting
);

edit_command!(
    ConduitFittingPlace,
    "conduit_fitting.place",
    "Place a conduit fitting or box",
    "Places a conduit fitting (MEP-ELEC-017) of `part` (elbow, tee, cross, coupling, cap, box) as `cable_tray_fitting.place` does; a `box` (an IfcJunctionBox) has 2 to 6 `connectors`, and along a conduit splits it. Refused on types without fittings. Returns the fitting and the new part of a split conduit.",
    "Conduit Fitting",
    crate::mep_runs::PlaceFittingParams,
    crate::mep_runs::PlaceReport,
    crate::mep_runs::place_conduit_fitting
);

edit_command!(
    MepFittingUpgrade,
    "mep_fitting.upgrade",
    "Upgrade a fitting (\"+\")",
    "Turns an elbow into a tee, its run continuing straight with an open leg, or a tee into a cross (MEP-DUCT-003, MEP-ELEC-016). Connections are kept. Returns the new part.",
    "Upgrade Fitting",
    crate::mep_runs::FittingParams,
    crate::mep_runs::Part,
    crate::mep_runs::upgrade
);

edit_command!(
    MepFittingDowngrade,
    "mep_fitting.downgrade",
    "Downgrade a fitting (\"−\")",
    "Removes an open leg (`leg`, or the last open one): a cross becomes a tee, a tee whose other legs turn becomes an elbow; refused when the leg is connected, when the remaining legs are in line, and for boxes. Returns the new part.",
    "Downgrade Fitting",
    crate::mep_runs::FittingParams,
    crate::mep_runs::Part,
    crate::mep_runs::downgrade
);

edit_command!(
    ConduitCreateParallel,
    "conduit.create_parallel",
    "Make parallel conduits",
    "Copies a level conduit run (`run_ids`, any of its elements) `h_count` across (the original included) at `h_offset` to the left of its direction (negative: right) and `v_count` up at `v_offset` (MEP-ELEC-017), with `bend` same (every bend the type's radius) or concentric (the bends share their centres, so radii grow by the offset outward; only for conduit types without fittings). Runs with branches or vertical legs are refused. Returns the elements made.",
    "Parallel Conduits",
    crate::mep_runs::ParallelParams,
    Vec<ElementId>,
    crate::mep_runs::create_parallel
);

edit_command!(
    CableTraySetSize,
    "cable_tray.set_size",
    "Resize cable tray",
    "Gives tray segments a new `width` and `height`; the legs of the fittings joined to them follow.",
    "Cable Tray Size",
    crate::mep_runs::SetSizeParams,
    (),
    crate::mep_runs::set_size
);

edit_command!(
    ConduitSetSize,
    "conduit.set_size",
    "Resize conduit",
    "Gives conduit a new `diameter` (one of its type's standard's sizes); the legs of the fittings joined to it follow.",
    "Conduit Size",
    crate::mep_runs::SetSizeParams,
    (),
    crate::mep_runs::set_size
);

edit_command!(
    MepSize,
    "mep.size",
    "Size ducts or pipes",
    "Sizes the segments of a system (`system_id`) or those given (`element_ids`) from their design flow, summed from the terminals beyond each one, walking from the system's equipment (MEP-CALC-001, MEP-PIPE-005): `method` equal_friction (default; `targets.friction` 1 Pa/m for ducts, 300 Pa/m for pipes), friction, velocity (`targets.velocity`, 8 m/s for ducts, 1.5 m/s for pipes) or friction_velocity with `combine` and/or; the smallest size of the segment type's sizing table meeting them, within `restrict` {height, width, inner_diameter} (restrictions win, with a warning; rectangles keep an aspect ratio up to 4); `branch_rule` calculated_only, match_connector or larger_of for branches to terminals; `equation` colebrook or haaland. Domestic water converts the fixture units beyond each segment with the fixture-unit table (`flush_valves` for the flush-valve curve). Air at 20 °C; water by the system type's temperature. Size-locked segments are skipped; sanitary and vent systems are refused. Returns the report.",
    "Size",
    crate::mep_sizing::SizeParams,
    crate::mep_sizing::SizeReport,
    crate::mep_sizing::size
);

edit_command!(
    DuctAccessoryPlace,
    "duct_accessory.place",
    "Insert a damper, filter, coil or sound attenuator",
    "Inserts an inline duct accessory (MEP-DUCT-004) `kind` fire_damper, smoke_damper, control_damper, balancing_damper, backdraft_damper, filter, heating_coil, cooling_coil or sound_attenuator, of the duct's size and shape and in its system: along a straight duct (`duct_id`, at `point` or its middle), which is split and connected through it, or on an open duct end at `point`. `length` face to face (default 300 mm for fire and smoke dampers, filters and coils, 200 mm for other dampers, 900 mm for sound attenuators). Refused with \"Not enough straight duct for this accessory\" when the straight duct is shorter than the accessory and two 10 mm stubs. An insulated duct's insulation continues over it. IFC: IfcDamper (FIREDAMPER, SMOKEDAMPER, CONTROLDAMPER, BALANCINGDAMPER, BACKDRAFTDAMPER), IfcFilter AIRPARTICLEFILTER, IfcCoil WATERHEATINGCOIL / WATERCOOLINGCOIL, IfcDuctSilencer ROUND / RECTANGULAR / FLATOVAL.",
    "Duct Accessory",
    crate::mep_runs::DuctAccessoryParams,
    crate::mep_runs::DuctAccessoryReport,
    crate::mep_runs::place_duct_accessory
);

edit_command!(
    FlexDuctCreate,
    "flex_duct.create",
    "Draw a flexible duct",
    "Draws a flex duct (MEP-DUCT-005): an IfcDuctSegment FLEXIBLESEGMENT along a spline through `points` (`[x, y, z]` above `level`, or `[x, y]` at `middle_elevation`, default 2.7 m), of a flexible type (`type_id`; the built-in Round or Rectangular Flex Duct when omitted: 3 mm roughness, minimum bend radius 1 × diameter). It starts on `start_port`, on an open duct connector at the first point, on a rigid duct's centreline (a tap from that duct's routing preferences is inserted; refused naming the size when none fits) or at a free point, and ends on `end_port`, a connector at the last point (joined, its direction followed) or a free point. `snap` finds connectors (and the start a centreline) in plan within 300 mm. Size: `diameter`, or `width` and `height`; else the connector's. System: `system_type_id`, else what it starts or ends on. A bend tighter than the type's minimum radius is drawn with a warning. Its length (for schedules, Qto_DuctSegmentBaseQuantities.Length and the pressure drop, times the type's loss multiplier) is the spline's.",
    "Flex Duct",
    crate::mep_flex::CreateParams,
    crate::mep_runs::RunReport,
    crate::mep_flex::create
);

edit_command!(
    DuctConvertToFlex,
    "duct.convert_to_flex",
    "Convert final duct segments to flex",
    "For each terminal in `terminal_ids` (MEP-DUCT-005 Convert to Flex), replaces the final rigid duct segment (with the elbow at the terminal, if any) by a flex duct of its size, system and level, from the segment's far end to the terminal's connector, when it is no longer than `max_length` (metres). Terminals whose final run is longer, or that do not end in a plain straight duct, are left and listed in `skipped` with the reason. `type_id`: a flexible type (default the built-in of the duct's shape). Returns `ids` (the flex ducts) and `skipped`.",
    "Convert to Flex Duct",
    crate::mep_flex::ConvertParams,
    crate::mep_flex::ConvertReport,
    crate::mep_flex::convert
);

edit_command!(
    MepRunJustify,
    "mep_run.justify",
    "Justify a run on a face or edge",
    "Aligns a duct, pipe, cable tray or conduit run whose segments change size (MEP-DUCT-006): `element_ids` are its segments and fittings, one chain without branches (else refused: \"Justify needs a single run without branches\"); the `control_end` segment (`start`, the end it was drawn from, or `end`) stays put and every other segment moves square to its axis so its `alignment` point (TL, TC, TR, ML, MC, MR, BL, BC, BR: top, middle or bottom × left, centre or right, as seen travelling from the control; round sections use their diameter) continues the control's line through transitions, couplings and accessories; across elbows segments move with what they follow. Fittings follow, transitions becoming eccentric. Size-locked and sloped segments are only moved. Each segment keeps the justification, so a later size change keeps its aligned face in place. A run end joined to something outside the run that would move is refused, naming it. Returns the control segment and the elements moved.",
    "Justify",
    crate::mep_justify::JustifyParams,
    crate::mep_justify::JustifyReport,
    crate::mep_justify::justify
);

edit_command!(
    MepSegmentHeal,
    "mep_segment.heal",
    "Rejoin two segments",
    "Joins two straight duct or pipe segments in line and of one size, whose facing ends are open (as deleting an inline accessory leaves them), into the first (MEP-DUCT-004 Heal); the second is deleted and the far ends keep their connections. Returns the joined segment.",
    "Heal",
    crate::mep_runs::HealParams,
    crate::ElementId,
    crate::mep_runs::heal
);

edit_command!(
    MepCoveringTypeCreate,
    "mep_covering_type.create",
    "Create an insulation or lining type",
    "Creates an insulation or duct lining type (MEP-DUCT-004): `covering` insulation or lining, a `material`, and for lining the air side's `roughness` (metres; 1.5 mm by default) used by the pressure-drop calculation. IFC: IfcCoveringType INSULATION. Returns its id.",
    "Create Covering Type",
    crate::mep_coverings::CreateTypeParams,
    crate::ElementId,
    crate::mep_coverings::create_type
);

edit_command!(
    MepInsulationAdd,
    "mep_insulation.add",
    "Add insulation",
    "Adds insulation of `type_id` (the built-in Duct Insulation when omitted) and `thickness` (25 mm by default; above 0) outside each duct, pipe, fitting or accessory (MEP-DUCT-004); one already there takes the new type and thickness. Other elements are skipped with the warning `mep_insulation.skipped`. Insulation follows its host's size and position and is deleted with it; it is included in clash checks and does not change pressure drops. IFC: IfcCovering INSULATION covering the host (IfcRelCoversBldgElements), thickness as Qto_CoveringBaseQuantities.Width. Returns the coverings.",
    "Add Insulation",
    crate::mep_coverings::AddParams,
    Vec<crate::ElementId>,
    crate::mep_coverings::add_insulation
);

edit_command!(
    MepInsulationSet,
    "mep_insulation.set",
    "Edit insulation",
    "Changes the type or thickness of the insulation on the elements (or of the given insulation) (MEP-DUCT-004 Edit Insulation). Returns the coverings changed.",
    "Edit Insulation",
    crate::mep_coverings::SetParams,
    Vec<crate::ElementId>,
    crate::mep_coverings::set_insulation
);

edit_command!(
    MepInsulationRemove,
    "mep_insulation.remove",
    "Remove insulation",
    "Deletes the insulation on the elements (or the given insulation) (MEP-DUCT-004). Returns the coverings deleted.",
    "Remove Insulation",
    crate::mep_coverings::RemoveParams,
    Vec<crate::ElementId>,
    crate::mep_coverings::remove_insulation
);

edit_command!(
    DuctLiningAdd,
    "duct_lining.add",
    "Add duct lining",
    "Adds lining of `type_id` (the built-in Duct Lining when omitted) and `thickness` (25 mm by default; above 0 and less than half the duct's smallest side) inside each duct and duct fitting (MEP-DUCT-004); others are skipped with the warning `duct_lining.skipped`. Lining reduces the free section the pressure-drop calculation uses (each side less twice the thickness) and gives it the lining type's roughness. IFC: IfcCovering INSULATION named Duct Lining covering the duct. Returns the coverings.",
    "Add Lining",
    crate::mep_coverings::AddParams,
    Vec<crate::ElementId>,
    crate::mep_coverings::add_lining
);

edit_command!(
    DuctLiningSet,
    "duct_lining.set",
    "Edit duct lining",
    "Changes the type or thickness of the lining in the ducts (or of the given lining) (MEP-DUCT-004). Returns the coverings changed.",
    "Edit Lining",
    crate::mep_coverings::SetParams,
    Vec<crate::ElementId>,
    crate::mep_coverings::set_lining
);

edit_command!(
    DuctLiningRemove,
    "duct_lining.remove",
    "Remove duct lining",
    "Deletes the lining in the ducts (or the given lining) (MEP-DUCT-004). Returns the coverings deleted.",
    "Remove Lining",
    crate::mep_coverings::RemoveParams,
    Vec<crate::ElementId>,
    crate::mep_coverings::remove_lining
);

read_command!(
    MepCoveringList,
    "mep_covering.list",
    "List insulation and lining",
    "Every insulation and duct lining (of the given hosts, when `element_ids` is given): its kind, host, type and thickness (MEP-DUCT-004).",
    crate::mep_coverings::ListParams,
    Vec<crate::mep_coverings::CoveringInfo>,
    crate::mep_coverings::list
);

edit_command!(
    MepRunSetSlope,
    "mep_run.set_slope",
    "Slope a section of pipe",
    "Sets the slope (rise over run; 0.02 for 2 %) of a connected section of pipe segments and fittings (`element_ids`) from `control_point` ({element_id, port}: one of its two open ends, the lowest by default), which stays; the pipe rises away from it (MEP-PIPE-002). Fittings follow, their run legs tilted; vertical segments keep their geometry; taps ride on their segments. Segments joined from outside (branches, the run beyond) have their joined end moved and their slope recalculated, fittings joined from outside move with them; anything else that cannot follow refuses the change, naming it. Refused \"Selection is not a single connected section\" when the elements are not one run. A slope not in the allowed list is applied with a warning. Writes Pset_PipeSegmentOccurrence.Gradient.",
    "Slope",
    crate::mep_slopes::SlopeParams,
    crate::mep_slopes::SlopeReport,
    crate::mep_slopes::set_slope
);

edit_command!(
    PipeFittingPlace,
    "pipe_fitting.place",
    "Place a pipe fitting",
    "Places a pipe fitting (MEP-PIPE-004) `part` elbow (`angle`, 90° by default, turning toward `direction`), tee, cross, coupling or cap on an open pipe end (`host_id` or found at `point`), taking its size and connecting; a tee, cross or coupling along a pipe splits it. Elbows along a pipe are refused: \"Elbows must be placed at an open end\".",
    "Pipe Fitting",
    crate::mep_runs::PlaceFittingParams,
    crate::mep_runs::PlaceReport,
    crate::mep_runs::place_pipe_fitting
);

edit_command!(
    PipeAccessoryPlace,
    "pipe_accessory.place",
    "Insert a valve, strainer or meter",
    "Inserts an inline pipe accessory (MEP-PIPE-004) `kind` gate_valve, ball_valve, butterfly_valve, globe_valve, check_valve, pressure_reducing_valve, relief_valve, strainer or water_meter in a pipe (`pipe_id`, at `point` or its middle), which is split; it takes the pipe's size and system; `rotation` turns a valve's handle about the pipe; `connection` flanged (from 50 mm by default) or threaded: a flanged one gets the routing preferences' union-role flange on each side. IFC: IfcValve (ISOLATING for gate, ball and butterfly, REGULATING globe, CHECK, PRESSUREREDUCING, PRESSURERELIEF), IfcFilter STRAINER, IfcFlowMeter WATERMETER; flanges IfcPipeFitting CONNECTOR.",
    "Pipe Accessory",
    crate::mep_runs::AccessoryParams,
    crate::mep_runs::AccessoryReport,
    crate::mep_runs::place_accessory
);

edit_command!(
    MepFittingTeeToCross,
    "mep_fitting.tee_to_cross",
    "Change a tee to a cross",
    "Changes a tee into a cross: a fourth leg opposite the branch, of the run's size, left open (MEP-PIPE-004).",
    "Tee to Cross",
    crate::mep_runs::TeeToCrossParams,
    (),
    crate::mep_runs::tee_to_cross
);

edit_command!(
    PipeCreateParallel,
    "pipe.create_parallel",
    "Parallel pipes",
    "Copies a pipe run (`run_ids`: any of its elements finds the whole run, level or sloped, without tees, crosses or taps) into a bank (MEP-PIPE-003): `h_count` across and `v_count` up, the original included (1–20 each), `h_offset` (to the left of the run's direction; negative: right) and `v_offset` (upward) centre to centre, at least the pipe's outside size (\"Offset smaller than pipe outside size\"). Each copy stays parallel through the bends with elbows by the type's routing preferences (concentric), the same type, size, system type and slope; copies join a system only through its equipment (reported), open ends stay open. Refused naming the tee, cross or tap that branches the run. Returns the new elements.",
    "Parallel Pipes",
    crate::mep_runs::ParallelParams,
    Vec<crate::ElementId>,
    crate::mep_runs::create_parallel_pipes
);

edit_command!(
    MepSettingsSetSlopes,
    "mep_settings.set_slopes",
    "Set the allowed pipe slopes",
    "Sets the allowed pipe slopes (rise over run, above 0 and at most 1) that the Slope Editor offers (Mechanical Settings › Slopes, MEP-PIPE-002).",
    "Pipe Slopes",
    crate::mep_slopes::SlopesParams,
    (),
    crate::mep_slopes::set_slopes
);

read_command!(
    MepSettingsSlopes,
    "mep_settings.slopes",
    "The allowed pipe slopes",
    "The allowed pipe slopes (rise over run): the project's, else Riviera's defaults (0.5 %, 1 %, 1/8 in per ft, 2 %, 1/4 in per ft, 4 %).",
    crate::mep_slopes::ListSlopesParams,
    Vec<f64>,
    crate::mep_slopes::list_slopes
);

edit_command!(
    MepRunCreateRiser,
    "mep_run.create_riser",
    "Create a riser",
    "From an open duct, pipe, cable tray or conduit connector (`element_id`, `connector_index`: a segment's 0 start or 1 end), an elbow from the routing preferences and one vertical segment of the same type, size and system up (or down, a drop) to `top_level` + `top_offset`, its far end open (MEP-DUCT-011). With `bind` (default) the end keeps to the level when the level's elevation changes, and the runs joined beyond it move with it. Refused, creating nothing: a connector that is not open, a surface connector, no elbow row for the size (\"No Elbow in routing preferences for 300 mm\"), the target at the start (\"Riser length is zero\") or too close for the elbow. Returns the segment and fitting.",
    "Create Riser",
    crate::mep_runs::RiserParams,
    crate::mep_runs::RunReport,
    crate::mep_runs::create_riser
);

edit_command!(
    MepRunBindRiser,
    "mep_run.bind_riser",
    "Bind a riser to a level",
    "Binds a vertical segment's end to `top_level` + `top_offset`, moving it (and the runs beyond it) there; without `top_level`, unbinds it, keeping its geometry (MEP-DUCT-011).",
    "Bind Riser",
    crate::mep_runs::BindRiserParams,
    (),
    crate::mep_runs::bind_riser
);

edit_command!(
    MepRunLockSize,
    "mep_run.lock_size",
    "Lock segments' sizes",
    "Size-locks (`locked` true) or unlocks segments: sizing leaves locked ones as they are and lists them as skipped (MEP-CALC-001). Returns how many changed.",
    "Lock Size",
    crate::mep_sizing::LockParams,
    usize,
    crate::mep_sizing::lock_size
);

edit_command!(
    FixtureUnitMethodSet,
    "fixture_unit_method.set",
    "Import a fixture-unit table",
    "Imports a fixture-unit table (MEP-PIPE-005): `name`, `source` (code and edition), `csv` with rows `fixture_units, flow_tank, flow_valve` ascending (a header line is skipped; a row out of order is refused naming its line), in `unit` l/s or gpm; for `system_types` (domestic water type ids), else as the default. Domestic water sizing converts the fixture units beyond each segment with it. Riviera ships none. Returns its id.",
    "Fixture-Unit Table",
    crate::mep_sizing::FixtureTableParams,
    String,
    crate::mep_sizing::set_fixture_table
);

read_command!(
    FixtureUnitMethodEvaluate,
    "fixture_unit_method.evaluate",
    "Convert fixture units to flow",
    "The flow (l/s) of a `fixture_units` total by a table (`table_id`, the default when omitted), on the flush-tank or (`flush_valves`) flush-valve curve, interpolated.",
    crate::mep_sizing::EvaluateFixtureParams,
    f64,
    crate::mep_sizing::evaluate_fixture
);

read_command!(
    MepPenetrations,
    "mep.penetrations",
    "Where runs pass through walls, floors and beams",
    "The crossings of ducts, pipes, cable tray and conduit (`run_ids`, or every run) with walls, floors, ceilings and beams (MEP-PEN-001): the run, host and its kind, the mode (create: an opening is made, following the run; flag: reported only, the default for framing), the point, clearance, size and the opening's outline (along and up a wall, or in plan for a slab).",
    crate::mep_penetrations::PenetrationsParams,
    Vec<crate::mep_penetrations::Crossing>,
    crate::mep_penetrations::penetrations
);

edit_command!(
    MepSetPenetrationRule,
    "mep.set_penetration_rule",
    "Set a penetration rule",
    "Sets how runs through a `host_category` (wall, floor, ceiling, framing) are treated, for one `system` classification or every one (MEP-PEN-001): `mode` create (an opening, the default for walls, floors and ceilings), flag (reported only; the only choice for framing) or never, and the `clearance` around the run (25 mm by default).",
    "Penetration Rule",
    crate::mep_penetrations::RuleParams,
    (),
    crate::mep_penetrations::set_rule
);

edit_command!(
    DuctPlaceholderCreate,
    "duct_placeholder.create",
    "Draw duct placeholders",
    "Draws duct placeholders (MEP-DUCT-007): single-line IfcDuctSegments without fittings or body (IFC `Axis` only), one per leg of `points` (`[x, y]` at `middle_elevation` above `level`, 2.7 m by default, or `[x, y, z]`), of `type_id` (its routing preferences are used on conversion), `shape` and size (`width` × `height`, or `diameter`), carrying `system_type_id`. Ends that meet join each other at any angle and size, and connectors of equipment there; an end on another placeholder's side splits it there. Placeholders count in system flow and Check Systems, not in sizing, pressure drop or interference. Convert them with `placeholder.convert`.",
    "Duct Placeholder",
    crate::mep_runs::CreateParams,
    crate::mep_placeholders::PlaceholderReport,
    crate::mep_placeholders::create_duct
);

edit_command!(
    PipePlaceholderCreate,
    "pipe_placeholder.create",
    "Draw pipe placeholders",
    "Draws pipe placeholders (MEP-DUCT-007) as `duct_placeholder.create` does duct placeholders, round only (`diameter`), at 2.4 m by default; `slope` makes level legs fall (rise over run) from the first point, and conversion keeps it.",
    "Pipe Placeholder",
    crate::mep_runs::CreateParams,
    crate::mep_placeholders::PlaceholderReport,
    crate::mep_placeholders::create_pipe
);

edit_command!(
    PlaceholderConvert,
    "placeholder.convert",
    "Convert placeholders to ducts or pipes",
    "Converts the placeholders among `ids` (MEP-DUCT-007) into real ducts or pipes with fittings from each type's routing preferences: legs in line join directly (a transition where the size changes), legs at an angle by an elbow, three legs by a tee (two in line, the branch square), four by a cross. Each placeholder keeps its GlobalId, size, slope and system; the segments are shortened by the fittings' legs. Where a point cannot be fitted (more than four legs, a branch off square, a size change at a bend, no routing row, a placeholder not being converted, a connector not faced at its size) its ends stay open and are listed in `open` with the reason, and a warning names each. Returns `element_ids` (segments then fittings). Undo restores the placeholders.",
    "Convert Placeholder",
    crate::mep_placeholders::ConvertParams,
    crate::mep_placeholders::ConvertReport,
    crate::mep_placeholders::convert
);

edit_command!(
    CircuitRenumber,
    "circuit.renumber",
    "Renumber a panel's circuits",
    "Renumber Circuits (MEP-ELEC-021): the circuits of the panel `panel_id` (feeders too, not one on feed-through lugs) move to the lowest slots from `start` (default 1), keeping their order and poles; locked circuits stay in their slots and the others flow round them. Refused, naming the circuit, when one would pass the last slot. Names follow the panel's naming scheme; hand-typed load names are kept. Reports each circuit before and after with its phases, and the phase loads and imbalance before and after, warning when the imbalance grows by more than 10 points. Nothing to move adds no undo step.",
    "Renumber Circuits",
    crate::mep_renumber::RenumberParams,
    crate::mep_renumber::Renumbering,
    crate::mep_renumber::renumber
);

read_command!(
    CircuitRenumberPreview,
    "circuit.renumber_preview",
    "Preview renumbering a panel",
    "What `circuit.renumber` would do to the panel `panel_id` from `start`, without changing it: each circuit's old and new name and slots, load name, phases and whether it moves, and the phase loads and imbalance before and after.",
    crate::mep_renumber::RenumberParams,
    crate::mep_renumber::Renumbering,
    crate::mep_renumber::preview
);

edit_command!(
    CircuitSetLocked,
    "circuit.set_locked",
    "Lock circuits in their slots",
    "Locks (`locked` true) or unlocks circuits (`circuit_ids`) in their slots: renumbering leaves locked circuits where they are (MEP-ELEC-015).",
    "Lock Circuits",
    crate::mep_renumber::LockParams,
    (),
    crate::mep_renumber::set_locked
);

edit_command!(
    MepColorLegendPlace,
    "mep_color_legend.place",
    "Place a duct or pipe legend",
    "Places a duct or pipe colour fill legend (MEP-DUCT-010) in the plan view `view_id` at `point` (its top-left corner): the view then colours that kind's segments, and fittings unless the scheme leaves them out, by the scheme `scheme_id` (a colorscheme of cat.ducts or cat.pipes, made with colorscheme.create: Flow, Velocity, Friction, Pressure Drop, Size, System Type, System Name; for pipes also Fluid Temperature and Slope). One duct and one pipe legend per view; deleting the legend removes the fill from that view only. Elements with no value take the scheme's No value colour. Returns the legend.",
    "Color Fill Legend",
    crate::mep_color_fill::PlaceParams,
    crate::id::ElementId,
    crate::mep_color_fill::place
);
