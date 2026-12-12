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

## 4. Editing a module

Editing a module needs to be a specific edit mode for editing the elements
of the module. The module can be viewed in isolation, or with the context
displayed translucently.

In regular edit mode, selecting an element of a module highlights the
entire module and offers to enter module edit mode.

## 5. Open questions

- How are duplicate arrays specified when the follow-line changes (a wall
  moves, a polyline is edited)? Copies re-place parametrically, or are
  re-laid out on demand?
- When a module is edited, do existing GlobalIds survive on copies, or are
  copies remade with new identities?
- In isolation view, is the rest of the model hidden or translucent by
  default, and can the user switch views without leaving the edit mode?
- Even/odd mirroring (§3.1): manual per-bay override is accepted — how
  is it invoked in the window (per-copy command, Properties toggle,
  click with a modifier), and does an override follow its bay when the
  array is re-laid out (count/pitch/path changes) or reset?
