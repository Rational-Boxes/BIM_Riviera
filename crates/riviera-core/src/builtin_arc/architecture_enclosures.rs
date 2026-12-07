// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Glazed-enclosure and growing-environment commands: glazing and frame libraries, enclosures, greenhouses, sun control, PV arrays and weather. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(GlazingListTypes),
        registry.add(GlazingCreateType),
        registry.add(GlazingSetType),
        registry.add(FrameListTypes),
        registry.add(FrameCreateType),
        registry.add(FrameSetType),
        registry.add(GrowingLayout),
        registry.add(GrowingSetLayout),
        registry.add(GrowingSummary),
        registry.add(GrowingCrops),
        registry.add(EnclosureSetClimate),
        registry.add(EnclosureCropLight),
        registry.add(GrowingLights),
        registry.add(GrowingSetLights),
        registry.add(GrowingLightsSummary),
        registry.add(EnclosureSetScreens),
        registry.add(EnclosureScreenLibrary),
        registry.add(EnclosureHeatLoss),
        registry.add(EnclosureVentilation),
        registry.add(EnclosureCo2),
        registry.add(EnclosureHeating),
        registry.add(EnclosureHeatingPipes),
        registry.add(EnclosurePadAndFan),
        registry.add(EnclosureCreate),
        registry.add(EnclosureSet),
        registry.add(EnclosureDetach),
        registry.add(EnclosureGet),
        registry.add(EnclosureForms),
        registry.add(EnclosureSetVents),
        registry.add(WeatherApply),
        registry.add(WeatherSetDesign),
        registry.add(WeatherGet),
        registry.add(ShadingBaffles),
        registry.add(ShadingSunCheck),
        registry.add(PvArray),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


read_command!(
    GlazingListTypes,
    "glazing.list_types",
    "List glazing build-ups and types",
    "The glazing library (ARC-GLZ-003): build-ups with light and PAR transmission, haze, U-value, g-value, \
     safety class, thickness, weight and least pitch, and their sources; and the project's glazing types \
     with their values (Riviera_GlazingUnit).",
    crate::builtin::NoParams,
    crate::glazing_library::Listing,
    crate::glazing_library::list
);

edit_command!(
    GlazingCreateType,
    "glazing.create_type",
    "Make a glazing type from the library",
    "Makes (or finds) a glazing type of a library build-up (`glazing`), `for` a roof (Sloped Glazing) or a \
     wall (curtain wall), with bars `spacing` apart along and `rise` up; its values go in \
     Riviera_GlazingUnit and its U-value in the common property set the energy model reads.",
    "Glazing Type",
    crate::glazing_library::CreateParams,
    crate::id::ElementId,
    crate::glazing_library::create_type
);

edit_command!(
    GlazingSetType,
    "glazing.set_type",
    "Change a glazing type's values",
    "Sets a sloped glazing or curtain wall type's glazing values from a library build-up (`glazing`) and/or \
     `values` (`light`, `par`, `haze`, `u`, `g`, `safety`, `thickness`, `weight`, `min_pitch`, `structure`).",
    "Glazing Values",
    crate::glazing_library::SetParams,
    (),
    crate::glazing_library::set_type
);

read_command!(
    FrameListTypes,
    "frame.list_types",
    "List frame systems and types",
    "The frame library (ARC-GLZ-003): glazing bar systems (aluminium, galvanised steel, timber, uPVC) with \
     their material, finish, bar section and the deflection limit of members carrying glass, and their \
     sources; and the project's types with frame values (Riviera_FrameSystem): frame types and glazing \
     types made on a frame.",
    crate::builtin::NoParams,
    crate::frame_library::Listing,
    crate::frame_library::list
);

edit_command!(
    FrameCreateType,
    "frame.create_type",
    "Make a frame type from the library",
    "Makes (or finds, by `name`) an IfcMemberType of a library frame system (`frame`), its values in \
     Riviera_FrameSystem. A glazed enclosure's `frame_system` puts the same frame on its glazing types.",
    "Frame Type",
    crate::frame_library::CreateParams,
    crate::id::ElementId,
    crate::frame_library::create_type
);

edit_command!(
    FrameSetType,
    "frame.set_type",
    "Change a frame type's values",
    "Sets a frame type's values from a library frame system (`frame`) and/or `values` (`material`, \
     `finish`, `bar_width`, `bar_depth`, `deflection_ratio`, `deflection_max`).",
    "Frame Values",
    crate::frame_library::SetParams,
    (),
    crate::frame_library::set_type
);

edit_command!(
    GrowingLayout,
    "growing.layout",
    "Lay out a growing system in a glazed enclosure",
    "Growing Layout (ARC-GLZ-005): fills an enclosure's floor with a `system` (benches, rolling_benches, \
     ebb_flow, nft) bay by bay between its posts: pieces `width` wide, `aisle` apart, run `direction` \
     across (from the side walls to a `main_aisle` along the middle) or along the length, `clearance` from \
     walls and posts, the growing surface `height` up; NFT channels fall `slope` and run at most 12 m. \
     Each piece is its own element; the layout follows its enclosure. Returns the layout.",
    "Growing Layout",
    crate::growing::LayoutParams,
    crate::id::ElementId,
    crate::growing::layout
);

edit_command!(
    GrowingSetLayout,
    "growing.set_layout",
    "Change a growing layout",
    "Changes a layout's system or sizes (as `growing.layout`); its pieces are laid out again.",
    "Edit Growing Layout",
    crate::growing::SetParams,
    (),
    crate::growing::set_layout
);

read_command!(
    GrowingSummary,
    "growing.summary",
    "Summarise a growing layout",
    "A layout's system, number of pieces, growing area, floor area and share (percent), and for NFT the \
     longest run.",
    crate::growing::SummaryParams,
    crate::growing::Summary,
    crate::growing::summary
);

read_command!(
    GrowingCrops,
    "growing.crops",
    "List the crop presets",
    "The crop presets for a growing climate (ARC-GLZ-008), from public extension sources: the least and \
     target daily light integral (mol·m⁻²·d⁻¹), day and night air temperature (°C), relative humidity \
     (percent), CO₂ set point with the vents shut (ppm) and the longest day under lamps (hours). Provisional.",
    crate::builtin::NoParams,
    Vec<crate::hothouse::Crop>,
    crate::hothouse::list_crops
);

edit_command!(
    EnclosureSetClimate,
    "enclosure.set_climate",
    "Set a glazed enclosure's growing climate",
    "Growing Climate (ARC-GLZ-008): a `crop` preset's values (growing.crops), or the enclosure's own, with \
     any of `target_dli`, `day_temperature` and `night_temperature` (°C), `humidity` ([least, most] \
     percent), `co2` (ppm) and `photoperiod` (hours) over them; written as Riviera_GrowingClimate. \
     `clear` removes it.",
    "Set Growing Climate",
    crate::hothouse::SetClimateParams,
    (),
    crate::hothouse::set_climate
);

read_command!(
    EnclosureCropLight,
    "enclosure.crop_light",
    "Report the crop's daily light month by month",
    "Crop Light (ARC-GLZ-009): each month's outdoor daily light integral (from the weather file's global \
     radiation, else the extraterrestrial radiation at the site's latitude × a `clearness` index, 0.5 by \
     default, or `outdoor_dli` given), the light through the roof glazing and past its bars, the grow \
     lights' addition over the photoperiod, and against the climate's target; the darkest month and the \
     lamp PPFD it needs.",
    crate::hothouse::CropLightParams,
    crate::hothouse::CropLight,
    crate::hothouse::crop_light
);

edit_command!(
    GrowingLights,
    "growing.lights",
    "Lay out grow lights in a glazed enclosure",
    "Grow Lights (ARC-GLZ-009): top-lights (IfcLightFixture) hung `height` above the floor on a grid \
     across each span, enough that their photons (`photon_flux` µmol/s each, × `maintenance`) give a mean \
     of `target_ppfd` over the floor; the target defaults to the climate's need in the darkest month \
     (else 110 µmol·m⁻²·s⁻¹). Each fixture is its own element; the layout follows its enclosure. Returns \
     the layout.",
    "Grow Lights",
    crate::hothouse::LightsParams,
    crate::id::ElementId,
    crate::hothouse::lights
);

edit_command!(
    GrowingSetLights,
    "growing.set_lights",
    "Change a grow-light layout",
    "Changes a grow-light layout's fixture, target, height or maintenance factor (as `growing.lights`); its \
     fixtures are laid out again.",
    "Edit Grow Lights",
    crate::hothouse::SetLightsParams,
    (),
    crate::hothouse::set_lights
);

read_command!(
    GrowingLightsSummary,
    "growing.lights_summary",
    "Summarise a grow-light layout",
    "A grow-light layout's fixtures, target and mean PPFD, power and power density, photon efficacy, the \
     DLI the lamps add over the photoperiod, and warnings (efficacy below 2.3 µmol/J).",
    crate::hothouse::LightsSummaryParams,
    crate::hothouse::LightsSummary,
    crate::hothouse::lights_summary
);

edit_command!(
    EnclosureSetScreens,
    "enclosure.set_screens",
    "Set a glazed enclosure's screens",
    "Screens (ARC-GLZ-010): up to three energy, shade or blackout `screens` ({kind, material?}; a library \
     material, the kind's default when absent), drawn flat under the gutters span by span (IfcShadingDevice \
     with Riviera_Screen), the first 250 mm under the eaves and each next 50 mm lower. [] removes them. Not \
     in tunnels yet.",
    "Set Screens",
    crate::hothouse::SetScreensParams,
    (),
    crate::hothouse::set_screens
);

read_command!(
    EnclosureScreenLibrary,
    "enclosure.screen_library",
    "List the screen materials",
    "The screen materials (ARC-GLZ-010): name, kind, light transmission, energy saving while closed, porous, \
     sources. Provisional values from public extension data.",
    crate::builtin::NoParams,
    Vec<crate::hothouse::ScreenMaterial>,
    crate::hothouse::list_screens
);

read_command!(
    EnclosureHeatLoss,
    "enclosure.heat_loss",
    "Estimate a glazed enclosure's heat loss",
    "Quick heat loss (ARC-GLZ-011) by the published greenhouse table method: Q = Σ(U·A)·C·W·ΔT + \
     0.33·N·V·ΔT watts, U·A by part (roof and wall glazing from their types, knee walls from their wall \
     types), C the frame's construction factor, W the wind factor for `wind` m/s, N air changes per hour \
     (`air_changes`, else by glazing), V the volume, ΔT from `inside` (the climate's night temperature, \
     else 15 °C) and `outside` (the weather's heating design temperature) in °C. With an energy screen, the \
     loss with it closed too.",
    crate::hothouse::HeatLossParams,
    crate::hothouse::HeatLoss,
    crate::hothouse::heat_loss
);

read_command!(
    EnclosureVentilation,
    "enclosure.ventilation",
    "Size a glazed enclosure's ventilation",
    "Ventilation sizing (ARC-GLZ-012) by the published rules: fan airflow at 8 cfm/ft² of floor (10 in a hot \
     `climate`, ¾ when not used in summer), raised for `elevation` and 15 % with `pads`; the fan count for \
     `fan_airflow` m³/s fans of `fan_diameter` m; inlets at least 1.25 × the fans' face area; pad area at \
     1.27 m/s (100 mm) or 2.03 m/s (150 mm) face velocity against 1 m² per 20 m² of floor; HAF and winter \
     airflow; the natural vents as a share of the floor against 15–20 %, with notes.",
    crate::hothouse::VentilationParams,
    crate::hothouse::Ventilation,
    crate::hothouse::ventilation
);

read_command!(
    EnclosureCo2,
    "enclosure.co2",
    "Size a glazed enclosure's CO₂ enrichment",
    "CO₂ enrichment sizing (ARC-GLZ-013): the supply to hold `setpoint` ppm (the climate's, else 1,000) with \
     the vents shut, by `glazing` (glass 0.50–0.60, plastic 0.25–0.35 kg/h per 100 m² at 1,300 ppm, scaled \
     to the set point's excess over 400 ppm), the natural-gas burner capacity (glass 30–36, plastic 15–18 kW \
     per 1,000 m²), the gas and water at that supply, and the control and safety notes.",
    crate::hothouse::Co2Params,
    crate::hothouse::Co2,
    crate::hothouse::co2
);

read_command!(
    EnclosureHeating,
    "enclosure.heating",
    "Size a glazed enclosure's heating",
    "Heating sizing (ARC-GLZ-014) from the quick heat loss (`inside`, `outside`, `wind` as \
     enclosure.heat_loss): unit heaters (at least one per 18 m of length, `heater_kw` each, 3.5–205 kW), \
     perimeter fin pipe at 1.15 kW/m and its runs round the house, under-bench fin pipe at 0.15 kW/m and the \
     runs the growing layout's benches take, root-zone heat at 63 W/m² over the growing area and its share \
     of the load, with notes.",
    crate::hothouse::HeatingParams,
    crate::hothouse::Heating,
    crate::hothouse::heating
);

edit_command!(
    EnclosureHeatingPipes,
    "enclosure.heating_pipes",
    "Lay a glazed enclosure's heating pipes",
    "Heating pipes laid out (ARC-GLZ-016): `system` `perimeter` lays fin pipe in `runs` loops (default the \
     heating sizing's, rounded up, for `outside`) round the inside of the walls, `offset` in (0.15 m), the \
     lowest `height` above the floor (0.3 m) and the rest 0.15 m above one another; `under_bench` lays \
     `runs` (4 under a bench 1.5 m wide or more, else 2) along each bench of the growing layouts, 0.3 m \
     below their tops. Pipe runs of `diameter` (1¼ in steel, 42.2 mm) in the hydronic supply system, \
     replacing the ones this system laid before (`remove` takes them away). Returns the runs, segments, fittings, length and output \
     at the fin-pipe rating.",
    "Heating Pipes",
    crate::hothouse::HeatingPipesParams,
    crate::hothouse::HeatingPipes,
    crate::hothouse::heating_pipes
);

edit_command!(
    EnclosurePadAndFan,
    "enclosure.pad_and_fan",
    "Lay a glazed enclosure's pad-and-fan cooling",
    "Pad-and-fan cooling laid out (ARC-GLZ-017) from the ventilation sizing (enclosure.ventilation: `climate`, \
     `fan_airflow`, `fan_size` 1.22 m, `pads` 100 or 150 mm): exhaust fans (IfcFan) spread across the far end \
     wall and the evaporative pad (IfcEvaporativeCooler) centred on the near one, `pad_height` high (1.5 m), its \
     length the pad area over its height (`reversed` swaps the ends). They follow the enclosure, replace its \
     earlier pad and fans, and `remove` takes them away. Returns the layout, fans, airflow, pad area and \
     length, with notes (a pad longer than the end wall, a house over 61 m long).",
    "Pad and Fan Cooling",
    crate::hothouse::CoolingParams,
    crate::hothouse::Cooling,
    crate::hothouse::pad_and_fan
);

edit_command!(
    EnclosureCreate,
    "enclosure.create",
    "Create a glazed enclosure",
    "Glazed Enclosure (ARC-GLZ-001/002): a greenhouse made of ordinary elements from a `form` (gable, \
     multispan, venlo) on a level: `length` along the ridges from `origin` at `rotation`, `span` of each \
     roof (Venlo: the truss width) and `spans` (Venlo: trusses; `peaks` roofs per truss), `bay`, `eave` \
     (gutter) height, `pitch`, optional `knee` wall and `gutters`. Makes sloped-glazing roofs, curtain-wall \
     sides and ends (the ends filling the gables), knee walls and eaves and valley gutters, and returns the \
     enclosure.",
    "Glazed Enclosure",
    crate::enclosures::CreateParams,
    crate::id::ElementId,
    crate::enclosures::create
);

edit_command!(
    EnclosureSet,
    "enclosure.set",
    "Change a glazed enclosure",
    "Changes an enclosure's parameters (as `enclosure.create`); its parts are built again.",
    "Edit Glazed Enclosure",
    crate::enclosures::SetParams,
    (),
    crate::enclosures::set
);

edit_command!(
    EnclosureDetach,
    "enclosure.detach",
    "Detach parts from their enclosure",
    "Leaves the parts as they are, no longer rebuilt (or deleted) with their enclosure.",
    "Detach from Enclosure",
    crate::enclosures::DetachParams,
    (),
    crate::enclosures::detach
);

read_command!(
    EnclosureGet,
    "enclosure.get",
    "Read a glazed enclosure",
    "An enclosure's form and parameters, width, ridge height and floor area, and its parts by kind.",
    crate::enclosures::GetParams,
    crate::enclosures::Info,
    crate::enclosures::get
);

edit_command!(
    EnclosureSetVents,
    "enclosure.set_vents",
    "Lay out an enclosure's vents",
    "Vents (ARC-GLZ-004): `kind` roof (ridge vents; a sawtooth's vertical faces) or side (bands along \
     the side walls' tops) laid out to `target_percent` of the floor area (0 for none), and how every \
     vent opens: the design `opening_angle`, `discharge` coefficient and `actuator`. The free and \
     effective vent areas are in `enclosure.get` and Riviera_Vent.",
    "Vents",
    crate::enclosures::SetVentsParams,
    (),
    crate::enclosures::set_vents
);

read_command!(
    EnclosureForms,
    "enclosure.forms",
    "List glazed enclosure forms",
    "The forms `enclosure.create` takes and each one's defaults (provisional, EXPERT_REVIEW E-44).",
    crate::builtin::NoParams,
    Vec<crate::enclosures::FormInfo>,
    crate::enclosures::forms
);

edit_command!(
    PvArray,
    "pv.array",
    "Place a rooftop PV array",
    "Fills a roof (MEP-ELEC-022) with rows of photovoltaic modules: the level's floors (or `outline`) less a `setback` from the edge (4 ft), kept `clearance` (1.2 m) from everything standing on it (roofs and glazing, equipment, lift overruns), the modules (`module` {width, length, watts}, default 1.722 × 1.134 m, 400 W) tilted `tilt` (10°) facing `azimuth` (default the equator), `gap` apart in rows `row_pitch` apart (default clear of the next row's shadow at noon on the winter solstice). An IfcSolarDevice (SOLARPANEL). Returns the modules, rows, kWp, area, pitch and what it kept clear of.",
    "PV Array",
    crate::pv_arrays::ArrayParams,
    crate::pv_arrays::Array,
    crate::pv_arrays::array
);

edit_command!(
    ShadingBaffles,
    "shading.baffles",
    "Place sun-control baffles",
    "Rows of blades (ARC-GLZ-019) filling the region `outline` with their tops `height` above `level`: running along `direction` (default 0), `spacing` apart (0.6 m), `depth` deep (0.4 m), `thickness` thick (25 mm), tilted `tilt` from vertical (default 0). An IfcShadingDevice (Baffle). Returns it, the blades and their length, and the cut-off profile angles from vertical each side.",
    "Baffles",
    crate::sun_control::BafflesParams,
    crate::sun_control::Baffles,
    crate::sun_control::baffles
);

read_command!(
    ShadingSunCheck,
    "shading.sun_check",
    "Check the sun on areas",
    "Follows the sun hour by hour on `days` (default 21 March, June, September and December) at the project's location, from points on each area (pools' water, rooms' floors, or `areas` by outline and height) toward the sun, cutting each ray to what the baffle arrays it crosses let through. Returns each area's share of the clear sky's direct sun (weighted by the sun's height), its peak hour and the hours, held to `max_share` (default 0.25).",
    [Effect::Read],
    crate::sun_control::SunCheckParams,
    crate::sun_control::SunCheck,
    |store, p| crate::sun_control::sun_check(store, Some(p))
);

edit_command!(
    WeatherApply,
    "weather.apply",
    "Apply a weather file",
    "Keeps an imported weather file (`file`) with its station, period and derived design conditions (`epw`, as `weather.import` reads them) (ANA-EM-001); the user's overrides stay. With `set_location`, the project takes the station's latitude, longitude, elevation and time zone. Use `weather.import` to read a file.",
    "Weather",
    crate::weather::ApplyParams,
    crate::weather::Weather,
    crate::weather::apply
);

edit_command!(
    WeatherSetDesign,
    "weather.set_design",
    "Set design conditions",
    "The user's design conditions over the weather file's (`overrides`: heating_dry_bulb, cooling_dry_bulb, cooling_wet_bulb in °C, daily_range in K, clearness 0–1; a missing value follows the file). Overrides survive importing the file again. Returns the weather.",
    "Design Conditions",
    crate::weather::DesignParams,
    crate::weather::Weather,
    crate::weather::set_design
);

read_command!(
    WeatherGet,
    "weather.get",
    "Weather and design conditions",
    "The project's weather file, station, period of record, the design conditions derived from the file, the user's overrides, and a revision bumped on every change (ANA-EM-001).",
    crate::weather::Empty,
    crate::weather::Weather,
    crate::weather::get_cmd
);
