// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Site and massing commands: toposolids, property lines, alignments, locations and masses. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(ToposolidCreate),
        registry.add(ToposolidSetPoints),
        registry.add(ToposolidSubdivide),
        registry.add(ToposolidGraded),
        registry.add(ToposolidSimplify),
        registry.add(SiteSetSettings),
        registry.add(LocationSet),
        registry.add(LocationSetAll),
        registry.add(LocationGet),
        registry.add(CoordinatesSetSurveyPoint),
        registry.add(CoordinatesSetProjectBasePoint),
        registry.add(CoordinatesSetCrs),
        registry.add(CoordinatesReport),
        registry.add(PositionRotateTrueNorth),
        registry.add(PropertyLineCreate),
        registry.add(SiteComponentPlace),
        registry.add(ToposolidCutFill),
        registry.add(ToposolidInfo),
        registry.add(PropertyLineArea),
        registry.add(MassCreate),
        registry.add(MassAddForm),
        registry.add(MassSetForm),
        registry.add(MassSetFloors),
        registry.add(WallCreateByFace),
        registry.add(FloorCreateByMassFloor),
        registry.add(RoofCreateByFace),
        registry.add(CurtainSystemCreateByFace),
        registry.add(ElementUpdateToFace),
        registry.add(MassFloors),
        registry.add(MassFaces),
        registry.add(MassSelectDependents),
        registry.add(AlignmentCreate),
        registry.add(AlignmentPointAt),
        registry.add(AlignmentStationOf),
        registry.add(AlignmentList),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    MassCreate,
    "mass.create",
    "Create a mass",
    "An in-place mass (ARC-MASS-001) from forms as for inplace.create, plus `loft` forms (`profiles: [{offset, points}]`, stacked closed profiles with as many points).",
    "In-Place Mass",
    crate::masses::CreateParams,
    crate::id::ElementId,
    crate::masses::create
);

edit_command!(
    MassAddForm,
    "mass.add_form",
    "Add a form to a mass",
    "Adds a form to a mass; returns its index.",
    "Create Form",
    crate::masses::AddFormParams,
    usize,
    crate::masses::add_form
);

edit_command!(
    MassSetForm,
    "mass.set_form",
    "Stretch a mass form",
    "Changes an extrusion form's start and end offsets.",
    "Edit Form",
    crate::masses::SetFormParams,
    (),
    crate::masses::set_form
);

edit_command!(
    MassSetFloors,
    "mass.set_floors",
    "Set mass floors",
    "The levels a mass has floors on (ARC-MASS-002), or `all`. Floors appear where a ticked level crosses the mass (not at its top) and follow it.",
    "Mass Floors",
    crate::masses::SetFloorsParams,
    (),
    crate::masses::set_floors
);

edit_command!(
    WallCreateByFace,
    "wall.create_by_face",
    "Walls by face",
    "Walls on a mass's upright faces (`faces` by name, mass.faces) (ARC-MASS-003): along the face's bottom edge, as high as the face, on `location_line` (default the exterior finish face); they keep their face for element.update_to_face.",
    "Wall by Face",
    crate::masses::ByFaceParams,
    Vec<crate::id::ElementId>,
    crate::masses::walls_by_face
);

edit_command!(
    FloorCreateByMassFloor,
    "floor.create_by_mass_floor",
    "Floors by mass floor",
    "Floors on a mass's mass floors (at `level_ids`, or all) (ARC-MASS-003).",
    "Floor by Face",
    crate::masses::FloorsByMassParams,
    Vec<crate::id::ElementId>,
    crate::masses::floors_by_mass
);

edit_command!(
    RoofCreateByFace,
    "roof.create_by_face",
    "Roofs by face",
    "A roof slab `thickness` thick on each upward mass face (ARC-ROOF-003); they keep their face for element.update_to_face.",
    "Roof by Face",
    crate::masses::ByFaceParams,
    Vec<crate::id::ElementId>,
    crate::masses::roofs_by_face
);

edit_command!(
    CurtainSystemCreateByFace,
    "curtainsystem.create_by_face",
    "Curtain system by face",
    "A curtain system on mass faces (ARC-CW-007): a grid on each face (Grid 1 and Grid 2 rules, default Fixed Distance 1.5 m), panels and mullions, border mullions shared where faces meet.",
    "Curtain System",
    crate::masses::SystemParams,
    crate::id::ElementId,
    crate::masses::system_by_face
);

edit_command!(
    ElementUpdateToFace,
    "element.update_to_face",
    "Update to face",
    "Walls, roofs and curtain systems made by face take their mass faces as they are now (ARC-MASS-003); walls with a level top keep it.",
    "Update to Face",
    crate::masses::UpdateParams,
    (),
    crate::masses::update_to_face
);

read_command!(
    MassFloors,
    "mass.floors",
    "A mass's floors",
    "Its mass floors with area, perimeter, volume and exterior surface area (m², m, m³).",
    [Effect::Read],
    crate::masses::MassParams,
    Vec<crate::masses::MassFloor>,
    |store, p| crate::masses::floors_of(store, p)
);

read_command!(
    MassFaces,
    "mass.faces",
    "A mass's faces",
    "Its named planar faces with their points and outward normals, for the by-face commands.",
    [Effect::Read],
    crate::masses::MassParams,
    Vec<crate::masses::MassFace>,
    |store, p| crate::masses::faces_of(store, p)
);

read_command!(
    MassSelectDependents,
    "mass.select_dependents",
    "Elements made from a mass",
    "The walls, roofs and curtain systems made by face from the mass.",
    [Effect::Read],
    crate::masses::MassParams,
    Vec<crate::id::ElementId>,
    |store, p| crate::masses::dependents(store, p)
);

edit_command!(
    ToposolidCreate,
    "toposolid.create",
    "Create a toposolid",
    "Solid terrain (ARC-TOPO-001) on a level: a `boundary` (omitted: the points' outline) and `points` (x, y and height above the level), triangulated into its top; `thickness` below its lowest point (default 1 m).",
    "Toposolid",
    crate::toposolids::CreateParams,
    crate::id::ElementId,
    crate::toposolids::create
);

edit_command!(
    ToposolidSetPoints,
    "toposolid.set_points",
    "Edit toposolid points",
    "Adds or moves points (`points`: a point at the same x and y takes the new height), removes points (`remove`) and toggles locks (`lock`).",
    "Edit Points",
    crate::toposolids::SetPointsParams,
    (),
    crate::toposolids::set_points
);

edit_command!(
    ToposolidSubdivide,
    "toposolid.subdivide",
    "Sub-divide a toposolid",
    "A region of a toposolid's surface raised by `offset` (ARC-TOPO-002); negative excavates the toposolid there.",
    "Sub-Divide",
    crate::toposolids::SubdivideParams,
    crate::id::ElementId,
    crate::toposolids::subdivide
);

edit_command!(
    ToposolidGraded,
    "toposolid.create_graded_region",
    "Create a graded region",
    "A copy of a toposolid to grade (ARC-TOPO-003), with all its points (`copy`) or the perimeter's (`perimeter_only`); toposolid.cut_fill measures it against the original.",
    "Graded Region",
    crate::toposolids::GradedParams,
    crate::id::ElementId,
    crate::toposolids::create_graded
);

edit_command!(
    ToposolidSimplify,
    "toposolid.simplify",
    "Simplify a toposolid",
    "Removes interior points that change the surface least, to `target_points` or within `max_vertical_error` (ARC-TOPO-005); reports the points left and the deviation from the original points. Locked points stay.",
    "Simplify",
    crate::toposolids::SimplifyParams,
    crate::toposolids::Simplified,
    crate::toposolids::simplify
);

edit_command!(
    LocationSet,
    "location.set",
    "Set the project location",
    "The project's place on Earth (DM-LOC-001): `lat` and `lon` (degrees, north and east positive), `elevation` above sea level (m), `time_zone` (hours from UTC), `dst` (daylight saving) and a `place` name. Written to IfcSite RefLatitude, RefLongitude and RefElevation on save. Returns the location.",
    "Location",
    crate::location::SetParams,
    crate::location::Location,
    crate::location::set
);

edit_command!(
    LocationSetAll,
    "location.set_all",
    "Set location and coordinates",
    "Sets every location value at once (`location`: latitude, longitude, elevation, time_zone, daylight_saving, place, project_base_point, survey_point {point, shared}, true_north in degrees counter-clockwise from project north, crs as EPSG:nnnn), as one undo step. Returns the location.",
    "Location",
    crate::location::SetAllParams,
    crate::location::Location,
    crate::location::set_all
);

read_command!(
    LocationGet,
    "location.get",
    "Project location",
    "The project's location and coordinate systems: latitude, longitude, elevation, time zone, daylight saving, place, the project base point, the survey point with its shared coordinates, the angle to true north (degrees, counter-clockwise from project north) and the CRS.",
    crate::location::Empty,
    crate::location::Location,
    crate::location::get_cmd
);

edit_command!(
    CoordinatesSetSurveyPoint,
    "coordinates.set_survey_point",
    "Set the survey point",
    "Places the survey point at `point` (internal coordinates, m) with the shared coordinates `shared_coords` there (easting, northing, height, m) (DM-LOC-001). Shared coordinates elsewhere follow it and true north; with a CRS, the IFC map conversion is calculated from it.",
    "Survey Point",
    crate::location::SurveyParams,
    (),
    crate::location::set_survey
);

edit_command!(
    CoordinatesSetProjectBasePoint,
    "coordinates.set_project_base_point",
    "Set the project base point",
    "Places the project base point at `point` (internal coordinates, m): project coordinates are measured from it. `angle_to_true_north` (degrees, counter-clockwise from project north) sets true north too. No element moves.",
    "Project Base Point",
    crate::location::BaseParams,
    (),
    crate::location::set_base
);

edit_command!(
    CoordinatesSetCrs,
    "coordinates.set_crs",
    "Set the coordinate reference system",
    "Names the projected CRS of the shared coordinates by its EPSG code (`epsg_code`, such as EPSG:25832; null clears it). Its form is checked, not its existence. With it, IFC4 files get an IfcMapConversion to an IfcProjectedCRS on save.",
    "Coordinate System",
    crate::location::CrsParams,
    (),
    crate::location::set_crs
);

read_command!(
    CoordinatesReport,
    "coordinates.report",
    "Report coordinates",
    "A point's (`point`, internal coordinates, m) project coordinates (from the project base point) and shared coordinates (easting, northing, height, from the survey point and true north), with the CRS.",
    crate::location::ReportParams,
    crate::location::Report,
    crate::location::report
);

edit_command!(
    PositionRotateTrueNorth,
    "position.rotate_true_north",
    "Rotate true north",
    "Turns true north by `angle` degrees counter-clockwise (DM-LOC-001): IFC TrueNorth, shared coordinates and sun directions change, no element moves. Returns the new angle from project north.",
    "Rotate True North",
    crate::location::RotateParams,
    f64,
    crate::location::rotate_true_north
);

edit_command!(
    SiteSetSettings,
    "site.set_settings",
    "Set site settings",
    "Contours every `contour_interval` metres, passing through `passing_elevation` (ARC-TOPO-004).",
    "Site Settings",
    crate::toposolids::SettingsParams,
    (),
    crate::toposolids::set_settings
);

edit_command!(
    PropertyLineCreate,
    "propertyline.create",
    "Create a property line",
    "A property line (ARC-SITE-001) sketched as `points`, or a `table` of rows (distance, bearing like N 45°30'00\" E or an azimuth, line or arc with radius and side L or R) from `origin`; reports its area when it closes.",
    "Property Line",
    crate::property_lines::CreateParams,
    crate::property_lines::Created,
    crate::property_lines::create
);

edit_command!(
    SiteComponentPlace,
    "sitecomponent.place",
    "Place a site component",
    "A component (tree, bench, car) at `point`, standing on a toposolid (`host_id`, following its surface) or the level.",
    "Site Component",
    crate::toposolids::SiteComponentParams,
    crate::id::ElementId,
    crate::toposolids::place_component
);

read_command!(
    ToposolidCutFill,
    "toposolid.cut_fill",
    "Cut and fill",
    "A graded region's cut, fill and net against its original (m³), exact for the triangulated surfaces.",
    [Effect::Read],
    crate::toposolids::IdParams,
    crate::toposolids::CutFill,
    |store, p| crate::toposolids::cut_fill_of(store, p)
);

read_command!(
    ToposolidInfo,
    "toposolid.info",
    "Toposolid figures",
    "Its surface area in plan, volume, point count and (sub-divisions) excavated volume.",
    [Effect::Read],
    crate::toposolids::IdParams,
    crate::toposolids::TopoInfo,
    |store, p| crate::toposolids::info(store, p)
);

read_command!(
    PropertyLineArea,
    "propertyline.area",
    "A property line's area",
    "Its area if it closes (m²).",
    [Effect::Read],
    crate::property_lines::AreaParams,
    Option<f64>,
    |store, p| crate::property_lines::area_of(store, p)
);

edit_command!(
    AlignmentCreate,
    "alignment.create",
    "Create an alignment",
    "A route set out by chainage on a level (ARC-ALN-001): `points` of intersection in plan, a circular \
     curve of `radii[i]` at each interior point (0: none), chainage from `start_station` at the first point, \
     and an optional vertical `profile` of {station, elevation, curve?} with symmetric parabolic curves. \
     Radii too large for their legs are refused. The shared foundation for roads and guideway devices.",
    "New Alignment",
    crate::alignments::CreateParams,
    crate::alignments::Created,
    crate::alignments::create
);

read_command!(
    AlignmentPointAt,
    "alignment.point_at",
    "Point on an alignment at a chainage",
    "The plan point at `station` along an alignment, moved `offset` m to the left (negative: right), with its \
     elevation from the profile, the direction of travel and the grade (ARC-ALN-001).",
    crate::alignments::PointAtParams,
    crate::alignments::PointAt,
    crate::alignments::point_at
);

read_command!(
    AlignmentStationOf,
    "alignment.station_of",
    "Chainage and offset of a point",
    "The chainage of the nearest point on an alignment to `point`, and its offset to the left (negative: \
     right) (ARC-ALN-001).",
    crate::alignments::StationOfParams,
    crate::alignments::StationOf,
    crate::alignments::station_of
);

read_command!(
    AlignmentList,
    "alignment.list",
    "List the alignments",
    "Lists the model's alignments (ARC-ALN-001): level, length, start and end chainage, curves (radius, \
     length, chainages, turning left or right) and the elevation range of the profile.",
    Option<crate::alignments::NoParams>,
    Vec<crate::alignments::Info>,
    crate::alignments::list
);
