// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Project-data commands registered with MEP: project globals/parameters, classification, space types, paths of travel, product documentation and standards transfer. Thin registration shims over the domain modules; see `crate::builtin_mep` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(SpaceTypeCreate),
        registry.add(BuildingTypeCreate),
        registry.add(SpaceTypeSet),
        registry.add(SpaceTypeDelete),
        registry.add(SpaceTypeList),
        registry.add(SpaceSetType),
        registry.add(BuildingSetType),
        registry.add(SpaceSeparatorCreate),
        registry.add(PathOfTravelCreate),
        registry.add(PathOfTravelUpdate),
        registry.add(PathOfTravelWaypoint),
        registry.add(PathOfTravelList),
        registry.add(RouteSettingsSet),
        registry.add(RouteSettingsGet),
        registry.add(DocsSetLink),
        registry.add(DocsUnlink),
        registry.add(DocsSetValues),
        registry.add(DocsMaterials),
        registry.add(DocsReplaceAll),
        registry.add(GlobalCreate),
        registry.add(GlobalSet),
        registry.add(GlobalDelete),
        registry.add(GlobalAssociate),
        registry.add(GlobalDissociate),
        registry.add(GlobalLabelDimension),
        registry.add(GlobalList),
        registry.add(GlobalSelectDriven),
        registry.add(FormulaValidate),
        registry.add(ClassificationCreate),
        registry.add(ClassificationAssign),
        registry.add(ClassificationUnassign),
        registry.add(ClassificationDelete),
        registry.add(ClassificationList),
        registry.add(ClassificationSearch),
        registry.add(ClassificationOf),
        registry.add(KeynotesSet),
        registry.add(KeynotesList),
        registry.add(StandardsApply),
    ];
    for r in results {
        r.expect("MEP commands are valid");
    }
}


edit_command!(
    SpaceTypeCreate,
    "space_type.create",
    "Make a space type",
    "Makes a space type (MEP-SET-004) for rooms' design loads: `name`, `values` (lighting_load_density and power_load_density W/m², area_per_person m², sensible_heat_per_person and latent_heat_per_person W, plenum_lighting 0–1, occupancy_schedule, lighting_schedule, power_schedule, heating_set_point and cooling_set_point °C, outside_air_per_person L/s and outside_air_per_area L/s·m², opening_time and closing_time \"08:00\"), or `from` another type's (Duplicate). Kept in the RXD document rxd:analysis. Returns its id.",
    "Space Type",
    crate::space_types::CreateParams,
    String,
    crate::space_types::create_space
);

edit_command!(
    BuildingTypeCreate,
    "building_type.create",
    "Make a building type",
    "Makes a building type (MEP-SET-004) with the same values as `space_type.create`. Returns its id.",
    "Building Type",
    crate::space_types::CreateParams,
    String,
    crate::space_types::create_building
);

edit_command!(
    SpaceTypeSet,
    "space_type.set",
    "Change a building or space type",
    "Renames (`name`) or changes the `values` of a building or space type (`which`: building | space; `type_id`: its id or name).",
    "Building/Space Type Settings",
    crate::space_types::SetParams,
    (),
    crate::space_types::set
);

edit_command!(
    SpaceTypeDelete,
    "space_type.delete",
    "Delete a building or space type",
    "Deletes a building or space type (`which`, `type_id`); refused while rooms or buildings use it, naming how many (\"The space type \\\"Office\\\" cannot be deleted: 12 spaces use it\").",
    "Delete Space Type",
    crate::space_types::DeleteParams,
    (),
    crate::space_types::delete
);

read_command!(
    SpaceTypeList,
    "space_type.list",
    "Building or space types",
    "The building or space types (`which`) with their values and how many buildings or rooms use each.",
    crate::space_types::ListParams,
    Vec<crate::space_types::TypeInfo>,
    crate::space_types::list
);

edit_command!(
    SpaceSetType,
    "space.set_type",
    "Give rooms a space type",
    "Gives the rooms `element_ids` the space type `type_id` (id or name); none clears it.",
    "Set Space Type",
    crate::space_types::AssignParams,
    (),
    crate::space_types::assign_space
);

edit_command!(
    BuildingSetType,
    "building.set_type",
    "Give a building a building type",
    "Gives the buildings `element_ids` the building type `type_id` (id or name); none clears it.",
    "Set Building Type",
    crate::space_types::AssignParams,
    (),
    crate::space_types::assign_building
);

edit_command!(
    PathOfTravelCreate,
    "path_of_travel.create",
    "Make a path of travel",
    "The shortest walking route (ANA-ROUTE-001) in the plan view `view_id` from `start` to `end` through `waypoints` in order, keeping the clearance from obstacles in the analysis zone: walls (doors passable, windows not) and components reaching into the zone, except ignored categories (route_settings). One level; stairs and ramps are not followed. Kept as a view annotation with its route, length and time (length ÷ walking speed). Refused when no route keeps clear. Returns the path.",
    "Path of Travel",
    crate::path_of_travel::CreateParams,
    crate::id::ElementId,
    crate::path_of_travel::create
);

edit_command!(
    PathOfTravelUpdate,
    "path_of_travel.update",
    "Update paths of travel",
    "Works the routes of paths of travel out again after the model changed: `ids`, or every path of `view_id` (or of the model) when empty. Returns the paths whose route changed.",
    "Update Paths of Travel",
    crate::path_of_travel::UpdateParams,
    Vec<crate::id::ElementId>,
    crate::path_of_travel::update
);

edit_command!(
    PathOfTravelWaypoint,
    "path_of_travel.add_waypoint",
    "Add a waypoint to a path of travel",
    "Adds the waypoint `point` to the path `id` at `index` among its waypoints (the end when omitted), or with `remove` removes the waypoint at `index`; the route is worked out again. Returns its length.",
    "Path Waypoint",
    crate::path_of_travel::WaypointParams,
    f64,
    crate::path_of_travel::waypoint
);

read_command!(
    PathOfTravelList,
    "path_of_travel.list",
    "Paths of travel",
    "Every path of travel (of `view_id` when given) with its view, length (m), time (s), route and waypoints.",
    crate::path_of_travel::ListParams,
    Vec<crate::path_of_travel::PathInfo>,
    crate::path_of_travel::list
);

edit_command!(
    RouteSettingsSet,
    "route_settings.set",
    "Set route analysis settings",
    "Route analysis settings (ANA-ROUTE-002): the analysis zone's `zone_bottom` and `zone_top` above the level (m), `walking_speed` (m/s), `clearance` (m) and `ignored_categories` (category keys whose elements are not obstacles). Run path_of_travel.update afterwards. Returns the settings.",
    "Route Settings",
    crate::path_of_travel::SettingsParams,
    crate::path_of_travel::Settings,
    crate::path_of_travel::set_settings
);

read_command!(
    RouteSettingsGet,
    "route_settings.get",
    "Route analysis settings",
    "The analysis zone offsets, walking speed, clearance and ignored categories.",
    crate::path_of_travel::Empty,
    crate::path_of_travel::Settings,
    crate::path_of_travel::get_settings
);

edit_command!(
    SpaceSeparatorCreate,
    "space_separator.create",
    "Add space separation lines",
    "Lines on the level `level_id` that split space for MEP spaces (MEP-SPACE-001) like walls, without bounding rooms (room separation lines bound both); `through` gives a point for an arc, per line. Spaces on the level update at once. Returns the lines.",
    "Space Separator",
    crate::room_separators::CreateParams,
    Vec<crate::id::ElementId>,
    crate::room_separators::create_space
);

edit_command!(
    GlobalCreate,
    "global.create",
    "Make a global parameter",
    "Makes a global parameter (DM-GPAR-001): `name` (unique, case-insensitive, no [ ] { } | ; < > @), `data_type` (length, area, volume, angle, number, integer, yes_no, text, material), a `value` (SI: metres, radians) or a `formula` over other globals (`CorridorWidth * 2 + 300 mm`; units must agree; cycles refused), `group`, `reporting` (its value read from the one dimension it labels) and `tooltip`. Returns its id.",
    "Global Parameters",
    crate::globals::CreateParams,
    String,
    crate::globals::create
);

edit_command!(
    GlobalSet,
    "global.set",
    "Change a global parameter",
    "Sets a global's (`global_id`: id or name) `value` or `formula` (empty removes it), `name`, `group` or `tooltip`. Formulas are worked out again and every labelled dimension and associated parameter follows, in one transaction: labelled dimensions keep their first reference and move the second.",
    "Global Parameters",
    crate::globals::SetParams,
    (),
    crate::globals::set
);

edit_command!(
    GlobalDelete,
    "global.delete",
    "Delete a global parameter",
    "Deletes a global: associated parameters keep their values, labelled dimensions are unlabelled (their lock removed). Refused while another global's formula uses it. Returns how many uses it had.",
    "Global Parameters",
    crate::globals::IdParams,
    crate::globals::DeleteReport,
    crate::globals::delete
);

edit_command!(
    GlobalAssociate,
    "global.associate",
    "Drive element parameters by a global",
    "Associates the instance parameter `param_ref` (as `param.set` takes it, or `insert.sill` for doors' and windows' sill height) of `element_ids` with the global `global_id` of the same data type: it takes the global's value now and whenever it changes. Type and read-only parameters are refused.",
    "Associate Global Parameter",
    crate::globals::AssociateParams,
    (),
    crate::globals::associate
);

edit_command!(
    GlobalDissociate,
    "global.dissociate",
    "Stop a global driving element parameters",
    "The parameter `param_ref` of `element_ids` keeps its value and is no longer driven by a global.",
    "Dissociate Global Parameter",
    crate::globals::DissociateParams,
    (),
    crate::globals::dissociate
);

edit_command!(
    GlobalLabelDimension,
    "global.label_dimension",
    "Label a dimension with a global",
    "Labels a one-segment dimension with a length global: a driving global locks it at its value (its first reference stays, the second moves, now and whenever the global changes); a reporting global reads its value from it (one dimension only).",
    "Label Dimension",
    crate::globals::LabelParams,
    (),
    crate::globals::label_dimension
);

read_command!(
    GlobalList,
    "global.list",
    "The global parameters",
    "Every global parameter with its value worked out now (formulas evaluated, reporting ones measured), formula, group, reporting flag, tooltip, associations and number of uses.",
    crate::builtin::NoParams,
    Vec<crate::globals::GlobalInfo>,
    crate::globals::list
);

read_command!(
    GlobalSelectDriven,
    "global.select_driven",
    "What a global drives",
    "The elements and dimensions the global `global_id` drives.",
    crate::globals::IdParams,
    Vec<crate::id::ElementId>,
    crate::globals::select_driven
);

read_command!(
    FormulaValidate,
    "formula.validate",
    "Check a formula",
    "Checks a `formula` over the global parameters (unknown names, units that do not agree, cycles through `global_id` when given) and returns its value now (SI).",
    crate::globals::ValidateParams,
    f64,
    crate::globals::validate
);

edit_command!(
    ClassificationCreate,
    "classification.create",
    "Add a classification system",
    "Adds a classification system to the project (DM-CLS-001): `name` (Uniclass 2015, OmniClass, …), `source`, `edition`, `location` and its table `items` [{code, parent?, title}] (parents must be in the table, codes unique). A system of the same name is replaced, keeping assignments whose codes remain. Files are read by `classification.load`. Returns its id.",
    "Classification System",
    crate::classification::CreateParams,
    String,
    crate::classification::create
);

edit_command!(
    ClassificationAssign,
    "classification.assign",
    "Classify elements",
    "Gives types or occurrences (`element_ids`) the `code` of the system `system_id` (id or name), replacing their code in that system; one code per system per element. Exported as IfcClassificationReference associated by IfcRelAssociatesClassification.",
    "Classify",
    crate::classification::AssignParams,
    (),
    crate::classification::assign
);

edit_command!(
    ClassificationUnassign,
    "classification.unassign",
    "Remove elements' classification",
    "Removes the elements' code in the system `system_id`.",
    "Unclassify",
    crate::classification::UnassignParams,
    (),
    crate::classification::unassign
);

edit_command!(
    ClassificationDelete,
    "classification.delete",
    "Remove a classification system",
    "Removes a classification system and every element's code in it; returns how many elements lost a code.",
    "Remove Classification System",
    crate::classification::DeleteParams,
    usize,
    crate::classification::delete
);

read_command!(
    ClassificationList,
    "classification.list",
    "The classification systems",
    "The project's classification systems with their source, edition, location, number of codes and number of elements classified.",
    crate::builtin::NoParams,
    Vec<crate::classification::SystemInfo>,
    crate::classification::list
);

read_command!(
    ClassificationSearch,
    "classification.search",
    "Search a classification table",
    "A system's codes whose code or title contains `text` (every code when empty), up to `limit` (500).",
    crate::classification::SearchParams,
    Vec<crate::classification::Item>,
    crate::classification::search
);

read_command!(
    ClassificationOf,
    "classification.of",
    "An element's classification",
    "An element's codes, one per system, with the system names and code titles.",
    crate::classification::OfParams,
    Vec<crate::classification::Classified>,
    crate::classification::of
);

edit_command!(
    KeynotesSet,
    "keynotes.set",
    "Set the keynote table",
    "Sets the project's keynote table: `path` (the file, relative to the project when beside it) and `entries` [{key, text, parent?}]. Files are read by `keynotes.load`.",
    "Keynotes",
    crate::classification::KeynoteTable,
    (),
    crate::classification::set_keynotes
);

read_command!(
    KeynotesList,
    "keynotes.list",
    "The keynote table",
    "The project's keynote file and entries, those whose key or text contains `text` (every entry when empty).",
    crate::classification::KeynoteListParams,
    crate::classification::KeynoteTable,
    crate::classification::list_keynotes
);

edit_command!(
    StandardsApply,
    "standards.apply",
    "Apply transferred project standards",
    "The target side of Transfer Project Standards (DM-XFER-001), normally called by `standards.transfer`: makes `creates` (elements with their GlobalIds, class, name and parameters), replaces the parameters of `updates` (elements of this project, GlobalIds kept), and writes `settings` (holder project, project_settings, parameters or a standards element class; key; value), as one transaction. Returns the number of changes.",
    "Transfer Project Standards",
    crate::standards_transfer::ApplyParams,
    usize,
    crate::standards_transfer::apply
);

edit_command!(
    DocsSetLink,
    "docs.set_link",
    "Set a material's documentation folder",
    "Sets or clears (`link` null) the FileEngine folder a project material's product documents are in (COL-FE-006): `link` {connection_id, url, folder_uid, folder_name}. docs.link fills it in from the server; this is its model half. The values taken from documents stay.",
    "Link Documentation",
    crate::product_docs::SetLinkParams,
    (),
    crate::product_docs::set_link
);

edit_command!(
    DocsUnlink,
    "docs.unlink",
    "Unlink a material's documentation folder",
    "Forgets a material's documentation folder (COL-FE-006); with `forget_values`, also the values taken from its documents.",
    "Unlink Documentation",
    crate::product_docs::UnlinkParams,
    (),
    crate::product_docs::unlink
);

edit_command!(
    DocsSetValues,
    "docs.set_values",
    "Write product data onto a material",
    "Writes values taken from a material's documents (COL-FE-007), one undo step: `set` (epd, hpd), `pset` (its IFC property set, default Riviera_<SET>), `values` {field: {value, unit, label, property, source {file_uid, file_name, version, run_id, cached}} or null to remove}. With `carbon` {gwp_a1a3, declared_unit, epd_number, program_operator, product, valid_until}, the EPD's GWP A1-A3 becomes the material's embodied-carbon factor in the Product EPDs library, per m2, m3, kg or piece from the declared unit (1,000 ft2, 1 m2, 1 tonne, ...), and the material is matched to it. docs.apply_extracted calls it with what the user accepted.",
    "Product Data",
    crate::product_docs::SetValuesParams,
    crate::product_docs::SetValuesOut,
    crate::product_docs::set_values
);

read_command!(
    DocsMaterials,
    "docs.materials",
    "Materials and their documentation",
    "The project's materials (COL-FE-006): those its walls, floors, ceilings and roofs use (`in_use`) and any documented, each with its documentation folder and the values taken from its documents by field set, each value with its source (document, version, extraction run).",
    crate::embodied_carbon::Empty,
    Vec<crate::product_docs::MaterialOut>,
    crate::product_docs::materials
);

edit_command!(
    DocsReplaceAll,
    "docs.replace_all",
    "Replace the product documentation",
    "Replaces the project's whole product documentation (COL-FE-006): every material's folder link and values, as docs.materials gives them, in one undo step. docs.publish_local uses it to relink published folders.",
    "Product Documentation",
    crate::product_docs::ReplaceAllParams,
    (),
    crate::product_docs::replace_all
);
