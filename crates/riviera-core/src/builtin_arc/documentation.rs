// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Documentation and model-management commands: view hiding/overrides, colour schemes, areas, publish sets, the type catalogue, materials, modify/measure tools, checking rules and codes. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(ViewHide),
        registry.add(ViewUnhide),
        registry.add(ViewHidden),
        registry.add(ViewOverrideElements),
        registry.add(ViewClearElementOverrides),
        registry.add(ViewSetCategoryOverride),
        registry.add(ViewClearCategoryOverride),
        registry.add(ViewOverrides),
        registry.add(StructuralMaterials),
        registry.add(StructuralStandards),
        registry.add(ViewSetDetailLevel),
        registry.add(ElementArrayLinear),
        registry.add(ElementArrayRadial),
        registry.add(RampAddRailings),
        registry.add(MeasureBetween),
        registry.add(MeasureChain),
        registry.add(MeasureAlong),
        registry.add(RoomSeparatorCreate),
        registry.add(TypeCatalogue),
        registry.add(TypeLoad),
        registry.add(TypeSaveToCatalogue),
        registry.add(TypeRemoveFromCatalogue),
        registry.add(ColorSchemeCreate),
        registry.add(ColorSchemeSetRows),
        registry.add(ColorSchemeDuplicate),
        registry.add(ColorSchemeDelete),
        registry.add(ColorSchemeLegend),
        registry.add(ViewSetColorScheme),
        registry.add(AreaSchemeCreate),
        registry.add(AreaSchemeSetRules),
        registry.add(AreaSchemeList),
        registry.add(AreaPlanCreate),
        registry.add(AreaBoundaryCreate),
        registry.add(AreaPlace),
        registry.add(AreaSetType),
        registry.add(AreaList),
        registry.add(RulesPacks),
        registry.add(RulesSetPacks),
        registry.add(RulesAddPack),
        registry.add(RulesRemovePack),
        registry.add(RulesSchema),
        registry.add(RulesSetAccessible),
        registry.add(PublishSaveSet),
        registry.add(PublishListSets),
        registry.add(PublishRemoveSet),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    ElementArrayLinear,
    "element.array_linear",
    "Array elements in a row",
    "Copies elements into a linear array (ARC-MOD-026): `count` members including the original, the \
     `vector` reaching the second member (`move_to: second`) or the last (`move_to: last`). The members \
     are independent copies (Group and Associate is not available yet). Returns the copies, member by \
     member.",
    "Array",
    crate::modify::ArrayLinearParams,
    Vec<Vec<ElementId>>,
    crate::modify::array_linear
);

edit_command!(
    ElementArrayRadial,
    "element.array_radial",
    "Array elements round a centre",
    "Copies elements into a radial array (ARC-MOD-026) round `center`: `count` members including the \
     original, `angle` reaching the second member (`second`) or the last (`last`; a full turn spaces \
     them evenly without doubling the original). Doors and windows cannot be rotated off their wall. \
     Returns the copies, member by member.",
    "Radial Array",
    crate::modify::ArrayRadialParams,
    Vec<Vec<ElementId>>,
    crate::modify::array_radial
);

edit_command!(
    RampAddRailings,
    "ramp.add_railings",
    "Add railings to ramps",
    "Railings along ramps' sides (`left`, `right` going up; default both), `inset` in from the edge \
     (default 50 mm), of a railing type (default the model's first). They follow each flight's slope, \
     run level over the landings and round the outside of corner landings, follow the ramp when it \
     changes and are deleted with it. A side that has a railing already is skipped. Returns the new \
     railings.",
    "Add Ramp Railings",
    crate::ramps::AddRailingsParams,
    Vec<ElementId>,
    crate::ramps::add_railings
);

/// A read-only command of a pure function.
macro_rules! read_command {
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, [$($eff:expr),*], $params:ty, $out:ty, $f:expr) => {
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
                effects: &[$($eff),*],
                transaction_name: "",
            };

            fn run(&self, cx: &mut CommandContext<'_>, p: $params) -> Result<$out> {
                let f: fn(&crate::store::Store, $params) -> Result<$out> = $f;
                f(cx.store(), p)
            }
        }
    };
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, $params:ty, $out:ty, $f:expr) => {
        read_command!($ty, $name, $summary, $desc, [Effect::Read], $params, $out, $f);
    };
}

edit_command!(
    ViewSetDetailLevel,
    "view.set_detail_level",
    "Set a view's detail level",
    "Sets a view's detail level (DOC-GFX-010): coarse, medium or fine. In Coarse plans structural \
     framing is drawn as single lines, braces with their Structural Settings symbol (STR-SET-001).",
    "Detail Level",
    crate::views::SetDetailLevelParams,
    (),
    crate::views::set_detail_level
);

read_command!(
    StructuralStandards,
    "structural.standards",
    "The model's structural defaults and standards",
    "From the model's building code (Model Properties): its region, the section catalogues offered first, \
     the default steel and concrete, and the design standards that apply there (loads, steel, concrete, \
     timber). The standards are named for reference; design checks need an analysis provider.",
    Option<serde_json::Value>,
    crate::codes::StructuralDefaults,
    |s, _| Ok(crate::codes::settings(s).code.structural())
);

read_command!(
    StructuralMaterials,
    "structural.materials",
    "List structural materials",
    "The structural materials library (STR-SEC-001): steel grades (fy, fu, E), concrete classes (fck, \
     fctm, Ecm) and timber grades and strength classes (bending, compression, E, density), with their \
     standards and public sources; the model's region's first (`preferred`). Values in MPa and kg/m³, \
     before design factors. Types name their material by `name`.",
    Option<crate::materials_library::ListParams>,
    Vec<crate::materials_library::Listed>,
    |s, p| Ok(crate::materials_library::list(s, &p.unwrap_or_default()))
);

read_command!(
    MeasureBetween,
    "measure.between",
    "Measure between two points",
    "The distance between two points ([x, y] or [x, y, z], metres) (ARC-MOD-023): its x, y and z \
     components, the plan distance and its angle from the x axis (degrees). Changes nothing.",
    crate::measure::BetweenParams,
    crate::measure::Between,
    |_, p| crate::measure::between(p)
);

read_command!(
    MeasureChain,
    "measure.chain",
    "Measure a chain of points",
    "The lengths of the segments of a chain of points, and their total (ARC-MOD-023).",
    crate::measure::ChainParams,
    crate::measure::Chain,
    |_, p| crate::measure::chain(p)
);

read_command!(
    MeasureAlong,
    "measure.along",
    "Measure along an element",
    "The length of a wall (along its location curve), curtain wall, ramp (its path) or grid line \
     (ARC-MOD-023).",
    crate::measure::AlongParams,
    f64,
    crate::measure::along
);

edit_command!(
    ViewHide,
    "view.hide",
    "Hide elements or categories in a view",
    "Hide in View (DOC-GFX-007): hides `element_ids` (or, with `by_category`, their categories) and \
     `categories` (keys such as `cat.walls`) in one view, saved with it and printed so. \
     `view.unhide` shows them again; `view.temp_apply` turns temporary hiding into this.",
    "Hide in View",
    crate::view_hiding::HideParams,
    (),
    crate::view_hiding::hide
);

edit_command!(
    ViewUnhide,
    "view.unhide",
    "Show hidden elements or categories in a view",
    "Shows `element_ids` and `categories` hidden in a view by `view.hide` again, or (`all`) everything \
     the view hides.",
    "Unhide in View",
    crate::view_hiding::UnhideParams,
    (),
    crate::view_hiding::unhide
);

edit_command!(
    ViewOverrideElements,
    "view.override_elements",
    "Override elements' graphics in a view",
    "Override Graphics in View by element (DOC-GFX-007): sets `override` attributes on elements in one \
     view, saved with it and printed so: `transparency` (0–100 %: translucent in 3D, lines faded in 2D) and \
     `halftone` (lines at half strength in plans, sections and elevations). Attributes left out keep \
     their value; an element's own override wins over its category's.",
    "Override Graphics in View",
    crate::view_overrides::OverrideElementsParams,
    (),
    crate::view_overrides::override_elements
);

edit_command!(
    ViewClearElementOverrides,
    "view.clear_element_overrides",
    "Clear elements' graphic overrides in a view",
    "Removes the element overrides of `element_ids` (or `all`) in one view.",
    "Clear Graphic Overrides",
    crate::view_overrides::ClearElementOverridesParams,
    (),
    crate::view_overrides::clear_element_overrides
);

edit_command!(
    ViewSetCategoryOverride,
    "view.set_category_override",
    "Override a category's graphics in a view",
    "Sets `override` attributes (`transparency`, `halftone`) for every element of a category (`cat.walls`) \
     in one view; elements' own overrides win over it.",
    "Override Category in View",
    crate::view_overrides::CategoryOverrideParams,
    (),
    crate::view_overrides::set_category_override
);

edit_command!(
    ViewClearCategoryOverride,
    "view.clear_category_override",
    "Clear a category's graphic override in a view",
    "Removes a category's override in one view.",
    "Clear Category Override",
    crate::view_overrides::ClearCategoryOverrideParams,
    (),
    crate::view_overrides::clear_category_override
);

read_command!(
    ViewOverrides,
    "view.overrides",
    "List a view's graphic overrides",
    "A view's element overrides (GlobalId, id, override; `id` null when deleted) and category overrides.",
    crate::view_overrides::OverridesParams,
    crate::view_overrides::Overrides,
    crate::view_overrides::overrides
);

read_command!(
    ViewHidden,
    "view.hidden",
    "List what a view hides",
    "The elements (GlobalId, id and name; `id` null when deleted) and categories a view hides by \
     `view.hide`, and how many elements that hides in all.",
    crate::view_hiding::HiddenParams,
    crate::view_hiding::HiddenList,
    crate::view_hiding::hidden
);

edit_command!(
    ColorSchemeCreate,
    "colorscheme.create",
    "Create a colour scheme",
    "A colour scheme (ARC-CLR-001) for `category` cat.rooms (default) or cat.areas, colouring by \
     `parameter` (Name, Number, Area, Perimeter or a parameter's name) `mode` value or range \
     (`ranges`: the rows' lower bounds, SI). Returns its key. Show it with view.set_color_scheme.",
    "Color Scheme",
    crate::color_schemes::CreateParams,
    String,
    crate::color_schemes::create
);

edit_command!(
    ColorSchemeSetRows,
    "colorscheme.set_rows",
    "Set a colour scheme's rows",
    "Replaces a colour scheme's rows (`{value | at_least, color: \"#rrggbb\", visible, caption?}`), \
     and optionally its title, parameter and mode. By value, values with no row are still coloured \
     from the palette.",
    "Edit Color Scheme",
    crate::color_schemes::SetRowsParams,
    (),
    crate::color_schemes::set_rows
);

edit_command!(
    ColorSchemeDuplicate,
    "colorscheme.duplicate",
    "Duplicate a colour scheme",
    "A copy of a colour scheme under a new name; returns its key.",
    "Duplicate Color Scheme",
    crate::color_schemes::DuplicateParams,
    String,
    crate::color_schemes::duplicate
);

edit_command!(
    ColorSchemeDelete,
    "colorscheme.delete",
    "Delete a colour scheme",
    "Deletes a colour scheme; plans that showed it show none.",
    "Delete Color Scheme",
    crate::color_schemes::DeleteParams,
    (),
    crate::color_schemes::delete
);

read_command!(
    ColorSchemeLegend,
    "colorscheme.legend",
    "A colour scheme's rows now",
    "The rows of a colour scheme as they apply now: stored rows and values found with no row yet \
     (palette colours), with whether each is in use.",
    [Effect::Read],
    crate::color_schemes::LegendParams,
    Vec<crate::color_schemes::RowNow>,
    |store, p| crate::color_schemes::legend(store, p)
);

edit_command!(
    ViewSetColorScheme,
    "view.set_color_scheme",
    "Show a colour scheme in a plan",
    "Fills a plan's rooms (or an area plan's areas) by a colour scheme (ARC-CLR-001); no \
     `scheme_id` clears it.",
    "Color Scheme",
    crate::color_schemes::SetViewParams,
    (),
    crate::color_schemes::set_view
);

edit_command!(
    AreaSchemeCreate,
    "areascheme.create",
    "Create an area scheme",
    "An area scheme (ARC-AREA-001) with its area types; returns its key. Gross Building and \
     Rentable exist from the start.",
    "Area Scheme",
    crate::areas::CreateSchemeParams,
    String,
    crate::areas::create_scheme
);

edit_command!(
    AreaSchemeSetRules,
    "areascheme.set_rules",
    "Set an area scheme's rules",
    "An area scheme's rule table (ARC-AREA-001): for area types `type_a` and `type_b` either side of \
     a picked wall boundary (`*` any, \"\" outside every area), the boundary's `position`: \
     centerline, face_a (the face toward type_a) or face_b. Optionally its area types.",
    "Area Rules",
    crate::areas::SetRulesParams,
    (),
    crate::areas::set_rules
);

read_command!(
    AreaSchemeList,
    "areascheme.list",
    "List area schemes",
    "The model's area schemes with their area types and rules.",
    [Effect::Read],
    crate::areas::SchemesParams,
    Vec<crate::areas::AreaScheme>,
    |store, p| crate::areas::list_schemes(store, p)
);

edit_command!(
    AreaPlanCreate,
    "areaplan.create",
    "Create area plans",
    "Area plans of `scheme_id` on levels (ARC-AREA-001); `auto_boundaries` adds boundaries on the \
     walls round the building's outside, placed by the scheme's rules.",
    "Area Plan",
    crate::areas::CreatePlanParams,
    Vec<crate::id::ElementId>,
    crate::areas::create_plan
);

edit_command!(
    AreaBoundaryCreate,
    "areaboundary.create",
    "Add area boundaries",
    "Area boundary lines in an area plan (ARC-AREA-001): drawn `lines` (fixed) or picked `wall_ids` \
     (they follow the walls), placed by the scheme's rules with `apply_rules`, else at `offset` from \
     the wall's centreline toward its exterior.",
    "Area Boundary",
    crate::areas::CreateBoundaryParams,
    Vec<crate::id::ElementId>,
    crate::areas::create_boundary
);

edit_command!(
    AreaPlace,
    "area.place",
    "Place an area",
    "An area at `point` in an area plan (ARC-AREA-001): its region is the loop of the scheme's \
     boundaries round it. `area_type` one of the scheme's types (default its first).",
    "Area",
    crate::areas::PlaceParams,
    crate::id::ElementId,
    crate::areas::place
);

edit_command!(
    AreaSetType,
    "area.set_type",
    "Change areas' type",
    "Changes areas' area type; boundaries placed by rules move to suit (ARC-AREA-001).",
    "Area Type",
    crate::areas::SetTypeParams,
    (),
    crate::areas::set_type
);

read_command!(
    AreaList,
    "area.list",
    "List areas",
    "Areas (of one scheme, or all) with their type, name, number and area (m²).",
    [Effect::Read],
    crate::areas::ListParams,
    Vec<crate::areas::AreaListItem>,
    |store, p| crate::areas::list(store, p)
);

read_command!(
    TypeCatalogue,
    "type.catalogue",
    "List the types an element could take",
    "The types of an element's kind (or a type's), DM-TYPE-002: those in the model first, then Riviera's starter types (doors, windows, roofs, floors, ceilings, walls and ramps by common size and build-up) and the component libraries' types of its category, with the user's own catalogue (DM-TYPE-004, `catalogue` or the per-user file) before the starters, each with where it comes from; loaded ones carry their `type_id`. Load one with `type.load`, then `element.set_type`.",
    [Effect::Read, Effect::FileRead],
    crate::type_catalogue::CatalogueParams,
    Vec<crate::type_catalogue::Entry>,
    crate::type_catalogue::catalogue
);

edit_command!(
    TypeLoad,
    "type.load",
    "Load a type from the catalogue",
    "Loads a `type.catalogue` entry of an element's kind (or a type's) into the model by `name`, with its values and layers (DM-TYPE-002); a type of that name and kind already in the model is reused. Returns the type, for `element.set_type`.",
    "Load Type",
    [Effect::Edit, Effect::FileRead],
    crate::type_catalogue::LoadParams,
    ElementId,
    crate::type_catalogue::load
);

read_command!(
    TypeSaveToCatalogue,
    "type.save_to_catalogue",
    "Save a type to the user's catalogue",
    "Copies a type (or an element's type) into the user's own type catalogue (DM-TYPE-004): `type-catalogue.json` in the per-user settings folder, or the shared file `catalogue`. It keeps its class, name and values (layers by material name), replacing an entry of its name and kind; every project then lists it in `type.catalogue` and loads it with `type.load`. Component types belong in component libraries, and a type that refers to other elements of its project is refused.",
    [Effect::Read, Effect::FileRead, Effect::FileWrite],
    crate::type_catalogue::SaveParams,
    crate::type_catalogue::Saving,
    crate::type_catalogue::save
);

read_command!(
    TypeRemoveFromCatalogue,
    "type.remove_from_catalogue",
    "Remove a type from the user's catalogue",
    "Takes the entry `name` of an element's kind out of the user's own type catalogue (DM-TYPE-004); the model's types are not touched. Returns false if it was not there.",
    [Effect::Read, Effect::FileRead, Effect::FileWrite],
    crate::type_catalogue::RemoveParams,
    bool,
    crate::type_catalogue::remove
);

edit_command!(
    RoomSeparatorCreate,
    "roomseparator.create",
    "Add room separation lines",
    "Lines on a level that split space for rooms like walls (ARC-ROOM-001); `through` gives a point \
     for an arc, per line. Rooms on the level update at once.",
    "Room Separator",
    crate::room_separators::CreateParams,
    Vec<crate::id::ElementId>,
    crate::room_separators::create
);

read_command!(
    RulesPacks,
    "rules.packs",
    "List the rule packs of every domain",
    "Lists the rule packs the project can use in every domain, or in one (ARC-RULE-001): bathroom (`bath`), \
     vertical transport (`vt`) and the shared-format domains such as `interiors`. Each has its domain, \
     format, layer, jurisdiction and edition, how many rules it holds, whether it is in use, and whether it \
     ships with Riviera.",
    Option<crate::rules::PacksParams>,
    Vec<crate::rules::PackSummary>,
    crate::rules::packs
);

edit_command!(
    RulesSetPacks,
    "rules.set_packs",
    "Choose a domain's rule packs",
    "Chooses the rule packs in use in a domain, by id (ARC-RULE-001); with no `packs`, they are chosen \
     automatically (for interiors, `ada_2010_interiors` with the ADA rule set). The bathroom and \
     vertical-transport domains keep their own choice, as `bath.set_rule_packs` and `vt.set_rule_packs` do.",
    "Rule Packs",
    crate::rules::SetPacksParams,
    (),
    crate::rules::set_packs
);

edit_command!(
    RulesAddPack,
    "rules.add_pack",
    "Add a rule pack to the project",
    "Adds a rule pack to the project, kept with the model (ARC-RULE-001), routed by its `format`: \
     `riviera.rules-1` (any shared domain), `riviera.bath-rules-1` or `riviera.vt-rules-1`. A pack with the \
     id of a shipped one, or of one the project has, replaces it. Returns its domain and id.",
    "Add Rule Pack",
    crate::rules::AddPackParams,
    crate::rules::Added,
    crate::rules::add_pack
);

edit_command!(
    RulesRemovePack,
    "rules.remove_pack",
    "Remove a project's rule pack",
    "Removes one of the project's own rule packs from a domain (ARC-RULE-001); a shipped pack it replaced \
     comes back.",
    "Remove Rule Pack",
    crate::rules::RemovePackParams,
    (),
    crate::rules::remove_pack
);

read_command!(
    RulesSchema,
    "rules.schema",
    "The shared rule pack schema",
    "Returns the published JSON schema of shared-format rule packs, `riviera.rules-1` (ARC-RULE-001, MIT).",
    Option<crate::rules::SchemaParams>,
    serde_json::Value,
    crate::rules::schema
);

edit_command!(
    RulesSetAccessible,
    "rules.set_accessible",
    "Mark elements accessible or not",
    "Marks furniture or equipment as subject to the accessibility packs' rules or not (ARC-RULE-002): the \
     ADA asks only some beds, rooms and machines to comply, so the others are marked not accessible. Code \
     and guidance packs apply to every element.",
    "Accessible Elements",
    crate::rules::SetAccessibleParams,
    (),
    crate::rules::set_accessible
);

edit_command!(
    PublishSaveSet,
    "publish.save_set",
    "Save a publish set",
    "Keeps a publish set with the model (COL-FE-015): its name, FileEngine connection and folder, and its \
     outputs, each a command that writes a file (`schedule.export`, `export.cobie`, `bcf.export`, …) with its \
     arguments apart from the destination and the file's name. With `set_id` it replaces that set. \
     `publish.run` publishes it.",
    "Save Publish Set",
    crate::publish_sets::SaveParams,
    crate::publish_sets::PublishSet,
    crate::publish_sets::save
);

read_command!(
    PublishListSets,
    "publish.list_sets",
    "List the publish sets",
    "Lists the publish sets kept with the model (COL-FE-015).",
    Option<crate::publish_sets::NoParams>,
    Vec<crate::publish_sets::PublishSet>,
    crate::publish_sets::list
);

edit_command!(
    PublishRemoveSet,
    "publish.remove_set",
    "Remove a publish set",
    "Removes a publish set from the model (COL-FE-015); what it published stays on FileEngine.",
    "Remove Publish Set",
    crate::publish_sets::RemoveParams,
    usize,
    crate::publish_sets::remove
);
