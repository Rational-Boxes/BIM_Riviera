# Feature Definition: Parametrically Duplicated Model Components

**Status:** Draft feature definition, 2026-12-12. This document defines the
feature; implementation sequencing and detailed design follow in the
specification when the work is scheduled.

## 1. Purpose

Parametrically duplicated model components ("modules") let a user model a
modular space once — for example a hotel room or an apartment — and then
duplicate it to fill the specified volumes (rooms/spaces) of the model.
The duplicates stay parametric: when the module or its placement rules
change, every duplicate updates, and the model's services (MEP
interconnects, openings in host walls) follow automatically.

## 2. Definitions

- **Module:** a subset of the model — a set of elements forming one
  repeatable unit (a hotel room with its walls, door, window, bathroom
  fixtures and services). A module is the thing that is duplicated; its
  elements are edited together, as one unit.
- **Duplicate array:** the arrangement that places copies of a module
  across the project. A duplicate array follows lines or elements:
  polylines, wall elements, and space boundaries — or fills a plane
  region in two dimensions (§3.5).
- **Host following:** when a duplicate is placed along a wall or another
  host element, its openings join to that wall so the openings merge into
  the wall (the duplicate does not carry duplicate wall segments or
  un-merged holes).

## 3. Duplication

Components (modules) are subsets of the IFC data model that are duplicated
across the project using lines or elements that the duplicate arrays
follow. These include polylines, wall elements, and space boundaries.

The main use case is to model a modular space, like a hotel room or an
apartment, and duplicate it to fill the specified volumes of the model.

### 3.1 Even/odd mirroring (handing)

A duplicate array may mirror every other copy — odd copies mirrored,
even copies not (or the reverse) — so neighbors share walls and services
and mirrored pairs face each other. This is the hotel's mode: rooms
alternate handedness down the corridor, each pair sharing one demising
wall.

- Mirroring is a per-array handing option (`alternate` vs. `none`), off
  by default unless the array opts in.
- Mirroring follows copy order along the array (1st, 2nd, 3rd, … per
  side, per level), independent of exclusions and variants: exclusions
  skip a bay without renumbering the parity of the rest.
- **Manual override (accepted):** a specific bay may be forced mirrored
  or unmirrored by hand (for example at a core, a corner, or an
  accessible room), overriding its positional parity without disturbing
  the parity of the other copies. Overrides are stored per copy in the
  array recipe and survive array edits that do not move that bay.

### 3.2 One duplication engine, two uses

Two duplication mechanisms exist today and overlap substantially:

- **Unit arrays** (`modular_units.rs`): a bay-typed module (a group type
  with a bay) placed bay-to-bay along a straight corridor line, one or
  both sides, over a range of levels, with exclusions, even/odd
  mirroring, per-level numbering, variant types, wall merging, and MEP
  connection (§4). This is the hotel's mechanism.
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
shared core rather than grow a third mechanism.

#### Proposed structure: a shared duplication base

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
- Handing (§3.1): even/odd mirroring as a placement option in the
  shared core. Path arrays gain it by inheriting the option; unit
  arrays keep its current positional parity semantics within it.

**Stays in each adapter (domain behavior, not base):**

- Unit arrays: bay/group templates, wall merging and rehosting,
  per-level numbering, variant types, multi-level placement, and
  `unit.connect` MEP (§4).
- Path arrays: component sources (with weights), mesh regeneration from
  the path, and unarray-to-independent-copies.

Each adapter consumes the base's computed placements (points,
rotations, mirrored flags, indices) and applies its own realization:
mesh copies for path arrays, group copies with merging and numbering
for unit arrays. New duplication features (following space boundaries,
forced per-bay handedness, trunk generation in §4) are added to the
base or the owning adapter — never as a third duplication mechanism.

#### Enhancement: unit arrays on richer host geometry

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
  space (§2) rather than a corridor.

The motivating example beyond rooms: an array of lighting elements
along a wall — sconces or luminaires at a fixed pitch or fitted count
(§3.3), hosted on the wall face, following it when it moves. The same
applies to other repeated services and fittings (diffusers, sprinklers,
receptacles) wherever a host path exists. Unit-array-specific behavior
(bay templates, merging into followed walls, numbering, variants,
even/odd handing, MEP connection per §4) layers on the shared placement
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
  follow the path (orientation §3.2), so wall-mounted copies turn with
  a curved or angled host.
- **Grow/shrink with the host:** when the host moves or resizes, offsets
  and heights are preserved (the copy re-hosts), rather than staying at
  absolute coordinates — the same parametric following as the path
  itself.

Examples (host path + parameters → placement):

- **Sconces along a wall:** host = the wall's location line; pitch
  2.4 m (or fitted count, §3.3); offset 0.05 m proud of the face;
  height 1.9 m up the wall; facing away from the wall. Move or shorten
  the wall and the sconces re-host at the same pitch/height.
- **Ceiling luminaires over a floor:** host = the floor's boundary loop
  (closed); spacing by maximum-spacing mode (§3.3 fit); height = host
  top (ceiling) less the luminaire's drop; facing down. Resize the
  floor and the grid re-fits.
- **Diffusers along a corridor:** host = the corridor line or the
  ceiling edges; offset to the corridor centreline; height at ceiling
  less drop (as the hotel's supply-air diffusers, §4); facing down,
  then MEP-connected to the corridor main.
- **Hotel rooms along a curved corridor wall:** host = the wall's
  curved location line; offset = corridor width/2 (signed by side);
  height = level (the bay's own geometry stands on the floor); facing
  along the path, with even/odd handing (§3.1) and openings merged into
  the followed wall (§4).

### 3.3 Fitting a non-multiple path (automated suggestion)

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
     an even divisor of the usable length (rounded to a sensible
     precision the user can accept or edit).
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

### 3.4 Applying duplication to other subsystems (survey)

The same parametric placement applies well beyond rooms. A survey of
the current subsystems shows several that already re-implement parts of
the duplication logic, are manual where an array would do, or would
gain fit suggestions and host following from the shared base (§3.2).
Each keeps its domain behavior as an adapter; the base supplies path /
plane following, distribution, fitting, exclusion, and numbering hooks.

**Already parametric — consolidate onto the base:**

- **Rebar area and fabric systems** (`rebar_systems.rs`, `rebar.rs`):
  area reinforcement is two independent 1D distributions (major/minor,
  faces) over a shared host plane with boundary clipping, cover insets,
  and hole fragmentation; MaximumSpacing already redistributes evenly
  (§3.3). Catalogue fabric nests a sheet grid over a wire grid with
  laps and stagger, but keeps fixed pitch with tail slack — no fit
  suggestion. Precast custom fabric (`precast_fabric.rs`) instead
  resizes sheets evenly to cover the piece exactly — an existing
  precedent for §3.3 stretch. Mass-concrete volume reinforcement would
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
  distribution. §3.5 unifies both.

**Manual today — an array would automate placement:**

- **Fire suppression — parametric sprinkler grids**
  (`mep_sprinklers.rs`): heads are placed one at a time today (pendent
  following the ceiling over the point, sidewall at a fixed 2.45 m,
  upright at 3.0 m), and the type's coverage area is stored but never
  used to space heads. The enhancement: parameterize fire suppression
  so a room or ceiling outline generates a sprinkler grid and the grid
  is **confirmed against the fire code** before it is accepted:
  - Grid spacing and count derive from the head type's coverage area
    and the space's occupancy/hazard parameters (maximum coverage per
    head, maximum spacing, minimum distance to walls), with the §3.3
    fit suggestion per axis when the room does not divide evenly.
  - Every generated head follows its ceiling (pendent/recessed/
    concealed) or its wall (sidewall loop at fixed height), as single
    placement already does.
  - Confirmation is a check, reported like other fit reports (§3.4):
    no head exceeds its coverage or spacing limits, wall distances are
    within limits, heads clear obstructions (beams, ducts, bulkheads)
    by the required distances, and every part of the room is within
    coverage of some head. A grid that cannot confirm is reported with
    its violations, not silently placed.
  - Confirmed heads connect to branch lines (§4) as real elements with
    their ceiling/wall host recipes, and the code parameters live in
    runtime standards configuration so the authority having
    jurisdiction's values can be adjusted without recompiling.
  - Hydraulic confirmation joins placement confirmation: each head's
    required discharge (K-factor at available pressure) is flow-modeled
    per §4.1, and underflow at any head flags the grid. Which code basis
    and hazard classes apply remains an open question (§7).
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
  would tap and connect every copy (§4), with flows summed per tap run.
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
region core (§3.5) while keeping its single aggregate element.

**Area layouts — 2D precedents** (`seating.rs`, `gym.rs`): seating
builds rows/columns per axis with aisle splits and composite cells
(table + chairs per cell); the gym studio layout is a fixed-cell grid
with an unplaced report. Their fit-reporting patterns (shortfall,
unplaced, kept-clear-of) are what §3.3/§3.5 suggestions should reuse.
Retail runs (`retail.rs`, `cabinets.rs`) already share a variable-width
`fill` helper and stay as-is.

### 3.5 Two-dimensional arrays on a plane

Duplication should also work in 2D: repeated elements on a plane or
host face — rivets or bolts on a steel joining plate, sprinklers or
luminaires over a ceiling, rebar fabric over a slab, PV modules over a
roof, tiles over a floor. A planar array is two 1D distributions
(§3.2) over a bounded region, realized per cell:

- **Host plane and region:** a work plane, member face, or host plane
  (floor/wall, as rebar already builds: boundary minus openings), or a
  drawn/derived region — a plate contour, a room/ceiling outline, a
  roof outline — optionally minus obstacles and no-go zones with a
  clearance (§3.4 PV precedent).
- **Per-axis distribution:** each axis takes the §3.2 modes (fixed
  pitch / number / max / min spacing, justification, insets)
  independently, replacing today's simultaneous count+spacing inputs
  (steel patterns) and fixed-pitch-with-tail-slack (fabric wires).
- **Edge offset:** an inset from the region boundary per axis (edge
  distance for bolts, cover for rebar, setback for PV), applied before
  distribution so counts fit inside.
- **Fit suggestion per axis (§3.3):** when the usable extent is not an
  even multiple of pitch or cell size, report and suggest per axis —
  stretch, adjust pitch/count, or absorb as margins — instead of
  silently overhanging, dropping holes, or leaving tail slack.
- **Cell test and partial cells:** a cell is kept when its centre (or
  footprint) lies in the region; the far-edge policy — clip partial
  cells, resize cells evenly, or drop them — is an explicit array
  option (today rebar fabric clips, precast fabric resizes, seating
  drops; §3.4). Line items (bars, wires) instead fragment at holes and
  boundaries, dropping fragments below a minimum length (rebar
  precedent).
- **Exclusions:** per-cell exclude/restore by index, plus automatic
  exclusion where a cell falls outside the region or over a hole —
  replacing silent failures (a bolt pattern that quietly emits fewer
  holes). Copies and their host features (holes for bolts) exclude
  identically.
- **Stagger:** alternate rows or columns offset by half a pitch (fabric
  lap stagger today; needed for staggered rivet groups). Even/odd
  handing (§3.1) applies per row likewise.
- **Follows the host:** layout is anchored to the region (insets +
  distribution), not absolute coordinates, so resizing the plate, wall,
  or roof re-fits the array; copy identity is kept by slot/index across
  count changes where the feature needs it (steel bolt slots today).

Examples:

- **Rivets/bolts on a joining plate:** host = plate contour on its
  face; gauge and pitch per axis with edge-distance insets; count
  suggested to fit (§3.3); cells over holes or outside the contour
  excluded with a warning; optional stagger. Resize the plate and the
  group re-fits, bolt identities kept by slot.
- **Code-confirmed sprinkler grid (§3.4):** host = ceiling/room outline;
  spacing and count from coverage per head and occupancy/hazard
  limits; per-copy ceiling following; coverage, wall-distance, and
  obstruction checks confirm the grid against the fire code; heads
  MEP-connected per copy (§4).
- **Luminaire ceiling grid:** host = ceiling/room outline; count
  suggested by inverting the lumen method to target lux; per-copy
  ceiling following; MEP-connected per copy (§4).
- **Rebar fabric / area bars:** the existing systems (§3.4) become the
  line-item form of the planar array, gaining per-axis fit choice.
- **PV field:** region minus obstacles with clearance; modules kept
  when fully inside; inputs stored and centres recomputed live.

## 4. MEP interconnects and openings

The model also needs to implement automation for MEP interconnects,
generating trunk lines, etc., for the services consumed by the duplicated
modules. When a module is placed, its service connectors join the trunk
lines (for example the corridor mains), and the flows each trunk serves
are summed — automatically, without manual rework per duplicate.

Openings in the modular component need to automatically join to the walls
the duplicates are following, to merge the openings into the wall.

### 4.1 Flow modeling and automatic flagging

Parametric MEP systems include flow modeling: duplicated copies carry
their connector flows (air-terminal preset flows, fixture loads,
sprinkler demand by K-factor and pressure, electrical loads), and the
flows rebuild automatically whenever the array or a module changes —
copies added or removed, a module edited, a trunk re-routed — with no
manual re-summing per duplicate. This reuses the existing network
machinery rather than duplicating it: per-segment design flow as the
sum of the terminals beyond it, with fixture-unit diversity where a
table is set (`mep_sizing.rs`), friction/velocity sizing targets, and
hydronic/network analysis (`mep_hydronic.rs`, `mep_network.rs`).

Potentially underflowing (and related) conditions are flagged
automatically, per segment, trunk, equipment item, and copy, with the
shortfall quantified (required vs. available) and located:

- **Underflow:** flow available at a segment, trunk, source equipment,
  or terminal is less than the summed demand beyond it — a main sized
  before copies were added, equipment capacity below the load it now
  serves, or a terminal that cannot receive its connector flow at the
  pressure available there. For sprinklers: a head whose available
  pressure/flow cannot deliver its required discharge (§3.4).
- **Overflow-side warnings:** velocity or pressure drop beyond the
  sizing targets or restrictions, and parallel branches starved or
  over-fed relative to each other (flow imbalance between branches
  serving identical copies).
- **Open or dead ends:** copies left with unconnected connectors,
  zero-flow terminals where demand is expected, or flow into a closed
  end with no outlet.
- **Electrical analogue:** circuit or panel load exceeding its
  breaker's or panel's capacity after bulk placement (§3.4).

Flags follow the §3.3 pattern: reported, never silently absorbed. A
flag offers remedies for the user to confirm — upsize the flagged
segment to the smallest size meeting its targets, raise or add source
capacity, or re-route the trunk — and the chosen remedy is stored in
the system recipe so it re-evaluates when the array changes. Diversity
(fixture-unit curves, demand factors) and sizing targets are runtime
standards configuration, adjustable without recompiling; which trunk
sizing rules apply by default, and who owns trunk elements, remain
open (§7).

**Automated sizing suggestions.** Each underflow or overflow-side flag
carries a computed suggestion, not just a warning:

- **Offer the size increase.** For a flagged pipe or duct segment (or
  the run of segments upstream of the starved copies), suggest
  increasing to the next size — or the smallest size from the sizing
  table — that meets the flow, velocity, and pressure-drop targets at
  the modeled (diversified) demand. The suggestion names the segments
  affected, the current and suggested sizes, and the predicted result
  (new velocity, pressure drop, and flow delivered at the previously
  starved copies), so the user accepts an informed change.
- **User confirms; nothing resizes silently.** Accepting applies the
  size to those segments and re-runs the flow model: if the bottleneck
  simply moves downstream, a fresh suggestion is offered for the next
  segment(s) — iteratively, until the flag clears or the user stops.
  Dismissing keeps the flag visible with its shortfall quantified.
- **When size alone cannot fix it:** if a bigger size is blocked (a
  sizing restriction such as maximum width/height or the terminal's
  connector size, or the largest table size still underflows), the
  suggestion says so and offers the alternatives instead — a parallel
  run, a re-routed or additional trunk, or raised source
  pressure/capacity — each with its predicted effect.
- **Applies across systems:** air ducts (terminal starvation by
  velocity/friction), water and hydronic pipe (pressure drop to the
  index copy), fire-suppression branch lines (per-head discharge,
  §3.4), and drainage by slope/capacity where modeled. Accepted sizes
  are stored in the segment/system recipes and re-suggested if a later
  array change re-creates the shortfall.

## 5. Editing a module

Editing a module needs to be a specific edit mode for editing the elements
of the module. The module can be viewed in isolation, or with the context
displayed translucently.

In regular edit mode, selecting an element of a module highlights the
entire module and offers to enter module edit mode.

## 6. Reviewing suggestions and flags (user-interface convention)

Duplication, fitting, code confirmation, and flow modeling (§3.3,
§3.4, §4.1) generate suggestions the user must review — a fit to
accept, a code violation to fix, a pipe to upsize. One convention
covers all of them: **a banner at the bottom of the 3D window**, in the
spirit of the existing results-explorer banner (the model has changed
since the analysis) and complementing the docked Issues pane and the
status bar.

- **Banner appears, work continues.** When a suggestion becomes
  available the banner shows a one-line summary — what was found,
  where, and that a fix is suggested — without a modal dialog
  interrupting modeling. Example: "Supply main to the Level 3 rooms
  underflows by 0.42 m³/s — a larger main is suggested. [Review]
  [Dismiss]". Severity is carried by text label as well as color.
- **Review brings up the suggested improvement.** Review expands the
  suggestion in place (or opens its detail): the evidence (required
  vs. available, the violating heads/copies/segments), the
  alternatives (§3.3 fit choices, §4.1 sizing suggestions, code-fix
  options), and each alternative's predicted effect. The affected
  elements are selected/highlighted in the 3D view so the user sees
  what will change, then [Apply] applies the chosen improvement
  (storing it in the recipe, §3.3/§4.1) or [Later] leaves it pending.
- **Dismiss hides the banner, not the flag.** Dismissing closes the
  banner for that suggestion; the underlying flag remains counted in
  the status bar (e.g. "2 suggestions"), which reopens the list. A
  suggestion that recurs after a model edit reappears in the banner.
  Applying a suggestion clears it and surfaces the next queued one.
- **Queue, by severity.** Simultaneous suggestions queue rather than
  stacking dialogs: the banner shows the most important first (code
  violations, then underflows, then fit remainders, as a working
  order) with a "+N more" count; Review lists the whole queue.
- **Persistent, not nagging:** suggestions are recomputed as the model
  changes; resolved ones disappear, outstanding ones stay listed in
  the status bar count until applied or fixed by editing. Hard errors
  keep the existing modal error path — the banner is only for
  reviewable suggestions and flags.

## 7. Open questions

- How are duplicate arrays specified when the follow-line changes (a wall
  moves, a polyline is edited)? Copies re-place parametrically, or are
  re-laid out on demand?
- When a module is edited, do existing GlobalIds survive on copies, or are
  copies remade with new identities?
- Which trunk-line sizing rules apply (the summed flow of how many
  modules, with what diversity), and who owns the trunk elements?
- In isolation view, is the rest of the model hidden or translucent by
  default, and can the user switch views without leaving the edit mode?
- Even/odd mirroring (§3.1): manual per-bay override is accepted — how
  is it invoked in the window (per-copy command, Properties toggle,
  click with a modifier), and does an override follow its bay when the
  array is re-laid out (count/pitch/path changes) or reset?
- Unification (§3.2): which mechanism owns path following — do unit
  arrays gain polyline/wall/boundary following through the shared core,
  and do path arrays gain bay templates, merging, and numbering — or
  does one subsume the other?
- Fitting (§3.3): what rounding/precision applies to a suggested pitch,
  and are stretches bounded (a bay may not resize past a tolerance
  without an explicit override)?
- Fire suppression (§3.4): which code basis, edition, and hazard /
  occupancy classes govern coverage, spacing, wall distance, and
  obstruction rules? (Hydraulic confirmation per head is included —
  §4.1 flow modeling flags underflow.)
- Planar arrays (§3.5): what is the default far-edge policy (clip,
  resize-even, or drop partial cells), and which anchoring/justification
  is default per axis?
- Suggestions banner (§6): what severity order queues the banner, and
  is a dismissal remembered per session, per project, or until the
  model next changes the suggestion?
