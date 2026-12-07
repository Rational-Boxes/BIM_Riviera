// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Structural analysis commands: the analytical model, loads and results. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(AnalyticalMemberCreate),
        registry.add(AnalyticalMemberCreateVertical),
        registry.add(AnalyticalMemberSetReleases),
        registry.add(AnalyticalMemberSet),
        registry.add(AnalyticalNodeMerge),
        registry.add(AnalyticalNodeMove),
        registry.add(AnalyticalModelReset),
        registry.add(AnalyticalPanelCreateByBoundary),
        registry.add(AnalyticalPanelCreateByExtrusion),
        registry.add(AnalyticalPanelSplit),
        registry.add(AnalyticalPanelSetCladding),
        registry.add(AnalyticalPanelSet),
        registry.add(AnalyticalOpeningCreate),
        registry.add(AnalyticalOpeningRemove),
        registry.add(AnalyticalAssociationAdd),
        registry.add(AnalyticalAssociationRemove),
        registry.add(AnalyticalPhysicalToAnalytical),
        registry.add(AnalyticalAnalyticalToPhysical),
        registry.add(AnalyticalDisconnect),
        registry.add(AnalyticalModelInfo),
        registry.add(ResultsPresets),
        registry.add(ResultsExtremes),
        registry.add(ResultsOverlay),
        registry.add(ResultsPackages),
        registry.add(ResultsShow),
        registry.add(ResultsApplyPreset),
        registry.add(ResultsHide),
        registry.add(ResultsSavePreset),
        registry.add(ResultsDeletePreset),
        registry.add(ResultsDeletePackage),
        registry.add(AnalyticalModelCheckSupports),
        registry.add(AnalyticalModelCheckConsistency),
        registry.add(AnalyticalModelCheck),
        registry.add(AnalyticalModelIgnoreIssue),
        registry.add(StructuralCodeSet),
        registry.add(LoadNatureCreate),
        registry.add(LoadCaseCreate),
        registry.add(LoadCaseDelete),
        registry.add(LoadCombinationCreate),
        registry.add(LoadCombinationGenerate),
        registry.add(LoadCreatePoint),
        registry.add(LoadCreateLine),
        registry.add(LoadCreateArea),
        registry.add(LoadSet),
        registry.add(LoadCaseSet),
        registry.add(LoadCombinationSet),
        registry.add(LoadCombinationDelete),
        registry.add(BoundaryConditionCreate),
        registry.add(BoundaryConditionAtColumnBases),
        registry.add(BoundaryConditionRemove),
        registry.add(LoadCaseList),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    AnalyticalMemberCreate,
    "analytical_member.create",
    "Create an analytical member",
    "Creates an analytical member (STR-AM-001), an IfcStructuralCurveMember, from `start` to `end` \
     (metres): its nodes are made there, or existing nodes within the node merge distance are used; \
     `role` beam, column, brace, member or tie; a column or beam `section_type_id`; `material`; both \
     ends' `releases` (fixed or pinned). It needs no physical element. Returns the member.",
    "Analytical Member",
    crate::analytical::CreateParams,
    ElementId,
    crate::analytical::create
);

edit_command!(
    AnalyticalMemberCreateVertical,
    "analytical_member.create_vertical",
    "Create a vertical analytical member",
    "Creates a vertical analytical member (a column) at `point` from `level` down to the level below \
     (STR-AM-001). Returns the member.",
    "Analytical Member",
    crate::analytical::VerticalParams,
    ElementId,
    crate::analytical::create_vertical
);

edit_command!(
    AnalyticalMemberSetReleases,
    "analytical_member.set_releases",
    "Set analytical members' end releases",
    "Sets members' end releases (STR-AM-001) at `end` (start, end or both): `preset` fixed or pinned, or \
     six `flags` (translations x, y, z, rotations x, y, z; true is fixed). A member pinned at both ends \
     is a PIN_JOINED_MEMBER.",
    "End Releases",
    crate::analytical::ReleaseParams,
    (),
    crate::analytical::set_releases
);

edit_command!(
    AnalyticalMemberSet,
    "analytical_member.set",
    "Change analytical members",
    "Changes analytical members' section type, material, role, Analyze As (releases, tension_only, \
     compression_only) or cross-section rotation. Physical elements change only through \
     analytical_automation.analytical_to_physical.",
    "Analytical Member",
    crate::analytical::MemberSetParams,
    (),
    crate::analytical::set_member
);

edit_command!(
    AnalyticalPanelCreateByBoundary,
    "analytical_panel.create_by_boundary",
    "Create an analytical panel by boundary",
    "A planar analytical panel (STR-AM-002) on `boundary` (corner points in metres, planar within 1 mm, \
     not crossing itself): an IfcStructuralSurfaceMember whose corners are nodes, merged with existing \
     nodes within the node merge distance so it connects to members and panels there. `thickness` \
     (default 200 mm), `material`, `role` (floor, wall or roof) and `analyze_as` (shell, membrane or \
     bending_plate). Returns the panel.",
    "Analytical Panel",
    crate::analytical_panels::BoundaryParams,
    ElementId,
    crate::analytical_panels::create_by_boundary
);

edit_command!(
    AnalyticalPanelCreateByExtrusion,
    "analytical_panel.create_by_extrusion",
    "Create an analytical panel by extrusion",
    "An analytical panel (STR-AM-002) extruded upwards by `depth` (default 3 m) from a profile on a \
     horizontal work plane at `elevation`: a `line` (a planar panel) or an `arc` from `start` through \
     `through` to `end` (a curved panel on a cylinder). Role wall by default. Returns the panel.",
    "Analytical Panel",
    crate::analytical_panels::ExtrusionParams,
    ElementId,
    crate::analytical_panels::create_by_extrusion
);

edit_command!(
    AnalyticalPanelSplit,
    "analytical_panel.split",
    "Split an analytical panel",
    "Splits a planar analytical panel along a line through two points (STR-AM-002): two panels sharing \
     new nodes where the line crosses the boundary, each with the properties, association and the \
     openings on its side. A line crossing an opening, or crossing a non-convex panel more than once, \
     is refused. Returns both panels (the original first).",
    "Split Panel",
    crate::analytical_panels::SplitParams,
    Vec<ElementId>,
    crate::analytical_panels::split
);

edit_command!(
    AnalyticalPanelSetCladding,
    "analytical_panel.set_cladding",
    "Mark an analytical panel as cladding",
    "Cladding panels (STR-AM-002) carry wind and snow loads to their supports but add no stiffness: \
     written as PredefinedType USERDEFINED with ObjectType CLADDING, and reported to analysis providers \
     with their stiffness excluded.",
    "Cladding",
    crate::analytical_panels::CladdingParams,
    (),
    crate::analytical_panels::set_cladding
);

edit_command!(
    AnalyticalPanelSet,
    "analytical_panel.set",
    "Change an analytical panel",
    "Changes an analytical panel's thickness, material, role (floor, wall, roof) or Analyze As (shell, \
     membrane, bending_plate).",
    "Analytical Panel",
    crate::analytical_panels::SetParams,
    (),
    crate::analytical_panels::set
);

edit_command!(
    AnalyticalOpeningCreate,
    "analytical_opening.create",
    "Create an analytical opening",
    "An opening in a planar analytical panel (STR-AM-002): its points are put on the panel's plane and \
     must lie inside the panel and clear of its other openings. Written as an inner bound of the \
     panel's face. Returns the panel and the opening's index.",
    "Analytical Opening",
    crate::analytical_panels::OpeningParams,
    crate::analytical_panels::OpeningOut,
    crate::analytical_panels::create_opening
);

edit_command!(
    AnalyticalOpeningRemove,
    "analytical_opening.remove",
    "Remove an analytical opening",
    "Removes opening `opening` (its index) from an analytical panel.",
    "Remove Analytical Opening",
    crate::analytical_panels::RemoveOpeningParams,
    (),
    crate::analytical_panels::remove_opening
);

edit_command!(
    AnalyticalModelReset,
    "analytical_model.reset",
    "Reset analytical elements",
    "Reset (STR-AM-008): analytical members and panels (or those of the given physical elements) back to \
     the position their physical element gives them, keeping their GlobalIds, sections, releases, loads \
     and supports, and clearing the manually adjusted flag. A node shared with elements not being reset \
     stays where it is and the reset element gets its own; those nodes are reported. Elements with no \
     physical element are refused, by name.",
    "Reset Analytical",
    crate::analytical::ResetParams,
    crate::analytical::ResetReport,
    crate::analytical::reset
);

edit_command!(
    AnalyticalNodeMove,
    "analytical_node.move",
    "Move analytical nodes",
    "Moves analytical nodes by `delta` (metres, project axes), or each by its own vector (`moves`), \
     as one undo step, and flags them as manually adjusted (STR-AM-008): the members using them move \
     with them, their loads and boundary conditions follow, and physical elements stay where they are. \
     Each node keeps its level. With `merge`, nodes then within the merge distance are merged (a node \
     dropped on another joins it). Returns the nodes.",
    "Adjust Analytical Model",
    crate::analytical::NodeMoveParams,
    Vec<ElementId>,
    crate::analytical::move_nodes
);

edit_command!(
    AnalyticalNodeMerge,
    "analytical_node.merge",
    "Merge analytical nodes",
    "Merges analytical nodes within `tolerance` (default the Structural Settings' node merge distance), \
     re-pointing their members, and removes nodes no member uses (STR-AM-003).",
    "Merge Nodes",
    Option<crate::analytical::MergeParams>,
    crate::analytical::MergeReport,
    |t, p| crate::analytical::merge(t, p.unwrap_or_default())
);

edit_command!(
    AnalyticalAssociationAdd,
    "analytical_association.add",
    "Associate physical and analytical elements",
    "Associates `physical_ids` with the analytical members `analytical_ids` (STR-AM-004). An element \
     already in an association is refused, and the association is named. Returns the members.",
    "Association",
    crate::analytical::AssociationParams,
    Vec<ElementId>,
    crate::analytical::associate
);

edit_command!(
    AnalyticalAssociationRemove,
    "analytical_association.remove",
    "Remove associations",
    "Removes the associations of the given analytical members or physical elements (all, when \
     omitted), leaving both models as they are. Returns the members disconnected.",
    "Remove Association",
    crate::analytical::DisconnectParams,
    Vec<ElementId>,
    crate::analytical::disconnect
);

edit_command!(
    AnalyticalPhysicalToAnalytical,
    "analytical_automation.physical_to_analytical",
    "Make the analytical model from the physical one",
    "Physical to analytical (STR-AM-006): an analytical member for each structural column, beam, brace \
     and truss member (`element_ids`, or every one without an association) along its axis (a column's \
     axis, a beam's location line), its nodes merged within the node merge distance, associated with it; \
     braces pinned, others fixed. Returns the report: created, updated, skipped with reasons.",
    "Physical to Analytical",
    Option<crate::analytical::AutomationParams>,
    crate::analytical::AutomationReport,
    |t, p| crate::analytical::physical_to_analytical(t, p.unwrap_or_default())
);

edit_command!(
    AnalyticalAnalyticalToPhysical,
    "analytical_automation.analytical_to_physical",
    "Update the physical model from the analytical one",
    "Analytical to physical (STR-AM-006): each associated analytical member's section type is given to \
     its physical elements where it differs (a beam type to beams, a column type to columns), for \
     example a size changed by analysis. Returns the report.",
    "Analytical to Physical",
    Option<crate::analytical::AutomationParams>,
    crate::analytical::AutomationReport,
    |t, p| crate::analytical::analytical_to_physical(t, p.unwrap_or_default())
);

edit_command!(
    AnalyticalDisconnect,
    "analytical_automation.disconnect",
    "Disconnect the analytical model",
    "Removes associations between the analytical and physical models (of the given elements, or all), \
     leaving both in place (STR-AM-006). Returns the members disconnected.",
    "Disconnect",
    crate::analytical::DisconnectParams,
    Vec<ElementId>,
    crate::analytical::disconnect
);

edit_command!(
    StructuralCodeSet,
    "structural_code.set",
    "Choose the load code template",
    "Chooses the code template for load natures and combinations (STR-LC-001): `asce7` (ASCE/SEI 7-22 \
     strength design) or `en1990` (EN 1990 expression 6.10 with the recommended factors). Its natures \
     replace the code natures; user natures stay.",
    "Load Code",
    crate::loads::CodeParams,
    (),
    crate::loads::set_code
);

edit_command!(
    LoadNatureCreate,
    "load_nature.create",
    "Add a load nature",
    "Adds a user load nature: name, symbol, action type (permanent, variable, extraordinary) and IFC \
     action source (DEAD_LOAD_G, LIVE_LOAD_Q, SNOW_S, WIND_W, …).",
    "Load Nature",
    crate::loads::NatureParams,
    (),
    crate::loads::create_nature
);

edit_command!(
    LoadCaseCreate,
    "load_case.create",
    "Create a load case",
    "Creates a load case (STR-LC-001), an IfcStructuralLoadCase of a nature (name or symbol), with a \
     category and a self-weight flag. Names are unique and contain no *, + or -. Returns the case.",
    "Load Case",
    crate::loads::CaseParams,
    ElementId,
    crate::loads::create_case
);

edit_command!(
    LoadCaseDelete,
    "load_case.delete",
    "Delete a load case",
    "Deletes a load case: its loads go with it, and it is taken out of the combinations that use it. \
     Returns how many loads and combinations were affected.",
    "Delete Load Case",
    crate::loads::DeleteCaseParams,
    crate::loads::CaseDeletion,
    crate::loads::delete_case
);

edit_command!(
    LoadCombinationCreate,
    "load_combination.create",
    "Create a load combination",
    "Creates a load combination (STR-LC-001), an IfcStructuralLoadGroup (LOAD_COMBINATION): a `formula` \
     such as `1.35*G1 + 1.5*Q1` of cases and other combinations (expanded; circular references refused), \
     a `limit_state` (ultimate, serviceability, quasi_permanent, frequent, rare, accidental, special) \
     and `usages`. Returns the combination.",
    "Load Combination",
    crate::loads::CombinationParams,
    ElementId,
    crate::loads::create_combination
);

edit_command!(
    LoadCombinationGenerate,
    "load_combination.generate",
    "Generate load combinations",
    "Generates combinations offline from a code template (default the project's): ASCE 7-22 §2.3 \
     strength combinations over the cases by nature (alternatives such as Lr, S or R one each), or EN \
     1990 expression 6.10 with each variable nature leading in turn plus the characteristic and \
     quasi-permanent SLS combinations. Cases of unknown natures are flagged. `add` creates them.",
    "Generate Combinations",
    Option<crate::loads::GenerateParams>,
    crate::loads::Generated,
    |t, p| crate::loads::generate(t, p.unwrap_or_default())
);

edit_command!(
    LoadCreatePoint,
    "load.create_point",
    "Place a point load",
    "Places a point load (STR-LOAD-001), an IfcStructuralPointAction, on an analytical node or at \
     `position` (0 to 1, default mid-span) along a member, in a case: Fx, Fy, Fz (N), Mx, My, Mz (N·m) \
     in project axes (gravity is negative Fz). It goes with its host or case. Returns the load.",
    "Point Load",
    crate::loads::PointParams,
    ElementId,
    crate::loads::create_point
);

edit_command!(
    LoadCreateArea,
    "load.create_area",
    "Place an area load",
    "Places a uniform area load (STR-LOAD-001) on an analytical panel: `value` Fx, Fy, Fz in N/m², in \
     project axes (gravity is negative z) or the panel's local axes (z its normal), on its true or \
     projected area. An IfcStructuralPlanarAction with an IfcStructuralLoadPlanarForce, its host by \
     IfcRelConnectsStructuralActivity, its case by IfcRelAssignsToGroup. For analysis it is carried to \
     the members lying on the panel by their tributary widths across its span. Returns the load.",
    "Area Load",
    crate::loads::AreaParams,
    ElementId,
    crate::loads::create_area
);

edit_command!(
    LoadSet,
    "load.set",
    "Change a load",
    "Changes a point, line or area load: its case (its nature follows), values (point `forces` and \
     `position`, line `start` and `end`, area `value`), `orientation` (project or host_local), \
     `projected` and `is_reaction`.",
    "Load",
    crate::loads::SetLoadParams,
    (),
    crate::loads::set_load
);

edit_command!(
    LoadCaseSet,
    "load_case.set",
    "Change a load case",
    "Changes a load case's name (combination formulas that use it follow), nature (its IFC action type \
     and source follow), category or self-weight flag.",
    "Load Case",
    crate::loads::SetCaseParams,
    (),
    crate::loads::set_case
);

edit_command!(
    LoadCombinationSet,
    "load_combination.set",
    "Change a load combination",
    "Changes a load combination's name (formulas that use it follow), formula (checked as on creation: \
     known names, numeric factors, not circular), limit state or usages (tags such as Gravity, Lateral, \
     Combined).",
    "Load Combination",
    crate::loads::SetCombinationParams,
    (),
    crate::loads::set_combination
);

edit_command!(
    LoadCombinationDelete,
    "load_combination.delete",
    "Delete a load combination",
    "Deletes a load combination; one another combination's formula uses is refused, naming it.",
    "Delete Load Combination",
    crate::loads::DeleteCombinationParams,
    (),
    crate::loads::delete_combination
);

edit_command!(
    LoadCreateLine,
    "load.create_line",
    "Place a line load",
    "Places a line load (STR-LOAD-001), an IfcStructuralCurveAction, along an analytical member in a \
     case: force per length (N/m, project axes) at the start and, for a linear load, the end; \
     `projected` for the projected length. Returns the load.",
    "Line Load",
    crate::loads::LineParams,
    ElementId,
    crate::loads::create_line
);

edit_command!(
    BoundaryConditionCreate,
    "boundary_condition.create",
    "Place a boundary condition",
    "Places a point boundary condition (STR-BC-001) at a node, or a member's start or end: Fixed, \
     Pinned, Roller (vertical translation only) or User (six dof, each fixed, released or a spring in \
     N/m or N·m/rad). Returns the node.",
    "Boundary Condition",
    crate::loads::BoundaryParams,
    ElementId,
    crate::loads::create_boundary
);

edit_command!(
    BoundaryConditionAtColumnBases,
    "boundary_condition.at_column_bases",
    "Support the analytical columns' feet",
    "Places a point boundary condition (default pinned) at the foot of every analytical column that no \
     member reaches from below. Returns the nodes.",
    "Column Base Supports",
    crate::loads::ColumnBasesParams,
    Vec<ElementId>,
    crate::loads::at_column_bases
);

edit_command!(
    BoundaryConditionRemove,
    "boundary_condition.remove",
    "Remove boundary conditions",
    "Removes the point boundary conditions of the given nodes (or members' start nodes).",
    "Remove Boundary Condition",
    crate::loads::RemoveBoundaryParams,
    (),
    crate::loads::remove_boundary
);

edit_command!(
    AnalyticalModelIgnoreIssue,
    "analytical_model.ignore_issue",
    "Ignore an analytical check issue",
    "Ignores (or with `ignore: false` un-ignores) an analytical check issue by its key (STR-AM-007), \
     with an optional reason. The ignore survives re-checks and saves, and lapses when any element the \
     issue involves changes geometry.",
    "Ignore Issue",
    crate::analytical_checks::IgnoreParams,
    (),
    crate::analytical_checks::ignore_issue
);

edit_command!(
    ResultsShow,
    "results.show",
    "Show results in a view",
    "Shows analysis results in a view (STR-RES-001): `result_type` (axial, shear_y, shear_z, torsion, \
     moment_y, moment_z, deformed, reactions) of `load_group` (a case or combination by name; default the \
     view's current one, else the first), `scale` (a multiplier on the automatic scale), `deformation` \
     (the deformed shape under a force diagram), `filter` (all, columns, beams, braces, transfer_beams) and \
     `labels`. Kept with the view; results never change the model.",
    "Show Results",
    crate::results::ShowParams,
    crate::results::Display,
    crate::results::show
);

edit_command!(
    ResultsApplyPreset,
    "results.apply_preset",
    "Show a results preset in a view",
    "Shows a preset (`results.presets`) in a view, for `load_group` (default the view's current one). The \
     panel presets are refused with the reason.",
    "Results Preset",
    crate::results::PresetParams,
    crate::results::Display,
    crate::results::apply_preset
);

edit_command!(
    ResultsHide,
    "results.hide",
    "Hide results in a view",
    "Stops showing analysis results in a view.",
    "Hide Results",
    crate::results::HideParams,
    (),
    crate::results::hide
);

edit_command!(
    ResultsSavePreset,
    "results.save_preset",
    "Save a results preset",
    "Saves the display a view shows as a project preset named `name` (its load case is not kept). Returns \
     the preset's id.",
    "Save Results Preset",
    crate::results::SavePresetParams,
    String,
    crate::results::save_preset
);

edit_command!(
    ResultsDeletePreset,
    "results.delete_preset",
    "Delete a results preset",
    "Deletes a project results preset; built-in presets cannot be deleted.",
    "Delete Results Preset",
    crate::results::DeletePresetParams,
    (),
    crate::results::delete_preset
);

edit_command!(
    ResultsDeletePackage,
    "results.delete_package",
    "Delete a result set",
    "Deletes the analysis results kept with the model (the Results Manager); views showing them stop.",
    "Delete Results",
    crate::results::DeletePackageParams,
    (),
    crate::results::delete_package
);

read_command!(
    AnalyticalModelInfo,
    "analytical_model.info",
    "The analytical model",
    "The analytical model's members (role, PredefinedType, ends, nodes, section type, material, releases, \
     associated physical elements), its node count, and the nodes only one member uses.",
    Option<serde_json::Value>,
    crate::analytical::ModelInfo,
    |s, _| Ok(crate::analytical::info(s))
);

read_command!(
    AnalyticalModelCheckSupports,
    "analytical_model.check_supports",
    "Check the analytical model's supports",
    "The support check (STR-AM-007): S1 members not supported at an end that needs it (a column's \
     lower end, both ends of a beam or brace) within the support distance; S2 groups of members that \
     carry one another without reaching a boundary condition (when circular references are checked); \
     S3 no boundary condition at all. `scope` is \"model\" (default) or a list of elements. Read-only: \
     returns `{run_at, tolerances, issues: [{key, code, severity, message, element_ids, measured?, \
     tolerance?, min?, max?, ignored}], counts_by_severity}`.",
    Option<crate::analytical_checks::CheckParams>,
    crate::analytical_checks::Report,
    |s, p| crate::analytical_checks::run(s, true, false, &p.unwrap_or_default().scope)
);

read_command!(
    AnalyticalModelCheckConsistency,
    "analytical_model.check_consistency",
    "Check the analytical model's consistency",
    "The consistency check (STR-AM-007), with the criteria turned on in Structural Settings: C1 \
     disconnected nodes (a gap above the merge distance, an end on another member's span with no node \
     there, free ends) and loads off their host; C2 isolated parts with no boundary condition (error); \
     C3 analytical members away from their physical element's axis beyond the analytical-to-physical \
     distance, or with a different section type or material; C4 members leaving the physical body; C5 \
     elements without a counterpart; C7 instability hints; C8 missing section or material. Read-only; \
     the same report as `analytical_model.check_supports`.",
    Option<crate::analytical_checks::CheckParams>,
    crate::analytical_checks::Report,
    |s, p| crate::analytical_checks::run(s, false, true, &p.unwrap_or_default().scope)
);

read_command!(
    AnalyticalModelCheck,
    "analytical_model.check",
    "Check the analytical model",
    "Both the support and the consistency checks (STR-AM-007) in one report, as Run Analysis runs \
     them first.",
    Option<crate::analytical_checks::CheckParams>,
    crate::analytical_checks::Report,
    |s, p| crate::analytical_checks::run(s, true, true, &p.unwrap_or_default().scope)
);

read_command!(
    ResultsPresets,
    "results.presets",
    "Results presets",
    "The Results Explorer's presets (STR-RES-001): the built-in ones (column axial forces, column bending \
     moments, column shear, support reactions, beam moments with deformation, beam shear, beam torsion, \
     transfer beam forces, brace axial forces, deformed shape, and the panel presets, which need panel \
     results and say so), then the project's own. Each has its display: result type, filter, scale, \
     deformation and labels.",
    Option<serde_json::Value>,
    Vec<crate::results::Preset>,
    |s, _| Ok(crate::results::presets(s))
);

read_command!(
    ResultsExtremes,
    "results.extremes",
    "Results extremes",
    "The smallest and largest value of a result type (axial, shear_y, shear_z, torsion, moment_y, moment_z, \
     deformed, reactions) in a load case or combination (default the first), optionally for columns, \
     beams, braces or transfer beams only, with the analytical member (or support node), its physical \
     elements, where along it and the point; and the 20 members with the largest absolute values. In kN, \
     kN·m or mm.",
    Option<crate::results::ExtremesParams>,
    crate::results::Extremes,
    |s, p| crate::results::extremes(s, &p.unwrap_or_default())
);

read_command!(
    ResultsOverlay,
    "results.overlay",
    "A results overlay",
    "What a view showing results draws (or what a given display would): a force diagram's outline and \
     hatching off each member in its local plane, positive and negative apart; the deformed members; or \
     reaction arrows at the supports; with value labels, the title, the extremes and whether the results \
     are stale. Metres, model coordinates.",
    Option<crate::results::OverlayParams>,
    crate::results::Overlay,
    |s, p| crate::results::overlay_of(s, &p.unwrap_or_default())
);

read_command!(
    ResultsPackages,
    "results.packages",
    "Result sets",
    "The Results Manager's list (STR-RES-001): the result set kept with the model, its job, time, \
     provider, whether the model changed since (stale), its load cases and combinations, members and \
     warnings.",
    Option<serde_json::Value>,
    Vec<crate::results::Package>,
    |s, _| Ok(crate::results::packages(s))
);

read_command!(
    LoadCaseList,
    "load_case.list",
    "Load natures, cases, combinations and supports",
    "The project's code template and load natures, its load cases with their load counts, its \
     combinations with each case's factor (nested combinations expanded), and its supported nodes.",
    Option<serde_json::Value>,
    crate::loads::Report,
    |s, _| Ok(crate::loads::report(s))
);
