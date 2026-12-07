// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Steelwork commands: steel detail, cuts, connections and numbering. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(ColumnLoadSection),
        registry.add(StructuralCatalogs),
        registry.add(ConnectionTypeList),
        registry.add(CustomCustomize),
        registry.add(CustomAdd),
        registry.add(CustomRemove),
        registry.add(CustomExpose),
        registry.add(CustomSet),
        registry.add(CustomList),
        registry.add(CheckSetForces),
        registry.add(CheckRecord),
        registry.add(CheckStatus),
        registry.add(NumberingRun),
        registry.add(NumberingPreview),
        registry.add(CutCope),
        registry.add(CutMiter),
        registry.add(CutSaw),
        registry.add(CutThrough),
        registry.add(CutBy),
        registry.add(CutUncope),
        registry.add(CutList),
        registry.add(ModShorten),
        registry.add(ModCopeSkewed),
        registry.add(ModContourCut),
        registry.add(ModCornerCut),
        registry.add(PlateCreate),
        registry.add(PlateSet),
        registry.add(PlateInfo),
        registry.add(BoltPatternCreate),
        registry.add(AnchorPatternCreate),
        registry.add(HolePatternCreate),
        registry.add(StudPatternCreate),
        registry.add(PatternSet),
        registry.add(PatternInfo),
        registry.add(WeldCreate),
        registry.add(WeldSet),
        registry.add(WeldInfo),
        registry.add(WeldEdges),
        registry.add(WeldReview),
        registry.add(WeldTables),
        registry.add(FaceList),
        registry.add(ConnectionRuleSets),
        registry.add(ConnectionReportCsv),
        registry.add(ConnectionAutomate),
        registry.add(ConnectionApplyAutomation),
        registry.add(ConnectionSetRuleSet),
        registry.add(ConnectionTypeEditParameters),
        registry.add(StructuralConnectionSetType),
        registry.add(StructuralConnectionOverride),
        registry.add(ConnectionCreate),
        registry.add(ConnectionSet),
        registry.add(ConnectionInfo),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    ColumnLoadSection,
    "column.load_section",
    "Load a standard section as a column type",
    "Makes a structural column type from a standard section in Riviera's catalogues (STR-COL-001), \
     for example `W12x40` (AISC) or `HEB 300` (Euronorm), with its exact dimensions, designation and \
     the family's usual steel grade as its material (or `material`). An existing type of the same \
     designation and material is reused. Returns the type.",
    "Load Section",
    crate::steel_sections::LoadParams,
    ElementId,
    crate::steel_sections::load_column_section
);

edit_command!(
    ConnectionAutomate,
    "structural_connection.automate",
    "Automate connections",
    "Places library connections on many joins at once (STR-STL-004). Joins are found in the framing \
     (`element_ids` limits them to those members' joins): each column's foot where no column stands \
     below, each beam end on the column or girder it rests on, and each brace end at the column (else \
     beam) its axis meets. Each gets the type of the first rule that matches (`rule_set` by name, \
     Default when omitted, or `rules` given here); a rule without a depth range uses its type's range \
     of applicability. Only steel members are connected. A join with a connection on the same members \
     is skipped, or with `existing: replace_generic` a generic one gets the type. Where the generator \
     fails a generic connection marked Failed holds the join. With `preview` nothing changes. Returns \
     the report: a line per join with its kind, point, members, type, status (placed, skipped, failed) \
     and reason, and the counts. The run is one undo step and is logged with the project.",
    "Automate Connections",
    crate::steel_auto::AutomateParams,
    crate::steel_auto::Report,
    crate::steel_auto::automate
);

edit_command!(
    ConnectionApplyAutomation,
    "structural_connection.apply_automation",
    "Apply an automation preview",
    "Applies a preview's report from `structural_connection.automate` as it stands (STR-STL-004): \
     its placed lines are placed (skipped again where a member has gone or a detailed connection has \
     appeared since). Returns the report of what was done.",
    "Automate Connections",
    crate::steel_auto::ApplyParams,
    crate::steel_auto::Report,
    crate::steel_auto::apply_report
);

edit_command!(
    ConnectionSetRuleSet,
    "structural_connection.set_rule_set",
    "Save a connection rule set",
    "Saves one of the project's connection automation rule sets by `name` (STR-STL-004): an ordered \
     list of `rules`, each a library `type_id`, a `join` (column_base, beam_column, beam_beam, brace), \
     and optional `main_sections`, `sections` (i_shape, channel, angle, tee, rectangular_hollow, \
     circular_hollow, …), `depth_min` and `depth_max` (metres, of the connected member). Null `rules` \
     removes it. Returns how many rule sets the project has.",
    "Connection Rule Set",
    crate::steel_auto::SetRuleSetParams,
    usize,
    crate::steel_auto::set_rule_set
);

edit_command!(
    ConnectionCreate,
    "structural_connection.create",
    "Place a structural connection",
    "Places a generic structural connection (STR-CONN-001) at the join of `member_ids` (two or more \
     beams, braces, truss members or columns whose axes meet within 500 mm; the first is the main \
     member): an IfcElementAssembly (USERDEFINED, STRUCTURAL_CONNECTION) carrying the connection's \
     information. It follows its members and goes when any of them goes. Plans draw it as a circle with \
     a spoke toward each member. Returns the connection.",
    "Structural Connection",
    crate::connections::CreateParams,
    ElementId,
    crate::connections::create
);

edit_command!(
    ConnectionSet,
    "structural_connection.set",
    "Set connections' information",
    "Sets structural connections' approval status, code-check status (not_checked, passed, failed), \
     fabricator and override-by-instance flag; an empty text clears it.",
    "Connection Information",
    crate::connections::SetParams,
    (),
    crate::connections::set
);

edit_command!(
    ConnectionTypeEditParameters,
    "connection_type.edit_parameters",
    "Change a connection type's parameters",
    "Changes a steel connection type's parameters for this project (metres or counts; null returns one to \
     the region's default); every connection of the type is made afresh. Returns how many.",
    "Connection Type Parameters",
    crate::steel_fab::EditTypeParams,
    usize,
    crate::steel_fab::edit_type
);

edit_command!(
    StructuralConnectionSetType,
    "structural_connection.set_type",
    "Give connections a type",
    "Gives connections a steel connection type (or `generic`): their members must fit the type's input \
     signature (count and roles); its plates, bolts, anchor rods and welds are made as fabrication \
     elements (IfcPlate, IfcMechanicalFastener, IfcFastener) aggregated by the connection.",
    "Connection Type",
    crate::steel_fab::SetTypeParams,
    Vec<ElementId>,
    crate::steel_fab::set_type
);

edit_command!(
    StructuralConnectionOverride,
    "structural_connection.override",
    "Override a connection's parameters",
    "Gives one connection its own parameter values (null returns one to the type's); its fabrication \
     elements are made afresh and it is flagged as overridden.",
    "Connection Parameters",
    crate::steel_fab::OverrideParams,
    (),
    crate::steel_fab::override_params
);

read_command!(
    StructuralCatalogs,
    "structural.catalogs",
    "List standard section catalogues",
    "The standard section catalogues built into Riviera (STR-COL-001): each one's family, standard, \
     shape, usual steel grade and designations. Their numbers come from public sources recorded in the \
     research log.",
    Option<crate::steel_sections::ListParams>,
    Vec<crate::steel_sections::CatalogInfo>,
    |s, p| Ok(crate::steel_sections::list(s, &p.unwrap_or_default()))
);

read_command!(
    ConnectionInfo,
    "structural_connection.info",
    "Structural connections' information",
    "For each connection: its type, join point, members (main first), approval status, code-check \
     status, fabricator and override flag.",
    crate::connections::InfoParams,
    Vec<crate::connections::Info>,
    |s, p| crate::connections::info(s, &p)
);

read_command!(
    ConnectionTypeList,
    "connection_type.list",
    "The steel connection library",
    "The built-in steel connection types (STR-STL-002), authored from first principles: shear plate \
     (fin plate), extended end plate, pinned base plate and brace gusset plate. Each has its group, \
     input signature (members and roles), parameters (key, label, length or count, tab, metric and \
     US defaults) with this project's values, and how many connections use it.",
    Option<serde_json::Value>,
    Vec<crate::steel_fab::TypeInfo>,
    |s, _| Ok(crate::steel_fab::list(s))
);

read_command!(
    ConnectionRuleSets,
    "structural_connection.rule_sets",
    "Connection automation rule sets",
    "The rule sets connection automation can use (STR-STL-004): the built-in Default (base plates \
     under columns, shear plates where beams meet columns or girders, gussets at braces' ends) and \
     the project's own, each an ordered list of rules (a type, the join kind: column_base, \
     beam_column, beam_beam or brace, optional main and connected sections and a depth range); the \
     library types' ranges of applicability (connected member depth, metres); and the runs so far.",
    Option<serde_json::Value>,
    crate::steel_auto::RulesInfo,
    |s, _| Ok(crate::steel_auto::rules_info(s))
);

read_command!(
    ConnectionReportCsv,
    "structural_connection.automation_csv",
    "An automation report as CSV",
    "An automation report (from `structural_connection.automate` or `apply_automation`) as CSV: one \
     row per join with its kind, point, members, type, status (placed, skipped, failed), reason and \
     connection.",
    crate::steel_auto::CsvParams,
    serde_json::Value,
    |_, p| Ok(crate::steel_auto::report_csv(p))
);

edit_command!(
    PlateCreate,
    "plate.create",
    "Place a steel plate",
    "Places a plate (STR-STL-005): a single closed `contour` (corners, or `segments` of lines and \
     arcs through a middle point, which must join within 0.1 mm and not cross) in the coordinates \
     of a work plane (`level` with `offset`, `grid`, `ref_plane`, an explicit `plane`) or of a \
     `face` of a column, beam, brace or plate (`{element, face, offset}`; faces from `face.list`). \
     `thickness` 1–200 mm (default 10 mm); `justification` bottom (the default: the plate on the \
     normal's side, outside a face), centre or top; `material`, `coating` and `role` (stiffener, \
     cap plate, …). A plate on a face moves with its element and stays where it was, unhosted, if \
     the element is deleted. IfcPlate (SHEET), drawn at Fine detail. Returns the plate.",
    "Plate",
    crate::steel_detail::PlateCreateParams,
    ElementId,
    crate::steel_detail::plate_create
);

edit_command!(
    PlateSet,
    "plate.set",
    "Edit plates",
    "Changes plates' `contour` (Edit Contour), `thickness`, `justification`, `material`, `coating` \
     or `role` (STR-STL-005).",
    "Edit Plate",
    crate::steel_detail::PlateSetParams,
    (),
    crate::steel_detail::plate_set
);

read_command!(
    PlateInfo,
    "plate.info",
    "Plates' contour and placement",
    "For each plate: its plane (and whether it is still hosted by a face), contour in the plane and \
     in the world, normal, thickness, justification, area, material, coating and role.",
    crate::steel_detail::IdsParams,
    Vec<crate::steel_detail::PlateInfo>,
    |s, p| crate::steel_detail::plate_info(s, p)
);

edit_command!(
    BoltPatternCreate,
    "bolt_pattern.create",
    "Place a bolt pattern",
    "Places bolts through the elements they join (STR-STL-006): `element_ids` (two or more), the \
     plane they are square to (a work plane or a `face`), and a `layout`: `{shape: rect, rows, \
     columns, spacing_x, spacing_y, centre}` or `{shape: circle, count, radius, centre, \
     start_angle}` in the plane. `diameter` (default M20, 3/4\" under US codes), `standard` \
     (generic_metric or generic_inch proportions), `grade`, `grip_increase`, `hole_tolerance` \
     (2 mm or 1/16\"), `slot`, `inverted`, `location` (shop, site), `coating`. The grip (first entry \
     to last exit through the elements), the bolt length under the head (grip, two washers, a nut \
     and thread, rounded up to 5 mm or 1/4\") and the holes in each element are found from the \
     elements' bodies. An IfcElementAssembly (FASTENER_GROUP) aggregating IfcMechanicalFastener \
     (BOLT) elements; holes are written to IFC as openings. Returns the pattern.",
    "Bolt Pattern",
    crate::steel_detail::PatternCreateParams,
    ElementId,
    crate::steel_detail::bolt_pattern_create
);

edit_command!(
    AnchorPatternCreate,
    "anchor_pattern.create",
    "Place an anchor pattern",
    "Places anchor rods between steel and concrete (STR-STL-006), as `bolt_pattern.create` with \
     `length` (default 400 mm): each rod from a nut above the steel down into the concrete \
     (IfcMechanicalFastener ANCHORBOLT).",
    "Anchor Pattern",
    crate::steel_detail::PatternCreateParams,
    ElementId,
    crate::steel_detail::anchor_pattern_create
);

edit_command!(
    HolePatternCreate,
    "hole_pattern.create",
    "Place a hole pattern",
    "Places holes through elements without fasteners (STR-STL-006), as `bolt_pattern.create`: the \
     holes in each element are found and written to IFC as openings.",
    "Hole Pattern",
    crate::steel_detail::PatternCreateParams,
    ElementId,
    crate::steel_detail::hole_pattern_create
);

edit_command!(
    StudPatternCreate,
    "shear_stud_pattern.create",
    "Place shear studs",
    "Places headed shear studs on one steel element's face (STR-STL-006): a `layout` in the plane, \
     `diameter` (default 19 mm) and `length` (default 100 mm), each stud standing out along the \
     face's normal (IfcMechanicalFastener STUDSHEARCONNECTOR).",
    "Shear Studs",
    crate::steel_detail::PatternCreateParams,
    ElementId,
    crate::steel_detail::stud_pattern_create
);

edit_command!(
    PatternSet,
    "fastener_pattern.set",
    "Edit fastener patterns",
    "Changes fastener patterns' `layout`, `diameter`, `grip_increase`, `hole_tolerance`, \
     `inverted`, `location`, `length` or `grade` (STR-STL-006), finding their grips and holes again \
     (with no changes, after the joined elements changed).",
    "Edit Fastener Pattern",
    crate::steel_detail::PatternSetParams,
    (),
    crate::steel_detail::pattern_set
);

read_command!(
    PatternInfo,
    "fastener_pattern.info",
    "Fastener patterns",
    "For each bolt, anchor, hole or shear stud pattern: its kind, elements, plane, positions, count, \
     diameter, standard and grade, grip, length, hole diameter (and slot), holes in each element, \
     location, whether inverted, and its fastener elements.",
    crate::steel_detail::IdsParams,
    Vec<crate::steel_detail::PatternInfo>,
    |s, p| crate::steel_detail::pattern_info(s, p)
);

read_command!(
    WeldEdges,
    "weld.edges",
    "Edges that can be welded",
    "The edges of the given elements where they touch each other within 1 mm (STR-STL-007): the \
     edges `weld.create` accepts, as pairs of points.",
    crate::steel_detail::IdsParams,
    Vec<[[f64; 3]; 2]>,
    |s, p| crate::steel_detail::weld_edges(s, p)
);

edit_command!(
    WeldCreate,
    "weld.create",
    "Place a weld",
    "Places a weld (STR-STL-007) along an `edge` where `element_ids` (two or more) touch within \
     1 mm (from `weld.edges`): `weld_type` and `weld_type_2` (fillet by default), `a` (the throat, \
     default 6 mm), `length` (from the edge's start; the whole edge by default), `surface`, \
     `preparation`, `location` (shop, site) and `intermittent` `{length, pitch}`; values from the \
     weld table (`weld.tables`). The weld keeps its place when the elements move and is flagged for \
     review; it goes when one of them is deleted. IfcFastener (WELD) with Pset_FastenerWeld. \
     Returns the weld.",
    "Weld",
    crate::steel_detail::WeldCreateParams,
    ElementId,
    crate::steel_detail::weld_create
);

edit_command!(
    WeldSet,
    "weld.set",
    "Edit welds",
    "Changes welds' type, throat, length, surface, preparation, location or intermittence, or with \
     `accept` clears *needs review* after their elements changed (STR-STL-007).",
    "Edit Weld",
    crate::steel_detail::WeldSetParams,
    (),
    crate::steel_detail::weld_set
);

read_command!(
    WeldInfo,
    "weld.info",
    "Welds",
    "For each weld: its elements, edge, types, throat, length, surface, preparation, location, \
     intermittence and whether it needs review (an element changed since it was placed or \
     accepted).",
    crate::steel_detail::IdsParams,
    Vec<crate::steel_detail::WeldInfo>,
    |s, p| crate::steel_detail::weld_info(s, p)
);

read_command!(
    WeldReview,
    "weld.review",
    "Welds needing review",
    "The welds whose elements changed since they were placed or accepted (STR-STL-007).",
    Option<serde_json::Value>,
    Vec<ElementId>,
    |s, _| Ok(crate::steel_detail::weld_review(s))
);

read_command!(
    WeldTables,
    "weld.tables",
    "The weld table",
    "The weld types, surface shapes and preparations welds take their values from (an open data \
     file, STR-STL-007).",
    Option<serde_json::Value>,
    crate::steel_detail::WeldTables,
    |_, _| Ok(crate::steel_detail::weld_tables())
);

read_command!(
    FaceList,
    "face.list",
    "Elements' faces",
    "The named faces of columns, beams, braces and steel plates (STR-STL-005): flange_1, \
     flange_2, web_1, web_2, start and end for framing, top and bottom for plates, each with its \
     plane's origin, x direction and outward normal. Plates and fastener patterns are placed on them \
     with `face: {element, face}`.",
    crate::steel_detail::IdsParams,
    Vec<crate::steel_detail::FaceInfo>,
    |s, p| crate::steel_detail::face_list(s, p)
);

edit_command!(
    CutCope,
    "steel_cut.cope",
    "Cope a member",
    "Copes one of two members that meet (STR-STL-008): the member whose end is at the joint (or \
     `cut_member_id`) loses what lies in the other's flange zones (their thickness plus \
     `clearance`, default 13 mm or 1/2\"), across its flange width plus the clearance. The cope \
     follows the main member (its depth). An IfcOpeningElement (USERDEFINED COPE) voiding the \
     member, in a new sub-connection. Returns the cuts and the sub-connection.",
    "Cope",
    crate::steel_cuts::CopeParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::cope
);

edit_command!(
    CutMiter,
    "steel_cut.miter",
    "Miter two members",
    "Cuts two members meeting at their ends on the plane halving the angle between them \
     (STR-STL-008), one cut on each, in a sub-connection.",
    "Miter",
    crate::steel_cuts::PairParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::miter
);

edit_command!(
    CutSaw,
    "steel_cut.saw",
    "Saw cut a member's end",
    "Cuts member `a`'s end flush with member `b`'s nearer flange (`part: flange`, the default) or \
     web face (`part: web`) (STR-STL-008).",
    "Saw Cut",
    crate::steel_cuts::PairParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::saw
);

edit_command!(
    CutThrough,
    "steel_cut.cut_through",
    "Cut through",
    "Cuts `cut_id` by the body of `cutter_id` grown by `gap` (STR-STL-008); the cut follows both.",
    "Cut Through",
    crate::steel_cuts::CutParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::cut_through
);

edit_command!(
    CutBy,
    "steel_cut.cut_by",
    "Cut by",
    "Cuts `cut_id` by the body of `cutter_id` where they intersect (STR-STL-008).",
    "Cut By",
    crate::steel_cuts::CutParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::cut_by
);

edit_command!(
    CutUncope,
    "steel_cut.uncope",
    "Uncope members",
    "Removes every cope (and skewed cope) on `member_ids` (STR-STL-008); a sub-connection left \
     with no cuts is deleted. Copes belonging to a connection are skipped and listed. With nothing \
     to remove it fails (`uncope.nothing`) and changes nothing.",
    "Uncope",
    crate::steel_cuts::UncopeParams,
    crate::steel_cuts::UncopeReport,
    crate::steel_cuts::uncope
);

read_command!(
    CutList,
    "steel_cut.list",
    "Steel cuts",
    "The cuts and modifiers on elements (every one when `element_ids` is omitted): kind and \
     parameters, target and sub-connection (STR-STL-008).",
    crate::steel_cuts::ListParams,
    Vec<crate::steel_cuts::CutInfo>,
    |s, p| crate::steel_cuts::list(s, p)
);

edit_command!(
    ModShorten,
    "steel_modifier.shorten",
    "Shorten a member end",
    "Moves a beam's or brace's `end` (start or end) back by `length` (forward when negative), \
     through its end extension; `angle_h` and `angle_w` (degrees) tilt the cut across its height and \
     width for a diagonal end (STR-STL-008).",
    "Shorten",
    crate::steel_cuts::ShortenParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::shorten
);

edit_command!(
    ModCopeSkewed,
    "steel_modifier.cope_skewed",
    "Cope a member end",
    "Notches a member's `end`: `length` back from it and `depth` down from the top (`top`, the \
     default) and/or up from the bottom (`bottom`), the notch's inner face turned by `angle` \
     degrees (STR-STL-008).",
    "Skewed Cope",
    crate::steel_cuts::CopeSkewedParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::cope_skewed
);

edit_command!(
    ModContourCut,
    "steel_modifier.contour_cut",
    "Cut a contour",
    "Cuts a closed `contour` (corners or segments) on a work plane or `face` out of an element, \
     `depth` into it (through by default) (STR-STL-008).",
    "Contour Cut",
    crate::steel_cuts::ContourCutParams,
    crate::steel_cuts::Made,
    crate::steel_cuts::contour_cut
);

edit_command!(
    ModCornerCut,
    "steel_modifier.corner_cut",
    "Cut a plate's corner",
    "Cuts a plate's `corner` (from 0, in contour order): `straight` (a chamfer), `convex` (rounded) \
     or `concave` (a notch arc), `size` along each edge from the corner; size 0 removes the cut \
     (STR-STL-008).",
    "Corner Cut",
    crate::steel_cuts::CornerCutParams,
    (),
    crate::steel_cuts::corner_cut
);

edit_command!(
    NumberingRun,
    "steel_numbering.run",
    "Number the steel",
    "Gives the model's steel parts their part marks and its shop assemblies their assembly marks \
     (STR-STL-010). Parts are steel columns, beams and braces, plates placed by hand and connection \
     plates; identical parts (a member's section, length, holes and cuts in its own frame, either way \
     round; a plate's thickness, outline and holes, however placed) share a mark, `c1`, `b1`, `br1`, \
     `p1` by kind (`options`: prefixes and the first number). An assembly is a main member and \
     everything shop-welded to it (shop welds; a connection's plates to their member); identical \
     assemblies share a mark, the prefix in capitals. Part marks go to each element's Tag and \
     `rxd:steel_marks`; each assembly becomes an IfcElementAssembly (STEEL_ASSEMBLY) tagged with its \
     mark, made again on each run. Returns the marks with their counts and elements.",
    "Steel Numbering",
    crate::steel_numbering::RunParams,
    crate::steel_numbering::Report,
    crate::steel_numbering::run
);

read_command!(
    NumberingPreview,
    "steel_numbering.preview",
    "Preview steel numbering",
    "The part and assembly marks `steel_numbering.run` would give, without changing the model \
     (STR-STL-010).",
    crate::steel_numbering::RunParams,
    crate::steel_numbering::Report,
    |s, p| crate::steel_numbering::preview(s, p)
);

edit_command!(
    CheckSetForces,
    "structural_connection.set_design_forces",
    "Set connections' design forces",
    "Sets the design forces connection code checks use (STR-STL-009): per load case or combination \
     (`group`), the axial force `n` (tension positive), the shear `v` in the connected member's depth \
     direction (a beam's end reaction), the shear `vh` across it and the moment `m` (N, N·m). An \
     empty list clears them.",
    "Design Forces",
    crate::connection_check::ForcesParams,
    (),
    crate::connection_check::set_design_forces
);

edit_command!(
    CheckRecord,
    "structural_connection.record_check",
    "Record a connection check",
    "Records a connection design provider's answer on a connection (STR-STL-009): its check items \
     (name, group, action, resistance, ratio, ok, the parameter that would strengthen it), after \
     setting `params` (Presize's sizes) if given. The status is ok when every item passes; the \
     utilisation is the largest ratio; the input answered is hashed so later changes show the status \
     as not calculated. `structural_connection.check` and `presize` call providers and record their \
     answers.",
    "Connection Check",
    crate::connection_check::RecordParams,
    crate::connection_check::CheckRecord,
    crate::connection_check::record
);

read_command!(
    CheckStatus,
    "structural_connection.check_status",
    "Connections' check status",
    "For each connection: its code check status (not_calculated, failed or ok; not calculated when \
     never checked or when it, its members or its design forces changed since), the last check's \
     provider, code, date, utilisation and items, and its design forces (STR-STL-009).",
    crate::connection_check::StatusParams,
    Vec<crate::connection_check::StatusInfo>,
    |s, p| crate::connection_check::status(s, p)
);

edit_command!(
    CustomCustomize,
    "structural_connection.customize",
    "Make a custom connection type",
    "Makes a named custom connection type (STR-STL-003) of standard or generic connections at one \
     join (`connection_ids`) and loose plates, fastener patterns and welds there (`element_ids`): \
     at most three members; the type records the members' roles and section families, each nested \
     connection with its parameters, and each plate, pattern and weld relative to the join (its point, \
     the main member's axis, the way the connected member leaves). What was chosen becomes the first \
     instance. Place the type with `structural_connection.create` and its `type_id` on joins with the \
     same members' roles and section families. Returns the type and the instance.",
    "Customize Connection",
    crate::custom_connections::CustomizeParams,
    crate::custom_connections::Customized,
    crate::custom_connections::customize
);

edit_command!(
    CustomAdd,
    "custom_connection.add_elements",
    "Add to a custom connection type",
    "Adds plates, fastener patterns or welds placed at one of a custom type's instances to the type, \
     and remakes every instance with them (STR-STL-003). With more than one instance it needs \
     `confirm` (the refusal states the count). Returns the instances remade.",
    "Edit Custom Connection",
    crate::custom_connections::EditParams,
    usize,
    crate::custom_connections::add_elements
);

edit_command!(
    CustomRemove,
    "custom_connection.remove_elements",
    "Remove from a custom connection type",
    "Removes sub-elements, picked in any instance, from a custom type and every instance \
     (STR-STL-003); patterns and welds on a removed plate go with it. With more than one instance it \
     needs `confirm` (the refusal states the count). Returns the instances remade.",
    "Edit Custom Connection",
    crate::custom_connections::EditParams,
    usize,
    crate::custom_connections::remove_elements
);

edit_command!(
    CustomExpose,
    "custom_connection.expose_parameter",
    "Expose a custom connection parameter",
    "Makes a sub-element's parameter a type parameter of a custom connection (STR-STL-003): `path` \
     is `<sub-element name>.<parameter>` (a plate's thickness, a pattern's diameter, a weld's a, a \
     nested connection's parameters). Returns its current value.",
    "Expose Parameter",
    crate::custom_connections::ExposeParams,
    f64,
    crate::custom_connections::expose
);

edit_command!(
    CustomSet,
    "custom_connection.set_parameter",
    "Set a custom connection parameter",
    "Sets an exposed type parameter of a custom connection and remakes every instance \
     (STR-STL-003). Returns the instances remade.",
    "Custom Connection Parameter",
    crate::custom_connections::SetParams,
    usize,
    crate::custom_connections::set_parameter
);

read_command!(
    CustomList,
    "custom_connection.list",
    "Custom connection types",
    "The project's custom connection types (STR-STL-003): id, name, members' roles and section \
     families, nested connections, plates, patterns and welds, exposed parameters, sub-element names \
     and instances.",
    Option<serde_json::Value>,
    Vec<crate::custom_connections::TypeInfo>,
    |s, _| Ok(crate::custom_connections::list(s))
);
