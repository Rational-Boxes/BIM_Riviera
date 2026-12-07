// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Environmental-analysis commands reached through MEP: energy model, annual energy, daylight, solar, embodied carbon and gbXML. Thin registration shims over the domain modules; see `crate::builtin_mep` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(CarbonAddLibrary),
        registry.add(CarbonMatch),
        registry.add(CarbonAutoMatch),
        registry.add(CarbonMaterials),
        registry.add(CarbonRecord),
        registry.add(SolarRecord),
        registry.add(EnergyModelGet),
        registry.add(EnergyRecord),
        registry.add(EnergyResultsCmd),
        registry.add(DaylightRecord),
        registry.add(DaylightResultsCmd),
        registry.add(GbxmlApplyLoads),
        registry.add(EnergyModelSummary),
        registry.add(EnergyModelSetThermal),
        registry.add(SolarResults),
        registry.add(CarbonResults),
    ];
    for r in results {
        r.expect("MEP commands are valid");
    }
}


edit_command!(
    CarbonAddLibrary,
    "embodied_carbon.add_library",
    "Add an emission factor library",
    "Adds emission factors to the project (ANA-CARB-001): `name`, `file` and `factors` [{id, name, class, unit (kg, m3, m2, piece), stages {a1_a3, a4, a5, c1_c4, d, biogenic} in kg CO2e per unit, density, service_life, source, valid_until}]. A library of the same name is replaced, keeping its id and the matches. Use embodied_carbon.import_factors to read a CSV. Returns its id.",
    "Emission Factors",
    crate::embodied_carbon::AddLibraryParams,
    String,
    crate::embodied_carbon::add_library
);

edit_command!(
    CarbonMatch,
    "embodied_carbon.match",
    "Match a material to a factor",
    "Matches the project material `material` (by name) to the factor `factor_ref` (library_id/factor_id), or unmatches it with null (ANA-CARB-001).",
    "Match Material",
    crate::embodied_carbon::MatchParams,
    (),
    crate::embodied_carbon::match_material
);

edit_command!(
    CarbonAutoMatch,
    "embodied_carbon.auto_match",
    "Propose factors for materials",
    "Proposes a factor for each unmatched material, the one whose name or class shares the most words with the material's name (ANA-CARB-001); with `apply` the proposals become matches. Materials no factor shares a word with stay unmatched. Returns material → factor_ref.",
    "Auto-match Materials",
    crate::embodied_carbon::AutoMatchParams,
    std::collections::BTreeMap<String, String>,
    crate::embodied_carbon::auto_match
);

read_command!(
    CarbonMaterials,
    "embodied_carbon.materials",
    "Materials for embodied carbon",
    "The project's materials in walls (layers less openings), floors, ceilings and roofs (ANA-CARB-001): each with its volume (m3), the elements it is in, matched or unmatched, its factor, and a proposal when unmatched.",
    crate::embodied_carbon::Empty,
    Vec<crate::embodied_carbon::MaterialRow>,
    crate::embodied_carbon::materials
);

edit_command!(
    EnergyRecord,
    "energy.record",
    "Record an annual energy run",
    "Keeps a finished annual energy run (ANA-ENV-005) on the project (the last ten): the analysis.energy job's results (monthly and annual heating and cooling loads, delivered heating, cooling, lighting and equipment energy, electricity, gas and operational carbon; EUI; peaks; each space's loads), its options, key map, weather revision and input hash. energy.collect calls it.",
    "Annual Energy",
    crate::annual_energy::RecordParams,
    crate::annual_energy::EnergyRun,
    crate::annual_energy::record
);

read_command!(
    EnergyResultsCmd,
    "energy.results",
    "Annual energy results",
    "An annual energy run's (`run_id`, else the latest) results: the options, the twelve months' and the year's end uses (kWh: heating_load, cooling_load, heating, cooling, lighting, equipment, electricity, gas; carbon kg CO2e, null without a grid factor), floor area, EUI (kWh/m2 a year), building peaks (W) and each space's annual loads and peaks.",
    crate::annual_energy::ReportParams,
    crate::annual_energy::Report,
    crate::annual_energy::report
);

edit_command!(
    DaylightRecord,
    "daylight.record",
    "Record a daylight study",
    "Keeps a finished daylight factor study (ANA-LIGHT-002, ANA-ENV-006) on the project (the last five): the analysis.daylight job's results (per space: sensor points and daylight factors, average, minimum, maximum, uniformity, share at the threshold, reflected component), its options, key map and input hash. daylight.collect calls it.",
    "Daylight Factor",
    crate::daylight::RecordParams,
    crate::daylight::DaylightStudy,
    crate::daylight::record
);

read_command!(
    DaylightResultsCmd,
    "daylight.results",
    "Daylight study results",
    "A daylight factor study's (`study_id`, else the latest) report: the options, the threshold, the sensor-weighted average and share of sensors at the threshold, and each space's sensor count, average, minimum, maximum, uniformity (minimum ÷ average), share at the threshold and reflected component (per cent).",
    crate::daylight::ReportParams,
    crate::daylight::Report,
    crate::daylight::report
);

edit_command!(
    GbxmlApplyLoads,
    "gbxml.apply_loads",
    "Apply gbXML loads",
    "Writes design loads read from a gbXML file (ANA-EM-004) onto the matching spaces: `spaces` (id, name, heating, cooling, cooling_sensible in W; heating_airflow, cooling_airflow in L/s), matched by id (sp- + GlobalId with $ as -), then by name and number, into Pset_SpaceThermalDesign; keeps the import's record (file, time, matched count, unmatched ids). gbxml.import_loads calls it.",
    "Import gbXML Loads",
    crate::gbxml::ApplyParams,
    crate::gbxml::ImportReport,
    crate::gbxml::apply
);

read_command!(
    EnergyModelGet,
    "energy_model.get",
    "The energy model",
    "The simplified energy model (ANA-EM-003, ANA-ENV-003), derived from the MEP spaces now: each placed, enclosed space as an analytical space (area, volume, height, system-zone) with its surfaces: exterior and interior walls (interior when another space lies beyond, with that space as `adjacent`), windows and doors in exterior walls, slab on grade or interior floor, roof or interior ceiling, air boundaries at separation lines; each with area, U-value (the type's ThermalTransmittance, else a class default), outward normal, element and outline.",
    crate::energy_model::Empty,
    crate::energy_model::EnergyModel,
    crate::energy_model::get
);

read_command!(
    EnergyModelSummary,
    "energy_model.summary",
    "Energy model summary",
    "The energy model's spaces, skipped spaces, area by surface class, surfaces still on default U-values, UA to the outside (W/K) and window-to-wall ratio.",
    crate::energy_model::Empty,
    crate::energy_model::Summary,
    crate::energy_model::summary
);

edit_command!(
    EnergyModelSetThermal,
    "energy_model.set_thermal",
    "Set a type's thermal values",
    "Sets an element type's U-value (`u_value`, W/m²K, written as ThermalTransmittance in its common property set: Pset_WallCommon, Pset_WindowCommon, Pset_DoorCommon, Pset_SlabCommon or Pset_RoofCommon, so it goes to IFC) and, for windows, the solar heat gain coefficient (`shgc`, Pset_DoorWindowGlazingType.SolarHeatGainTransmittance); null clears a value (the class default is used).",
    "Thermal Values",
    crate::energy_model::ThermalParams,
    (),
    crate::energy_model::set_thermal
);

edit_command!(
    SolarRecord,
    "solar.record",
    "Record a solar study",
    "Keeps a finished solar study (ANA-SOLAR-001, ANA-ENV-002): the analysis.solar job's `results` (per face: grid points and kWh/m² values, area, mean, total, PV energy, cost and payback), its type, period, grid, PV settings and the hash of its inputs. solar.collect calls it; the last ten studies are kept. Returns the study.",
    "Solar Study",
    crate::solar::RecordParams,
    crate::solar::Study,
    crate::solar::record
);

read_command!(
    SolarResults,
    "solar.results",
    "Solar study results",
    "A solar study's (`study_id`, else the latest) per-face results: element, area (m²), mean insolation (kWh/m²), total (kWh), and for PV studies kWh a year, cost and simple payback; with the period, sun hours and totals.",
    crate::solar::ResultsParams,
    crate::solar::StudyReport,
    crate::solar::results
);

edit_command!(
    CarbonRecord,
    "embodied_carbon.record",
    "Record an embodied carbon run",
    "Keeps a finished embodied carbon run (ANA-CARB-001, ANA-ENV-001): the `results` of an analysis.carbon job, its distillation's `key_map` (element key → GlobalId) and `inputs`, the `factors` used and the `options`. embodied_carbon.collect calls it; the last ten runs are kept. Returns the run.",
    "Embodied Carbon",
    crate::embodied_carbon::RecordParams,
    crate::embodied_carbon::Run,
    crate::embodied_carbon::record
);

read_command!(
    CarbonResults,
    "embodied_carbon.results",
    "Embodied carbon results",
    "A run's (`run_id`, else the latest) totals by stage, results by category, material and element, excluded materials and the unmatched share (ANA-CARB-001), with the elements whose inputs changed since (stale) and whether the matched factors changed.",
    crate::embodied_carbon::ResultsParams,
    crate::embodied_carbon::Results,
    crate::embodied_carbon::results
);
