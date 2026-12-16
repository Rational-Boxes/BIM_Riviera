-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Riviera contributors

-- title: Office lighting grid
-- description: An open-plan office's suspended ceiling with a stair void, lit by a planar array of ceiling luminaires: columns and rows every 2.4 m, 1.2 m in from the walls, centred; the luminaires over the void left out, those reaching into it dropped. A cell under a skylight is left out by hand, the other luminaires kept. The array follows the ceiling.
--
-- Riviera sample model (test-data/samples): a planar array (DUPLICATION_ENGINE.md §4,
-- `array.planar`) of ceiling luminaires hung under a ceiling with a hole. Each axis has its own
-- distribution, justification and edge inset; cells over the stair void are left out and copies
-- partly over it dropped by the array's partial-cell policy. The 2.4 m pitch leaves space over
-- on both axes, so the suggestions banner offers fits (adjust the pitch, centre).

local l1 = riviera.level.list()[1].id
riviera.view.create_plan{ level_ids = { l1 } }
riviera.view.create_plan{ kind = "ceiling_plan", level_ids = { l1 } }
riviera.view.create_3d{}

local function wall(a, b)
  return riviera.wall.create{ curve = { line = { start = a, ["end"] = b } }, base_level = l1, top_constraint = { unconnected = 3.6 } }
end
local function edge(a, b)
  return { line = { start = a, ["end"] = b } }
end
local function ring(x0, y0, x1, y1)
  return { edge({ x0, y0 }, { x1, y0 }), edge({ x1, y0 }, { x1, y1 }), edge({ x1, y1 }, { x0, y1 }), edge({ x0, y1 }, { x0, y0 }) }
end

-- The office: 18 × 12 m inside its walls.
local c = { { -0.1, -0.1 }, { 18.1, -0.1 }, { 18.1, 12.1 }, { -0.1, 12.1 } }
for i = 1, 4 do
  wall(c[i], c[i % 4 + 1])
end
riviera.floor.create{ loops = { ring(-0.1, -0.1, 18.1, 12.1) }, level_id = l1 }

-- The suspended ceiling at 2.7 m, with the stair void (11.5–14.5 m by 4–9 m) as a hole.
local ceiling = riviera.ceiling.create{ loops = { ring(0, 0, 18, 12), ring(11.5, 4, 14.5, 9) }, level_id = l1, offset = 2.7 }

-- The luminaires: every 2.4 m each way, 1.2 m in from the walls, centred; partial copies
-- dropped.
local t = riviera.mep_type.load_starters{ names = { "Ceiling Luminaire" } }
local axis = { mode = "fixed", value = 2.4, justify = "centre", inset_start = 1.2, inset_end = 1.2 }
local grid = riviera.array.planar{ source = { type_id = t["Ceiling Luminaire"] }, region = { host = ceiling }, level = l1, u = axis, v = axis, partial = "drop", name = "Office lighting" }
local l = grid.layout
print(string.format("%d luminaires: %d columns × %d rows; %d over the void left out, %d reaching into it dropped",
  l.placed, l.columns, l.rows, l.outside, l.dropped))
for _, s in ipairs(riviera.suggestions.list{}) do
  print("  " .. s.severity .. ": " .. s.title)
end

-- A skylight over the second column of the first row: that cell left out (Empty Cells). Each
-- copy's GlobalId comes from its cell, so the other luminaires keep theirs.
local l2 = riviera.array.set_planar{ array_id = grid.array_id, excluded = { { 1, 0 } } }.layout
print(string.format("Skylight: %d luminaires, %d left out by hand", l2.placed, l2.excluded))
