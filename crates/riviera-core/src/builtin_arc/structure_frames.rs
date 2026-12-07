// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Structural framing commands: beams, columns, foundations and structural settings. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(ColumnPlace),
        registry.add(ColumnPlaceStructural),
        registry.add(ColumnPlaceAtGrids),
        registry.add(ColumnPlaceSlanted),
        registry.add(ColumnSetSlant),
        registry.add(ColumnLocationMark),
        registry.add(ColumnCheck),
        registry.add(BeamCreate),
        registry.add(BraceCreate),
        registry.add(StructuralAnalysisRecord),
        registry.add(StructuralAnalysisResults),
        registry.add(BeamSystemCreateSketch),
        registry.add(BeamSystemCreateAuto),
        registry.add(BeamSystemSetLayout),
        registry.add(BeamSystemRemove),
        registry.add(BeamSystemInfo),
        registry.add(TrussCreate),
        registry.add(TrussSet),
        registry.add(TrussEditProfile),
        registry.add(TrussAttach),
        registry.add(TrussDetach),
        registry.add(TrussRemove),
        registry.add(TrussInfo),
        registry.add(FootingPlace),
        registry.add(PilePlace),
        registry.add(PileCapPlace),
        registry.add(WallSetStructuralUsage),
        registry.add(StructuralSettingsSet),
        registry.add(StructuralSettingsGet),
        registry.add(FloorSetStructural),
        registry.add(FloorSetSpanDirection),
        registry.add(FootingPlaceAtColumns),
        registry.add(FootingPlaceAtGrids),
        registry.add(WallFoundationCreate),
        registry.add(FoundationSlabCreate),
        registry.add(FoundationInfo),
        registry.add(BraceLoadSection),
        registry.add(BeamCreateOnGrids),
        registry.add(BeamSetUsage),
        registry.add(BeamSet),
        registry.add(BeamLoadSection),
        registry.add(BeamInfo),
        registry.add(FramingSetJustification),
        registry.add(FramingSetExtension),
        registry.add(FramingSetCutback),
        registry.add(FramingDisjoin),
        registry.add(FramingJoin),
        registry.add(ColumnSet),
        registry.add(ColumnAttach),
        registry.add(ColumnDetach),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


edit_command!(
    ColumnPlace,
    "column.place_architectural",
    "Place an architectural column",
    "Places a non-structural column (ARC-COL-001) of a column type (the default 400 × 400 mm type when \
     omitted) centred at `point`, rotated by `rotation`, from a base level and offset to a top level \
     and offset or a height. Written as an IfcColumn (Pset_ColumnCommon.LoadBearing false). Returns \
     the column.",
    "Column",
    crate::columns::PlaceParams,
    ElementId,
    crate::columns::place
);

edit_command!(
    ColumnPlaceStructural,
    "column.place",
    "Place a structural column",
    "Places a load-bearing column (STR-COL-001) of a structural column type (the default 400 × 400 mm \
     concrete type when omitted, made on first use) centred at `point`, rotated by `rotation`, from a \
     base level and offset to a top level and offset or a height. Structural types carry a section \
     (rectangular, round, I or H, channel, angle, tee, rectangular or round hollow), a structural \
     material and a designation. Written as an IfcColumn with Pset_ColumnCommon.LoadBearing true. \
     Returns the column.",
    "Structural Column",
    crate::columns::PlaceParams,
    ElementId,
    crate::columns::place_structural
);

edit_command!(
    ColumnPlaceAtGrids,
    "column.place_at_grids",
    "Place structural columns at grid crossings",
    "Places a structural column at every point where two of `grid_ids` cross (STR-COL-001), turned to \
     the grids' direction plus `rotation`; one undo step. Returns the columns.",
    "Columns at Grids",
    crate::columns::PlaceAtGridsParams,
    Vec<ElementId>,
    crate::columns::place_at_grids
);

edit_command!(
    ColumnPlaceSlanted,
    "column.place_slanted",
    "Place a slanted structural column",
    "Places an inclined structural column (STR-COL-002) between `p1` and `p2` (plan points), each at \
     its level and offset; the lower end is the base (the ends are swapped, with a warning, if `p1` is \
     higher). `style` end_point (the top stays at its point when levels change) or angle (the angle \
     from horizontal stays, the top moves). Ends are cut horizontally. Returns the column.",
    "Slanted Column",
    crate::columns::PlaceSlantedParams,
    ElementId,
    crate::columns::place_slanted
);

edit_command!(
    ColumnSetSlant,
    "column.set_slant",
    "Set columns' slant",
    "Makes columns vertical, slanted by end point (`top_point`), or slanted by angle (`angle` from \
     horizontal toward `azimuth`); the base stays put. Omitted values keep the column's current lean.",
    "Column Slant",
    crate::columns::SetSlantParams,
    (),
    crate::columns::set_slant
);

edit_command!(
    ColumnSet,
    "column.set",
    "Change columns",
    "Changes columns' centre, rotation, base level and offset, or top constraint and offset; omitted \
     values are kept.",
    "Edit Column",
    crate::columns::SetParams,
    (),
    crate::columns::set
);

edit_command!(
    ColumnAttach,
    "column.attach",
    "Attach columns' tops",
    "Attaches columns' tops to a Riviera roof, floor or ceiling above them (ARC-COL-001): the top \
     follows the target's underside over the column's section at its lowest point (`minimum`), middle \
     (`midline`) or highest point (`maximum`, the default), plus `offset`; with `maximum` and \
     `midline` the top is cut by the underside.",
    "Attach Column",
    crate::columns::AttachParams,
    (),
    crate::columns::attach
);

edit_command!(
    ColumnDetach,
    "column.detach",
    "Detach columns' tops",
    "Detaches columns' tops: they go back to their top constraint.",
    "Detach Column",
    crate::columns::DetachParams,
    (),
    crate::columns::detach
);

edit_command!(
    BeamCreate,
    "beam.create",
    "Place a beam",
    "Places a structural beam (STR-BEAM-001) along `curve` (plan, metres) at `reference_level`, each \
     end `start_offset` / `end_offset` above it (so it can slope). The type defaults to the region's \
     usual rolled beam (W12X26, IPE 300 or UB 305x165x40), made on first use. By default the location \
     line is the section's top centre (`z_justification` top, `y_justification` centre). Each end joins \
     what supports it (a column or wall it ends in, or a beam it frames into), stopping at its face less \
     the cutback (12.5 mm for steel). Usage `automatic` follows the supports: on columns or walls a \
     girder, on girders a joist, on joists a purlin; purlins and horizontal bracing are written as \
     IfcMember, others as IfcBeam. Returns the beam.",
    "Beam",
    crate::beams::CreateParams,
    ElementId,
    crate::beams::create
);

edit_command!(
    BeamSystemCreateSketch,
    "beam_system.create_sketch",
    "Create a beam system from a boundary",
    "Creates a beam system (STR-BSYS-001), an IfcElementAssembly (BEAM_GRID), that fills `boundary` \
     (plan corners) with parallel beams running along edge `direction_edge`, at `level` + `offset`. \
     `layout_rule`: fixed_distance (`value` the centre spacing), fixed_number (`value` beams), \
     maximum_spacing (the fewest beams keeping the spacing at or below `value`) or clear_spacing \
     (`value` between faces); `justification` beginning, end or centre for spaced rules. Edges on \
     beams or walls are locked to them, so the beams follow when the supports move. Its beams are \
     ordinary beams that join their supports (usually joists). Returns the system.",
    "Beam System",
    crate::beams::SystemSketchParams,
    ElementId,
    crate::beams::create_system_sketch
);

edit_command!(
    BeamSystemCreateAuto,
    "beam_system.create_auto",
    "Create a beam system in a bay",
    "Creates a beam system (STR-BSYS-001) in the bay around `point`: the smallest loop of beams at \
     `level` + `offset` and walls through that height, its edges locked to them, the beams parallel \
     to the support nearest the point. Layout as beam_system.create_sketch. Returns the system.",
    "Beam System",
    crate::beams::SystemAutoParams,
    ElementId,
    crate::beams::create_system_auto
);

edit_command!(
    BeamSystemSetLayout,
    "beam_system.set_layout",
    "Change a beam system's layout",
    "Changes a beam system's layout rule, value, justification or beam type (any omitted are kept) and \
     lays its beams out afresh for its bay as it is now. Returns the new beams.",
    "Beam System Layout",
    crate::beams::SetLayoutParams,
    Vec<ElementId>,
    crate::beams::set_layout
);

edit_command!(
    BeamSystemRemove,
    "beam_system.remove",
    "Remove a beam system, keeping its beams",
    "Removes a beam system (STR-BSYS-001) and keeps its beams where they are, as independent beams. \
     Deleting the system with element.delete deletes its beams too. Returns the beams kept.",
    "Remove Beam System",
    crate::beams::SystemParams,
    Vec<ElementId>,
    crate::beams::remove_system
);

edit_command!(
    TrussCreate,
    "truss.create",
    "Create a truss",
    "Creates a truss (STR-TRUSS-001) from `start` to `end` (plan) at `level` + `offset`: an \
     IfcElementAssembly (TRUSS) whose chords (IfcMember CHORD) and webs (STRUT) are laid out by \
     `layout` (pratt, howe or warren) in `panels` panels, `height` deep, the bearing chord (bottom or \
     top) on the line. The members follow the truss when it is stretched (keeping the panel count). \
     Returns the truss.",
    "Truss",
    crate::beams::TrussParams,
    ElementId,
    crate::beams::create_truss
);

edit_command!(
    TrussEditProfile,
    "truss.edit_profile",
    "Edit a truss's profile",
    "Edit Profile (STR-TRUSS-001): the chords' shapes as points (fraction along the span 0 to 1, height \
     above the truss's base in metres); the top chord must stay above the bottom one. The profile becomes \
     Custom and the members are made afresh, the chords split at each point.",
    "Edit Truss Profile",
    crate::beams::TrussProfileParams,
    (),
    crate::beams::edit_truss_profile
);

edit_command!(
    TrussAttach,
    "truss.attach",
    "Attach a truss's top chord to a roof",
    "Attaches a truss's top chord to a roof that covers it (STR-TRUSS-001): the chord follows the roof's \
     underside, less half its depth, at each panel point, and keeps following it when the roof changes.",
    "Attach Truss",
    crate::beams::TrussAttachParams,
    (),
    crate::beams::attach_truss
);

edit_command!(
    TrussDetach,
    "truss.detach",
    "Detach a truss's top chord",
    "Detaches a truss's top chord from its roof; it returns to the truss's profile.",
    "Detach Truss",
    crate::beams::TrussDetachParams,
    (),
    crate::beams::detach_truss
);

edit_command!(
    TrussSet,
    "truss.set",
    "Change a truss",
    "Changes a truss's line (it stretches, keeping its panels), height, bearing chord or offset (the \
     members follow), or its layout (pratt, howe, warren, fink, king_post, queen_post), panel count, \
     profile (flat, gable, mono, scissor, bowstring), heel height or a scissor's bottom rise (the members \
     are made afresh).",
    "Edit Truss",
    crate::beams::TrussSetParams,
    (),
    crate::beams::set_truss
);

edit_command!(
    TrussRemove,
    "truss.remove",
    "Remove a truss, keeping its members",
    "Removes a truss (STR-TRUSS-001) and keeps its members where they are, as plain framing. Deleting \
     the truss with element.delete deletes its members too. Returns the members kept.",
    "Remove Truss",
    crate::beams::TrussIdParams,
    Vec<ElementId>,
    crate::beams::remove_truss
);

edit_command!(
    StructuralAnalysisRecord,
    "structural_analysis.record",
    "Keep an analysis's results",
    "Keeps a finished structural analysis's results with the model (ANA-FEA-001), keys mapped back to \
     GlobalIds; `structural_analysis.collect` calls it. The previous results are replaced.",
    "Analysis Results",
    crate::structural_model::RecordParams,
    (),
    crate::structural_model::record
);

edit_command!(
    BraceCreate,
    "brace.create",
    "Place a brace",
    "Places a brace (STR-BRACE-001), an IfcMember (BRACE), from `start_point` at `start_level` + \
     `start_offset` to `end_point` at `end_level` + `end_offset`. An end on a column's or beam's axis \
     is attached to it at its ratio along it, and follows it when it moves or changes level (`attach` \
     false: free ends). The type defaults to the region's usual brace section (HSS6X6X3/8, HEA 160 or \
     UC 152x152x23). Usage: horizontal bracing when both ends are level, otherwise other. Ends join and \
     cut back like beams' (the framing.* commands). Returns the brace.",
    "Brace",
    crate::beams::BraceParams,
    ElementId,
    crate::beams::create_brace
);

edit_command!(
    StructuralSettingsSet,
    "structural_settings.set",
    "Change structural settings",
    "Changes the project's structural settings (STR-SET-001): `key` and `value`, or several `values`, \
     with the dialog's rules (offsets and cutbacks 0–100 mm on paper; analytical tolerances above 0 \
     and at most 2000 mm, the node merge distance below the support distance; spacing and load scales \
     above 0). An error names the key and the allowed range. Keys: brace_symbol (parallel_line or \
     none), brace_offset, kicker_symbol, coarse_cutback, point_to_point_steel (steel members are not \
     shortened where they join), member_supports_check, consistency_check, circular_references_check, \
     support_distance, analytical_distance, node_merge_distance, alignment_distance, boundary_spacing, \
     force_scale, linear_force_scale, area_force_scale, moment_scale, label_loads.",
    "Structural Settings",
    crate::structural::SetSettingsParams,
    (),
    crate::structural::set_settings
);

edit_command!(
    WallSetStructuralUsage,
    "wall.set_structural_usage",
    "Set walls' structural usage",
    "Sets walls' structural usage (STR-WALL-001): bearing, shear or structural_combined make them \
     structural walls (IfcWall SHEAR for shear, SOLIDWALL otherwise, Pset_WallCommon.LoadBearing true, \
     the exact usage kept in RXD); non_bearing makes them ordinary walls again. `wall.create` takes \
     `structural` and `structural_usage` too.",
    "Structural Usage",
    crate::structural::WallUsageParams,
    (),
    crate::structural::set_wall_usage
);

edit_command!(
    FloorSetStructural,
    "floor.set_structural",
    "Make floors structural",
    "Makes floors structural (STR-FLOOR-001: Pset_SlabCommon.LoadBearing true, a span direction along \
     the boundary's first edge unless one is set) or not.",
    "Structural Floor",
    crate::structural::FloorStructuralParams,
    (),
    crate::structural::set_floor_structural
);

edit_command!(
    FloorSetSpanDirection,
    "floor.set_span_direction",
    "Set a floor's span direction",
    "Sets a structural floor's span direction (STR-FLOOR-001) along one of its outline's edges \
     (`edge_index`) or a plan `vector`; a floor that is not structural becomes structural.",
    "Span Direction",
    crate::structural::SpanParams,
    (),
    crate::structural::set_span
);

edit_command!(
    PilePlace,
    "pile.place",
    "Place a pile",
    "Places a single pile (STR-FND-004), an IfcPile (BORED or DRIVEN by its type), its top centred at \
     `point` at `level` + `offset`, running down its `length` (default its type's). The default type is \
     a 450 mm bored pile 12 m long (18\", 40 ft in US models). Returns the pile.",
    "Pile",
    crate::foundations::PileParams,
    ElementId,
    crate::foundations::place_pile
);

edit_command!(
    PileCapPlace,
    "pile_cap.place",
    "Place a pile cap with its piles",
    "Places a pile cap (STR-FND-004): an IfcFooting (PILE_CAP) of a pile cap type, its top at `level` + \
     `offset`, with its type's grid of piles laid out under it (IfcPile, aggregated by the cap in IFC). \
     The piles follow the cap and go with it. The default type has four piles at three diameters. \
     Returns the cap.",
    "Pile Cap",
    crate::foundations::PlaceParams,
    ElementId,
    crate::foundations::place_pile_cap
);

edit_command!(
    FootingPlace,
    "footing.place",
    "Place an isolated footing",
    "Places an isolated footing (STR-FND-001), an IfcFooting (PAD_FOOTING), centred at `point`, its top \
     at `level` + `offset` and its thickness below, turned by `rotation`. The type defaults to \
     1800 × 1800 × 500 mm (6'-0\" × 6'-0\" × 1'-6\" in US models) in the region's concrete. Returns the \
     footing.",
    "Isolated Footing",
    crate::foundations::PlaceParams,
    ElementId,
    crate::foundations::place
);

edit_command!(
    FootingPlaceAtColumns,
    "footing.place_at_columns",
    "Place footings under columns",
    "Places an isolated footing under each of `column_ids` (STR-FND-001), joined to it: centred under it, \
     turned with it, its top at the column's base, following the column (and staying where it was if \
     the column is deleted). Columns that already have one are skipped; one undo step.",
    "Footings at Columns",
    crate::foundations::AtColumnsParams,
    Vec<ElementId>,
    crate::foundations::place_at_columns
);

edit_command!(
    FootingPlaceAtGrids,
    "footing.place_at_grids",
    "Place footings at grid crossings",
    "Places an isolated footing at every crossing of `grid_ids` (STR-FND-001), turned to the grids, its \
     top at `level` + `offset`; one undo step.",
    "Footings at Grids",
    crate::foundations::AtGridsParams,
    Vec<ElementId>,
    crate::foundations::place_at_grids
);

edit_command!(
    WallFoundationCreate,
    "wall_foundation.create",
    "Place wall foundations",
    "Places a wall foundation (STR-FND-002), an IfcFooting (STRIP_FOOTING), under each of `wall_ids`: \
     along the wall's length plus the type's end extension, its top at the wall's base. Bearing types \
     are a width centred on the wall; retaining types a toe beyond the exterior face and a heel beyond \
     the interior face. It follows the wall and is deleted with it. The default type is a bearing \
     footing 600 × 300 mm (24\" × 12\"). Walls that already have one are skipped.",
    "Wall Foundation",
    crate::foundations::WallFoundationParams,
    Vec<ElementId>,
    crate::foundations::create_wall_foundations
);

edit_command!(
    FoundationSlabCreate,
    "foundation_slab.create",
    "Create a foundation slab",
    "Creates a foundation slab (STR-FND-003): an IfcSlab (BASESLAB) bounded by `boundary` (outer loops \
     the slab, inner loops openings), its top at `level` + `offset` and its thickness below. The type \
     defaults to a 300 mm (12\") foundation slab type. Returns the slab.",
    "Foundation Slab",
    crate::foundations::SlabParams,
    ElementId,
    crate::foundations::create_slab
);

edit_command!(
    BraceLoadSection,
    "brace.load_section",
    "Load a standard section as a brace type",
    "Makes a brace type (IfcMemberType, BRACE) from a standard section in Riviera's catalogues \
     (STR-SEC-001), for example `HSS6X6X3/8` or `L4X4X3/8`, with its usual steel grade (or `material`). \
     Returns the type.",
    "Load Brace Section",
    crate::steel_sections::LoadParams,
    ElementId,
    crate::beams::load_brace_section
);

edit_command!(
    BeamCreateOnGrids,
    "beam.create_on_grids",
    "Place beams along grid lines",
    "Along each of `grid_ids`, places a beam in every bay between consecutive columns on the line that \
     reach `level` (STR-BEAM-001), their tops at the level plus `offset`; one undo step. Returns the \
     beams.",
    "Beams on Grids",
    crate::beams::OnGridsParams,
    Vec<ElementId>,
    crate::beams::create_on_grids
);

edit_command!(
    BeamSetUsage,
    "beam.set_usage",
    "Set beams' structural usage",
    "Sets and locks beams' structural usage (girder, joist, purlin, horizontal_bracing, other), or \
     `automatic` to follow their supports again. The IFC PredefinedType and ObjectType follow; the IFC \
     class (IfcBeam or IfcMember) is the one the beam was made with.",
    "Beam Usage",
    crate::beams::SetUsageParams,
    (),
    crate::beams::set_usage
);

edit_command!(
    BeamSet,
    "beam.set",
    "Change beams",
    "Changes beams' reference level (keeping their ends in place), end offsets, cross-section rotation, \
     orientation (normal or horizontal), y and z justification and offsets, extensions or usage; \
     omitted values are kept.",
    "Edit Beam",
    crate::beams::SetParams,
    (),
    crate::beams::set
);

edit_command!(
    BeamLoadSection,
    "beam.load_section",
    "Load a standard section as a beam type",
    "Makes a beam type from a standard section in Riviera's catalogues (STR-SEC-001), for example \
     `W12X26` (AISC) or `IPE 300` (Euronorm), with its dimensions, designation and usual steel grade \
     (or `material`). An existing type of the same designation and material is reused. Returns the \
     type.",
    "Load Beam Section",
    crate::steel_sections::LoadParams,
    ElementId,
    crate::beams::load_section
);

edit_command!(
    FramingSetJustification,
    "framing.set_justification",
    "Set framing justification",
    "Sets where beams' location lines run across their sections (STR-BEAM-002): `y_just` origin, \
     left, centre or right with `y_offset` (positive to the left), and `z_just` origin, top, centre or \
     bottom with `z_offset` (positive up).",
    "Justification",
    crate::beams::JustificationParams,
    (),
    crate::beams::set_justification
);

edit_command!(
    FramingSetExtension,
    "framing.set_extension",
    "Extend a framing end",
    "Lengthens (or, negative, shortens) a beam's `end` (start or end) beyond its join by `length` \
     (STR-BEAM-002); the location line stays.",
    "Extension",
    crate::beams::EndLengthParams,
    (),
    crate::beams::set_extension
);

edit_command!(
    FramingSetCutback,
    "framing.set_cutback",
    "Set a framing end's cutback",
    "Sets the gap a beam's joined `end` leaves at its support's face (STR-BEAM-002); by default \
     12.5 mm for steel, none for others.",
    "Cutback",
    crate::beams::EndLengthParams,
    (),
    crate::beams::set_cutback
);

edit_command!(
    FramingDisjoin,
    "framing.disjoin",
    "Disjoin a framing end",
    "Releases a beam's `end` from its join (STR-BEAM-002): it runs to its location line's end, with no \
     cutback. `framing.join` joins it again.",
    "Disjoin",
    crate::beams::EndParams,
    (),
    crate::beams::disjoin
);

edit_command!(
    FramingJoin,
    "framing.join",
    "Join a framing end again",
    "Joins a disjoined beam `end` to its support again (STR-BEAM-002).",
    "Join",
    crate::beams::EndParams,
    (),
    crate::beams::join
);

read_command!(
    ColumnCheck,
    "column.check",
    "Slenderness advisories for structural columns",
    "For each structural column (or `column_ids`), its height over its section's least radius of \
     gyration (K = 1), and the public guidance for its material and the model's region it exceeds: \
     steel L/r preferably not over 200 (AISC 360 user note); concrete k·lu/r over 22 (ACI 318, sway \
     frames) in US and Canadian models; under the Eurocodes λ is reported, its limit depending on the \
     axial load. Advisories for modelling, not design checks.",
    Option<crate::columns::CheckParams>,
    Vec<crate::columns::Advisory>,
    |s, p| crate::columns::check(s, &p.unwrap_or_default())
);

read_command!(
    ColumnLocationMark,
    "column.location_mark",
    "Columns' location marks",
    "Each column's location mark (STR-COL-001): the grid crossing nearest it, as its lines' names \
     (\"C-4\"), with the offset in millimetres when it is off the crossing. Computed, never stored.",
    crate::columns::MarkParams,
    Vec<crate::columns::Mark>,
    |s, p| crate::columns::location_marks(s, &p)
);

read_command!(
    FoundationInfo,
    "foundation.info",
    "Footings' and wall foundations' elevations and sizes",
    "For each footing or wall foundation: its top, its Elevation at Bottom, its plan area and volume, and \
     the column or wall it is joined to.",
    crate::foundations::InfoParams,
    Vec<crate::foundations::Info>,
    |s, p| crate::foundations::info(s, &p)
);

read_command!(
    BeamSystemInfo,
    "beam_system.info",
    "A beam system's bay, layout and beams",
    "A beam system's boundary as it is now (edges on their supports), beam direction, layout rule and \
     value, its beams, and the centre spacing between its layout lines.",
    crate::beams::SystemParams,
    crate::beams::SystemInfo,
    |s, p| crate::beams::system_info(s, &p)
);

read_command!(
    TrussInfo,
    "truss.info",
    "A truss's layout and members",
    "A truss's layout, panels, height and span, and its chords and webs.",
    crate::beams::TrussIdParams,
    crate::beams::TrussInfo,
    |s, p| crate::beams::truss_info(s, &p)
);

read_command!(
    StructuralSettingsGet,
    "structural_settings.get",
    "The structural settings",
    "The project's structural settings (STR-SET-001): symbolic representation (brace and kicker \
     symbols, brace offset and coarse cutback in paper millimetres), point-to-point steel, analytical \
     checks and tolerances (metres), boundary condition spacing and load display scales.",
    Option<serde_json::Value>,
    crate::structural::Settings,
    |s, _| Ok(crate::structural::settings(s))
);

read_command!(
    StructuralAnalysisResults,
    "structural_analysis.results",
    "The structural analysis results",
    "The last collected structural analysis (ANA-FEA-001): its job, time, provider, whether the model \
     changed since (stale), warnings, a summary per case and combination (largest displacement and \
     moment, total vertical reaction), and each member's internal forces at stations in `case` (default \
     the first): N, Vy, Vz, T, My, Mz in its local axes (N, N·m).",
    Option<crate::structural_model::ReportParams>,
    crate::structural_model::Report,
    |s, p| crate::structural_model::report(s, &p.unwrap_or_default())
);

read_command!(
    BeamInfo,
    "beam.info",
    "Beams' usage, length and supports",
    "For each beam: its structural usage (resolved from its supports when automatic) and whether it is \
     locked, its cut length, what each end rests on (a column, wall or beam), and its section's \
     designation and material.",
    crate::beams::InfoParams,
    Vec<crate::beams::Info>,
    |s, p| crate::beams::info(s, &p)
);
