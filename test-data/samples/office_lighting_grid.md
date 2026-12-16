# Office lighting grid: building it by hand

How to build `office_lighting_grid.ifc` in the window. Each step names the UI path; the script
`office_lighting_grid.lua` is the reference.

Start with **File › New**, and open a Level 1 plan (View › Floor Plan).

1. **The office.** Architecture › **Wall** (3600 high): a rectangle 18.2 × 12.2 m, from
   (−0.1, −0.1) to (18.1, 12.1). Architecture › **Floor** over the same rectangle.
2. **The ceiling.** Architecture › **Ceiling**, offset 2700: sketch the 18 × 12 m rectangle
   from (0, 0) to (18, 12), then the stair void as a second loop from (11.5, 4) to (14.5, 9)
   (Coordinates (XY) types the corners). Finish: the void is a hole in the ceiling.
3. **The luminaire.** Systems › Electrical › load the starter **Ceiling Luminaire** type and
   place one anywhere; select it.
4. **The grid.** Modify › **Array over Region** (AG), then click the ceiling. In the form:
   columns and rows *Fixed Distance* 2400, justification *Centre* for both (there is no default:
   the form asks), edge inset 1200 for both, copies partly outside *Drop them*. OK. Delete the
   luminaire you placed by hand.

Check: the status bar reports the luminaires placed, those over the void left out and those
reaching into it dropped; `array.planar_members` lists them by cell. The copies hang under the
ceiling (a ceiling plan or 3D view shows them).

5. **Fits (optional).** The 2.4 m pitch leaves 0.6 m over across the columns and 1.8 m across
   the rows: the suggestions banner under the views shows two fit warnings. Review one to adjust
   that axis's pitch or centre it; Undo puts it back.
6. **A skylight.** Select the array; in Properties type *2,1* in **Left Out** (the second
   column of the first row, numbered from 1 from the south-west corner): that cell is left out,
   23 luminaires. The others keep their GlobalIds, which come from their cells. Clearing the row
   brings the cell back.
7. **It follows the ceiling.** Move the ceiling, or edit its boundary: the luminaires follow.
   Select the array and use Modify | Planar Arrays › **Edit Planar Array** to change the spacing,
   stagger or what partial copies do.
