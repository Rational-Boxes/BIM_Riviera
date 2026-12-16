-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Riviera contributors

-- title: Changing the fire code basis
-- description: A timber-framed workshop in Germany, sprinklered to EN 12845 (the code offered first for its location). A project fire code pack kept with the model tightens the wall distance for combustible walls; switching to it flags the grid against the new clause, and laying it out again fixes it. The model then moves to Japan's Fire Service Act rules, whose radius model confirms the same heads, which keep their identity.
--
-- Riviera sample model (test-data/samples): the fire code basis as a model setting
-- (PARAMETRIC_MEP.md §3.1, MEP-PIPE-012). `fire_code.import_pack` keeps a project pack
-- (en12845_combustible_walls.json, beside this script) with the model: a layer on the shipped
-- EN 12845 pack. Changing the basis never moves heads by itself: grids are re-checked, findings
-- name the clause, and the heads move when you lay them out again. Values are from authorities'
-- restatements and secondary sources (research note 24): each limit says how sure it is.

local l1 = riviera.level.list()[1].id
riviera.view.create_plan{ level_ids = { l1 } }
riviera.view.create_plan{ kind = "ceiling_plan", level_ids = { l1 } }
riviera.view.create_3d{}

local function edge(a, b)
  return { line = { start = a, ["end"] = b } }
end
local function ring(x0, y0, x1, y1)
  return { edge({ x0, y0 }, { x1, y0 }), edge({ x1, y0 }, { x1, y1 }), edge({ x1, y1 }, { x0, y1 }), edge({ x0, y1 }, { x0, y0 }) }
end

-- The workshop: 16 × 10 m inside timber-framed walls, a ceiling at 3.0 m.
local c = { { -0.1, -0.1 }, { 16.1, -0.1 }, { 16.1, 10.1 }, { -0.1, 10.1 } }
for i = 1, 4 do
  riviera.wall.create{ curve = edge(c[i], c[i % 4 + 1]), base_level = l1, top_constraint = { unconnected = 4.0 } }
end
riviera.floor.create{ loops = { ring(-0.1, -0.1, 16.1, 10.1) }, level_id = l1 }
riviera.room.place{ level_id = l1, point = { 8, 5 }, name = "Workshop" }
local ceiling = riviera.ceiling.create{ loops = { ring(0, 0, 16, 10) }, level_id = l1, offset = 3.0 }

-- The model follows DIN 18065 (Germany), so EN 12845 is offered first for its fire code.
riviera.code.set{ code = "din_18065" }
local offered = {}
for _, p in ipairs(riviera.fire_code.packs{}) do
  if p.suggested then offered[#offered + 1] = p.title end
end
print("Offered for this location: " .. table.concat(offered, "; "))
riviera.fire_code.set_basis{ pack = "en12845", default_hazard = "oh1" }

local t = riviera.mep_type.load_starters{ names = { "Pendent Sprinkler" } }
local head = t["Pendent Sprinkler"]
riviera.sprinkler_type.set{ type_id = head, k_factor = 80.0, activation_temperature = 68.0, response = "quick", activation = "bulb" }

-- The heads as they are (a grid keeps its heads when the code changes, until laid out again).
local function report(name, r)
  local k = r.check
  print(string.format("%s: %d heads at %.2f × %.2f m (%s, %s); %s", name, k.heads, k.spacing[1], k.spacing[2],
    k.limits.standard, k.limits.hazard_name, k.confirmed and "confirmed" or (#k.violations .. " violation(s)")))
end
local function check(grid)
  return { check = riviera.sprinkler.grid_check{ grid_id = grid } }
end

-- EN 12845 Ordinary Hazard Group 1: 4.0 m spacing, 2.0 m from a wall, 12 m² a head. 4 × 3
-- would be 13.3 m² a head, so a fifth column: 5 × 3 at 3.2 × 3.33 m.
local grid = riviera.sprinkler.grid{ head_type = head, region = { host = ceiling }, level = l1, name = "Workshop sprinklers" }
report("EN 12845", grid)
local first = riviera.sprinkler.grids{}[1].heads[1][1]

-- The walls are combustible: EN 12845 Cl 12.4.1 keeps heads within 1.5 m of them. The project
-- pack (kept with the model, a layer on EN 12845) says so; as the basis, it flags the grid.
riviera.fire_code.import_pack{ path = riviera.script_dir .. "/en12845_combustible_walls.json" }
riviera.fire_code.set_basis{ pack = "en12845_combustible_walls", default_hazard = "oh1" }
report("Combustible walls, before", check(grid.grid_id))
for _, s in ipairs(riviera.suggestions.list{}) do
  print("  " .. s.severity .. ": " .. s.title)
end
-- Laid out again (Review › Lay out to the code): 3.0 m spacing, 1.5 m from a wall; 6 × 4.
for _, s in ipairs(riviera.suggestions.list{}) do
  if s.id:find("^sprinkler.grid:") and s.id:find(":coverage") then
    print("  " .. riviera.suggestions.apply{ id = s.id, remedy = "relayout" }.done)
    break
  end
end
report("Combustible walls", check(grid.grid_id))

-- The same design checked to Japan's Fire Service Act rules (another building, another
-- country): every point within 2.1 m of a head in an "other" (not fire-resistive) building.
-- The heads already meet it; the grid is only marked as laid out to another code until it is
-- laid out again, which keeps every head.
riviera.fire_code.set_basis{ pack = "jp_fsa", default_hazard = "other" }
report("Japan, before", check(grid.grid_id))
for _, s in ipairs(riviera.suggestions.list{}) do
  print("  " .. s.severity .. ": " .. s.title)
  if s.id:find(":basis$") then
    print("  " .. riviera.suggestions.apply{ id = s.id, remedy = "relayout" }.done)
  end
end
report("Japan", check(grid.grid_id))
print("The first head is still element " .. first .. ": " .. tostring(riviera.sprinkler.grids{}[1].heads[1][1] == first))
