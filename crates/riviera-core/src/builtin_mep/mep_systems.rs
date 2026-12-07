// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! MEP systems commands: connectors, system types and systems, networks and equipment. Thin registration shims over the domain modules; see `crate::builtin_mep` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(ConnectorAdd),
        registry.add(ConnectorSet),
        registry.add(ConnectorRemove),
        registry.add(ConnectorList),
        registry.add(MepConnect),
        registry.add(MepDisconnect),
        registry.add(MepConnectTouching),
        registry.add(MepNetworkOf),
        registry.add(MepTypeCreate),
        registry.add(MepTypeLoadStarters),
        registry.add(SystemTypeList),
        registry.add(SystemTypeCreate),
        registry.add(SystemTypeSet),
        registry.add(SystemCreate),
        registry.add(SystemAdd),
        registry.add(SystemRemove),
        registry.add(SystemSelectEquipment),
        registry.add(SystemDisconnectEquipment),
        registry.add(SystemDivide),
        registry.add(SystemSet),
        registry.add(SystemList),
        registry.add(SystemUnassigned),
        registry.add(MepCheckSystems),
        registry.add(MepCheckDisconnects),
        registry.add(AirTerminalPlace),
        registry.add(SpaceAirflow),
        registry.add(MechEquipmentPlace),
        registry.add(EquipmentSetCreate),
        registry.add(EquipmentSetAdd),
        registry.add(EquipmentSetRemove),
        registry.add(EquipmentSetSetDuty),
        registry.add(EquipmentSetList),
        registry.add(SystemFlowTotals),
        registry.add(MepConnectInto),
        registry.add(SystemZoneCreate),
        registry.add(SystemZoneAssign),
        registry.add(SystemZoneSet),
        registry.add(SystemZoneInfo),
        registry.add(SystemZoneApplyConvert),
        registry.add(MepNetworkCalculate),
        registry.add(AnalyticalSegmentList),
        registry.add(SystemInspectorStart),
        registry.add(AnalyticalSegmentOverride),
        registry.add(MepSettingsSetFrictionEquation),
        registry.add(PressureLossReportExport),
        registry.add(PressureLossReportSavePreset),
    ];
    for r in results {
        r.expect("MEP commands are valid");
    }
}


edit_command!(
    ConnectorAdd,
    "connector.add",
    "Add a connector to a component type",
    "Adds an MEP connector to a component type (MEP-CONN-001): a `domain` (duct, pipe, electrical, cable_tray, conduit), its `origin` and outward `direction` in the type's frame (metres, the insertion point at the origin), a `shape` (round, rectangular, oval) and `diameter` or `width` and `height`, and the domain's values: duct and pipe `classification` (supply_air, return_air, exhaust_air, other_air, hydronic_supply, hydronic_return, domestic_hot_water, domestic_cold_water, sanitary, vent, fire_protection_wet/dry/pre_action/other, other; fitting and global for fittings), `flow_direction` (in, out, bidirectional), `flow_config` (calculated, preset, system), `flow` (m³/s), `flow_factor` (0–1), `loss_method`, `utility`, `fixture_units`, `connection_type`; electrical `electrical` {system, voltage, poles, load (VA), power_factor, lagging, load_classification, motor}; conduit `surface`. Every copy of the type gets the port. Returns its index.",
    "Add Connector",
    crate::mep::AddParams,
    usize,
    crate::mep::add
);

edit_command!(
    ConnectorSet,
    "connector.set",
    "Change a connector",
    "Changes connector `connector_index` (MEP-CONN-001). On a component type any of its values (as `connector.add`); its copies follow. On a placed copy only its system and flow values (classification, flow_direction, flow_config, flow, flow_factor, loss_method, utility, fixture_units, electrical) for that copy; geometry and size belong to the type and are refused.",
    "Change Connector",
    crate::mep::SetParams,
    (),
    crate::mep::set
);

edit_command!(
    ConnectorRemove,
    "connector.remove",
    "Remove a connector from a type",
    "Removes connector `connector_index` from a component type: connections to its ports are dropped and the copies' later connectors keep their connections and values.",
    "Remove Connector",
    crate::mep::RemoveParams,
    (),
    crate::mep::remove
);

read_command!(
    ConnectorList,
    "connector.list",
    "A type's connectors or a copy's ports",
    "The connectors of a component type, or the ports of a placed copy with where each is (project coordinates, metres), its outward direction, the ports it is connected to and the systems it is in.",
    crate::mep::ListParams,
    Vec<crate::mep::ConnectorInfo>,
    crate::mep::list
);

edit_command!(
    MepConnect,
    "mep.connect",
    "Connect two ports",
    "Joins two ports `port_a` and `port_b` ({element, port}) (MEP-CONN-002). Refused across domains, for electrical ports (they join through circuits), when a port already has a partner (conduit surface connectors take any number), and when shapes or sizes differ (\"Connectors differ in size or shape and no transition is available\"). Returns the connection.",
    "Connect",
    crate::mep::ConnectParams,
    crate::mep::Connection,
    crate::mep::connect
);

edit_command!(
    MepDisconnect,
    "mep.disconnect",
    "Disconnect two ports",
    "Separates two connected ports (MEP-CONN-002); refused when they are not connected.",
    "Disconnect",
    crate::mep::ConnectParams,
    (),
    crate::mep::disconnect
);

edit_command!(
    MepConnectTouching,
    "mep.connect_touching",
    "Connect coinciding ports",
    "Connects the open ports of `element_ids` (every element with connectors when empty) to other open ports that coincide with them: within 0.5 mm, facing each other within 0.5°, of the same domain, shape and size (MEP-CONN-002). Placing and moving components does this by itself. Returns the connections made.",
    "Connect",
    crate::mep::ConnectTouchingParams,
    Vec<crate::mep::Connection>,
    crate::mep::connect_touching
);

read_command!(
    MepNetworkOf,
    "mep.network_of",
    "The elements connected to an element",
    "The elements of an element's network (MEP-CONN-002): every element reached through connections, it first.",
    crate::mep::NetworkParams,
    Vec<ElementId>,
    crate::mep::network_of
);

edit_command!(
    MepTypeCreate,
    "mep_type.create",
    "Make a box-shaped MEP component type",
    "Makes a component type of a box `size` [width, depth, height] (metres; insertion point at the bottom centre) of a `category` (mechanical_equipment, air_terminal, plumbing_fixture, lighting_fixture, electrical_equipment, electrical_fixture, sprinkler, generic_model, …), an optional RGBA `color`, with `connectors` (each as `connector.add` without the type). Place copies with `mesh_object.place`. Returns the type.",
    "MEP Component Type",
    crate::mep::CreateTypeParams,
    ElementId,
    crate::mep::create_type
);

edit_command!(
    MepTypeLoadStarters,
    "mep_type.load_starters",
    "Load the starter MEP component types",
    "Loads Riviera's starter MEP component types (`names`, all when empty): Air Handling Unit, Supply Diffuser 600, Return Grille 600, Exhaust Fan, Water Heater, Circulation Pump, Lavatory, Water Closet, Distribution Board, Receptacle, Ceiling Luminaire, the plumbing fixtures, control devices, VAV Box, Pendent, Upright and Sidewall Sprinkler, Chiller, Boiler and Fan Coil Unit (an unknown name is refused listing them all): simple boxes with connectors, sizes and flows Riviera's own provisional values, for laying out systems before manufacturers' content. A type of the same name already in the model is reused. Returns the types by name.",
    "Load MEP Types",
    crate::mep::LoadStartersParams,
    std::collections::BTreeMap<String, ElementId>,
    crate::mep::load_starters
);

read_command!(
    SystemTypeList,
    "system_type.list",
    "The MEP system types",
    "Every system type (MEP-SYS-001): the built-in one of each classification (as changed) and those made, with colour, line pattern, material, calculations, abbreviation, rise/drop symbols, fluid and temperature.",
    crate::mep_systems::Empty,
    Vec<crate::mep_systems::SystemType>,
    crate::mep_systems::list_types
);

edit_command!(
    SystemTypeCreate,
    "system_type.create",
    "Make an MEP system type",
    "Makes a system type of a `classification` named `name` (unique), starting from the classification's built-in type, with any of `color` (RGBA 0–1), `line_pattern`, `material`, `calculations` (all, flow_only, performance, none), `abbreviation`, `rise_drop`, `fluid`, `fluid_temperature` (°C), `flow_conversion`, `ifc_predefined` (hydronic: HEATING or CHILLEDWATER) (MEP-SYS-001). Returns its id.",
    "System Type",
    crate::mep_systems::CreateTypeParams,
    String,
    crate::mep_systems::create_type
);

edit_command!(
    SystemTypeSet,
    "system_type.set",
    "Change an MEP system type",
    "Changes a system type's values (as `system_type.create`) (MEP-SYS-001); the members of its systems are drawn in its new colour.",
    "Change System Type",
    crate::mep_systems::SetTypeParams,
    (),
    crate::mep_systems::set_type
);

edit_command!(
    SystemCreate,
    "system.create",
    "Make an MEP system",
    "Makes a duct or piping system (`kind`: duct, piping; power, data and switch systems come with circuits) of `element_ids` (terminals, fixtures, equipment) by their connectors of the system type's classification (`system_type_id`, by default the first member's classification's built-in type) (MEP-SYS-002). An element without such a free connector is refused. The name is `name` (unique within the classification) or the type's name and a number. Returns the system (an IfcDistributionSystem).",
    "Create System",
    crate::mep_systems::CreateParams,
    ElementId,
    crate::mep_systems::create
);

edit_command!(
    SystemAdd,
    "system.add",
    "Add elements to an MEP system",
    "Adds `element_ids` to a system by their connectors of its classification (MEP-SYS-002).",
    "Add To System",
    crate::mep_systems::MembersParams,
    (),
    crate::mep_systems::add
);

edit_command!(
    SystemRemove,
    "system.remove",
    "Remove elements from an MEP system",
    "Takes `element_ids` out of a system (MEP-SYS-002); equipment among them stops serving it.",
    "Remove From System",
    crate::mep_systems::MembersParams,
    (),
    crate::mep_systems::remove
);

edit_command!(
    SystemSelectEquipment,
    "system.select_equipment",
    "Set a system's equipment",
    "Sets the equipment that serves a system (MEP-SYS-002); it joins the system by its connector of the system's classification.",
    "Select Equipment",
    crate::mep_systems::EquipmentParams,
    (),
    crate::mep_systems::select_equipment
);

edit_command!(
    SystemDisconnectEquipment,
    "system.disconnect_equipment",
    "Disconnect a system's equipment",
    "Stops the equipment serving a system; it leaves the system (MEP-SYS-002).",
    "Disconnect Equipment",
    crate::mep_systems::SystemParams,
    (),
    crate::mep_systems::disconnect_equipment
);

edit_command!(
    SystemDivide,
    "system.divide",
    "Divide an MEP system",
    "Splits a system whose members form several separate networks into one system per network, named \"Name 1\", \"Name 2\", … (the first keeps the original's identity); the equipment goes with its network (MEP-SYS-002). Returns the systems.",
    "Divide System",
    crate::mep_systems::SystemParams,
    Vec<ElementId>,
    crate::mep_systems::divide
);

edit_command!(
    SystemSet,
    "system.set",
    "Rename an MEP system or change its type",
    "Renames a system (`name`, unique within its classification: \"A system with this name already exists\") or gives it another type of the same classification (`system_type_id`).",
    "Change System",
    crate::mep_systems::SetParams,
    (),
    crate::mep_systems::set
);

read_command!(
    SystemList,
    "system.list",
    "The MEP systems",
    "Every system (or those with `element_id`): name, classification, type, member ports and elements, and equipment.",
    crate::mep_systems::ListParams,
    Vec<crate::mep_systems::SystemInfo>,
    crate::mep_systems::list
);

read_command!(
    SystemUnassigned,
    "system.unassigned",
    "Connectors in no system",
    "Duct and pipe ports in no system, by domain (the System Browser's Unassigned node).",
    crate::mep_systems::Empty,
    std::collections::BTreeMap<String, Vec<(ElementId, usize)>>,
    crate::mep_systems::list_unassigned
);

read_command!(
    MepCheckSystems,
    "mep_check.systems",
    "Check duct or pipe systems",
    "Checks duct or pipe systems or circuits (`kind`: duct, pipe, circuit) (MEP-SYS-005); circuits: no panel, or a panel whose distribution system does not fit. Systems: systems not well connected (no equipment, or members not connected to it), flow and demand mismatches (a preset equipment flow unlike its preset terminals' total; a calculated outlet with nothing downstream) and flow direction mismatches (connected connectors both In or both Out). Each issue: kind, elements, connectors and message. Changes nothing.",
    crate::mep_systems::CheckParams,
    Vec<crate::mep_systems::Issue>,
    crate::mep_systems::check
);

read_command!(
    MepCheckDisconnects,
    "mep_check.show_disconnects",
    "Open connectors",
    "The open connectors of `domains` (duct, pipe, cable_tray, conduit; all when empty) (MEP-SYS-005): ports with no partner, with where each is.",
    crate::mep_systems::DisconnectsParams,
    Vec<crate::mep::Port>,
    crate::mep_systems::disconnects
);

edit_command!(
    MepNetworkCalculate,
    "mep_network.calculate",
    "Calculate pressure drop",
    "Calculates a duct or pipe system's network (`system_id`; every duct and pipe system when omitted, refusals then being warnings) from its equipment (MEP-CALC-002): each segment's and fitting's design flow, velocity, friction (Darcy–Weisbach; `equation` colebrook or haaland, the project's setting by default) and loss (segments by friction over their length, fittings by Riviera's coefficients of the velocity pressure, taps by the branch coefficient, terminals by their connector's coefficient or specific loss; overrides win), the critical path to the terminal with the highest loss, static pressures and terminals' excess pressure. Systems whose type calculates Flow Only get flows and velocities without losses. The results are kept on the system and its elements until their inputs change (then stale). Returns each system's critical loss and how many analytical segments it has.",
    "Calculate Network",
    crate::mep_network::CalculateParams,
    crate::mep_network::CalculateReport,
    crate::mep_network::calculate
);

read_command!(
    AnalyticalSegmentList,
    "analytical_segment.list",
    "A system's analytical segments",
    "The kept network results of a system (MEP-CALC-002): its analytical segments (one per segment and fitting: network id, size, flow m³/s, velocity m/s, length, friction Pa/m, coefficient, loss Pa, static pressure Pa, critical, overridden, branches), terminals (own and path loss, excess pressure), the critical path from the equipment, the critical loss and total flow, and `stale` when the model has changed since it was calculated. Refused when never calculated.",
    crate::mep_network::ListParams,
    crate::mep_network::NetworkResult,
    crate::mep_network::list
);

read_command!(
    SystemInspectorStart,
    "system_inspector.start",
    "Inspect a system's pressure",
    "Starts the System Inspector on a duct or pipe system (MEP-CALC-003): refused for fire protection, without equipment, unless its type's Calculations is All or Performance, with open connectors (\"System has open connectors: N. Run Show Disconnects\"), or while its results are stale (run mep_network.calculate). Returns its kept results with its sections: stretches of constant flow between junctions, each with its elements, flow, velocity, loss, static pressure in and out, critical flag, centreline and terminal; and terminals' excess pressure. In the window the inspector draws flow arrows, highlights the critical path and shows a section's values on hover; it changes nothing and ends when the model is edited.",
    crate::mep_network::InspectParams,
    crate::mep_network::NetworkResult,
    crate::mep_network::inspect
);

edit_command!(
    AnalyticalSegmentOverride,
    "analytical_segment.override",
    "Override a segment's loss",
    "Gives a duct or pipe segment or fitting a measured or given `loss` (Pa), or a fitting a `coefficient`, in place of the calculated one; `clear` removes them (MEP-CALC-002). The network's results become stale until it is calculated again; reports mark it overridden.",
    "Override Loss",
    crate::mep_network::OverrideParams,
    (),
    crate::mep_network::set_override
);

edit_command!(
    MepSettingsSetFrictionEquation,
    "mep_settings.set_friction_equation",
    "Set the friction equation",
    "Sets the project's friction equation for network calculations: colebrook (default) or haaland (MEP-CALC-002).",
    "Friction Equation",
    crate::mep_network::EquationParams,
    (),
    crate::mep_network::set_equation
);

edit_command!(
    PressureLossReportExport,
    "pressure_loss_report.export",
    "Write a pressure loss report",
    "Writes the pressure loss report of `system_ids` to `path` as `format` csv (SI base units, a header naming them; one row per segment, fitting, total and critical-path step) or html (the project's units) (MEP-CALC-004). `settings`: a `preset_id`, or `sections` (project, system, total, segments, fittings, critical_path; all by default), `without_fittings`, `without_critical_path`. Only systems whose type calculates All, with equipment, are reported; stale or missing results are calculated first (an undoable change). `overwrite` to replace a file.",
    "Pressure Loss Report",
    [Effect::Edit, Effect::FileWrite],
    crate::mep_network::ReportParams,
    crate::mep_network::ReportResult,
    crate::mep_network::export_report
);

edit_command!(
    PressureLossReportSavePreset,
    "pressure_loss_report.save_preset",
    "Save pressure loss report settings",
    "Saves report settings (sections, without_fittings, without_critical_path) as a named preset in the MEP settings, so a team uses one format (MEP-CALC-004). Returns its id.",
    "Report Preset",
    crate::mep_network::PresetParams,
    String,
    crate::mep_network::save_preset
);

edit_command!(
    AirTerminalPlace,
    "air_terminal.place",
    "Place an air terminal",
    "Places an air terminal (MEP-DUCT-009): a component of an Air Terminal type (`type_id`; diffusers, grilles, registers, louvres) at `point` on `level`, `offset` above it, turned by `rotation`. `flow` (m³/s) becomes its duct connector's preset flow. With `duct_id` (a straight level duct) it goes on the duct's bottom face at the point on its axis nearest `point`, its upward connector joined to a tap port the duct gains there. Its preset flow counts toward the supply, return or exhaust airflow of the room it stands in (`space.airflow`). Returns the terminal, the duct and the room.",
    "Air Terminal",
    crate::mep_equipment::AirTerminalParams,
    crate::mep_equipment::AirTerminalReport,
    crate::mep_equipment::place_air_terminal
);

read_command!(
    SpaceAirflow,
    "space.airflow",
    "Rooms' actual airflow",
    "Each room's actual supply, return and exhaust airflow (m³/s, MEP-DUCT-009): the preset flows of the air terminals standing in it, by their connectors' classification, with the terminals counted. `room_ids` narrows it; every room with terminals when empty. Room schedules show the same as Actual Supply, Return and Exhaust Airflow.",
    crate::mep_equipment::AirflowParams,
    Vec<crate::mep_equipment::SpaceAirflow>,
    crate::mep_equipment::airflow
);

edit_command!(
    MechEquipmentPlace,
    "mech_equipment.place",
    "Place mechanical equipment",
    "Places mechanical equipment (MEP-DUCT-009): a component of an air handler or other unitary equipment, VAV box, fan, boiler, chiller, pump or space heater (radiator) type at `point` on `level`, `offset` above it, turned by `rotation`; its connectors join those they meet. Returns its id.",
    "Mechanical Equipment",
    crate::mep_equipment::EquipmentParams,
    crate::id::ElementId,
    crate::mep_equipment::place_equipment
);

edit_command!(
    EquipmentSetCreate,
    "equipment_set.create",
    "Make an equipment set",
    "Groups two or more mechanical equipment units (`equipment_ids`, typically pumps) into a duty/standby set (MEP-DUCT-009): an IfcGroup with ObjectType EquipmentSet; `duty_ids` are on duty and the rest stand by. A unit is in one set at most. Only duty units count in `system.flow_totals`. Returns the set.",
    "Equipment Set",
    crate::mep_equipment::CreateSetParams,
    crate::id::ElementId,
    crate::mep_equipment::create_set
);

edit_command!(
    EquipmentSetAdd,
    "equipment_set.add",
    "Add units to an equipment set",
    "Adds `equipment_ids` to the set `set_id`, standing by unless `duty`.",
    "Add to Equipment Set",
    crate::mep_equipment::EditSetParams,
    (),
    crate::mep_equipment::add_to_set
);

edit_command!(
    EquipmentSetRemove,
    "equipment_set.remove",
    "Remove units from an equipment set",
    "Takes `equipment_ids` out of the set `set_id`; refused if no duty unit would be left.",
    "Remove from Equipment Set",
    crate::mep_equipment::EditSetParams,
    (),
    crate::mep_equipment::remove_from_set
);

edit_command!(
    EquipmentSetSetDuty,
    "equipment_set.set_duty",
    "Choose an equipment set's duty units",
    "Makes `duty_ids` (units of the set `set_id`) the duty units; the others stand by.",
    "Set Duty Units",
    crate::mep_equipment::SetDutyParams,
    (),
    crate::mep_equipment::set_duty
);

read_command!(
    EquipmentSetList,
    "equipment_set.list",
    "The equipment sets",
    "Every equipment set with its duty and standby units.",
    crate::builtin::NoParams,
    Vec<crate::mep_equipment::EquipmentSetInfo>,
    crate::mep_equipment::list_sets
);

read_command!(
    SystemFlowTotals,
    "system.flow_totals",
    "A system's flow totals",
    "A system's terminal flow (the preset flows of its terminals and fixtures, m³/s) and equipment flow (each unit's largest connector flow in the system); units standing by in an equipment set are listed but not counted (MEP-DUCT-009).",
    crate::mep_equipment::TotalsParams,
    crate::mep_equipment::FlowTotals,
    crate::mep_equipment::flow_totals
);

edit_command!(
    MepConnectInto,
    "mep.connect_into",
    "Connect a connector into a main",
    "Draws a duct or pipe (MEP-DUCT-009) from the open connector `connector_index` of `element_id` into the straight level main `target_id`, at the connector's size and the main's type: out along the connector (straight up or down to the main's height when it faces up or down), then square to the main, ending on its side, where the routing preferences put a tee or tap. Refused when the connector faces away from the main or the main does not pass it. Returns the run as `duct.create` does.",
    "Connect Into",
    crate::mep_equipment::ConnectIntoParams,
    crate::mep_runs::RunReport,
    crate::mep_equipment::connect_into
);

edit_command!(
    SystemZoneCreate,
    "system_zone.create",
    "Make a system-zone",
    "Makes a system-zone (MEP-ZONE-001): an IfcSpatialZone (THERMAL) on `level_id` marking the area an air system, water loop or zone equipment serves, either sketched (`boundary`, its corners in plan, metres) or covering the whole level (`whole_level`: the box round everything on it, kept up to date). `height` defaults to the next level (3 m on the top level). Every MEP space on the level inside or touching it is assigned to it. Returns its id.",
    "System-Zone",
    crate::system_zones::CreateParams,
    crate::id::ElementId,
    crate::system_zones::create
);

edit_command!(
    SystemZoneAssign,
    "system_zone.assign",
    "Assign a system-zone",
    "Assigns the system-zone `zone_id` to what serves it, `equipment_or_system_id`: a piece of mechanical equipment or an MEP system (an air system or a water loop); null clears it. In IFC the system serves the zone by IfcRelServicesBuildings, equipment is grouped into its IfcZone.",
    "Assign System-Zone",
    crate::system_zones::AssignParams,
    (),
    crate::system_zones::assign
);

edit_command!(
    SystemZoneSet,
    "system_zone.set",
    "Change system-zones",
    "Changes system-zones (`zone_ids`): `name`, a new `boundary` or `whole_level`, `height` (null follows the levels), the heating and cooling set points (°C), humidity limits (relative, %) and outdoor air per person (m³/s) and per area (m³/s per m²); null clears a value. The heating set point must be below the cooling one. Set points are written to Pset_SpaceThermalRequirements on each assigned space.",
    "Edit System-Zone",
    crate::system_zones::SetParams,
    (),
    crate::system_zones::set
);

read_command!(
    SystemZoneInfo,
    "system_zone.info",
    "System-zones",
    "Each system-zone's (`zone_ids`, or every one) name, level, whether it covers the whole level, outline, area and height, its assigned spaces (MEP spaces on its level inside or touching it) with their numbers, what serves it (equipment or system) and its set points.",
    crate::system_zones::InfoParams,
    Vec<crate::system_zones::ZoneInfo>,
    crate::system_zones::info_cmd
);

edit_command!(
    SystemZoneApplyConvert,
    "system_zone.apply_convert",
    "Replace legacy zones",
    "Replaces each legacy IfcZone (`zones[].legacy_id`) with a system-zone of its name on `level_id` with the given `boundary`, `height` and `props` (set points), as `system_zone.convert_legacy` works them out. One undo step. Returns the system-zones.",
    "Convert Zones",
    crate::system_zones::ApplyConvertParams,
    Vec<crate::id::ElementId>,
    crate::system_zones::apply_convert
);
