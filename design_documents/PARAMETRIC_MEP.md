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
  per §2, and underflow at any head flags the grid. The code basis and
  hazard classes come from the model setting below (§3.1).

### 3.1 Fire code basis as a model setting

**Decided (owner, 2026-12-15):** survey the fire codes and make the
code basis a model setting. The survey is research note 24
(`research/24_fire_sprinkler_codes.md`, sources S2869–S2941). It
found that the codes share one rule shape (maximum area per head,
maximum spacing, maximum distance to walls, minimum head spacing,
density over an area of operation at a minimum pressure) but differ in
values, hazard classes, coverage model and layering, so the program
fixes none of them:

- **Fire code packs.** Each code basis is a runtime JSON pack in the
  existing rule-pack pattern (`STANDARDS_CONFIGURATION_SURVEY.md`),
  holding: the base standard, edition and optional layer (national
  annex or insurer rules); its hazard classes, named in its own terms;
  the coverage model per head kind (**area + spacing** for standard
  heads under most codes, **radius** for Japan's Fire Service Act,
  **listing-governed** for residential and extended-coverage heads);
  area, spacing, wall-distance and minimum-spacing limits per hazard
  and ceiling construction; deflector-to-ceiling bands; obstruction
  rule tables; and hydraulic design per hazard (density, area of
  operation, minimum head pressure, duration, hose allowance, K-factor
  range). Every row carries its clause, source and confidence, and
  findings quote them.
- **First packs**, in order: NFPA 13 (2025, with 2022), NFPA 13R,
  NFPA 13D, EN 12845, EN 12845 + LPC Rules (UK), BS 9251, AS 2118.1,
  IS 15105, GB 50084 and Japan's Fire Service Act; then the VdS CEA
  4001 and Hong Kong FSD layers, and FM Global when its data sheets
  can be read. Codes that adopt another (UAE, Saudi SBC 801 and
  much of Latin America on NFPA 13; Canada's NBC on NFPA 13/13R/13D)
  resolve to that pack.
- **The setting.** The model stores one selected basis (pack, edition,
  layer) and a model-wide default hazard class; each space may set its
  own hazard class, and a system or space may narrow the standard
  within the family (NFPA 13 vs 13R vs 13D; EN 12845 vs BS 9251).
  Reading and setting the basis and the classes are registered
  commands, so they are scriptable and in the MCP toolset. A project
  may add or edit packs for its authority having jurisdiction without
  recompiling.
- **No silent default.** Grid generation and confirmation do not run
  against an unset basis: they ask the user to choose, offering the
  packs that match the project's location.
- **Changing the basis** re-checks every grid and hydraulic result and
  reports what now fails through the review flow (`SUGGESTIONS_UI.md`);
  hazard classes the new code does not share are offered for
  re-assignment, never mapped automatically.
- **Provisional values stay visible.** No standard's own text was
  read (all are login-walled or paywalled); shipped values come from
  authority restatements and secondary sources, marked [V]/[S]/[U]
  per row. A check that relies on an unconfirmed row says so in its
  finding. Confirming the values is E-144.

### 3.2 Build status

First build 2026-12-15 (`DUPLICATION_ENGINE.md` §6 phase 6; spec MEP-PIPE-012):

- **Built.**
  - The fire code packs and basis of §3.1: ten shipped packs from research note 24, codes that adopt another resolving to it, project packs, per-space hazard classes, and no silent default.
  - Sprinkler grids on ceilings, rooms, spaces or typed outlines, with spacing derived from the class's limits (area and spacing, radius or listing) or fixed with a fit report. Heads are real elements kept by cell and re-laid when the outline changes.
  - The confirmation check (coverage and wall distance, maximum spacing and area per head, minimum spacing). Its findings go to the suggestions banner quoting the clause, source and confidence.
  - A change of basis re-checks the grids and flags classes the new code lacks.
  - Sample: `office_sprinkler_grid`.
- **Not yet.**
  - Sidewall loops at fixed height.
  - Staggered layouts.
  - Obstruction rules (beams, ducts, bulkheads).
  - Deflector bands.
  - The small-room rule.
  - Ceiling construction variants of the area limits.
  - Narrowing the standard per system or space.
  - Hydraulic confirmation per head (§2 flow modelling) and branch lines to the heads (§1).
  - In-view sketching of a drawn outline (typed corners only).
  - Values to confirm with a fire protection engineer (E-144, E-147).

## 4. Open questions

Both questions below were answered by the owner on 2026-12-15. The
engineering values behind each answer still **need expert review**
and are logged in `EXPERT_REVIEW.md`: E-143 (diversity tables) and
E-144 (fire code pack values).

- Trunk-line sizing rules and ownership — **decided (owner,
  2026-12-15):** propose resolution options to the user when a problem
  is detected (§2, "Trunk rules and ownership"); no fixed rule is
  imposed silently. Remaining for experts: the diversity tables and
  demand factors per system and jurisdiction that the options offer
  (Expert review: E-143.)
- Fire suppression code basis — **decided (owner, 2026-12-15):**
  survey the fire codes (research note 24) and make the basis a model
  setting (§3.1). Remaining for experts: confirming each pack's values
  against the standards, and the gaps the survey could not read (FM
  Global DS 2-0, exact NFPA tables, LPC TB229, BS 9251 Table 2, VdS,
  NZS 4541, SS CP 52, GB 50084 tables). (Expert review: E-144.)
