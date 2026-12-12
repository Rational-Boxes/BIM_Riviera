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
