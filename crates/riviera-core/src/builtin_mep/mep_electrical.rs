// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Electrical commands: distribution systems, panels, circuits, cables, panel schedules and lighting. Thin registration shims over the domain modules; see `crate::builtin_mep` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(ElectricalSettingsGet),
        registry.add(ElectricalSettingsSet),
        registry.add(DistributionSystemCreate),
        registry.add(VoltageCreate),
        registry.add(PanelSet),
        registry.add(PanelList),
        registry.add(CircuitCreate),
        registry.add(CircuitAdd),
        registry.add(CircuitRemove),
        registry.add(CircuitSelectPanel),
        registry.add(CircuitDisconnectPanel),
        registry.add(CircuitCompatiblePanels),
        registry.add(CircuitList),
        registry.add(PanelCreateFeeder),
        registry.add(PanelSetSupply),
        registry.add(PanelHierarchy),
        registry.add(CircuitSet),
        registry.add(PanelScheduleCreate),
        registry.add(PanelScheduleChangePanel),
        registry.add(PanelLoadsSummary),
        registry.add(CircuitProperties),
        registry.add(CircuitSizeCable),
        registry.add(CircuitSetPath),
        registry.add(CircuitResetPath),
        registry.add(CircuitPath),
        registry.add(ConductorSizeCreate),
        registry.add(CableTypeCreate),
        registry.add(ConductorAmpacitySet),
        registry.add(WiringSet),
        registry.add(ElectricalEquipmentPlace),
        registry.add(DevicePlace),
        registry.add(LightingFixturePlace),
        registry.add(LightingFixtureTypeSetPhotometry),
        registry.add(ComponentTypeSetCalcPoint),
        registry.add(SpaceElements),
        registry.add(LightingCalcAverage),
        registry.add(LightingFixtureTypeSetLighting),
        registry.add(ConduitStandardCreate),
    ];
    for r in results {
        r.expect("MEP commands are valid");
    }
}


read_command!(
    ElectricalSettingsGet,
    "electrical_settings.get",
    "The electrical settings",
    "The project's electrical settings (MEP-SET-002): voltage definitions (value, minimum, maximum), distribution systems (phase single or three, wye or delta, wires, line-to-line and line-to-ground voltage), the circuit naming scheme (numerical, prefixed, panel_name_number) and whether multi-pole circuits are named by their first slot only.",
    crate::mep_electrical::Empty,
    crate::mep_electrical::ElectricalSettings,
    crate::mep_electrical::get_settings
);

edit_command!(
    ElectricalSettingsSet,
    "electrical_settings.set",
    "Change the electrical settings",
    "Sets the project's circuit naming scheme (`naming`: numerical, prefixed, panel_name_number) and `first_slot_only` (MEP-ELEC-012); every circuit on a panel set to By Project is renamed.",
    "Electrical Settings",
    crate::mep_electrical::SetSettingsParams,
    (),
    crate::mep_electrical::set_settings
);

edit_command!(
    DistributionSystemCreate,
    "distribution_system.create",
    "Make a distribution system",
    "Adds a distribution system (MEP-SET-002): `name`, `phase` (single, three), `configuration` (wye, delta), `wires` (2–4), `v_ll` and `v_lg` (volts; three-phase needs v_ll). Returns its id.",
    "Distribution System",
    crate::mep_electrical::DistributionParams,
    String,
    crate::mep_electrical::create_distribution
);

edit_command!(
    VoltageCreate,
    "voltage.create",
    "Make a voltage definition",
    "Adds a voltage definition (MEP-SET-002): `name`, `value`, `min` and `max` (volts). Returns its id.",
    "Voltage",
    crate::mep_electrical::VoltageParams,
    String,
    crate::mep_electrical::create_voltage
);

edit_command!(
    PanelSet,
    "panel.set",
    "Set a panel's name, distribution system and slots",
    "Sets a panel's (electrical equipment with an electrical connector) `name` (shown in circuit numbers), `distribution_system`, `slots` (1–168; poles take every second slot) and `naming` (by_project, numerical, prefixed, panel_name_number). Refused when its circuits would no longer fit. Circuits are renumbered.",
    "Panel",
    crate::mep_electrical::PanelSetParams,
    (),
    crate::mep_electrical::set_panel
);

read_command!(
    PanelList,
    "panel.list",
    "The panels",
    "Every panel with its distribution system, slots, naming, circuits, used slots and connected load (VA).",
    crate::mep_electrical::Empty,
    Vec<crate::mep_electrical::PanelInfo>,
    crate::mep_electrical::list_panels
);

edit_command!(
    CircuitCreate,
    "circuit.create",
    "Make a circuit",
    "Makes a circuit (MEP-ELEC-002) of `kind` (power, data, telephone, security, fire_alarm, nurse_call, controls, communication) of devices and fixtures by their electrical connectors of the kind; power circuits have a `voltage` and `poles` (the first device's when omitted), and devices of another voltage or pole count are skipped and reported, with warnings. A device on another circuit moves to it. Returns the circuit, the devices added, skipped (with the reason) and moved.",
    "Create Circuit",
    crate::mep_electrical::CreateParams,
    crate::mep_electrical::CircuitReport,
    crate::mep_electrical::create
);

edit_command!(
    CircuitAdd,
    "circuit.add",
    "Add devices to a circuit",
    "Adds devices to a circuit (MEP-ELEC-003); an incompatible one is refused with \"Incompatible: <reason>\"; one on another circuit is moved off it.",
    "Add to Circuit",
    crate::mep_electrical::MembersParams,
    crate::mep_electrical::CircuitReport,
    crate::mep_electrical::add
);

edit_command!(
    CircuitRemove,
    "circuit.remove",
    "Remove devices from a circuit",
    "Takes devices off a circuit (MEP-ELEC-003); removing the last one deletes the circuit.",
    "Remove from Circuit",
    crate::mep_electrical::MembersParams,
    (),
    crate::mep_electrical::remove
);

edit_command!(
    CircuitSelectPanel,
    "circuit.select_panel",
    "Put a circuit on a panel",
    "Puts a circuit on a panel from `slot` (refused when taken or beyond the last slot) or in the first free slots that fit its poles (MEP-ELEC-003): refused when the panel's distribution system does not give the circuit's voltage (line to ground for one pole, line to line for two or three; three poles need three phases) or it is full. The circuit is numbered by the panel's naming scheme. Returns its number.",
    "Select Panel",
    crate::mep_electrical::PanelParams,
    String,
    crate::mep_electrical::select_panel
);

edit_command!(
    CircuitDisconnectPanel,
    "circuit.disconnect_panel",
    "Take a circuit off its panel",
    "Frees the circuit's slots (MEP-ELEC-003); it keeps its members and loses its number.",
    "Disconnect Panel",
    crate::mep_electrical::CircuitParams,
    (),
    crate::mep_electrical::disconnect_panel
);

read_command!(
    CircuitCompatiblePanels,
    "circuit.compatible_panels",
    "Panels a circuit can go on",
    "The panels whose distribution system fits a circuit and that have free slots for it, optionally those whose name contains `search`, with their distribution system and free slots.",
    crate::mep_electrical::CompatibleParams,
    Vec<crate::mep_electrical::PanelChoice>,
    crate::mep_electrical::compatible_panels
);

read_command!(
    CircuitList,
    "circuit.list",
    "The circuits",
    "Every circuit (or those on a panel or with a device): number, kind, voltage, poles, members, panel, slots and load (VA).",
    crate::mep_electrical::ListParams,
    Vec<crate::mep_electrical::CircuitInfo>,
    crate::mep_electrical::list
);

edit_command!(
    PanelCreateFeeder,
    "panel.create_feeder",
    "Feed a panel from another",
    "Feeds a panel or transformer (`child_panel_id`) from another (`parent_panel_id`) (MEP-ELEC-006): a feeder circuit from the parent to the child's feed connector, on a `connection` breaker (taking slots) or the parent's feed-through lugs (no slot; one per parent, the parent's lugs on). The child's distribution system must match what the parent gives (a transformer gives its secondary: \"Transformer has no secondary distribution system\" until it is set). Loops are refused naming the chain. The parent then carries the child's whole connected load. Returns the feeder.",
    "Feeder",
    crate::mep_electrical::FeederParams,
    ElementId,
    crate::mep_electrical::create_feeder
);

edit_command!(
    PanelSetSupply,
    "panel.set_supply",
    "Choose a panel's supply",
    "Moves a panel's feeder to another source (`source_id`), with the checks of `panel.create_feeder`, or makes one. Returns the feeder.",
    "Select Supply",
    crate::mep_electrical::SupplyParams,
    ElementId,
    crate::mep_electrical::set_supply
);

read_command!(
    PanelHierarchy,
    "panel.hierarchy",
    "The distribution tree",
    "The panels from `root_id` (or every panel without a supply) down through their feeders: name, connected load (VA, sub-panels included), feeder and children.",
    crate::mep_electrical::HierarchyParams,
    Vec<crate::mep_electrical::PanelNode>,
    crate::mep_electrical::hierarchy
);

edit_command!(
    CircuitSet,
    "circuit.set",
    "Set a circuit's load name and rating",
    "Sets a circuit's `load_name` (empty: made from its loads again, the load classification and first device, or for a feeder the panel it feeds), `rating` (the protective device, amperes; 0 clears it), `cable_type` (a cable type's id; empty: the project's default), `cable_size` (a conductor size's id for the phase conductors, kept with a warning when it fails the checks; empty: sized automatically) and `runs` (parallel sets) (MEP-ELEC-005). Sizing re-runs on every change. Panel schedules show and edit the load name and rating.",
    "Circuit Properties",
    crate::mep_electrical::CircuitSetParams,
    (),
    crate::mep_electrical::set_circuit
);

edit_command!(
    PanelScheduleCreate,
    "panel_schedule.create",
    "Make panel schedules",
    "Makes a panel schedule for each of `panel_ids` (MEP-ELEC-013): a live schedule view of the panel's circuits in slot order (number, load name, trip, poles, load per phase, total, classification), feeders on lugs, the totals and currents per phase, and the loads summary by load classification with demand factors (sub-panels rolling up by their own classifications). Load names and trips are edited in their cells. Returns the schedules.",
    "Panel Schedule",
    crate::mep_panel_schedule::CreateParams,
    Vec<ElementId>,
    crate::mep_panel_schedule::create
);

edit_command!(
    PanelScheduleChangePanel,
    "panel_schedule.change_panel",
    "Show another panel in a panel schedule",
    "Points a panel schedule (`view_id`) at another panel (MEP-ELEC-015).",
    "Change Panel",
    crate::mep_panel_schedule::ChangePanelParams,
    (),
    crate::mep_panel_schedule::change_panel
);

read_command!(
    PanelLoadsSummary,
    "panel.loads_summary",
    "A panel's loads by classification",
    "A panel's connected load by load classification, through its sub-panels, with each classification's demand factor and the estimated demand (VA) (MEP-ELEC-010, 013).",
    crate::mep_panel_schedule::SummaryParams,
    Vec<crate::mep_panel_schedule::SummaryLine>,
    crate::mep_panel_schedule::summary_command
);

edit_command!(
    ConduitStandardCreate,
    "conduit_standard.create",
    "Make a conduit standard",
    "Adds a conduit standard to the Electrical Settings (MEP-ELEC-017): `name` and its `sizes` [{diameter (outside, metres), name?, bend_radius? (metres)}]. Conduit types name a standard; only its sizes can be drawn. Built in: iec_61386 (16–63 mm) and emt (1/2\" to 2\" with their bend radii). Returns its id.",
    "Conduit Standard",
    crate::mep_electrical::ConduitStandardParams,
    String,
    crate::mep_electrical::create_conduit_standard
);

read_command!(
    CircuitProperties,
    "circuit.properties",
    "A circuit's calculated properties",
    "A circuit's calculated properties (MEP-ELEC-005): number, load name, phase labels, elements, apparent load (VA), power factor, design current (A), rating, path mode, offset, points and length (m) and whether a custom path is out of date (MEP-ELEC-004), cable type, conductor size (sized automatically unless given, `cable_size_auto`), runs, voltage drop (V and % of the circuit's voltage) against its limit, the corrected ampacity where the table gives one, and warnings (a size that fails, no ampacity table, no panel).",
    crate::mep_cables::CircuitRefParams,
    crate::mep_cables::CircuitCalc,
    crate::mep_cables::properties
);

edit_command!(
    CircuitSizeCable,
    "circuit.size_cable",
    "Size a circuit's cable",
    "Sizes a circuit's phase conductors again (a size given by hand is dropped), optionally with its own voltage drop limit `max_vd_percent` (MEP-ELEC-005): the smallest size of the cable type's size system whose voltage drop over the path length is within the limit and which, where the ampacity table has rows for the cable's material and insulation, carries the rating (or the design current) after the correction factor. Returns the circuit's properties.",
    "Size Cable",
    crate::mep_cables::SizeParams,
    crate::mep_cables::CircuitCalc,
    crate::mep_cables::size_cable
);

edit_command!(
    CircuitSetPath,
    "circuit.set_path",
    "Set a circuit's path",
    "Sets a circuit's path (MEP-ELEC-004): `mode` farthest_device (the orthogonal route, X then Y then Z, from the panel's connector to the most distant device), all_devices (a daisy chain through every device by nearest neighbour) or custom (`nodes` [x, y, z] after the panel, then the farthest device; flagged when devices move), and `offset` (metres, −10 to 10: horizontal runs above the higher end, or below the lower for a negative one). Refused for a circuit without a panel.",
    "Circuit Path",
    crate::mep_cables::PathParams,
    (),
    crate::mep_cables::set_path
);

edit_command!(
    CircuitResetPath,
    "circuit.reset_path",
    "Reset a circuit's path",
    "Drops a custom path's nodes: the circuit runs to its farthest device again (MEP-ELEC-004).",
    "Reset Path",
    crate::mep_cables::CircuitRefParams,
    (),
    crate::mep_cables::reset_path
);

read_command!(
    CircuitPath,
    "circuit.path",
    "A circuit's path",
    "A circuit's path mode, nodes, offset, points, length (m) and whether it may be out of date (MEP-ELEC-004).",
    crate::mep_cables::CircuitRefParams,
    crate::mep_cables::PathOut,
    crate::mep_cables::path_command
);

edit_command!(
    ConductorSizeCreate,
    "conductor_size.create",
    "Add a conductor size",
    "Adds a conductor size (MEP-SET-003): `name` and `area_mm2`, or an AWG `gauge` (14, 2, 1/0 … 4/0; its area from the AWG definition). Built in: IEC 1–300 mm² and AWG 22 to 4/0 with 250–500 kcmil. Returns its id.",
    "Conductor Size",
    crate::mep_cables::ConductorSizeParams,
    String,
    crate::mep_cables::create_conductor_size
);

edit_command!(
    CableTypeCreate,
    "cable_type.create",
    "Add a cable type",
    "Adds a cable type (MEP-SET-003): `name`, `material_id` (copper, aluminium), `insulation_id` (pvc 70 °C, xlpe 90 °C, thhn 90 °C), and either `size_system` (iec or awg: circuits using it are sized from those sizes) or fixed `phase_conductors` {count, size_id}; `neutral` and `ground`. Built in: Cu/PVC (the default), Cu/XLPE, Al/XLPE and Cu THHN (AWG). Returns its id.",
    "Cable Type",
    crate::mep_cables::CableTypeParams,
    String,
    crate::mep_cables::create_cable_type
);

edit_command!(
    ConductorAmpacitySet,
    "conductor_ampacity.set",
    "Set conductor ampacities",
    "Sets rows of the ampacity table (MEP-SET-003) `rows` [{material, insulation, size, amperes}] (amperes 0 removes a row). Riviera ships no ampacities, as code tables may be copyrighted: enter your code's values. Sizing checks current capacity only for cables whose material and insulation have rows. Returns the table's row count.",
    "Ampacities",
    crate::mep_cables::AmpacityParams,
    usize,
    crate::mep_cables::set_ampacities
);

edit_command!(
    WiringSet,
    "wiring.set",
    "Change the wiring settings",
    "Sets the project's wiring settings (MEP-SET-002): `default_cable_type`, `max_voltage_drop_percent` (3 by default), `correction_factor` applied to ampacities (ambient and grouping together; 1 by default), `path_offset` (metres) and conductor `reactance` (Ω/m, 0.00008 by default).",
    "Wiring Settings",
    crate::mep_cables::WiringParams,
    (),
    crate::mep_cables::set_wiring
);

edit_command!(
    ElectricalEquipmentPlace,
    "electrical_equipment.place",
    "Place electrical equipment",
    "Places electrical equipment (MEP-ELEC-001): a panelboard, switchboard, motor control centre (IfcElectricDistributionBoard) or transformer type at `point` on `level`: on the face of `host_wall`, or of the nearest wall within 300 mm (its back against it, following it), else standing free (`work_plane`), `offset` above the level (0 by default). Returns its id.",
    "Electrical Equipment",
    crate::mep_lighting::PlaceParams,
    crate::id::ElementId,
    crate::mep_lighting::place_equipment
);

edit_command!(
    DevicePlace,
    "device.place",
    "Place an electrical device",
    "Places a device (MEP-ELEC-001): a receptacle or data, telephone or communications outlet (IfcOutlet), a switch (IfcSwitchingDevice), a fire alarm or security device (IfcAlarm) or a detector (IfcSensor) on the face of `host_wall` or the nearest wall within 300 mm, `offset` above the level (0.3 m by default), following the wall; else free (`work_plane`). Returns its id.",
    "Device",
    crate::mep_lighting::PlaceParams,
    crate::id::ElementId,
    crate::mep_lighting::place_device
);

edit_command!(
    LightingFixturePlace,
    "lighting_fixture.place",
    "Place a lighting fixture",
    "Places a lighting fixture (MEP-ELEC-001): under `host_ceiling` or the ceiling over `point` on `level`, its top at the ceiling's underside and following it; on the face of `host_wall` when given (2.1 m up by default); else at `offset` (2.6 m less its height by default). The room it belongs to is decided by its type's room calculation point (`component_type.set_calc_point`). Returns its id.",
    "Lighting Fixture",
    crate::mep_lighting::PlaceParams,
    crate::id::ElementId,
    crate::mep_lighting::place_fixture
);

edit_command!(
    LightingFixtureTypeSetPhotometry,
    "lighting_fixture_type.set_photometry",
    "Give a lighting fixture type a photometric file",
    "Reads an IES LM-63 (.ies) or EULUMDAT (.ldt) photometric web `file` for the lighting fixture type `type_id` and keeps its name, lumens and peak intensity, with a `colour_temperature` (K, 3000 by default); none clears it. On export each fixture of the type gets an IfcLightSourceGoniometric whose distribution is an IfcDocumentReference to the file. Returns what was read.",
    "Photometry",
    crate::mep_lighting::PhotometryParams,
    Option<crate::mep_lighting::Photometry>,
    crate::mep_lighting::set_photometry
);

edit_command!(
    ComponentTypeSetCalcPoint,
    "component_type.set_calc_point",
    "Set a type's room calculation point",
    "Sets a component type's room calculation point (MEP-ELEC-001), in its own frame (metres; none: the insertion point): the room each copy belongs to for schedules (the Room field), `space.elements` and calculations is the one this point lies in, wherever the body reaches.",
    "Room Calculation Point",
    crate::mep_lighting::CalcPointParams,
    (),
    crate::mep_lighting::set_calc_point
);

read_command!(
    SpaceElements,
    "space.elements",
    "The components in a room",
    "The placed components whose room calculation point lies in the room `room_id`, optionally of `categories` (lighting_fixture, electrical_fixture, …).",
    crate::mep_lighting::ContentsParams,
    Vec<crate::id::ElementId>,
    crate::mep_lighting::contents
);

read_command!(
    LightingCalcAverage,
    "lighting.calc_average",
    "Average estimated illumination",
    "The lumen (zonal cavity) method for each space (`space_ids`, or every space; ANA-LIGHT-001): E = N × Φ × CU × LLF ÷ A over the lighting fixtures whose room calculation point is in the space, Φ from the type's photometric file or its own lumens, RCR = 2.5 × h_rc × perimeter ÷ area from the workplane to the fixtures' average height, CU interpolated in the type's CU table at the RCR and the space's reflectances, LLF from the space, else the type, else 0.8. Each result has the illuminance (lx), RCR, fixtures counted, excluded fixtures with their reason (no CU data, no lumen data), the target (Pset_SpaceLightingRequirements.Illuminance) and whether it is met; unplaced or unenclosed spaces are skipped with a reason. Worked out from the model as it is now.",
    crate::mep_illumination::CalcParams,
    Vec<crate::mep_illumination::Illumination>,
    crate::mep_illumination::calc_average
);

edit_command!(
    LightingFixtureTypeSetLighting,
    "lighting_fixture_type.set_lighting",
    "Set a fixture type's lumen method data",
    "Sets a lighting fixture type's (`type_id`) data for average estimated illumination (ANA-LIGHT-001): `lumens` per fixture (used when its photometric file states none), `light_loss_factor` (0–1; 0.8 when none) and `cu_table` {rcr: [rising RCR rows], columns: [[ceiling, wall, floor reflectance 0–1]...], values: [[CU per column] per row]}; null clears a value. Riviera ships no CU tables: take them from the manufacturer's data. Returns the type's data.",
    "Lighting Data",
    crate::mep_illumination::SetLightingParams,
    crate::mep_illumination::LightingData,
    crate::mep_illumination::set_lighting
);
