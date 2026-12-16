# Specification: Shared Duplication Engine

**Status:** Draft specification, 2026-12-12, split from `PARAMETRIC_MODULES.md`. Companion to `PARAMETRIC_MODULES.md` (the module feature), `PARAMETRIC_MEP.md`, and `SUGGESTIONS_UI.md`.

One duplication base serves unit arrays and path arrays (§1), with automated fitting for non-multiple paths (§2), broader applications across subsystems (§3), and two-dimensional arrays on a plane (§4).

## 1. One duplication engine, two uses

Two duplication mechanisms exist today and overlap substantially:

- **Unit arrays** (`modular_units.rs`): a bay-typed module (a group type
  with a bay) placed bay-to-bay along a straight corridor line, one or
  both sides, over a range of levels, with exclusions, even/odd
  mirroring, per-level numbering, variant types, wall merging, and MEP
  connection (`PARAMETRIC_MEP.md` §1). This is the hotel's mechanism.
- **Path arrays** (`path_arrays.rs`): a component repeated along a path
  — drawn polyline/arc/spline, a wall's or grid's location line, or a
  host's edges — remaining parametric when the path element changes,
  with number/fixed/max/min spacing, corner handling, orientation
  (follow/fixed/outward/inward), seeded variation, and per-member
  exclude/restore. Mirroring per se is not offered; orientation and
  placement are.

Both should converge on one duplication engine: one path-following and
distribution core (path sources, spacing modes, corners, orientation,
exclusions), with module behavior layered on top (bay templates,
merging, numbering, variants, MEP connection, even/odd handing). The
unification must not regress either surface: path arrays keep following
picked elements and regenerating; unit arrays keep merging, numbering,
and connecting. Until unified, new duplication work should extend the
shared core rather than grow a third mechanism. **Decided:** overlapping
features become available to both systems — a capability implemented
in the shared base (richer path following, distribution modes,
handedness, fitting, planar arrays) serves unit arrays and path
arrays alike; the adapters keep only their domain behavior (§1
"Stays in each adapter" below).

### Proposed structure: a shared duplication base

The two mechanisms overlap substantially (each is roughly 1,100 lines).
The shared logic should be factored into one base — a `duplication`
module in `riviera-core` — with the two features as thin adapters over
it. What belongs where:

**Shared base (extracted once, used by both):**

- Path geometry: sampling drawn polylines, arcs and splines; picked
  wall/grid location lines; host boundary loops; cumulative lengths;
  point-and-tangent at a distance along the path, with corner bisectors.
  (Today path arrays own this fully; unit arrays reimplement the
  straight-line case inline.)
- Distribution: number / fixed / maximum-spacing / minimum-spacing
  modes, justification (start/end/centre), include-start/end, insets,
  and corner handling (through / every corner / skip). (Today path
  arrays own this; unit arrays walk bays with pitch/start/exclusions.)
- Placement computation: distances along the path → copy points,
  rotations, and mirrored flags, honoring exclusions. Seeded per-copy
  variation (turn/scale/jitter/choice) lives here too.
- Bookkeeping: recipe read/write, element resolution, member
  exclude/restore bookkeeping, and transform (move/rotate/mirror) of
  drawn paths.

**Shared with parameters (one engine, options):**

- Path source: drawn, element, or host edges. A unit array's straight
  corridor segment is the degenerate drawn case, not a separate path
  type (`modular_units.rs` `path: [[f64; 2]; 2]`).
- Orientation: follow / fixed / outward / inward, plus offset. Unit
  arrays' corridor offset and left/right/both sides become offset
  variants of the same options.
- Handing (`PARAMETRIC_MODULES.md` §3.1): even/odd mirroring as a placement option in the
  shared core. Path arrays gain it by inheriting the option; unit
  arrays keep its current positional parity semantics within it.

**Stays in each adapter (domain behavior, not base):**

- Unit arrays: bay/group templates, wall merging and rehosting,
  per-level numbering, variant types, multi-level placement, and
  `unit.connect` MEP (`PARAMETRIC_MEP.md` §1).
- Path arrays: component sources (with weights), mesh regeneration from
  the path, and unarray-to-independent-copies.

Each adapter consumes the base's computed placements (points,
rotations, mirrored flags, indices) and applies its own realization:
mesh copies for path arrays, group copies with merging and numbering
for unit arrays. New duplication features (following space boundaries,
forced per-bay handedness, trunk generation in `PARAMETRIC_MEP.md` §1) are added to the
base or the owning adapter — never as a third duplication mechanism.

### Enhancement: unit arrays on richer host geometry

Through the shared base, unit arrays should support the same host
geometry path arrays already follow, not only a straight corridor line:

- **Drawn paths:** polylines (with corners), arcs and splines — e.g.
  bays following a curved or L-shaped corridor.
- **Picked elements:** a wall's location line (straight or curved) or a
  grid line, followed parametrically: place the array, then move the
  wall and the copies follow.
- **Host edges:** a floor's, ceiling's or deck's boundary loop (closed),
  copies on the host's top — e.g. a ring of units or fixtures around a
  space.
- **Space boundaries:** a room's boundary, for duplicates that fill a
  space (`PARAMETRIC_MODULES.md` §2) rather than a corridor.

The motivating example beyond rooms: an array of lighting elements
along a wall — sconces or luminaires at a fixed pitch or fitted count
(§2), hosted on the wall face, following it when it moves. The same
applies to other repeated services and fittings (diffusers, sprinklers,
receptacles) wherever a host path exists. Unit-array-specific behavior
(bay templates, merging into followed walls, numbering, variants,
even/odd handing, MEP connection per `PARAMETRIC_MEP.md` §1) layers on the shared placement
computation unchanged; only the path source widens.

Host-following placements need additional placement parameters, beyond
the path itself:

- **Offset from the host** (m): how far out from the host face/line each
  copy sits — e.g. a sconce proud of the wall, units clear of a corridor
  face. Path arrays already carry a lateral offset; unit arrays carry
  the corridor width. One offset concept, signed by side.
- **Height up the host** (m above the host's base, or above the level
  for floor/ceiling hosts): e.g. lights at X height up the wall,
  diffusers at ceiling height. For host-edge paths this is the host's
  top plus an offset (path arrays' `Height::HostTop` model); for wall
  hosts it is a height along the wall, independent of the copy's own
  geometry origin where the template allows.
- **Facing host-relative:** copies face the host, face away from it, or
  follow the path (orientation §1), so wall-mounted copies turn with
  a curved or angled host.
- **Grow/shrink with the host:** when the host moves or resizes, offsets
  and heights are preserved (the copy re-hosts), rather than staying at
  absolute coordinates — the same parametric following as the path
  itself.

Examples (host path + parameters → placement):

- **Sconces along a wall:** host = the wall's location line; pitch
  2.4 m (or fitted count, §2); offset 0.05 m proud of the face;
  height 1.9 m up the wall; facing away from the wall. Move or shorten
  the wall and the sconces re-host at the same pitch/height.
- **Ceiling luminaires over a floor:** host = the floor's boundary loop
  (closed); spacing by maximum-spacing mode (§2 fit); height = host
  top (ceiling) less the luminaire's drop; facing down. Resize the
  floor and the grid re-fits.
- **Diffusers along a corridor:** host = the corridor line or the
  ceiling edges; offset to the corridor centreline; height at ceiling
  less drop (as the hotel's supply-air diffusers, `PARAMETRIC_MEP.md` §1); facing down,
  then MEP-connected to the corridor main.
- **Hotel rooms along a curved corridor wall:** host = the wall's
  curved location line; offset = corridor width/2 (signed by side);
  height = level (the bay's own geometry stands on the floor); facing
  along the path, with even/odd handing (`PARAMETRIC_MODULES.md` §3.1) and openings merged into
  the followed wall (`PARAMETRIC_MEP.md` §1).

## 2. Fitting a non-multiple path (automated suggestion)

When the space or path to be filled is not an even multiple of the
duplicated component — a bay pitch, a fixed spacing, a count — the
duplication should offer an automated fit suggestion instead of silently
leaving a remainder gap or an overhang:

- **Report the mismatch.** Placing an array (or changing its path,
  pitch, count, or start) reports how the available length divides:
  usable length, number of whole copies, and the leftover remainder
  (start, end, or split, per the justification).
- **Suggest a resize.** Offer to resize for fitting, as alternatives:
  1. **Stretch evenly** — keep the copy count and divide the usable
     length evenly (path arrays' maximum/minimum-spacing modes already
     do this; unit arrays offer it as an explicit fit).
  2. **Adjust the pitch** — keep the bay template, change the pitch to
     an even divisor of the usable length (rounded to the precision
     below, which the user can accept or edit).
  3. **Adjust the count** — add or drop copies at the bay pitch and
     report the resulting leftover.
  4. **Absorb as margins** — keep count and pitch, distribute the
     remainder as start/end insets (justification).
- **User confirms.** The suggestion is offered, never applied silently:
  the user picks an alternative (or dismisses it and keeps the
  remainder), and the chosen fit is stored in the array recipe so it
  re-evaluates when the path changes.
- **Re-suggest on change.** When a followed path changes length (a wall
  moves, a polyline is edited), the fit is re-evaluated and a fresh
  suggestion is offered if the stored fit no longer divides evenly.
- **Copy exceeds its space — flag it (decided).** If a duplicated
  copy does not fit the space available to it — a bay whose
  width/pitch exceeds the usable length, a stretched fit that would
  resize it past the available space (or past a tolerance), or any
  copy partially overlapping past its host, path end, or region
  boundary (a lighting fixture hanging partly off the end of its
  wall, a luminaire half beyond the ceiling edge, a unit footprint
  crossing the room boundary) — that is a problem to flag to the
  user, quantified (by how much it exceeds, and where), via the
  suggestions banner (`SUGGESTIONS_UI.md`). It is never silently
  clipped, overflowed, or dropped. Flagging is graduated by a
  tolerance (a user-defined model parameter, like precision): within
  tolerance the state is a **warning** (advisory, the copy stays
  placed); beyond tolerance it becomes a **model error** (surfaced as
  an error on the model, first in the banner queue, until remedied or
  explicitly overridden for that case, which returns it to a warning).
  The flag offers remedies: reduce
  the count, adjust the pitch, pick a different fit, exclude/move the
  offending copy, re-host it, or override the tolerance explicitly
  for this case. Planar cells likewise (§4): a cell larger than the
  usable extent, or only partially overlapping the region, flags
  rather than vanishing (subject to an explicitly chosen partial-cell
  policy, §4, whose dropped/clipped count is still reported).
- **Precision is a model parameter (decided).** The rounding/precision
  applied to suggested pitches and fits is user-defined as a model
  parameter, not hard-coded. The suggestion is presented at that
  precision, and the user may override the precision case-by-case in
  the suggestion review UI (`SUGGESTIONS_UI.md`) without changing the
  model parameter.

## 3. Applying duplication to other subsystems (survey)

The same parametric placement applies well beyond rooms. A survey of
the current subsystems shows several that already re-implement parts of
the duplication logic, are manual where an array would do, or would
gain fit suggestions and host following from the shared base (§1).
Each keeps its domain behavior as an adapter; the base supplies path /
plane following, distribution, fitting, exclusion, and numbering hooks.

**Already parametric — consolidate onto the base:**

- **Rebar area and fabric systems** (`rebar_systems.rs`, `rebar.rs`):
  area reinforcement is two independent 1D distributions (major/minor,
  faces) over a shared host plane with boundary clipping, cover insets,
  and hole fragmentation; MaximumSpacing already redistributes evenly
  (§2). Catalogue fabric nests a sheet grid over a wire grid with
  laps and stagger, but keeps fixed pitch with tail slack — no fit
  suggestion. Precast custom fabric (`precast_fabric.rs`) instead
  resizes sheets evenly to cover the piece exactly — an existing
  precedent for §2 stretch. Mass-concrete volume reinforcement would
  be repeated area sets spaced through the thickness: a stack of planar
  arrays, placed and re-fitted parametrically instead of bar by bar.
- **Curtain walling** (`curtain.rs`): mullion/transom spacing re-solves
  FixedDistance / FixedNumber / Max / Min with justification — the same
  distribution as the duplication core, reimplemented. Vents are
  per-cell selections on that grid.
- **Steel connection bolts** (`steel_detail.rs`, `steel_fab.rs`):
  generic rect/circle bolt patterns on a face/work plane already follow
  a member's move, but count and spacing are both given (no fit), there
  is no edge-distance inset, no hole exclusion (a bolt outside the plate
  fails silently), and patterns do not follow plate resize. The four
  hardcoded connection generators (base plate anchors, shear plate,
  end plate, gusset row) derive positions from member size — the only
  steel code that truly fits its host — but each loop is its own
  distribution. §4 unifies both.

**Manual today — an array would automate placement:**

- **Fire suppression** — see `PARAMETRIC_MEP.md` §3 (parametric, code-confirmed sprinkler grids).
- **Lighting fixtures and devices** (`mep_lighting.rs`): fixtures,
  wall devices (0.3 m up), and wall fixtures (2.1 m) are single manual
  placements with per-category heights. Wall loops at fixed height and
  ceiling grids over a room are the array forms; the lumen method
  (`mep_illumination.rs`) can invert to suggest the count.
- **Decorative lighting** (`decorative_lighting.rs`): sconces along a
  wall and pendants over a table already compute centred even fits —
  imperatively, for real hosted elements the virtual path array cannot
  produce. These are path-array semantics (max-spacing along a wall;
  fixed spacing along a host axis) needing the real-element adapter.
- **Air terminals along a duct** (`mep_equipment.rs`): each terminal
  taps the main and connects individually; an array along the main
  would tap and connect every copy (`PARAMETRIC_MEP.md` §1), with flows summed per tap run.
  Hydronic terminals need the supply+return pair form of the same hook.
- **Electrical devices**: same wall loop as lighting, plus circuit
  assignment and renumbering after bulk placement
  (`mep_electrical.rs`, `mep_renumber.rs`).
- **Run hangers/supports** (`mep_runs.rs`): not built; the textbook
  maximum-spacing-along-a-segment array once they exist.

**A third duplication mechanism to converge — PV arrays**
(`pv_arrays.rs`): a rotated-frame area fill with setback, obstacle
clearance, and corners-inside tests — the most sophisticated area
filler in the codebase — but it bakes module centres into one aggregate
solid and drops the inputs, so editing the roof cannot reflow the field.
Through the shared base it would store its inputs (region, setback,
clearance, gap, pitch) and recompute centres live, sharing the 2D
region core (§4) while keeping its single aggregate element.

**Area layouts — 2D precedents** (`seating.rs`, `gym.rs`): seating
builds rows/columns per axis with aisle splits and composite cells
(table + chairs per cell); the gym studio layout is a fixed-cell grid
with an unplaced report. Their fit-reporting patterns (shortfall,
unplaced, kept-clear-of) are what §2/§4 suggestions should reuse.
Retail runs (`retail.rs`, `cabinets.rs`) already share a variable-width
`fill` helper and stay as-is.

## 4. Two-dimensional arrays on a plane

Duplication should also work in 2D: repeated elements on a plane or
host face — rivets or bolts on a steel joining plate, sprinklers or
luminaires over a ceiling, rebar fabric over a slab, PV modules over a
roof, tiles over a floor. A planar array is two 1D distributions
(§1) over a bounded region, realized per cell:

- **Host plane and region:** a work plane, member face, or host plane
  (floor/wall, as rebar already builds: boundary minus openings), or a
  drawn/derived region — a plate contour, a room/ceiling outline, a
  roof outline — optionally minus obstacles and no-go zones with a
  clearance (§3 PV precedent).
- **Per-axis distribution:** each axis takes the §1 modes (fixed
  pitch / number / max / min spacing, justification, insets)
  independently, replacing today's simultaneous count+spacing inputs
  (steel patterns) and fixed-pitch-with-tail-slack (fabric wires).
- **Edge offset:** an inset from the region boundary per axis (edge
  distance for bolts, cover for rebar, setback for PV), applied before
  distribution so counts fit inside.
- **Fit suggestion per axis (§2):** when the usable extent is not an
  even multiple of pitch or cell size, report and suggest per axis —
  stretch, adjust pitch/count, or absorb as margins — instead of
  silently overhanging, dropping holes, or leaving tail slack.
- **Cell test and partial cells:** a cell is kept when its centre (or
  footprint) lies in the region; the far-edge policy — clip partial
  cells, resize cells evenly, or drop them — is an explicit array
  option (today rebar fabric clips, precast fabric resizes, seating
  drops; §3), selected case-by-case per array in the user interface
  rather than fixed by a global default; a copy only partially
  overlapping the region or its host edge (e.g. a fixture partly off
  the end of a wall) is flagged per §2 unless that policy was
  explicitly chosen, in which case the affected count is reported.
  Per-axis anchoring and
  justification are likewise user-selectable per array in the user
  interface. Line items (bars, wires) instead fragment at holes and
  boundaries, dropping fragments below a minimum length (rebar
  precedent).
- **Exclusions:** per-cell exclude/restore by index, plus automatic
  exclusion where a cell falls outside the region or over a hole —
  replacing silent failures (a bolt pattern that quietly emits fewer
  holes). Copies and their host features (holes for bolts) exclude
  identically.
- **Stagger:** alternate rows or columns offset by half a pitch (fabric
  lap stagger today; needed for staggered rivet groups). Even/odd
  handing (`PARAMETRIC_MODULES.md` §3.1) applies per row likewise.
- **Follows the host:** layout is anchored to the region (insets +
  distribution), not absolute coordinates, so resizing the plate, wall,
  or roof re-fits the array; copy identity is kept by slot/index across
  count changes where the feature needs it (steel bolt slots today).

Examples:

- **Rivets/bolts on a joining plate:** host = plate contour on its
  face; gauge and pitch per axis with edge-distance insets; count
  suggested to fit (§2); cells over holes or outside the contour
  excluded with a warning; optional stagger. Resize the plate and the
  group re-fits, bolt identities kept by slot.
- **Code-confirmed sprinkler grid (`PARAMETRIC_MEP.md` §3):** host = ceiling/room outline;
  spacing and count from coverage per head and occupancy/hazard
  limits; per-copy ceiling following; coverage, wall-distance, and
  obstruction checks confirm the grid against the fire code; heads
  MEP-connected per copy (`PARAMETRIC_MEP.md` §1).
- **Luminaire ceiling grid:** host = ceiling/room outline; count
  suggested by inverting the lumen method to target lux; per-copy
  ceiling following; MEP-connected per copy (`PARAMETRIC_MEP.md` §1).
- **Rebar fabric / area bars:** the existing systems (§3) become the
  line-item form of the planar array, gaining per-axis fit choice.
- **PV field:** region minus obstacles with clearance; modules kept
  when fully inside; inputs stored and centres recomputed live.

## 5. Open questions

- Unification (§1) — **decided:** overlapping features become available
  to both systems. Path following (polyline/wall/boundary/host edges,
  §1), distribution, handedness, fitting, and planar placement live in
  the shared base for unit arrays and path arrays alike; neither
  mechanism subsumes the other — each adapter keeps only its domain
  behavior. Migration sequencing: §6 (proposed with the start of the
  build, 2026-12-15).
- Fitting (§2) — precision **decided:** user-defined precision as a
  model parameter, overridable case-by-case in the suggestion review
  UI. Stretches **decided:** if a copy (bay or other duplicate, e.g. a
  fixture partly off the end of its wall) exceeds the available space
  or only partially overlaps its host/region, flag it to the user as
  a problem, quantified, with remedies — never silently clip,
  overflow, or drop (§2). Tolerance **decided:** flagging is graduated
  — within tolerance a warning, beyond tolerance a model error (§2).
  Remaining: the shipped default value of the tolerance model
  parameter.
- Planar arrays (§4) — **decided:** the far-edge policy (clip,
  resize-even, or drop partial cells) and per-axis anchoring /
  justification are user-selectable preferences, chosen case-by-case
  per array in the user interface; there is no fixed global default.

## 6. Implementation sequence

The epic is built in phases, each leaving both array kinds working and
tested. The sequence was proposed when the build started (2026-12-15).
Each phase is recorded here as it lands.

1. **Shared base — built 2026-12-15.** `duplication.rs` holds path
   following (`PathSpec`, `path_geometry`, `Run`), distribution
   (`Distribution`, `Run::distances`, corners, insets), orientation and
   seeded variation, handing with per-slot overrides, fit reports
   (`fit`, `duplication.fit`), overrun severity, and the precision and
   tolerance model parameters (`duplication.settings`,
   `duplication.set_settings`; starter values E-145). Path arrays are a
   thin adapter over it, with no change in behaviour.
2. **Unit arrays on the base — built 2026-12-15.** Unit arrays follow a
   drawn polyline, arc or spline, a wall's or grid's line, or a host's
   edges (`follow`), as well as the straight `path`. Handing parity
   follows each bay's slot, so exclusions no longer shift it
   (`PARAMETRIC_MODULES.md` §3.1). Per-copy handing overrides are set
   with `unit.set_handing` and the Unit Handing tool, and stay with their
   bay. Each placement reports how every free stretch fits.
3. **Copy identity and host following — built 2026-12-15.** Re-placing an
   array matches each copy to its bay (level, side, slot) and moves it,
   remaking its members in place: they keep their elements and GlobalIds
   (`PARAMETRIC_MODULES.md` §3.0). Bays that newly appear get new copies,
   and bays that are gone are deleted. Editing a unit (or any group type)
   remakes every instance in place the same way. The report says how many
   identities were kept, new and removed. Merging runs after every copy is
   in place, each copy into those before it. A unit array that follows a
   wall, grid or host is placed again in the same edit when that element
   changes, with handing overrides kept with their bays (a path now too
   short for a bay leaves the copies and warns). Not yet: walls a copy
   merged away come back with new GlobalIds when they are built again; a
   variant swap gives its copy new members; `unit.connect` branches are
   removed on re-placement and drawn again by connecting; stored fit
   choices re-offered as suggestions come with phase 4.
4. **Suggestions and flags — first build 2026-12-15.** A suggestions
   service (`suggestions.rs`; `suggestions.list`, `suggestions.dismiss`,
   `suggestions.apply`) collects items in the decided severity order, newest
   first within a severity. Dismissals are stored with the model along with
   what each item amounted to (severity, elements, magnitude), and are
   pruned after every edit once the problem is resolved. The window shows
   a banner under the views: one line with Review and Dismiss, or a row of
   colour-coded items (with a severity word and mark) folding into
   "+N more"; View › Suggestions lists them all. Review selects what an
   item affects and applies a remedy in one undo step. Sources so far:
   unit-array stretches that do not divide into whole bays (remedies:
   adjust the pitch, centre the bays, limit the count) and arrays whose
   followed path has become shorter than a bay (an overrun graduated by
   the tolerance; remedy: detach). Not yet: path-array and planar
   overruns, the per-case tolerance override and precision override in
   review, highlighting in the item's colour in 3D, and more sources
   (code checks, flow underflows) as their phases land.
5. **Planar arrays (§4) — first build 2026-12-15.** `planar_arrays.rs`
   (`array.planar`, `array.set_planar`, `array.planar_members`; Modify ›
   Array over Region, AG, and Edit Planar Array). A component repeats over
   a drawn polygon or a host's boundary, with the host's inner loops as
   holes, less drawn no-go zones kept clear by a clearance. Copies hang
   under a ceiling and sit on other hosts. Each axis has its own
   distribution, justification and edge insets; justification has no
   default. The insets come off before distributing, so footprints stay
   inside them. Cells whose point is outside or over a hole are left out
   and counted. Copies partly outside follow the array's chosen policy
   (drop, keep, or even the spacing flush with the insets); with none
   chosen they are kept and flagged on the banner, graded by the
   tolerance, with the policies as remedies. A fixed pitch that leaves
   more than the tolerance over offers a fit per axis (adjust the pitch,
   centre). Stagger by rows or columns, alternate handing by row, and
   exclusion by cell are supported (in the window, Properties › Left Out
   for planar and path arrays alike). The array follows its host and moves,
   turns and mirrors with a drawn region. Unarray works on it. It is built
   on the path-array pipeline, so drawing, overlap checks and IFC export
   are shared. In IFC each copy's GlobalId is derived from the array's and
   its cell (or, for path arrays, its index), so copies keep their
   identities across saves. Not yet: several components with weights,
   per-copy ceiling following on sloped hosts, line items (bars, wires),
   copies' host features (bolt holes), the region drawn with arcs, and
   picking a copy in a plan where a ceiling's area is picked first.
6. **Parametric MEP** (`PARAMETRIC_MEP.md`) — fire suppression first
   built 2026-12-15. Fire code packs and the code basis
   (`fire_codes.rs`; §3.1): ten shipped packs (NFPA 13, 13R, 13D,
   EN 12845, EN 12845 with the LPC Rules, BS 9251, AS 2118.1, IS 15105,
   GB 50084, Japan's Fire Service Act) as runtime JSON
   (`schemas/fire/packs`, MIT schema `riviera.fire-codes-1`), each row
   with its clause, source and confidence. Codes that adopt another
   resolve to it; project packs are kept with the model. The basis
   (pack, edition, default hazard class) and per-space hazard classes are
   model settings with no silent default (`fire_code.*`; Systems › Fire
   Protection › Fire Code Basis and Hazard Class). Sprinkler grids
   (`sprinkler_grids.rs`; `sprinkler.grid`, `sprinkler.set_grid`,
   `sprinkler.grid_check`, `sprinkler.grids`, `sprinkler.release_grid`;
   §3) fill a ceiling, room, space or drawn outline with real heads
   spaced to the code's limits, kept by cell and re-laid when the
   outline changes. The confirmation check (coverage and wall distance,
   maximum spacing and area per head, minimum spacing) reports code
   violations, fixed-spacing fits and grids laid out to another basis on
   the suggestions banner, and a space whose class the new basis lacks
   as a model error with the new code's classes as remedies. The check
   measures the heads as placed, so a grid laid out to another class or
   code is flagged until laid out again. A project pack is imported from
   the Fire Code Basis dialog. Samples: `office_sprinkler_grid`,
   `fire_code_basis_change` (a project pack, then Japan's rules), and
   `mep_fire`, whose office heads are now a grid. Not yet: sidewall loops, staggered layouts,
   obstruction and deflector rules, the small-room rule, narrowing the
   standard per system or space (13 vs 13R), hydraulic confirmation per
   head, branch lines to the heads, and in-view sketching of a drawn
   outline (typed corners only). Flow rebuild on array change and the
   trunk problem options come next.
7. **Subsystem consolidation (§3)**: lighting and device wall loops,
   decorative lighting, air terminals along ducts, PV fields, curtain
   grids, steel bolt patterns and rebar, one at a time onto the base.
