# Cabins along a curved path: building it by hand

How to build `cabins_on_a_curve.ifc` in the window. Each step names the UI path; **[gap]** marks
a step the window cannot do yet ([gaps](#gaps)). The script `cabins_on_a_curve.lua` is the
reference.

Start with **File › New**, and open a Level 1 plan (View › Floor Plan).

1. **The cabin.** Off to the side at x = 100 m, draw four walls with Architecture › **Wall**
   (3000 high): the front from (100, 0) to (104, 0), the back from (100, 5) to (104, 5), and the
   sides from (100, 0) to (100, 5) and from (104, 0) to (104, 5).
2. **Its door.** Architecture › **Door**: in the front wall, 0.8 m from its left end.
3. **Its room.** Architecture › Room & Area › **Room**: click inside the cabin.
4. **The unit type.** Select the walls, the door and the room, then Architecture › Model ›
   **Create Unit Type**: name it *Cabin*, click its bay corner at (100, 0), and enter width 4 m
   and depth 5 m.
5. **Along the arc.** **[gap]** Architecture › Model › **Unit Array** clicks a straight corridor
   line; following a drawn arc is in the command only (`unit.array` with `follow` = the points
   (0, 0), (20, 10), (40, 0) and `shape` arc). The rest of its options: levels Level 1, sides
   *Left of the line*, corridor 3 m, first bay at 0.5 m, pitch 4.5 m, handing on.
6. **One cabin's handing.** Select cabin 104 (any part of it), then Modify | Model Groups ›
   **Unit Handing** › *Not mirrored*. The other cabins keep their handing.

Check: `unit.list` lists the cabins along the outside of the arc, every other one mirrored
except 104. The arc's 46.4 m does not divide into 4.5 m bays: the suggestions banner under the
views shows a fit warning, *Cabins: 1.360 m left over*.

7. **Accept the fit.** Click **Review** on the banner: the cabins are selected and the remedies
   listed (adjust the pitch to 4.650 m, limit to 9, or centre the bays). Choose *Adjust the
   pitch to 4.650 m* and OK; the banner clears. The cabins move along the arc but stay the same
   cabins: each keeps its elements (and so its GlobalIds in IFC), and 104 keeps the handing you
   gave it.

## Gaps

- The Unit Array tool clicks a straight line only. Following a drawn polyline, arc or spline, a
  wall or grid line, or a host's edges needs the command (`follow`).
