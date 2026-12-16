// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! HVAC and plumbing commands: mechanical settings and spaces, hydronics, sprinklers, gutters, controls, loads and the MEP analytical model. Thin registration shims over the domain modules; see `crate::builtin_mep` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;


pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(LoadClassificationCreate),
        registry.add(LoadClassificationSet),
        registry.add(LoadClassificationDelete),
        registry.add(DemandFactorCreate),
        registry.add(DemandFactorSet),
        registry.add(DemandFactorDelete),
        registry.add(DemandFactorEvaluate),
        registry.add(LoadClassificationList),
        registry.add(MechControlDevicePlace),
        registry.add(PlumbingFixturePlace),
        registry.add(SprinklerPlace),
        registry.add(SprinklerTypeSet),
        registry.add(SprinklerGrid),
        registry.add(SprinklerSetGrid),
        registry.add(SprinklerGridCheck),
        registry.add(SprinklerGrids),
        registry.add(SprinklerReleaseGrid),
        registry.add(FireCodePacks),
        registry.add(FireCodePack),
        registry.add(FireCodeBasis),
        registry.add(FireCodeSetBasis),
        registry.add(FireCodeSetHazard),
        registry.add(FireCodeImportPack),
        registry.add(FireCodeRemovePack),
        registry.add(HydronicSetEnabled),
        registry.add(HydronicAnalyze),
        registry.add(HydraulicSeparationAdd),
        registry.add(HydraulicSeparationRemove),
        registry.add(AnalyticalPipeConnectionCreate),
        registry.add(AnalyticalPipeConnectionCreateAuto),
        registry.add(AnalyticalPipeConnectionSet),
        registry.add(AnalyticalPipeConnectionList),
        registry.add(MechanicalSettingsGet),
        registry.add(MechanicalSettingsSet),
        registry.add(DuctSizeTableGet),
        registry.add(DuctSizeTableSet),
        registry.add(PipeSegmentCreate),
        registry.add(FluidCreate),
        registry.add(SpacePlace),
        registry.add(SpacePlaceAuto),
        registry.add(SpaceUnplace),
        registry.add(SpaceSet),
        registry.add(SpaceNameFromRooms),
        registry.add(SpaceInfo),
        registry.add(LoadsRecord),
        registry.add(LoadsReport),
        registry.add(MechControlDeviceAssign),
        registry.add(MechControlDeviceList),
        registry.add(SizingCalculatorCandidates),
        registry.add(GutterCreate),
        registry.add(GutterSet),
        registry.add(GutterAddOutlet),
        registry.add(GutterSize),
    ];
    for r in results {
        r.expect("MEP commands are valid");
    }
}


edit_command!(
    LoadClassificationCreate,
    "load_classification.create",
    "Make a load classification",
    "Adds a load classification (MEP-ELEC-009): `name` (1–64 characters, unique without case), `demand_factor_id` (default constant 100 %) and `space_load`. Connectors name it in `electrical.load_classification`. Returns its id.",
    "Load Classification",
    crate::mep_loads::ClassificationCreateParams,
    String,
    crate::mep_loads::create_classification
);

edit_command!(
    LoadClassificationSet,
    "load_classification.set",
    "Change a load classification",
    "Renames a load classification (every connector naming it is renamed too) or changes its `demand_factor_id` or `space_load` (MEP-ELEC-009). Panel schedule summaries follow.",
    "Load Classification",
    crate::mep_loads::ClassificationSetParams,
    (),
    crate::mep_loads::set_classification
);

edit_command!(
    LoadClassificationDelete,
    "load_classification.delete",
    "Delete a load classification",
    "Deletes a load classification (MEP-ELEC-009); while connectors use it, `replace_with` (another classification's id) is required and they take it. The defaults (Lighting, Power, HVAC, Motor, Other) cannot be deleted. Returns how many connectors moved.",
    "Delete Load Classification",
    crate::mep_loads::ClassificationDeleteParams,
    usize,
    crate::mep_loads::delete_classification
);

edit_command!(
    DemandFactorCreate,
    "demand_factor.create",
    "Make a demand factor",
    "Adds a demand factor (MEP-ELEC-010): `name`, `method` (constant, quantity: by the number of loads, load: by their total VA), `ranges` [{from, to?, percent}] (one for constant), `incremental` (each range's percentage on the part in it; otherwise the whole total at the percentage of its range) and `motor_percents` (the largest-motor rule: motor loads in descending order, the last percentage for the rest). Returns its id.",
    "Demand Factor",
    crate::mep_loads::DemandFactorParams,
    String,
    crate::mep_loads::create_demand_factor
);

edit_command!(
    DemandFactorSet,
    "demand_factor.set",
    "Change a demand factor",
    "Changes a demand factor's name, method, ranges, incremental flag or motor percentages (MEP-ELEC-010).",
    "Demand Factor",
    crate::mep_loads::DemandFactorSetParams,
    (),
    crate::mep_loads::set_demand_factor
);

edit_command!(
    DemandFactorDelete,
    "demand_factor.delete",
    "Delete a demand factor",
    "Deletes a demand factor no load classification uses (MEP-ELEC-010); the 100 % default is kept.",
    "Delete Demand Factor",
    crate::mep_loads::DemandFactorDeleteParams,
    (),
    crate::mep_loads::delete_demand_factor
);

read_command!(
    DemandFactorEvaluate,
    "demand_factor.evaluate",
    "Apply a demand factor",
    "The demand (VA) of `loads` (VA each, or {va, motor}) under a demand factor (MEP-ELEC-010).",
    crate::mep_loads::EvaluateParams,
    f64,
    crate::mep_loads::evaluate_command
);

read_command!(
    LoadClassificationList,
    "load_classification.list",
    "The load classifications",
    "The load classifications (MEP-ELEC-009) with their demand factor, space-load flag, how many connectors name them and whether they are defaults. Demand factors are in `electrical_settings.get`.",
    crate::mep_electrical::Empty,
    Vec<crate::mep_loads::ClassificationInfo>,
    crate::mep_loads::list_classifications
);

edit_command!(
    MechControlDevicePlace,
    "mech_control_device.place",
    "Place a control device",
    "Places a thermostat, humidistat, sensor or controller (a component type of the Mechanical Control Device, Sensor or Controller category) at `point` on `level`, `offset` (mounting height, 1.5 m by default) above it (MEP-DUCT-012): on the face of `host_wall` (`side` exterior or interior, else the side the point is on), or of the nearest wall face within 300 mm; with `work_plane`, or no wall near, free (`rotation`). On a wall it follows the face, its back against it. `controlled_ids` as mech_control_device.assign. Returns its id.",
    "Place Control Device",
    crate::mep_controls::PlaceParams,
    crate::ElementId,
    crate::mep_controls::place
);

edit_command!(
    PlumbingFixturePlace,
    "plumbing_fixture.place",
    "Place a plumbing fixture",
    "Places a plumbing fixture or waste terminal (a component type of the Plumbing Fixture or Waste Terminal category: basins, WCs, sinks, showers, urinals, floor drains) at `point` on `level`, `offset` above it (0 by default) (MEP-PIPE-006): on the face of `host_wall` (`side`), or of the nearest wall face within 300 mm, its back (+y, where its connectors are) against the face; it then follows the wall, and stays where it is with a warning if the wall is deleted. With `work_plane`, or no wall near, free (`rotation`). Returns its id.",
    "Place Plumbing Fixture",
    crate::mep_controls::PlaceParams,
    crate::ElementId,
    crate::mep_controls::place_fixture
);

edit_command!(
    SprinklerPlace,
    "sprinkler.place",
    "Place a sprinkler",
    "Places a sprinkler head (a component type of the Sprinkler category) at `point` on `level` (MEP-PIPE-007), by its type's mounting: pendent (and recessed, concealed, ceiling) heads hang from `host_ceiling`, or the ceiling on the level over the point, their top at its underside (`offset` from the underside), and follow it; with no ceiling, at the default ceiling height. Upright heads stand 3 m above the level, or on `host_ceiling`. Sidewall heads go on the face of `host_wall` or the nearest wall within 300 mm, 2.45 m up, their back against it. `work_plane`: hosted by nothing, `offset` above the level. Returns its id.",
    "Place Sprinkler",
    crate::mep_sprinklers::PlaceParams,
    crate::ElementId,
    crate::mep_sprinklers::place
);

edit_command!(
    SprinklerTypeSet,
    "sprinkler_type.set",
    "Set sprinkler head properties",
    "Sets a sprinkler type's head (MEP-PIPE-007): `mounting` (pendant, recessed_pendant, concealed, ceiling, upright, sidewall, cutoff, other), `k_factor` (L/min/bar^½), `activation_temperature` (°C), `response` (quick, standard), `activation` (bulb, fusible_solder), `coverage_area` (m²), `connection_size` (m). Kept as Pset_FireSuppressionTerminalTypeSprinkler on the type: the K-factor as DischargeCoefficient, the temperature in kelvin; a bulb's liquid colour follows its rating. Heads are chosen, not sized: Riviera does not select them. Returns the type.",
    "Sprinkler Type Properties",
    crate::mep_sprinklers::SetTypeParams,
    crate::ElementId,
    crate::mep_sprinklers::set_type
);

edit_command!(
    SprinklerGrid,
    "sprinkler.grid",
    "Fill a room or ceiling with sprinklers",
    "Lays out a sprinkler grid (PARAMETRIC_MEP.md §3): a room, MEP space or ceiling (`region.host`), or drawn `region.points`, filled with heads of `head_type` (pendent, recessed, concealed or upright; not sidewall) spaced to the model's fire code basis (fire_code.set_basis; with none set it fails, offering the packs for the model's location). The hazard class is `hazard`, else the space's (fire_code.set_hazard), else the model's default. Each axis (`angle` turns the grid) gets the fewest heads, evenly spaced with half a space at each wall, within the class's maximum spacing, wall distance and area per head (radius classes: every point within the radius; listing classes: the head type's coverage area). `pitch` [along, across] fixes the spacing instead, centred, with each axis's fit reported. Heads are real elements hanging from their ceiling, kept by cell when the grid is laid out again, and re-laid when the outline changes. Returns the layout and the grid's confirmation against the code: a grid that does not confirm is placed, reported and flagged on the suggestions banner.",
    "Sprinkler Grid",
    crate::sprinkler_grids::CreateParams,
    crate::sprinkler_grids::Report,
    crate::sprinkler_grids::create
);

edit_command!(
    SprinklerSetGrid,
    "sprinkler.set_grid",
    "Change a sprinkler grid",
    "Changes a sprinkler grid's head type, outline, angle, hazard class (`clear_hazard`: the space's or model's again), fixed spacing (`clear_pitch`: the code's again), offset or empty cells (`exclude`, `include`, `include_all`; cells are [column, row]), and lays it out again to the current basis, keeping each remaining cell's head. Returns the layout, what happened to the heads and the confirmation.",
    "Edit Sprinkler Grid",
    crate::sprinkler_grids::SetParams,
    crate::sprinkler_grids::Report,
    crate::sprinkler_grids::set
);

read_command!(
    SprinklerGridCheck,
    "sprinkler.grid_check",
    "Confirm a sprinkler grid against the fire code",
    "Checks a sprinkler grid's heads as they are against the model's fire code basis: every part of the outline within a head's coverage (wall distances included), no spacing or area per head over the maximum, no two heads closer than the minimum. Returns each violation, the limits with their clause, source and confidence (unconfirmed values say so), the layout the grid would make now, and whether it was laid out to another basis or class. Obstructions, deflector distances and hydraulics are not checked yet.",
    crate::sprinkler_grids::GridParams,
    crate::sprinkler_grids::Check,
    crate::sprinkler_grids::check_command
);

read_command!(
    SprinklerGrids,
    "sprinkler.grids",
    "List sprinkler grids",
    "Every sprinkler grid: its recipe, its heads (id and cell) and its confirmation against the fire code basis, or why it cannot be checked.",
    Option<serde_json::Value>,
    Vec<crate::sprinkler_grids::GridInfo>,
    crate::sprinkler_grids::list
);

edit_command!(
    SprinklerReleaseGrid,
    "sprinkler.release_grid",
    "Release a sprinkler grid's heads",
    "Ends a sprinkler grid: its heads stay where they are as ordinary heads, and the grid goes. Returns how many heads were released.",
    "Release Sprinkler Grid",
    crate::sprinkler_grids::GridParams,
    usize,
    crate::sprinkler_grids::release
);

read_command!(
    FireCodePacks,
    "fire_code.packs",
    "List fire code packs",
    "The fire sprinkler code packs the model can use (PARAMETRIC_MEP.md §3.1): shipped ones (NFPA 13, 13R, 13D, EN 12845, EN 12845 with the LPC Rules, BS 9251, AS 2118.1, IS 15105, GB 50084, Japan's Fire Service Act), each replaced by a project pack of the same id, then the project's own. Each with its standard, editions, layer, the countries it applies in, codes that adopt it, its hazard classes, whether it applies where the model is (`suggested`) and whether it is kept with the model.",
    Option<serde_json::Value>,
    Vec<crate::fire_codes::PackInfo>,
    crate::fire_codes::list
);

read_command!(
    FireCodePack,
    "fire_code.pack",
    "Read a fire code pack",
    "A fire code pack in full (by its id, or a code that adopts it): each hazard class's coverage model and limits (maximum area per head, spacing and wall distance, minimum spacing, radius) and hydraulic design (density, area of operation, minimum pressure, duration, design heads, flow a head), each with its clause, source and confidence (V verified in an authority's restatement, S secondary sources agree, U unconfirmed or disputed).",
    crate::fire_codes::PackParams,
    crate::fire_codes::Pack,
    crate::fire_codes::pack
);

read_command!(
    FireCodeBasis,
    "fire_code.basis",
    "Read the fire code basis",
    "The model's fire code basis (pack, edition and default hazard class), or none when not chosen, with the packs that apply where the model is.",
    Option<serde_json::Value>,
    crate::fire_codes::BasisReport,
    crate::fire_codes::get_basis
);

edit_command!(
    FireCodeSetBasis,
    "fire_code.set_basis",
    "Set the fire code basis",
    "Sets the model's fire code basis (Model Properties › Fire Code): `pack` (an id from fire_code.packs, or a code that adopts one), its `edition` (the newest when omitted) and the `default_hazard` class of spaces that set none, in the pack's terms. Sprinkler grids are then checked against it; a change re-checks every grid (heads are not moved: the suggestions banner offers the new layout), and spaces whose class the new code lacks are flagged for a new class, never mapped.",
    "Fire Code Basis",
    [Effect::Edit, Effect::Settings],
    crate::fire_codes::SetBasisParams,
    crate::fire_codes::BasisReport,
    crate::fire_codes::set_basis
);

edit_command!(
    FireCodeSetHazard,
    "fire_code.set_hazard",
    "Set a space's fire hazard class",
    "Sets the fire hazard class of rooms or MEP spaces (`space_ids`), in the basis's terms; null `hazard` returns them to the model's default. Sprinkler grids in them are re-checked against the class.",
    "Space Hazard Class",
    crate::fire_codes::SetHazardParams,
    (),
    crate::fire_codes::set_hazard
);

edit_command!(
    FireCodeImportPack,
    "fire_code.import_pack",
    "Keep a fire code pack with the model",
    "Reads a riviera.fire-codes-1 pack (JSON, schema schemas/fire/riviera.fire-codes-1.schema.json) from `path` and keeps it with the model, replacing a pack of the same id: an authority having jurisdiction's own values, without recompiling. Returns its id.",
    "Import Fire Code Pack",
    [Effect::Edit, Effect::FileRead],
    crate::fire_codes::ImportParams,
    String,
    crate::fire_codes::import_pack
);

edit_command!(
    FireCodeRemovePack,
    "fire_code.remove_pack",
    "Drop a fire code pack kept with the model",
    "Drops a pack kept with the model (`id`); a shipped pack of the same id applies again.",
    "Remove Fire Code Pack",
    crate::fire_codes::PackParams,
    (),
    crate::fire_codes::remove_pack
);

edit_command!(
    HydronicSetEnabled,
    "hydronic.set_enabled",
    "Turn hydronic network analysis on or off",
    "Turns hydronic network analysis on or off (Mechanical Settings › Pipe › Calculation, MEP-PIPE-008). Off by default.",
    "Hydronic Network Analysis",
    crate::mep_hydronic::EnabledParams,
    (),
    crate::mep_hydronic::set_enabled
);

read_command!(
    HydronicAnalyze,
    "hydronic.analyze",
    "Analyse hydronic loops",
    "Analyses the closed-loop hydronic networks (MEP-PIPE-008; the analysis must be on): the loops left joined when hydraulic separations are taken out, each with one pump, primary where a boiler or chiller is, secondary and tertiary across separations. Per loop: the pump's flow (its terminals' design flows, plus the flows of the loops beyond the separations it serves) and head (the largest circuit loss from discharge through a terminal or separation back to suction, from pipe friction, fitting and equipment connector losses), the critical terminal and each load's circuit loss. Loops that cannot be analysed are listed in `problems` (two pumps in one loop, no source, no pipes, no terminals, an open circuit).",
    crate::mep_hydronic::AnalyzeParams,
    crate::mep_hydronic::HydronicReport,
    crate::mep_hydronic::analyze
);

edit_command!(
    HydraulicSeparationAdd,
    "hydraulic_separation.add",
    "Add a hydraulic separation",
    "Marks a pipe, pipe fitting or tank as a hydraulic separation (a decoupler, MEP-PIPE-008): with the tees joined directly to it (a common pipe between close tees) it splits the network into primary, secondary and tertiary loops, each pump reporting only its own loop's pressure drop. Returns the element.",
    "Add Hydraulic Separation",
    crate::mep_hydronic::SeparationParams,
    crate::ElementId,
    crate::mep_hydronic::add
);

edit_command!(
    HydraulicSeparationRemove,
    "hydraulic_separation.remove",
    "Remove a hydraulic separation",
    "Removes the hydraulic separation mark from a pipe, fitting or tank (MEP-PIPE-008).",
    "Remove Hydraulic Separation",
    crate::mep_hydronic::SeparationParams,
    (),
    crate::mep_hydronic::remove
);

edit_command!(
    AnalyticalPipeConnectionCreate,
    "analytical_pipe_connection.create",
    "Connect equipment to a pipe analytically",
    "Joins an equipment connector to a pipe logically, without modelling the connection (MEP-PIPE-009): it attaches at the connector's perpendicular projection onto the pipe's centreline, or the nearer pipe end beyond it, and follows both as they move. Only an open pipe connector whose classification matches the pipe's (its own or its system's) is joined (\"Connector 2: Hydronic Return, pipe is Hydronic Supply\" otherwise). The connector then counts as connected, the equipment joins the pipe's system, and flow passes in the hydronic analysis. Deleting the equipment or the pipe deletes it (`element.delete` deletes it alone); a physical pipe on the same connector replaces it. Returns its id.",
    "Analytical Connection",
    crate::mep_analytical::CreateParams,
    crate::ElementId,
    crate::mep_analytical::create
);

edit_command!(
    AnalyticalPipeConnectionCreateAuto,
    "analytical_pipe_connection.create_auto",
    "Connect equipment to the nearest pipes analytically",
    "Joins each open pipe connector of the equipment analytically to the nearest pipe of its classification within `radius` (3 m by default) (MEP-PIPE-009). Connectors with no such pipe are skipped and listed (`skipped`, and the warning `analytical_connection.skipped`). Returns the connections made.",
    "Analytical Connections",
    crate::mep_analytical::AutoParams,
    crate::mep_analytical::AutoReport,
    crate::mep_analytical::create_auto
);

edit_command!(
    AnalyticalPipeConnectionSet,
    "analytical_pipe_connection.set",
    "Set an analytical connection's loss",
    "Sets an analytical pipe connection's fixed loss (Pa; null for none), counted in the hydronic analysis (MEP-PIPE-009).",
    "Analytical Connection Loss",
    crate::mep_analytical::SetParams,
    (),
    crate::mep_analytical::set
);

read_command!(
    AnalyticalPipeConnectionList,
    "analytical_pipe_connection.list",
    "List analytical pipe connections",
    "Every analytical pipe connection (MEP-PIPE-009): its equipment, connector and pipe, where it attaches (and whether at a pipe end), and its fixed loss.",
    crate::mep_analytical::ListParams,
    Vec<crate::mep_analytical::Resolved>,
    crate::mep_analytical::list
);

edit_command!(
    MechControlDeviceAssign,
    "mech_control_device.assign",
    "Assign controlled elements",
    "Sets the elements a control device controls (`add` to add to them): equipment, VAV boxes, dampers, terminals, of any discipline; not the device itself, another control device or a type (MEP-DUCT-012). In IFC: an IfcRelFlowControlElements to each distribution flow element.",
    "Assign Controlled Element",
    crate::mep_controls::AssignParams,
    (),
    crate::mep_controls::assign
);

read_command!(
    MechControlDeviceList,
    "mech_control_device.list",
    "Control devices",
    "Every control device: its type name, IFC class and predefined type, host wall and the elements it controls (MEP-DUCT-012).",
    crate::mep_controls::ListParams,
    Vec<crate::mep_controls::DeviceInfo>,
    crate::mep_controls::list
);

read_command!(
    SizingCalculatorCandidates,
    "sizing_calculator.candidates",
    "Candidate sizes for a duct or pipe",
    "The Sizing Calculator (MEP-CALC-005): candidate sizes for one duct or pipe segment (`element_id`: its flow, kept or from its system, domain, shape, type and roughness) or a `flow` in m³/s with `domain` and `shape`, against `friction` (Pa/m) and `velocity` (m/s) bands {target, tolerance 0–0.5, 10 % by default; targets 1 Pa/m and 5 m/s for ducts, 300 Pa/m and 1.5 m/s for pipes} and an `aspect` maximum {max, 3 by default}; with no basis, friction. From the type's sizing table (rectangles wider than high, or `swap`), within `restrict`; each with friction, velocity, aspect ratio, equivalent diameter and deviations, closest to the friction target first. When none meets every basis, the three nearest, with the note \"No size within tolerance\". Nothing changes; apply with duct.set_size or pipe.set_size.",
    crate::mep_calculator::CandidatesParams,
    crate::mep_calculator::CandidatesResult,
    crate::mep_calculator::candidates
);

edit_command!(
    GutterCreate,
    "gutter.create",
    "Hang a gutter along a roof's eaves",
    "Makes a gutter (MEP-PIPE-010) along `roof_id`'s eave curves `edges` (keys from roof.eaves, in order round the roof; every eave when empty): an IfcPipeSegment (GUTTER) of `profile` half_round (default), k_style or box, `width` (125 mm) and `depth` (half the width), hung on the fascia (or at the eave), mitred at corners, falling at `fall` (1:500) toward its outlets. It follows the roof: changing the overhang, fascia or bearing moves it. Returns the gutter.",
    "Gutter",
    crate::mep_gutters::CreateParams,
    ElementId,
    crate::mep_gutters::create
);

edit_command!(
    GutterSet,
    "gutter.set",
    "Change a gutter",
    "Changes a gutter's `profile`, `width`, `depth` or `fall` (MEP-PIPE-010).",
    "Gutter",
    crate::mep_gutters::SetParams,
    (),
    crate::mep_gutters::set
);

edit_command!(
    GutterAddOutlet,
    "gutter.add_outlet",
    "Add an outlet and downspout to a gutter",
    "Adds an outlet to a gutter (MEP-PIPE-010) `at` metres along it, or nearest a plan `point` (its middle when neither): an IfcPipeFitting (CONNECTOR) of the downspout's `diameter` (68 mm), with, given `downspout_to` ({level: id} or {point: [x, y, z]}), a downspout: down from the outlet, back toward the wall by the eave's offset with bends, then down to that level (or point). The gutter, outlet and downspout join one Storm Drainage system (made when needed); the gutter now falls toward the outlet. Returns where, the fitting, the downspout and the system.",
    "Gutter Outlet",
    crate::mep_gutters::OutletParams,
    crate::mep_gutters::OutletReport,
    crate::mep_gutters::add_outlet
);

read_command!(
    GutterSize,
    "gutter.size",
    "Check a gutter's and downspouts' sizes",
    "Checks a gutter (MEP-PIPE-010) at a design `rainfall` intensity (mm/h, 75 by default): the plan area of the roof faces draining to it, shared between its outlets by the length nearest each, gives each outlet's flow, checked against the gutter's capacity (Manning flowing full, n 0.012, at its fall) and the downspout's (an orifice under half the gutter's depth); too small ones are flagged.",
    crate::mep_gutters::SizeParams,
    crate::mep_gutters::SizeReport,
    crate::mep_gutters::size
);

read_command!(
    MechanicalSettingsGet,
    "mechanical_settings.get",
    "Mechanical settings",
    "The project's Mechanical Settings (MEP-SET-001) at a dotted `path` (the whole tree when empty): `hidden_line` (draw, line_style, inside_gap, outside_gap, single_line_gap in paper mm); `duct` (fitting_annotation_scale, fitting_annotation_size, air_density kg/m³, air_viscosity Pa·s, size_separator, size_suffix, connector_separator, flat_on_top, flat_on_bottom, rise_drop_size, `angles` {mode: any | increment {step} | list {angles}}, `conversion` {main_type, branch_type, main_offset, branch_offset, flex, flex_max_length}, `sizes` {rectangular, oval, round: [{size m, in_lists, in_sizing}]}, `calculation.friction_equation` colebrook | haaland | altshul_tsal); `pipe` (annotation_size, size_prefix, size_suffix, connector_separator, angles, conversion, `segments` [{id, material, schedule, roughness, sizes [{nominal, inner, outer, in_lists, in_sizing}]}], `fluids` [{id, name, table [{temperature °C, density, viscosity Pa·s}]}], `slopes` (rise over run, zero first), `calculation` {hydronic_analysis, pressure_drop}).",
    crate::mep_mech_settings::GetParams,
    serde_json::Value,
    crate::mep_mech_settings::get
);

edit_command!(
    MechanicalSettingsSet,
    "mechanical_settings.set",
    "Change a mechanical setting",
    "Sets the Mechanical Setting at the dotted `path` (as `mechanical_settings.get` shows the tree) to `value`, checked before anything is kept: air properties above zero, angle increments above 0° and at most 90°, listed angles 0–180°, sizes above zero and not repeated, fluids' temperatures rising. `pipe.slopes` must keep zero (\"The zero slope cannot be removed\"); a slope over 45° is kept with a warning. Corners of duct and pipe runs, and placeholder conversion, keep to `duct.angles` and `pipe.angles`.",
    "Mechanical Settings",
    crate::mep_mech_settings::SetParams,
    (),
    crate::mep_mech_settings::set
);

read_command!(
    DuctSizeTableGet,
    "duct_size_table.get",
    "A duct size table",
    "A duct shape's size table (`shape`: rectangular, oval, round): each size (metres) with Used in Size Lists and Used in Sizing.",
    crate::mep_mech_settings::DuctSizesParams,
    Vec<crate::mep_mech_settings::SizeRow>,
    crate::mep_mech_settings::get_duct_sizes
);

edit_command!(
    DuctSizeTableSet,
    "duct_size_table.set",
    "Set a duct size table",
    "Replaces a duct shape's size table (`shape`, `sizes`: [{size m, in_lists, in_sizing}]). Sizes in lists are offered in the size drop-downs; sizes in sizing are what sizing chooses from for types without their own table. Taking a size off leaves ducts of that size as they are.",
    "Duct Sizes",
    crate::mep_mech_settings::DuctSizeTableParams,
    (),
    crate::mep_mech_settings::set_duct_sizes
);

edit_command!(
    PipeSegmentCreate,
    "pipe_segment.create",
    "Make a pipe segment",
    "Makes a pipe segment (MEP-SET-001): a material (`material_id`, its name) with a `schedule` or class, `roughness` (m) and `sizes` [{nominal, inner, outer (m), in_lists, in_sizing}]. Pipe sizing chooses from the segments' sizes in sizing for types without their own table; the first segment made replaces the built-in Generic one. Each size is exported as an IfcPipeSegmentType with Pset_PipeSegmentTypeCommon. Returns its id.",
    "Pipe Segment",
    crate::mep_mech_settings::PipeSegmentParams,
    String,
    crate::mep_mech_settings::create_segment
);

edit_command!(
    FluidCreate,
    "fluid.create",
    "Make a fluid",
    "Makes a fluid (MEP-SET-001): `name` and a `table` of temperature (°C), density (kg/m³) and dynamic viscosity (Pa·s), interpolated for systems whose type names the fluid at its temperature (outside the table: \"Temperature outside fluid table range\"). Water is built in. Returns its id.",
    "Fluid",
    crate::mep_mech_settings::FluidParams,
    String,
    crate::mep_mech_settings::create_fluid
);

edit_command!(
    SpacePlace,
    "space.place",
    "Place a space",
    "Places an MEP space (MEP-SPACE-001): an IfcSpace (ObjectType MEPSpace, SPACE) filling the region around `point` on `level_id`, bounded as rooms are, from `base_offset` to `limit_offset` above `upper_limit` (its own level and 4000 mm by default), numbered in sequence unless `number` is given. Spaces are separate from rooms; a space under a room is occupiable. Returns its id.",
    "Space",
    crate::mep_spaces::PlaceParams,
    crate::id::ElementId,
    crate::mep_spaces::place
);

edit_command!(
    SpacePlaceAuto,
    "space.place_auto",
    "Place spaces automatically",
    "Places a space in every enclosed region of the level `level_id` larger than 0.025 m² that has none, numbered in sequence top to bottom, then left to right. Returns the spaces.",
    "Place Spaces Automatically",
    crate::mep_spaces::PlaceAutoParams,
    Vec<crate::id::ElementId>,
    crate::mep_spaces::place_auto
);

edit_command!(
    SpaceUnplace,
    "space.unplace",
    "Unplace spaces",
    "Unplaces the spaces `ids`: they keep their number, name and properties and stay in schedules as Not Placed until deleted; `space.set` with a `point` places one again.",
    "Unplace Spaces",
    crate::mep_spaces::IdsParams,
    (),
    crate::mep_spaces::unplace
);

edit_command!(
    SpaceSet,
    "space.set",
    "Change spaces",
    "Sets spaces' (`ids`) number, name, `point` (placing an unplaced one), `limit_offset`, `base_offset`, `condition` (heated_and_cooled, heated, cooled, unconditioned, vented, naturally_vented_only), `return_air_plenum`, ceiling, wall and floor reflectances (0–1), `workplane_height`, specified supply, return and exhaust airflow (m³/s; negative clears), and `overrides` of the space type's values (lighting_load_density, power_load_density, area_per_person, sensible_heat_per_person, latent_heat_per_person, occupancy_schedule, lighting_schedule, power_schedule, heating_set_point, cooling_set_point, outside_air_per_person, outside_air_per_area; null returns a value to the type's). The type itself is set with `space.set_type`.",
    "Space Properties",
    crate::mep_spaces::SetParams,
    (),
    crate::mep_spaces::set
);

edit_command!(
    SpaceNameFromRooms,
    "space.name_from_rooms",
    "Name spaces from rooms",
    "Space Naming (MEP-SPACE-001): each space (`ids`, or every space) takes the number and name of the room placed at its location. Returns the spaces named.",
    "Space Naming",
    crate::mep_spaces::NameParams,
    Vec<crate::id::ElementId>,
    crate::mep_spaces::name_from_rooms
);

read_command!(
    SpaceInfo,
    "space.info",
    "Spaces' properties",
    "Each space's (`ids`, or every space) number, name, whether placed and enclosed, area, volume and height, whether occupiable, its space type, properties, the effective values (the type's with the overrides, which are listed), actual lighting and power loads and densities from the fixtures and devices in it, actual supply, return and exhaust airflow from its terminals, and the number of people.",
    crate::mep_spaces::InfoParams,
    Vec<crate::mep_spaces::SpaceInfo>,
    crate::mep_spaces::infos
);

edit_command!(
    LoadsRecord,
    "hc_loads.record",
    "Record a loads run",
    "Keeps a finished heating and cooling loads run (ANA-HCL-001, ANA-ENV-004): the analysis.loads job's results (per space: heating, cooling sensible, latent and total, peak hour, components, airflows; per system-zone; the building's coincident peak), its key map, design temperatures, infiltration class, weather revision and input hash; writes each space's Pset_SpaceThermalDesign (CoolingDesignAirflow, HeatingDesignAirflow, TotalSensibleHeatGain, TotalHeatGain, TotalHeatLoss). hc_loads.collect calls it.",
    "Heating and Cooling Loads",
    crate::hvac_loads::RecordParams,
    crate::hvac_loads::LoadsRun,
    crate::hvac_loads::record
);

read_command!(
    LoadsReport,
    "hc_loads.report",
    "Loads report",
    "A loads run's (`run_id`, else the latest) report: design temperatures, infiltration class, heating and cooling totals, the coincident cooling peak and hour, each space's loads with components and airflows, and each system-zone's heating, cooling and peak hour.",
    crate::hvac_loads::ReportParams,
    crate::hvac_loads::Report,
    crate::hvac_loads::report
);
