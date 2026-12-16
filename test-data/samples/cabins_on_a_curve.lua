-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Riviera contributors

-- title: Cabins along a curved path
-- description: A cabin drawn once, made a unit type, and repeated along a curved path (an arc) with every other copy mirrored; one copy's handing is set by hand, and the array reports how the path divides into bays. Accepting the fit suggestion re-spaces the cabins, each keeping its identity and its own handing.
--
-- Riviera sample model (test-data/samples): the shared duplication engine (DUPLICATION_ENGINE.md
-- §1–§2) under modular units (ARC-GRP-004). The cabin (four walls, a door near one end of its
-- front wall, and its room) is made the unit type "Cabin" with a 4 m × 5 m bay. `unit.array`
-- follows a drawn arc through three points rather than a straight corridor line, the cabins on
-- its outside, 4.5 m apart so neighbours on the curve stay clear of each other. Every other
-- copy is mirrored by its slot along the path, so the doors pair up; `unit.set_handing` then
-- forces the fourth cabin (number 104) unmirrored, leaving the others as they are. The placement's `fits`
-- say how the path's length divides into bays, with fit suggestions for what is left over;
-- accepting one re-spaces the cabins, which keep their GlobalIds and overrides (§3).

local level = riviera.level.list()[1].id
riviera.view.create_plan{ level_ids = { level } }

local function wall(a, b)
  return riviera.wall.create{ curve = { line = { start = a, ["end"] = b } }, base_level = level, top_constraint = { unconnected = 3.0 } }
end

-- The cabin, drawn off to the side at x = 100: its front wall on the path side (y = 0), 4 m
-- wide and 5 m deep, the door 0.8 m from its left end.
local x0 = 100
local front = wall({ x0, 0 }, { x0 + 4, 0 })
local back = wall({ x0, 5 }, { x0 + 4, 5 })
local left = wall({ x0, 0 }, { x0, 5 })
local right = wall({ x0 + 4, 0 }, { x0 + 4, 5 })
local door = riviera.door.place{ host_wall_id = front, point_along = 0.8 }
local room = riviera.room.place{ level_id = level, point = { x0 + 2, 2.5 } }
riviera.unit.create_type{ element_ids = { front, back, left, right, door, room }, name = "Cabin", origin = { x0, 0 }, width = 4.0, depth = 5.0 }

-- Along an arc from (0, 0) through (20, 10) to (40, 0): the cabins on its left, the outside of
-- the curve, 1.5 m off the path, from 0.5 m along it every 4.5 m.
local a = riviera.unit.array{
  unit_type = "Cabin", levels = { level }, sides = "left", corridor = 3.0, start = 0.5, pitch = 4.5,
  follow = { points = { { 0, 0 }, { 20, 10 }, { 40, 0 } }, shape = "arc" },
  name = "Cabins",
}
print(string.format("%d cabins", a.copies))
for _, f in ipairs(a.fits) do
  print(string.format("%.2f–%.2f m: %d whole bays, %.2f m left over%s", f.from, f.to, f.fit.whole, f.fit.remainder, f.fit.even and "" or " (fit suggested)"))
end

-- The fourth cabin (number 104: slot 3, mirrored by parity) set unmirrored by hand.
for _, c in ipairs(riviera.unit.list{ array_id = a.array_id }) do
  if c.number == "104" then
    riviera.unit.set_handing{ element_id = c.copy, mirrored = false }
  end
end

-- The fit accepted (Review on the banner, *Adjust the pitch*): the cabins move to the new
-- pitch but stay the same cabins (the same elements, so the same GlobalIds in IFC), and 104
-- keeps its handing.
local before = {}
for _, c in ipairs(riviera.unit.list{ array_id = a.array_id }) do
  before[c.number] = c.copy
end
for _, s in ipairs(riviera.suggestions.list{}) do
  if s.id:find("^unit.fit:") then
    for _, r in ipairs(s.remedies) do
      if r.id:find("^pitch:") then
        print(riviera.suggestions.apply{ id = s.id, remedy = r.id }.done)
        break
      end
    end
  end
end
local kept = 0
for _, c in ipairs(riviera.unit.list{ array_id = a.array_id }) do
  if before[c.number] == c.copy then kept = kept + 1 end
  if c.number == "104" then print("Cabin 104 mirrored: " .. tostring(c.mirrored)) end
end
print(string.format("%d of %d cabins kept their identity", kept, #riviera.unit.list{ array_id = a.array_id }))
