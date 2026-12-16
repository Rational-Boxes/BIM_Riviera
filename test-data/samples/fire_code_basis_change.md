# Changing the fire code basis: building it by hand

How to build `fire_code_basis_change.ifc` in the window. Each step names the UI path; the
script `fire_code_basis_change.lua` is the reference. The project pack it imports,
`en12845_combustible_walls.json`, is beside it in the samples folder.

Start with **File › New**, and open a Level 1 plan (View › Floor Plan).

1. **The workshop.** Architecture › **Wall** (4000 high): a rectangle 16.2 × 10.2 m, from
   (−0.1, −0.1) to (16.1, 10.1). Architecture › **Floor** over it; Architecture › **Room**:
   click inside, name it Workshop.
2. **The ceiling.** Architecture › **Ceiling**, offset 3000: a rectangle from (0, 0) to (16, 10)
   (Coordinates (XY) types the corners).
3. **Its country.** Manage › **Model Properties** (UN): Building code *DIN 18065* (Germany).
   The fire codes for the model's location now come first.
4. **The fire code.** Systems › Fire Protection › **Fire Code Basis**: *EN 12845* is listed
   first, marked (this location). Next: its newest edition, default hazard class *Ordinary
   Hazard Group 1*.
5. **The grid.** Select the ceiling (a ceiling plan shows it); Systems › Fire Protection ›
   **Sprinkler Grid** (SG), *Pendent Sprinkler*, spacings blank. EN 12845 OH1 allows 4.0 m
   spacing, 2.0 m from a wall and 12 m² a head: 4 × 3 heads would cover 13.3 m² each, so a
   fifth column, 5 × 3 at 3.2 × 3.33 m, confirmed.
6. **A project pack.** The walls are timber-framed: EN 12845 Cl 12.4.1 keeps heads within 1.5 m
   of combustible walls, which the shipped pack does not model. **Fire Code Basis** again, the
   last entry *Import a code pack from a file…*: choose `en12845_combustible_walls.json`. It is
   kept with the model (listed as kept with the model from now on) and chosen; Next, *Ordinary
   Hazard Group 1*, **Set Basis**.
7. **The grid flagged.** The heads do not move: the suggestions banner shows a code violation,
   the walls' strips more than 1.5 m from a head, quoting Cl 12.4.1. Review it, *Lay out to the
   code*: 6 × 4 heads at 2.67 × 2.5 m. The 15 heads whose cells remain are moved, not replaced
   (they keep their GlobalIds); nine are added.
8. **Another code.** **Fire Code Basis**: *Japan Fire Service Act*, default class *Other
   building* (every point within 2.1 m of a head). The heads already meet it; the banner's
   advisory says the grid was laid out to another code. Review it and lay it out again: the
   same 6 × 4 heads, each kept.

Check: select a head, Modify | Sprinkler Grids › **Check Grid**: confirmed against the Fire
Service Act's 2.1 m radius, with its source and how sure it is. `fire_code.packs` lists the
project pack, kept with the model when it is saved.
