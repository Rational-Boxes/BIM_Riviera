-- SPDX-License-Identifier: GPL-3.0-or-later
-- Copyright (C) 2026 Riviera contributors

-- title: Office sprinkler grids
-- description: An office and a store room under suspended ceilings, sprinklered to NFPA 13: the model's fire code basis set first (there is no default), the store room given its own hazard class, and each ceiling filled with pendent heads spaced by the code and confirmed against it. A fixed spacing that breaks the store's area limit is flagged with its clause and laid out to the code again.
--
-- Riviera sample model (test-data/samples): sprinkler grids (PARAMETRIC_MEP.md §3,
-- `sprinkler.grid`) on the fire code basis (§3.1, `fire_code.set_basis`). NFPA 13's Light
-- Hazard (offices) allows 4.6 m spacing and 20.9 m² a head; Ordinary Hazard Group 2 (the store)
-- 12.1 m². Each axis gets the fewest heads, evenly spaced with half a space at each wall; heads
-- are added along the wider spacing until the area per head is met. The heads hang from the
-- ceilings, keep their identity by cell, and the grids follow the ceilings. Values are from
-- authorities' restatements and secondary sources (research note 24): each limit says how sure
-- it is.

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

-- The floor: 18 × 12 m inside its walls; the office (x 0–11 m) and, past a partition, the
-- store room (x 11.2–18 m).
local c = { { -0.1, -0.1 }, { 18.1, -0.1 }, { 18.1, 12.1 }, { -0.1, 12.1 } }
for i = 1, 4 do
  wall(c[i], c[i % 4 + 1])
end
wall({ 11.1, -0.1 }, { 11.1, 12.1 })
riviera.floor.create{ loops = { ring(-0.1, -0.1, 18.1, 12.1) }, level_id = l1 }
local office = riviera.room.place{ level_id = l1, point = { 5, 6 }, name = "Office" }
local store = riviera.room.place{ level_id = l1, point = { 14.5, 6 }, name = "Store" }

-- Suspended ceilings at 2.7 m.
local office_ceiling = riviera.ceiling.create{ loops = { ring(0, 0, 11, 12) }, level_id = l1, offset = 2.7 }
local store_ceiling = riviera.ceiling.create{ loops = { ring(11.2, 0, 18, 12) }, level_id = l1, offset = 2.7 }

-- The code basis: NFPA 13 (offered first for a US model), its newest edition, Light Hazard
-- unless a room says otherwise. The store room is Ordinary Hazard Group 2.
riviera.fire_code.set_basis{ pack = "nfpa13", default_hazard = "lh" }
riviera.fire_code.set_hazard{ space_ids = { store }, hazard = "oh2" }

-- Quick-response pendent heads, K 80, 68 °C.
local t = riviera.mep_type.load_starters{ names = { "Pendent Sprinkler" } }
local head = t["Pendent Sprinkler"]
riviera.sprinkler_type.set{ type_id = head, k_factor = 80.0, activation_temperature = 68.0, response = "quick", activation = "bulb" }

local function report(name, r)
  local l = r.layout
  print(string.format("%s: %d heads, %d × %d at %.2f × %.2f m (%s, %s); %s", name, l.placed, l.columns, l.rows,
    l.pitch[1], l.pitch[2], r.check.limits.standard, r.check.limits.hazard_name,
    r.check.confirmed and "confirmed" or (#r.check.violations .. " violation(s)")))
end

-- The office: 11 × 12 m takes 3 × 3 heads (3.67 × 4.0 m, 14.7 m² each).
local og = riviera.sprinkler.grid{ head_type = head, region = { host = office_ceiling }, level = l1, name = "Office sprinklers" }
report("Office", og)
-- The store: 6.8 × 12 m takes 2 × 3 at 4.6 m spacing, but 13.6 m² a head is over 12.1 m², so a
-- fourth row: 2 × 4 (3.4 × 3.0 m).
local sg = riviera.sprinkler.grid{ head_type = head, region = { host = store_ceiling }, level = l1, name = "Store sprinklers" }
report("Store", sg)

-- Lining the store's rows up with the office's (4.0 m) breaks its area limit: flagged with the
-- clause, and laid out to the code again from the suggestions banner.
local bad = riviera.sprinkler.set_grid{ grid_id = sg.grid_id, pitch = { 3.4, 4.0 } }
report("Store at 3.4 × 4.0 m", bad)
for _, s in ipairs(riviera.suggestions.list{}) do
  print("  " .. s.severity .. ": " .. s.title)
  if s.id:find("max_area") then
    print("    " .. riviera.suggestions.apply{ id = s.id, remedy = "relayout" }.done)
  end
end
report("Store", { layout = riviera.sprinkler.grid_check{ grid_id = sg.grid_id }.layout, check = riviera.sprinkler.grid_check{ grid_id = sg.grid_id } })
