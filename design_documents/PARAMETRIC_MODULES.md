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
  polylines, wall elements, and space boundaries.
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

## 4. MEP interconnects and openings

The model also needs to implement automation for MEP interconnects,
generating trunk lines, etc., for the services consumed by the duplicated
modules. When a module is placed, its service connectors join the trunk
lines (for example the corridor mains), and the flows each trunk serves
are summed — automatically, without manual rework per duplicate.

Openings in the modular component need to automatically join to the walls
the duplicates are following, to merge the openings into the wall.

## 5. Editing a module

Editing a module needs to be a specific edit mode for editing the elements
of the module. The module can be viewed in isolation, or with the context
displayed translucently.

In regular edit mode, selecting an element of a module highlights the
entire module and offers to enter module edit mode.

## 6. Open questions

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
