# Specification: Parametric MEP Systems

**Status:** Draft specification, 2026-12-12, split from `PARAMETRIC_MODULES.md`. Companion to `PARAMETRIC_MODULES.md` (the module feature), `DUPLICATION_ENGINE.md` (placement, fitting, planar arrays), and `SUGGESTIONS_UI.md`.

Parametric MEP for duplicated modules and bulk-placed devices: automatic interconnects (§1), flow modeling with automatic flagging and sizing suggestions (§2), and code-confirmed parametric fire-suppression grids (§3).

## 1. MEP interconnects and openings

The model also needs to implement automation for MEP interconnects,
generating trunk lines, etc., for the services consumed by the duplicated
modules. When a module is placed, its service connectors join the trunk
lines (for example the corridor mains), and the flows each trunk serves
are summed — automatically, without manual rework per duplicate.

Openings in the modular component need to automatically join to the walls
the duplicates are following, to merge the openings into the wall.

## 2. Flow modeling and automatic flagging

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
  pressure/flow cannot deliver its required discharge (§3).
- **Overflow-side warnings:** velocity or pressure drop beyond the
  sizing targets or restrictions, and parallel branches starved or
  over-fed relative to each other (flow imbalance between branches
  serving identical copies).
- **Open or dead ends:** copies left with unconnected connectors,
  zero-flow terminals where demand is expected, or flow into a closed
  end with no outlet.
- **Electrical analogue:** circuit or panel load exceeding its
  breaker's or panel's capacity after bulk placement
  (`DUPLICATION_ENGINE.md` §3).

Flags follow the `DUPLICATION_ENGINE.md` §2 pattern: reported, never silently absorbed. A
flag offers remedies for the user to confirm — upsize the flagged
segment to the smallest size meeting its targets, raise or add source
capacity, or re-route the trunk — and the chosen remedy is stored in
the system recipe so it re-evaluates when the array changes. Diversity
(fixture-unit curves, demand factors) and sizing targets are runtime
standards configuration, adjustable without recompiling.

**Trunk rules and ownership — decided (owner, 2026-12-15): propose
resolution options when a problem is detected.** No single trunk
sizing rule or ownership policy is imposed silently. The flow model
detects the problem and the user picks a resolution from proposed
options, each shown with its predicted effect; the choice is stored
in the system recipe and re-offered only if a later change re-creates
the problem. Problems and the options proposed for them:

- **Trunk under-sized for the summed demand** (copies added, a module
  edited): the sizing suggestions below — upsize, parallel run,
  re-route, raise source capacity.
- **Trunk sized at full undiversified sum** where the system has a
  diversity basis available: offer (a) keep the full sum (safe, the
  starting state), (b) apply a configured diversity table or demand
  factor, naming it, or (c) a user-entered diversity factor; each
  with the resulting sizes.
- **Trunk over-sized or left with dead legs** after copies are
  removed: offer downsizing to the smallest size meeting targets,
  trimming the dead leg, capping it, or keeping it as spare capacity.
- **Ownership conflict** — a regeneration would change a trunk segment
  the user has edited by hand, or a trunk is shared between arrays or
  with hand-drawn branches: offer (a) let the array own and
  regenerate the segment, (b) keep the user's segment and flag any
  shortfall it causes, or (c) detach the segment from the array
  (it becomes ordinary model content). Nothing a user edited is
  overwritten without one of these being chosen.

Problems follow the `SUGGESTIONS_UI.md` review flow (banner queue,
accept/dismiss, per-case override). The engineering values behind the
options — diversity tables per system and jurisdiction — still need
expert input (E-143).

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
  §3), and drainage by slope/capacity where modeled. Accepted sizes
  are stored in the segment/system recipes and re-suggested if a later
  array change re-creates the shortfall.

## 3. Fire suppression (parametric sprinkler grids)

Heads are placed one at a time today (`mep_sprinklers.rs`: pendent
following the ceiling over the point, sidewall at a fixed 2.45 m,
upright at 3.0 m), and the type's coverage area is stored but never
used to space heads. The enhancement: parameterize fire suppression
so a room or ceiling outline generates a sprinkler grid and the grid
is **confirmed against the fire code** before it is accepted:

- Grid spacing and count derive from the head type's coverage area
  and the space's occupancy/hazard parameters (maximum coverage per
  head, maximum spacing, minimum distance to walls), with the `DUPLICATION_ENGINE.md` §2
  fit suggestion per axis when the room does not divide evenly.
- Every generated head follows its ceiling (pendent/recessed/
  concealed) or its wall (sidewall loop at fixed height), as single
  placement already does.
- Confirmation is a check, reported like other fit reports
  (`DUPLICATION_ENGINE.md` §3):
  no head exceeds its coverage or spacing limits, wall distances are
  within limits, heads clear obstructions (beams, ducts, bulkheads)
  by the required distances, and every part of the room is within
  coverage of some head. A grid that cannot confirm is reported with
  its violations, not silently placed.
- Confirmed heads connect to branch lines (§1) as real elements with
  their ceiling/wall host recipes, and the code parameters live in
  runtime standards configuration so the authority having
  jurisdiction's values can be adjusted without recompiling.
- Hydraulic confirmation joins placement confirmation: each head's
  required discharge (K-factor at available pressure) is flow-modeled
  per §2, and underflow at any head flags the grid. Which code basis
  and hazard classes apply remains an open question (§4).

## 4. Open questions

Both questions below **need expert review** and are logged in
`EXPERT_REVIEW.md` for subject-matter experts to advise on: E-143
(trunk sizing/ownership) and E-144 (fire-suppression code basis).

- Trunk-line sizing rules and ownership — **decided (owner,
  2026-12-15):** propose resolution options to the user when a problem
  is detected (§2, "Trunk rules and ownership"); no fixed rule is
  imposed silently. Remaining for experts: the diversity tables and
  demand factors per system and jurisdiction that the options offer
  (Expert review: E-143.)
- Fire suppression (§3): which code basis, edition, and hazard /
  occupancy classes govern coverage, spacing, wall distance, and
  obstruction rules? (Hydraulic confirmation per head is included —
  §2 flow modeling flags underflow.) (Expert review: E-144.)
