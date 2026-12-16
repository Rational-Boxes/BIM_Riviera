# Office sprinkler grids: building it by hand

How to build `office_sprinkler_grid.ifc` in the window. Each step names the UI path; the script
`office_sprinkler_grid.lua` is the reference.

Start with **File › New**, and open a Level 1 plan (View › Floor Plan).

1. **The rooms.** Architecture › **Wall** (3600 high): a rectangle 18.2 × 12.2 m, from
   (−0.1, −0.1) to (18.1, 12.1), and a partition from (11.1, −0.1) to (11.1, 12.1).
   Architecture › **Floor** over the rectangle. Architecture › **Room**: click in the office
   (left) and in the store room (right); name them Office and Store.
2. **The ceilings.** Architecture › **Ceiling**, offset 2700: a rectangle from (0, 0) to
   (11, 12) over the office, and another from (11.2, 0) to (18, 12) over the store (Coordinates
   (XY) types the corners).
3. **The fire code.** Systems › Fire Protection › **Fire Code Basis**. The codes for the model's
   location (a US model: NFPA 13, 13R, 13D) are listed first. Choose *NFPA 13*, then edition
   *2025* and default hazard class *Light Hazard*. There is no default: Sprinkler Grid asks for
   a basis if none is chosen.
4. **The store's class.** Select the Store room; Systems › Fire Protection › **Hazard Class**:
   *Ordinary Hazard Group 2*.
5. **The office grid.** Select the office ceiling (a ceiling plan shows it); Systems › Fire
   Protection › **Sprinkler Grid** (SG). Head type *Pendent Sprinkler* (loaded if the model has
   none), hazard class *From the room or space*, spacings blank (the code's), angle 0. OK: 3 × 3
   heads at 3.67 × 4.0 m, confirmed against NFPA 13 Light Hazard (status bar).
6. **The store grid.** The same on the store's ceiling: 2 × 4 heads at 3.4 × 3.0 m. At 4.6 m
   spacing 2 × 3 heads would each cover 13.6 m², over the 12.1 m² Ordinary Hazard limit, so a
   fourth row is added.

Check: select a head and use Modify | Sprinkler Grids › **Check Grid**: it states the limits
with their clause, source and how sure they are, and confirms the grid.

7. **A spacing that breaks the code (optional).** Select a store head; Modify | Sprinkler Grids
   › **Edit Grid**: spacing along 3400, across 4000. The suggestions banner shows a code
   violation (13.6 m² a head, over 12.1 m²) quoting NFPA 13 Table 10.2.4.2.1(b). Review it and
   choose *Lay out to the code*: back to 2 × 4, each remaining cell keeping its head.
8. **It follows the ceiling.** Edit a ceiling's boundary: its grid is laid out again, keeping
   the heads whose cells remain. **Empty Cells** leaves selected heads' cells empty (the check
   reports any gap); **Release Grid** turns the heads into ordinary heads.
