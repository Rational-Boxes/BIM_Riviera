# Feature Definition: Parametrically Duplicated Model Components

**Status:** Draft feature definition, 2026-12-12. This document defines the
feature; implementation sequencing and detailed design follow in the
specification when the work is scheduled.

**Companion specifications:** `DUPLICATION_ENGINE.md` (the shared
duplication base, fitting, planar arrays, and the applications
survey), `PARAMETRIC_MEP.md` (parametric MEP systems, flow modeling,
fire suppression), and `SUGGESTIONS_UI.md` (reviewing suggestions and
flags).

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
  region in two dimensions (`DUPLICATION_ENGINE.md` §4).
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

**Host changes re-evaluate the array — decided (owner, 2026-12-15).**
When a followed host changes (a wall moves, a polyline is edited, a
space boundary is reshaped), the array re-places its copies
parametrically and re-evaluates the user's stored resolutions against
the new geometry: the fit chosen per axis, exclusions, variants,
handing overrides, accepted MEP remedies (`PARAMETRIC_MEP.md` §2) and
per-case overrides of flags (`DUPLICATION_ENGINE.md` §2). A resolution
that still applies is re-applied without asking; one the new geometry
invalidates (the chosen pitch no longer divides the length, an
excluded bay no longer exists, an override now exceeds its space) is
re-offered as a fresh suggestion or flag through the review flow
(`SUGGESTIONS_UI.md`), never silently dropped or silently kept.

### 3.0 Copy identity (GlobalIds)

**Decided (owner, 2026-12-15):** copies keep their identities wherever
possible, for compatibility with systems that do not implement
parametric layouts (IFC viewers, coordination and clash tools, BCF
issues, FileEngine and BIMserver revisions, facility-management
records). An exported duplicate is an ordinary element, and a
downstream tool can only follow it across revisions if its GlobalId is
stable.

- Editing a module updates each copy's elements **in place**: an element
  that still exists in the module keeps its GlobalId in every copy.
  Only elements added to the module get new ids; elements removed
  from it are deleted from the copies.
- Re-placement after a host or array change matches copies to their
  previous instances by stable bay key (array, side, level, ordinal
  along the path, ignoring exclusions — the same key that carries
  parity in §3.1) and keeps their ids; a bay that newly appears gets
  new ids, and a bay that disappears is deleted, not renumbered onto
  a neighbour.
- Where identity cannot be preserved (a variant swap that changes an
  element's class, a merge that combines elements), the change is
  reported with old and new ids, so issues and links that pointed at
  the old id can be re-pointed.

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
- **Decided (owner, 2026-12-15):** mirroring is enabled per array and
  overridden on an instance. The override is set on the copy itself —
  select the copy and toggle its handing (an instance property and an
  equivalent command, so it is scriptable and in the MCP toolset) —
  not through an array-wide control. The override belongs to that
  instance: it follows the copy's preserved identity (§3.0) when the
  array is re-laid out, and is re-offered for review if a re-layout
  removes or invalidates its bay (§3).

## 4. Editing a module

Editing a module needs to be a specific edit mode for editing the elements
of the module. The module can be viewed in isolation, or with the context
displayed translucently. **Decided (owner, 2026-12-15):** the context is
a toggle — with context (rest of the model translucent) or without
(hidden) — switchable at any time while in module edit mode, without
leaving it.

In regular edit mode, selecting an element of a module highlights the
entire module and offers to enter module edit mode.

## 5. Open questions

All four were answered by the owner on 2026-12-15:

- Follow-line changes — **decided:** copies re-place parametrically and
  the user's stored resolutions are re-evaluated against the new host
  geometry; those that no longer apply are re-offered (§3).
- Copy identity when a module is edited — **decided:** preserve
  GlobalIds wherever possible, for compatibility with systems that do
  not implement parametric layouts (§3.0).
- Isolation view — **decided:** a toggle with and without context
  (translucent vs. hidden), switchable without leaving module edit
  mode (§4).
- Even/odd mirroring overrides — **decided:** enabled per array,
  overridden on an instance; the override follows the instance (§3.1).
