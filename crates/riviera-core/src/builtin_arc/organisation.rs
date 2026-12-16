// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Model-organisation commands: groups, parts, selection sets, path arrays, constraints, datums, work planes, scope boxes, model lines/text, in-place elements, mesh objects and component libraries. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;


pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(MeshObjectInspect),
        registry.add(MeshObjectImport),
        registry.add(MeshObjectReload),
        registry.add(MeshObjectPlace),
        registry.add(MeshObjectSet),
        registry.add(MeshObjectSetType),
        registry.add(MeshObjectTypes),
        registry.add(LibraryCreate),
        registry.add(LibraryOpen),
        registry.add(LibraryBundled),
        registry.add(LibraryList),
        registry.add(LibraryImportFiles),
        registry.add(LibraryGetMeta),
        registry.add(LibrarySetMeta),
        registry.add(LibraryDeleteItems),
        registry.add(LibraryRestoreItems),
        registry.add(ComponentPlace),
        registry.add(ArrayAlongPath),
        registry.add(ArraySet),
        registry.add(ArrayExcludeMember),
        registry.add(ArrayRestoreMember),
        registry.add(ArrayMembers),
        registry.add(ArrayUnarray),
        registry.add(ArrayPlanar),
        registry.add(ArraySetPlanar),
        registry.add(ArrayPlanarMembers),
        registry.add(DuplicationSettings),
        registry.add(DuplicationSetSettings),
        registry.add(DuplicationFit),
        registry.add(SuggestionsList),
        registry.add(SuggestionsDismiss),
        registry.add(SuggestionsApply),
        registry.add(RefPlaneCreate),
        registry.add(RefPlaneRename),
        registry.add(RefPlaneSet),
        registry.add(RefPlaneList),
        registry.add(WorkPlaneSet),
        registry.add(WorkPlaneGet),
        registry.add(WorkPlaneShow),
        registry.add(WorkPlaneList),
        registry.add(ElementSetWorkPlane),
        registry.add(ElementDissociateWorkPlane),
        registry.add(ModelLineCreate),
        registry.add(ModelLineSet),
        registry.add(ModelLineList),
        registry.add(ModelLineStyles),
        registry.add(DatumSetExtent),
        registry.add(DatumResetTo3d),
        registry.add(DatumMaximize3d),
        registry.add(DatumPropagateExtents),
        registry.add(DatumSetBubble),
        registry.add(DatumAddElbow),
        registry.add(DatumAssignScopeBox),
        registry.add(DatumGet),
        registry.add(ScopeBoxCreate),
        registry.add(ScopeBoxSetExtents),
        registry.add(ScopeBoxList),
        registry.add(ViewAssignScopeBox),
        registry.add(ConstraintLockDimension),
        registry.add(ConstraintUnlockDimension),
        registry.add(ConstraintSetEquality),
        registry.add(ConstraintLockAlignment),
        registry.add(ConstraintDelete),
        registry.add(ConstraintList),
        registry.add(DimTemporaryQuery),
        registry.add(DimTemporarySet),
        registry.add(DimMakePermanent),
        registry.add(ViewRevealConstraints),
        registry.add(PartsCreate),
        registry.add(PartsDivide),
        registry.add(PartsMerge),
        registry.add(PartsExclude),
        registry.add(PartsRestore),
        registry.add(PartsSetOverrides),
        registry.add(ViewSetPartsVisibility),
        registry.add(PartsInfo),
        registry.add(ModelTextCreate),
        registry.add(InPlaceCreate),
        registry.add(InPlaceAddForm),
        registry.add(InPlaceRemoveForm),
        registry.add(ModelTextSet),
        registry.add(GroupCreate),
        registry.add(GroupPlace),
        registry.add(GroupUngroup),
        registry.add(GroupSwapType),
        registry.add(GroupDuplicateType),
        registry.add(GroupRenameType),
        registry.add(GroupEdit),
        registry.add(GroupAddMembers),
        registry.add(GroupRemoveMembers),
        registry.add(GroupFinish),
        registry.add(GroupCancel),
        registry.add(GroupExcludeMember),
        registry.add(GroupRestoreMember),
        registry.add(GroupMoveMemberToProject),
        registry.add(SelectionSetSave),
        registry.add(SelectionSetEdit),
        registry.add(SelectionSetDelete),
        registry.add(SelectionSetRename),
        registry.add(GroupList),
        registry.add(SelectionSetLoad),
        registry.add(SelectionSetList),
        registry.add(SelectionSetSetExport),
        registry.add(LibraryUpdates),
        registry.add(LibraryReloadItem),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


read_command!(
    MeshObjectInspect,
    "mesh_object.inspect",
    "Inspect a mesh file",
    "Reads a mesh file (OBJ with its MTL, STL, PLY, glTF, GLB) with import `options` (units, up axis, \
     insertion point, clean-up) and reports what it holds without importing it (DM-IMP-015): format, \
     triangles, vertices, materials, its size in metres, the units and up axis used and whether the file \
     stated them, open and non-manifold edges and whether it is a closed solid.",
    [Effect::Read, Effect::FileRead],
    crate::mesh_objects::InspectParams,
    crate::mesh_objects::Report,
    crate::mesh_objects::inspect
);

edit_command!(
    MeshObjectImport,
    "mesh_object.import",
    "Import a mesh as a custom object type",
    "Imports a mesh file (OBJ, STL, PLY, glTF, GLB) as a custom object type (DM-IMP-015): the mesh is \
     stored once in the type, in metres and Z up, with its insertion point (bottom centre by default) at \
     the origin; each material becomes a slot with its colour. `category` (generic_model, furniture, \
     column, plumbing_fixture, lighting_fixture, planting) decides the IFC classes. Meshes above \
     1,000,000 triangles need `allow_large`; above 5,000,000 they are refused. Returns the type; place \
     copies with mesh_object.place.",
    "Import Object",
    [Effect::Edit, Effect::FileRead],
    crate::mesh_objects::ImportParams,
    ElementId,
    crate::mesh_objects::import
);

edit_command!(
    MeshObjectReload,
    "mesh_object.reload",
    "Reload a custom object type from its file",
    "Re-reads a custom object type's mesh from its source file, or from `path`, with its own or new \
     import `options`. Every copy changes; slot colours are kept where slot names still match.",
    "Reload from File",
    [Effect::Edit, Effect::FileRead],
    crate::mesh_objects::ReloadParams,
    (),
    crate::mesh_objects::reload
);

edit_command!(
    MeshObjectPlace,
    "mesh_object.place",
    "Place a custom object",
    "Places a copy of a custom object type at plan `point` on `level`, `offset` above it, turned by \
     `rotation` and optionally mirrored. Copies share the type's mesh. Returns the copy.",
    "Place Object",
    crate::mesh_objects::PlaceParams,
    ElementId,
    crate::mesh_objects::place
);

edit_command!(
    MeshObjectSet,
    "mesh_object.set",
    "Change custom objects",
    "Changes custom objects' point, level, offset, rotation or mirror; omitted values are kept.",
    "Edit Object",
    crate::mesh_objects::SetParams,
    (),
    crate::mesh_objects::set
);

edit_command!(
    MeshObjectSetType,
    "mesh_object.set_type",
    "Change a custom object type",
    "Changes a custom object type's name, uniform `scale` (every copy) and slot colours, its \
     `category` while it has no copies, and its IFC `predefined_type` (`BED`, `TABLE`, … for furniture) \
     or, for a USERDEFINED type, its `element_type` (`Dresser`, `Treadmill`), which its copies take as \
     their ObjectType. Rule packs select furniture by these (ARC-RULE-002).",
    "Edit Object Type",
    crate::mesh_objects::SetTypeParams,
    (),
    crate::mesh_objects::set_type
);

read_command!(
    MeshObjectTypes,
    "mesh_object.types",
    "List custom object types",
    "The project's custom object types: name, category, triangles, size, scale, material slots, source \
     file and how many copies each has.",
    crate::mesh_objects::TypesParams,
    Vec<crate::mesh_objects::TypeInfo>,
    crate::mesh_objects::list_types
);

read_command!(
    LibraryCreate,
    "library.create",
    "Make a Component Library",
    "Makes a Component Library (DM-LIB-004) at `path`: the folder (made when missing) with a \
     `riviera-library.json` manifest in its root. A folder that already holds 3D files becomes a library \
     as it is; a manifest already there is kept. Returns the library's summary.",
    [Effect::FileRead, Effect::FileWrite],
    crate::library::CreateParams,
    crate::library::LibraryInfo,
    crate::library::create
);

read_command!(
    LibraryOpen,
    "library.open",
    "Open a Component Library",
    "Opens the Component Library at `path` (a folder with a riviera-library.json): its id, name and item \
     count. A folder without a manifest is refused (make one with library.create).",
    [Effect::FileRead],
    crate::library::OpenParams,
    crate::library::LibraryInfo,
    crate::library::open_library
);

read_command!(
    LibraryBundled,
    "library.bundled",
    "List the bundled Component Libraries",
    "Lists the Component Libraries that ship with Riviera (DM-LIB-006): interiors furniture, gym \
     equipment, and retail and checkout fixtures, each a folder of model fragments (IFC files) with its \
     manifest. Each has its path, id, name and item count; place an item with component.place_fragment \
     (`library` = its path, `item` = the fragment's path in it).",
    [Effect::FileRead],
    Option<crate::library::BundledParams>,
    Vec<crate::library::LibraryInfo>,
    crate::library::bundled
);

read_command!(
    LibraryList,
    "library.list",
    "List a library folder",
    "A Component Library folder's sub-folders (with how many items are in and below each) and items: \
     mesh files (objects) and IFC files (fragments), each with its name, category, tags and format from \
     the manifest or its folder's settings. `recursive` lists every item below the folder.",
    [Effect::FileRead],
    crate::library::ListParams,
    crate::library::Listing,
    crate::library::list
);

read_command!(
    LibraryImportFiles,
    "library.import_files",
    "Import files into a library",
    "Import into Library: copies `files` (OBJ with its MTL and textures, STL, PLY, glTF with its buffers \
     and images, GLB, IFC) into `folder` of the library and adds their entries to its manifest, with \
     `details` (name, category, tags, import options, product data). A file whose content is already in \
     the library is skipped unless `import_duplicates`; a name in use gets a suffix. Returns what was \
     imported and skipped.",
    [Effect::FileRead, Effect::FileWrite],
    crate::library::ImportFilesParams,
    crate::library::ImportReport,
    crate::library::import_files
);

read_command!(
    LibraryGetMeta,
    "library.get_meta",
    "Get a library item's details",
    "A library item's details from the manifest (what its file's format may not hold) and the settings \
     it inherits from its folder.",
    [Effect::FileRead],
    crate::library::GetMetaParams,
    crate::library::ItemMeta,
    crate::library::get_meta
);

read_command!(
    LibrarySetMeta,
    "library.set_meta",
    "Set library items' details",
    "Sets items' details in the library's manifest (name, description, category, tags, import options, \
     product, provenance, properties; null clears one), or a folder's settings (paths ending in /). The \
     files themselves are not changed.",
    [Effect::FileRead, Effect::FileWrite],
    crate::library::SetMetaParams,
    (),
    crate::library::set_meta
);

read_command!(
    LibraryDeleteItems,
    "library.delete_items",
    "Delete library items",
    "Moves items (and companion files no other item uses) to the library's .deleted folder with their \
     manifest entries; library.restore_items brings them back.",
    [Effect::FileRead, Effect::FileWrite],
    crate::library::DeleteItemsParams,
    Vec<String>,
    crate::library::delete_items
);

read_command!(
    LibraryRestoreItems,
    "library.restore_items",
    "Restore deleted library items",
    "Brings items deleted with library.delete_items back to where they were, with their details.",
    [Effect::FileRead, Effect::FileWrite],
    crate::library::DeleteItemsParams,
    Vec<String>,
    crate::library::restore_items
);

edit_command!(
    ComponentPlace,
    "component.place",
    "Place components",
    "Place Component: one copy at each of `points` on `level` (with `offset`, `rotation`, `mirror`) of a \
     custom object type in the project (`type_id`), or of a Component Library item (`library` and \
     `item`), which is loaded into the project as a type the first time and reused after. Returns the \
     copies.",
    "Place Component",
    [Effect::Edit, Effect::FileRead],
    crate::library::PlaceParams,
    Vec<ElementId>,
    crate::library::place
);

edit_command!(
    ArrayAlongPath,
    "array.along_path",
    "Array along a path",
    "Array along Path (ARC-MOD-033): repeats components (custom object types, or library items loaded as \
     types; several with weights for a random choice) along a path: drawn `points` (polyline, closed or \
     not; `shape` arc through three points; spline through points), a wall or grid `element`, or a floor's, \
     ceiling's or deck's `host_edges` (copies on its top). `distribution`: number, fixed distance (with \
     `justify`), max or min spacing; `counts` per side with corners. `corners`: through, every_corner, \
     skip. `orientation`: follow, fixed, outward, inward, plus `rotation_offset`. `variation`: seeded \
     random rotation and scale ranges and jitter across the path. The array stays parametric: its \
     copies regenerate when the path element, count or component changes. Returns the array.",
    "Array along Path",
    [Effect::Edit, Effect::FileRead],
    crate::path_arrays::AlongPathParams,
    ElementId,
    crate::path_arrays::along_path
);

edit_command!(
    ArrayPlanar,
    "array.planar",
    "Array over a region",
    "Repeats a component over a region of a plane (DUPLICATION_ENGINE.md §4): luminaires or sprinklers \
     over a ceiling, bollards over a plaza, planters over a deck. `region`: drawn `points`, or a `host` \
     (a floor, ceiling or deck) whose boundary it fills, its inner loops as holes (copies on its top), \
     less `obstacles` kept `clearance` clear. `angle` turns the grid. Per axis (`u` along the angle, `v` \
     across): `mode` number, fixed, max or min with its `value`, `justify` start, end or centre (no \
     default: choose it), and `inset_start`/`inset_end` edge offsets, inside which the copies' \
     footprints stay. Cells outside the region or over a hole are left out and counted. `partial` \
     says what copies partly outside do: drop, keep (overhanging) or resize (the axes' spacing \
     evened so the copies sit flush with the insets); leave it out to have them flagged on the \
     suggestions banner. `stagger` rows or columns by half a pitch; `handing` alternate mirrors every \
     other row. The array stays parametric and follows its host. Returns the array and its layout: \
     copies placed, left out, partial, and each fixed axis's fit.",
    "Array over Region",
    [Effect::Edit, Effect::FileRead],
    crate::planar_arrays::CreateParams,
    crate::planar_arrays::Report,
    crate::planar_arrays::create
);

edit_command!(
    ArraySetPlanar,
    "array.set_planar",
    "Change a planar array",
    "Changes a planar array's component, region, obstacles, clearance, level, offset, height, angle, \
     axes, partial-cell policy (`clear_partial` to have partial copies flagged again), stagger, \
     handing, turn or `excluded` cells ([column, row]). Omitted values are kept. Returns the layout.",
    "Edit Planar Array",
    [Effect::Edit, Effect::FileRead],
    crate::planar_arrays::SetParams,
    crate::planar_arrays::Report,
    crate::planar_arrays::set
);

read_command!(
    ArrayPlanarMembers,
    "array.planar_members",
    "List a planar array's copies",
    "A planar array's copies (cell, point, turn, mirrored) and its layout: copies placed, cells left \
     out (outside the region, over a hole or in a no-go zone, or excluded), partial copies and what \
     was done with them, the worst overhang, each axis's spacing and each fixed axis's fit.",
    crate::planar_arrays::ArrayParams,
    crate::planar_arrays::Listing,
    crate::planar_arrays::list
);

edit_command!(
    ArraySet,
    "array.set",
    "Change a path array",
    "Changes a path array's components, path, level, offset, distribution, ends, insets, corners, \
     orientation, variation or height; `reseed` picks a new random arrangement. Omitted values are kept.",
    "Edit Array",
    [Effect::Edit, Effect::FileRead],
    crate::path_arrays::SetParams,
    (),
    crate::path_arrays::set
);

edit_command!(
    ArrayExcludeMember,
    "array.exclude_member",
    "Exclude an array member",
    "Leaves a gap at a path array member's place (by index), for an entrance between two columns, say.",
    "Exclude Member",
    crate::path_arrays::MemberParams,
    (),
    crate::path_arrays::exclude_member
);

edit_command!(
    ArrayRestoreMember,
    "array.restore_member",
    "Restore array members",
    "Restores an excluded path array member (by index), or all of them (`\"all\"`).",
    "Restore Member",
    crate::path_arrays::MemberParams,
    (),
    crate::path_arrays::restore_member
);

read_command!(
    DuplicationSettings,
    "duplication.settings",
    "The model's duplication settings",
    "The model parameters the duplication engine uses (DUPLICATION_ENGINE.md §2): `precision`, the step fit suggestions round pitches and sizes down to, and `tolerance`, the overrun past its space up to which a copy is a warning (beyond it, a model error). Starter values 5 mm and 10 mm (provisional, E-145).",
    Option<crate::bath_rules::NoParams>,
    crate::duplication::Settings,
    |store, _| Ok(crate::duplication::settings(store))
);

edit_command!(
    DuplicationSetSettings,
    "duplication.set_settings",
    "Set the model's duplication settings",
    "Sets the model's duplication `precision` (the rounding step of fit suggestions) or `tolerance` (an overrun up to it is a warning, beyond it a model error); omitted ones are kept. Returns the settings.",
    "Duplication Settings",
    crate::duplication::SetSettingsParams,
    crate::duplication::Settings,
    crate::duplication::set_settings
);

read_command!(
    DuplicationFit,
    "duplication.fit",
    "How copies fit a length",
    "How a `usable` length divides into copies of `size` at `pitch` (default the size): the whole copies, the remainder, whether it is even to the model's precision (or `precision` given), and the alternatives a fit suggestion offers (DUPLICATION_ENGINE.md §2): stretch evenly, adjust the pitch, adjust the count, or absorb the remainder as margins.",
    crate::duplication::FitParams,
    crate::duplication::FitReport,
    crate::duplication::fit_command
);

read_command!(
    SuggestionsList,
    "suggestions.list",
    "List suggestions to review",
    "The suggestions and flags to review (SUGGESTIONS_UI.md), most severe first (model errors, code violations, underflows, fit warnings, advisories; newest first within each): id, severity, title, the evidence, the elements affected, the size of the problem and the remedies offered, each with its predicted effect. Dismissed items are left out unless `include_dismissed`. Sources so far: unit arrays whose stretches do not divide into whole bays, and arrays whose followed path is now shorter than a bay.",
    Option<crate::suggestions::ListParams>,
    Vec<crate::suggestions::Suggestion>,
    crate::suggestions::list
);

edit_command!(
    SuggestionsDismiss,
    "suggestions.dismiss",
    "Dismiss a suggestion",
    "Hides a suggestion (`id`) until it has something new to say: a higher severity, more elements affected, a larger problem, or the problem resolved and come back. The problem itself stays counted with `include_dismissed`. The dismissal is stored with the model.",
    "Dismiss Suggestion",
    crate::suggestions::ItemParams,
    (),
    crate::suggestions::dismiss
);

edit_command!(
    SuggestionsApply,
    "suggestions.apply",
    "Apply a suggestion",
    "Applies one of a suggestion's remedies (`id`, `remedy` as listed) in one undo step, then returns what it did and the suggestions to review now (a bottleneck that moves shows up as a new one).",
    "Apply Suggestion",
    crate::suggestions::ApplyParams,
    crate::suggestions::Applied,
    crate::suggestions::apply
);

read_command!(
    ArrayMembers,
    "array.members",
    "List a path array's members",
    "A path array's members as they are now: index, point, height, rotation, scale and component type.",
    crate::path_arrays::ArrayParams,
    Vec<crate::path_arrays::Member>,
    crate::path_arrays::list_members
);

edit_command!(
    ArrayUnarray,
    "array.unarray",
    "Unarray",
    "Turns a path or planar array's members into independent custom objects where they stand, and \
     deletes the array. Returns the new objects.",
    "Unarray",
    crate::path_arrays::ArrayParams,
    Vec<ElementId>,
    crate::path_arrays::unarray
);

edit_command!(
    RefPlaneCreate,
    "refplane.create",
    "Create a reference plane",
    "Creates a reference plane (ARC-REFP-001): an unbounded construction plane through the line from \
     `start` to `end` and containing the direction of the view it is drawn in (`view_normal`; up for a \
     plan, so the plane is vertical). Points are `[x, y]` (at `z`, or the `level`'s elevation, else 0) \
     or `[x, y, z]`. A named plane (names are unique) is offered as a work plane. Written as an \
     IfcAnnotation (ObjectType ReferencePlane) with its line as the Axis representation. Returns the \
     plane.",
    "Reference Plane",
    crate::ref_planes::CreateParams,
    ElementId,
    crate::ref_planes::create
);

edit_command!(
    RefPlaneRename,
    "refplane.rename",
    "Rename a reference plane",
    "Renames a reference plane; an empty name unnames it (it then no longer appears among the named \
     work planes).",
    "Rename Reference Plane",
    crate::ref_planes::RenameParams,
    (),
    crate::ref_planes::rename
);

edit_command!(
    RefPlaneSet,
    "refplane.set",
    "Change a reference plane",
    "Moves a reference plane's line ends (`[x, y]` keeps their heights) or changes its subcategory \
     (empty clears it). Model lines on the plane follow it.",
    "Edit Reference Plane",
    crate::ref_planes::SetParams,
    (),
    crate::ref_planes::set
);

read_command!(
    RefPlaneList,
    "refplane.list",
    "List reference planes",
    "Every reference plane: its name, line, view direction, normal and subcategory.",
    crate::builtin::NoParams,
    Vec<crate::ref_planes::RefPlaneInfo>,
    crate::ref_planes::list_command
);

edit_command!(
    WorkPlaneSet,
    "workplane.set",
    "Set a view's work plane",
    "Sets the active work plane of a view (ARC-WP-001), which the Model Line tool and other \
     work-plane tools draw on: one of `level` (with an `offset`), `grid`, `ref_plane` or an explicit \
     `plane` `{origin, x_dir, normal}`. A plan's work plane is its level until one is set.",
    "Set Work Plane",
    crate::work_planes::SetParams,
    crate::work_planes::WorkPlaneInfo,
    crate::work_planes::set
);

read_command!(
    WorkPlaneGet,
    "workplane.get",
    "Get a view's work plane",
    "A view's active work plane: what defines it, a label, the resolved plane (origin, x, y, normal), \
     and whether its grid is shown.",
    crate::work_planes::ViewParams,
    crate::work_planes::WorkPlaneInfo,
    crate::work_planes::get
);

edit_command!(
    WorkPlaneShow,
    "workplane.show",
    "Show or hide the work plane",
    "Shows or hides a view's work plane as a grid (with `grid_spacing`, metres).",
    "Show Work Plane",
    crate::work_planes::ShowParams,
    (),
    crate::work_planes::show
);

read_command!(
    WorkPlaneList,
    "workplane.list",
    "List the named work planes",
    "The planes a work plane can be chosen from by name: levels, grids and named reference planes.",
    crate::builtin::NoParams,
    Vec<crate::work_planes::NamedPlane>,
    crate::work_planes::list_named
);

edit_command!(
    ElementSetWorkPlane,
    "element.set_work_plane",
    "Move elements to another work plane",
    "Puts model lines on another work plane (one of `level` with `offset`, `grid`, `ref_plane` or \
     `plane`), projected onto it where they stand; they then follow that plane.",
    "Pick New Work Plane",
    crate::work_planes::SetElementParams,
    (),
    crate::work_planes::set_element
);

edit_command!(
    ElementDissociateWorkPlane,
    "element.dissociate_work_plane",
    "Dissociate elements from their work plane",
    "Fixes model lines where they are, on a plane that no longer follows its level, grid or \
     reference plane.",
    "Dissociate",
    crate::work_planes::ElementsParams,
    (),
    crate::work_planes::dissociate
);

edit_command!(
    ModelLineCreate,
    "modelline.create",
    "Draw model lines",
    "Draws model lines (ARC-MLIN-001): 3D lines on a work plane, shown in every view. Each curve \
     (`line` with optional `through` points: one makes an arc, more a spline) is in the work plane's \
     coordinates: on a level, plan x and y; on a vertical plane, along its line from its start and up. \
     The plane is one of `level` (with `offset`), `grid`, `ref_plane` or `plane` (the lowest level when \
     omitted). `line_style` is one of `modelline.styles`. The lines follow their plane. Written as \
     IfcAnnotation (ObjectType ModelLine) with a styled 3D polyline. Returns one line per curve.",
    "Model Lines",
    crate::model_lines::CreateParams,
    Vec<ElementId>,
    crate::model_lines::create
);

edit_command!(
    ModelLineSet,
    "modelline.set",
    "Change model lines",
    "Changes model lines' line style, or one line's curve (work plane coordinates).",
    "Edit Model Lines",
    crate::model_lines::SetParams,
    (),
    crate::model_lines::set
);

read_command!(
    ModelLineList,
    "modelline.list",
    "List model lines",
    "Every model line as it is now: its world polyline, line style and work plane.",
    crate::builtin::NoParams,
    Vec<crate::model_lines::ModelLineInfo>,
    crate::model_lines::list_command
);

read_command!(
    ModelLineStyles,
    "modelline.styles",
    "List line styles",
    "The line styles model lines can use: name, pen, pattern and colour.",
    crate::builtin::NoParams,
    Vec<crate::model_lines::LineStyle>,
    crate::model_lines::styles_command
);

edit_command!(
    DatumSetExtent,
    "datum.set_extent",
    "Move a datum's end",
    "Moves one end (`start` or `end`) of a level, grid or reference plane (ARC-DATUM-001). Without a \
     view, `point` is `[x, y]` in plan and sets the 3D (model) extent shared by every view. In a plan \
     view it sets that view's 2D extent; in a section or elevation `point` is `[across, height]` and \
     sets the view's range (a grid's heights, a level's ends). `model: true` sets the 3D extent from \
     the view instead.",
    "Datum Extent",
    crate::datum_extents::SetExtentParams,
    (),
    crate::datum_extents::set_extent
);

edit_command!(
    DatumResetTo3d,
    "datum.reset_to_3d",
    "Reset to 3D extents",
    "Removes the datums' 2D extents in a view, so they show their 3D extents there again.",
    "Reset to 3D Extents",
    crate::datum_extents::ViewDatumsParams,
    (),
    crate::datum_extents::reset_to_3d
);

edit_command!(
    DatumMaximize3d,
    "datum.maximize_3d",
    "Maximize 3D extents",
    "Stretches grids and reference planes over the model's bounding box (in plan and in height, with \
     a 1 m margin); a level crosses every view again.",
    "Maximize 3D Extents",
    crate::datum_extents::DatumsParams,
    (),
    crate::datum_extents::maximize_3d
);

edit_command!(
    DatumPropagateExtents,
    "datum.propagate_extents",
    "Propagate extents",
    "Copies the datums' 2D extents, bubbles and elbows in one view to other views: plans to plans, \
     sections and elevations to parallel ones.",
    "Propagate Extents",
    crate::datum_extents::PropagateParams,
    (),
    crate::datum_extents::propagate
);

edit_command!(
    DatumSetBubble,
    "datum.set_bubble",
    "Show or hide a datum's bubble",
    "Shows or hides a datum's bubble at one end (`start` or `end`) in one view.",
    "Datum Bubble",
    crate::datum_extents::BubbleParams,
    (),
    crate::datum_extents::set_bubble
);

edit_command!(
    DatumAddElbow,
    "datum.add_elbow",
    "Add an elbow to a grid",
    "Adds a jog near a grid's bubble at one end in one plan: the bubble moves `offset` paper \
     millimetres to the left of the line's direction (negative: right; 5 by default; 0 removes it).",
    "Add Elbow",
    crate::datum_extents::ElbowParams,
    (),
    crate::datum_extents::add_elbow
);

edit_command!(
    DatumAssignScopeBox,
    "datum.assign_scope_box",
    "Assign datums to a scope box",
    "Assigns levels, grids and reference planes to a scope box (ARC-SCOPE-001), or clears it (`null`). \
     They then show only in views whose plane crosses the box, and grid and reference plane lines are \
     clipped to its footprint and follow it. Cleared, they keep their extents.",
    "Assign Scope Box",
    crate::datum_extents::AssignParams,
    (),
    crate::datum_extents::assign_scope_box
);

read_command!(
    DatumGet,
    "datum.get",
    "Get a datum's extents",
    "A datum's 3D extent (line, heights, plan extent, scope box) and, with a view, its 2D extent there \
     (`mode` 3D or 2D), bubbles and elbows.",
    crate::datum_extents::GetParams,
    crate::datum_extents::DatumState,
    crate::datum_extents::get
);

edit_command!(
    ScopeBoxCreate,
    "scopebox.create",
    "Create a scope box",
    "Creates a named scope box (ARC-SCOPE-001) from a rectangle in plan (two opposite corners, square to \
     an optional `rotation`), from a level (or below the lowest) up `height` (or above the highest level). \
     Written as an IfcAnnotation (ObjectType ScopeBox) with a Box representation. Returns the box.",
    "Scope Box",
    crate::scope_boxes::CreateParams,
    ElementId,
    crate::scope_boxes::create
);

edit_command!(
    ScopeBoxSetExtents,
    "scopebox.set_extents",
    "Change a scope box",
    "Resizes a scope box to two opposite corners `min` and `max` (`[x, y, z]`, square to its rotation), \
     turns it (`rotation`) or renames it. Its datums follow.",
    "Edit Scope Box",
    crate::scope_boxes::SetExtentsParams,
    (),
    crate::scope_boxes::set_extents
);

read_command!(
    ScopeBoxList,
    "scopebox.list",
    "List scope boxes",
    "Every scope box: name, centre, size, rotation, heights and the datums assigned to it.",
    crate::builtin::NoParams,
    Vec<crate::scope_boxes::ScopeBoxInfo>,
    crate::scope_boxes::list_command
);

edit_command!(
    ViewAssignScopeBox,
    "view.assign_scope_box",
    "Assign views to a scope box",
    "Records the scope box of views (or clears it with `null`); their crop regions will follow it.",
    "Assign Scope Box",
    crate::scope_boxes::AssignViewsParams,
    (),
    crate::scope_boxes::assign_views
);

edit_command!(
    ConstraintLockDimension,
    "constraint.lock_dimension",
    "Lock a dimension",
    "Locks a dimension's segment (or every segment) at its current value (ARC-CNST-001): from then on \
     moving one of its references moves the other with it. Returns the new constraints.",
    "Lock Dimension",
    crate::constraints::LockParams,
    Vec<ElementId>,
    crate::constraints::lock_dimension
);

edit_command!(
    ConstraintUnlockDimension,
    "constraint.unlock_dimension",
    "Unlock a dimension",
    "Removes the locks of a dimension's segment, or of all its segments.",
    "Unlock Dimension",
    crate::constraints::LockParams,
    (),
    crate::constraints::unlock_dimension
);

edit_command!(
    ConstraintSetEquality,
    "constraint.set_equality",
    "Make a dimension's segments equal (EQ)",
    "Turns EQ on (the dimension's inner references move so its segments are equal, and stay so) or \
     off. Needs a dimension with at least two segments. Returns the constraint when on.",
    "EQ",
    crate::constraints::EqualityParams,
    Option<ElementId>,
    crate::constraints::set_equality
);

edit_command!(
    ConstraintLockAlignment,
    "constraint.lock_alignment",
    "Lock an alignment",
    "Locks two aligned, parallel references together (references as for `dim.create_aligned`: \
     `face:ext`, `face:int` or `axis` of walls, `axis` of grids and reference planes). They then move \
     together. Returns the constraint.",
    "Lock Alignment",
    crate::constraints::AlignmentParams,
    ElementId,
    crate::constraints::lock_alignment
);

edit_command!(
    ConstraintDelete,
    "constraint.delete",
    "Delete constraints",
    "Deletes constraints (Remove Constraints); the elements stay where they are.",
    "Remove Constraints",
    crate::constraints::DeleteParams,
    (),
    crate::constraints::delete
);

read_command!(
    ConstraintList,
    "constraint.list",
    "List constraints",
    "The model's constraints (or those on one element): kind, references, direction, locked value, \
     the dimension that made it, and whether it holds now.",
    crate::constraints::ListParams,
    Vec<crate::constraints::ConstraintInfo>,
    crate::constraints::list
);

read_command!(
    DimTemporaryQuery,
    "dim.temporary_query",
    "Temporary dimensions of an element",
    "The temporary dimensions of an element (ARC-DIM-001): from a straight wall's location line, a grid or \
     a reference plane to the nearest parallel wall, grid or reference plane on each side (within 30 m); \
     from a door's or window's centre along its wall to the nearest crossing walls. Each has its ends, \
     value, the other reference and the direction that lengthens it.",
    crate::temp_dims::QueryParams,
    Vec<crate::temp_dims::TempDim>,
    crate::temp_dims::query
);

edit_command!(
    DimTemporarySet,
    "dim.temporary_set",
    "Drive a temporary dimension",
    "Moves an element so its temporary dimension `index` has `value` (metres); the other reference \
     stays. Doors and windows slide along their wall.",
    "Move",
    crate::temp_dims::SetParams,
    (),
    crate::temp_dims::set
);

edit_command!(
    DimMakePermanent,
    "dim.make_permanent",
    "Make a temporary dimension permanent",
    "Creates an aligned dimension in a view in place of an element's temporary dimension `index`. \
     Returns the dimension.",
    "Dimension",
    crate::temp_dims::PermanentParams,
    ElementId,
    crate::temp_dims::make_permanent
);

edit_command!(
    ViewRevealConstraints,
    "view.reveal_constraints",
    "Reveal constraints",
    "Shows (or hides) every constraint in a view, drawn in red (ARC-CNST-001).",
    "Reveal Constraints",
    crate::constraints::RevealParams,
    (),
    crate::constraints::reveal
);

edit_command!(
    GroupCreate,
    "group.create",
    "Create a group",
    "Makes the elements (and the doors and windows of walls among them) the first instance of a new group type (ARC-GRP-001); its origin is the middle of their extent. Returns the type's key and the instance.",
    "Create Group",
    crate::groups::CreateParams,
    crate::groups::Created,
    crate::groups::create
);

edit_command!(
    GroupPlace,
    "group.place",
    "Place a group",
    "A new instance of a group type with its origin at `point`, turned by `rotation`: its members are made from the type's template.",
    "Place Group",
    crate::groups::PlaceParams,
    crate::id::ElementId,
    crate::groups::place
);

edit_command!(
    GroupUngroup,
    "group.ungroup",
    "Ungroup",
    "Group instances go; their members stay as independent elements.",
    "Ungroup",
    crate::groups::InstancesParams,
    Vec<crate::id::ElementId>,
    crate::groups::ungroup
);

edit_command!(
    GroupSwapType,
    "group.swap_type",
    "Swap group type",
    "Instances become another group type at their origins.",
    "Swap Group",
    crate::groups::SwapParams,
    (),
    crate::groups::swap_type
);

edit_command!(
    GroupDuplicateType,
    "group.duplicate_type",
    "Duplicate a group type",
    "A copy of a group type under a new name; returns its key.",
    "Duplicate Group",
    crate::groups::TypeNameParams,
    String,
    crate::groups::duplicate_type
);

edit_command!(
    GroupRenameType,
    "group.rename_type",
    "Rename a group type",
    "Renames a group type and its instances.",
    "Rename Group",
    crate::groups::TypeNameParams,
    (),
    crate::groups::rename_type
);

edit_command!(
    GroupEdit,
    "group.edit",
    "Edit a group",
    "Opens the group editor on an instance (ARC-GRP-002): its members can then be changed, added (group.add_members) and removed (group.remove_members) until group.finish or group.cancel.",
    "Edit Group",
    crate::groups::InstanceParams,
    (),
    crate::groups::edit
);

edit_command!(
    GroupAddMembers,
    "group.add_members",
    "Add to the edited group",
    "Elements join the group being edited.",
    "Add to Group",
    crate::groups::MembersParams,
    (),
    crate::groups::add_members
);

edit_command!(
    GroupRemoveMembers,
    "group.remove_members",
    "Remove from the edited group",
    "Members leave the group being edited (they stay as elements).",
    "Remove from Group",
    crate::groups::MembersParams,
    (),
    crate::groups::remove_members
);

edit_command!(
    GroupFinish,
    "group.finish",
    "Finish editing a group",
    "The edited instance becomes its type's template and every other instance of the type is remade from it.",
    "Finish Group",
    crate::groups::NoParams,
    (),
    crate::groups::finish
);

edit_command!(
    GroupCancel,
    "group.cancel",
    "Cancel editing a group",
    "The edited instance is remade from its type as it was; elements added go back to being independent.",
    "Cancel Group",
    crate::groups::NoParams,
    (),
    crate::groups::cancel
);

edit_command!(
    GroupExcludeMember,
    "group.exclude_member",
    "Exclude a group member",
    "A member (by element or key) is gone from this instance only (ARC-GRP-003).",
    "Exclude",
    crate::groups::MemberParams,
    (),
    crate::groups::exclude_member
);

edit_command!(
    GroupRestoreMember,
    "group.restore_member",
    "Restore excluded members",
    "An excluded member (or all, without `member_key`) comes back.",
    "Restore Excluded",
    crate::groups::RestoreParams,
    (),
    crate::groups::restore_member
);

edit_command!(
    GroupMoveMemberToProject,
    "group.move_member_to_project",
    "Move a member to the project",
    "A member leaves this instance as an independent element; returns it.",
    "Move to Project",
    crate::groups::MemberParams,
    crate::id::ElementId,
    crate::groups::move_member_to_project
);

edit_command!(
    SelectionSetSave,
    "selectionset.save",
    "Save a selection",
    "Names a set of elements (ARC-SEL-002); members of groups join as their group. A taken name is refused unless `replace`. Returns its key.",
    "Save Selection",
    crate::selection_sets::SaveParams,
    String,
    crate::selection_sets::save
);

edit_command!(
    SelectionSetEdit,
    "selectionset.edit",
    "Edit a saved selection",
    "Adds and removes members of a saved selection.",
    "Edit Selection",
    crate::selection_sets::EditParams,
    (),
    crate::selection_sets::edit
);

edit_command!(
    SelectionSetDelete,
    "selectionset.delete",
    "Delete a saved selection",
    "Deletes a saved selection.",
    "Delete Selection",
    crate::selection_sets::SetParams,
    (),
    crate::selection_sets::delete
);

edit_command!(
    SelectionSetRename,
    "selectionset.rename",
    "Rename a saved selection",
    "Renames a saved selection.",
    "Rename Selection",
    crate::selection_sets::RenameParams,
    (),
    crate::selection_sets::rename
);

read_command!(
    GroupList,
    "group.list",
    "List groups",
    "Group types with their member counts and instances.",
    [Effect::Read],
    crate::groups::NoParams,
    Vec<crate::groups::TypeInfo>,
    |store, p| crate::groups::list(store, p)
);

read_command!(
    SelectionSetLoad,
    "selectionset.load",
    "Load a saved selection",
    "The members of a saved selection that still exist (select them with selection.set).",
    [Effect::Read],
    crate::selection_sets::SetParams,
    Vec<crate::id::ElementId>,
    |store, p| crate::selection_sets::load(store, p)
);

read_command!(
    SelectionSetList,
    "selectionset.list",
    "List saved selections",
    "Saved selections by name with their member counts.",
    [Effect::Read],
    crate::selection_sets::ListParams,
    Vec<crate::selection_sets::SetInfo>,
    |store, p| crate::selection_sets::list(store, p)
);

edit_command!(
    SelectionSetSetExport,
    "selectionset.set_export",
    "Export selection sets as IfcGroups",
    "The project option Selection sets as IfcGroup (ARC-SEL-002): with `as_ifc_group`, each saved selection is written on save as an IfcGroup (ObjectType SelectionSet) whose IfcRelAssignsToGroup lists exactly its members that still exist.",
    "Selection Sets Export",
    crate::selection_sets::ExportParams,
    (),
    crate::selection_sets::set_export
);

edit_command!(
    InPlaceCreate,
    "inplace.create",
    "Model in place",
    "A unique free-form element (ARC-INPL-001) of a `category` (Generic Models, Walls, Floors, Roofs, \
     Ceilings, Columns, Casework, Furniture, Stairs, Railings), named, with forms: each `kind` \
     extrusion (`start`, `end` out of its plane), blend (`top` profile, `start`, `end`), revolve \
     (`axis` two points in the plane, `start`, `end` angles) or sweep (`path` in plan, `z`, \
     `closed`; the profile x across, y up), with a `profile` in its work plane, solid or `void`.",
    "Model In-Place",
    crate::in_place::CreateParams,
    crate::id::ElementId,
    crate::in_place::create
);

edit_command!(
    InPlaceAddForm,
    "inplace.add_form",
    "Add a form to an in-place element",
    "Adds a solid or void form (as in inplace.create) to an in-place element; returns its index.",
    "Add Form",
    crate::in_place::AddFormParams,
    usize,
    crate::in_place::add_form
);

edit_command!(
    InPlaceRemoveForm,
    "inplace.remove_form",
    "Remove a form from an in-place element",
    "Removes an in-place element's form by index.",
    "Remove Form",
    crate::in_place::RemoveFormParams,
    (),
    crate::in_place::remove_form
);

edit_command!(
    ModelTextCreate,
    "modeltext.create",
    "Place model text",
    "Three-dimensional lettering on a work plane (ARC-MTXT-001): `text` (line breaks for lines), at \
     `point` in the plane, `size` letter height (default 300 mm), `depth` out of the plane (0 flat), \
     `rotation`, `align` left, center or right.",
    "Model Text",
    crate::model_text::CreateParams,
    crate::id::ElementId,
    crate::model_text::create
);

edit_command!(
    ModelTextSet,
    "modeltext.set_text",
    "Edit model text",
    "Changes a model text's text, size, depth, alignment or material.",
    "Edit Text",
    crate::model_text::SetParams,
    (),
    crate::model_text::set
);

edit_command!(
    PartsCreate,
    "parts.create",
    "Create parts",
    "Divides each element into parts (ARC-PART-001): one per layer of a straight layered wall (its finished body sliced at the layer boundaries, openings and joins included), or one for the whole body of a single-layer wall, floor, ceiling, roof, column or beam. Parts follow their element. Ineligible elements are skipped with a warning.",
    "Create Parts",
    crate::parts::CreateParams,
    Vec<crate::id::ElementId>,
    crate::parts::create
);

edit_command!(
    PartsDivide,
    "parts.divide",
    "Divide parts",
    "Cuts parts into pieces (ARC-PART-002) along sketched `lines` (each swept along the work plane's `normal`, by default the first part's largest face's) and intersecting `refs` (levels, grids and reference planes with an offset, which the cuts follow), with a `gap` between pieces.",
    "Divide Parts",
    crate::parts::DivideParams,
    crate::parts::Divided,
    crate::parts::divide
);

edit_command!(
    PartsMerge,
    "parts.merge",
    "Merge parts",
    "One part from touching parts of the same material (ARC-PART-003); the merged parts are kept, not drawn, until it is deleted.",
    "Merge Parts",
    crate::parts::IdsParams,
    crate::id::ElementId,
    crate::parts::merge
);

edit_command!(
    PartsExclude,
    "parts.exclude",
    "Exclude parts",
    "Excluded parts stay in the model but are not drawn, scheduled or exported (ARC-PART-003).",
    "Exclude Parts",
    crate::parts::IdsParams,
    (),
    crate::parts::exclude
);

edit_command!(
    PartsRestore,
    "parts.restore",
    "Restore parts",
    "Brings excluded parts back.",
    "Restore Parts",
    crate::parts::IdsParams,
    (),
    crate::parts::restore
);

edit_command!(
    PartsSetOverrides,
    "parts.set_overrides",
    "Set part overrides",
    "A part's own `material` (empty for Material By Original) and Base Level (`base_level_id`, or `base_level`: by_original or non_associated) (ARC-PART-004).",
    "Part Overrides",
    crate::parts::OverridesParams,
    (),
    crate::parts::set_overrides
);

edit_command!(
    ViewSetPartsVisibility,
    "view.set_parts_visibility",
    "Set a view's parts visibility",
    "`show_parts` (sources with parts hidden), `show_original` (parts hidden) or `show_both` (ARC-PART-004).",
    "Parts Visibility",
    crate::parts::VisibilityParams,
    (),
    crate::parts::set_visibility
);

read_command!(
    PartsInfo,
    "parts.info",
    "A part's properties",
    "Volume, largest face area, material (and whether by original), Core or Finish, original category and type, base level, excluded and whether it is divided or merged (ARC-PART-004).",
    [Effect::Read],
    crate::parts::InfoParams,
    crate::parts::PartInfo,
    |store, p| crate::parts::info(store, p)
);

read_command!(
    LibraryUpdates,
    "library.updates",
    "Placed components with updates in their library",
    "Lists each type in the project placed from the library at `library` (a folder, or a FileEngine library's \
     address, brought up to date first) and whether its item has changed there since it was loaded \
     (COL-FE-016): current, changed (*Update available*) or missing; an item that moved is found by its GUID.",
    crate::library::UpdatesParams,
    Vec<crate::library::Update>,
    crate::library::updates
);

edit_command!(
    LibraryReloadItem,
    "library.reload_item",
    "Reload a component from its library",
    "Reads a placed type's mesh again from its item in the library at `library` (COL-FE-016): every copy \
     changes, slot colours are kept where the slots' names still match, and the type's link follows an item \
     that moved.",
    "Reload from Library",
    crate::library::ReloadItemParams,
    (),
    crate::library::reload_item
);
