-- SPDX-License-Identifier: MIT
-- Copyright (C) 2026 Riviera contributors

-- A sample atrium smoke provider (survey §6.3): the NFPA 92B (1991) steady axisymmetric
-- plume, written as an example of the provider interface — the same correlations the
-- built-in check uses, so the two agree. It is not a complete smoke design: it ignores
-- balcony spill plumes, stratification, wind and the current NFPA 92 edition's methods.
--
-- `smoke(input)` gets the distilled atrium (storeys open, height, void area, highest
-- walkway, design fire, clearance, ambient temperature and the configured coefficients)
-- and returns { smoke = {...}, findings = {...} } in the atrium report's shapes.
--
-- NFPA 92B (1991): Qc = convective fraction × Q; flame height zl = k·Qc^e; mass flow at
-- the interface above the flame 0.071·Qc^(1/3)·z^(5/3) + 0.0018·Qc, below it
-- 0.032·Qc^0.6·z; plume temperature from cp; density 353/(T+273.15); exhaust m/ρ;
-- fill-time correlation valid for A/H² in [0.9, 14] and z/H in [0.2, 1).

local function fmt(n, digits) return string.format("%." .. digits .. "f", n) end

return {
  title = "NFPA 92B atrium smoke (sample)",

  description = "A sample atrium smoke provider: the NFPA 92B (1991) steady axisymmetric plume "
    .. "for a design fire, with the layer held above the highest walkway and the fill time.",

  capability = "atrium_smoke",
  codes = { "nfpa92b_1991" },
  version = "1991.1",

  run = function()
    riviera.ui.message("This plugin is an atrium smoke provider: use atrium.check with smoke_by.")
  end,

  smoke = function(input)
    local k = input.coefficients
    local fire = input.fire_kw
    local qc = input.convective_fraction * fire
    local clear = math.max(input.walkway_height + input.clearance, 1.0)
    local zl = k.flame_height_k * qc ^ k.flame_height_exp
    local m
    if clear > zl then
      m = k.mass_above_k * qc ^ k.mass_above_exp * clear ^ (5.0 / 3.0) + k.mass_above_lin * qc
    else
      m = k.mass_below_k * qc ^ k.mass_below_exp * clear
    end
    local tp = input.ambient_c + qc / (m * k.cp)
    local rho = k.rho_k / (tp + 273.15)
    local exhaust = m / rho
    local ah2 = input.area / math.max(input.height * input.height, 1e-9)
    local zh = clear / math.max(input.height, 1e-9)
    local fill_time = nil
    if ah2 >= k.fill_ah2_min and ah2 <= k.fill_ah2_max and zh >= k.fill_zh_min and zh < k.fill_zh_max then
      fill_time = ah2 * input.height ^ (4.0 / 3.0) / fire ^ (1.0 / 3.0) * math.exp((k.fill_exp_k - zh) / k.fill_exp_div)
    end

    local findings = {}
    local function find(rule, severity, message)
      findings[#findings + 1] = { rule = rule, severity = severity, message = message }
    end
    if clear >= input.height - 1e-6 then
      find("IBC 909 / NFPA 92", "error", string.format(
        "the smoke layer cannot be held %s m above the highest walkway (%s m up) under a roof %s m up: raise the roof or keep the top floor out of the smoke zone",
        fmt(input.clearance, 2), fmt(input.walkway_height, 1), fmt(input.height, 1)))
    elseif input.height - clear < k.layer_depth_share * input.height - 1e-6 then
      find("NFPA 92B", "note", string.format(
        "the smoke layer is %s m deep, under 20 %% of the %s m height: the 6 ft clearance and the layer depth conflict; use the alternative-methods route",
        fmt(input.height - clear, 1), fmt(input.height, 1)))
    end
    find("NFPA 92", "note", string.format(
      "a %s MW fire's plume carries %s kg/s at %s m; exhaust about %s m³/s at %s °C to hold the layer there (a steady axisymmetric plume, NFPA 92B 1991: check the current edition)",
      fmt(fire / 1000.0, 0), fmt(m, 0), fmt(clear, 1), fmt(exhaust, 0), fmt(tp, 0)))

    return {
      smoke = {
        fire = fire,
        convective = qc,
        clear_height = clear,
        flame_height = zl,
        mass_flow = m,
        plume_temperature = tp,
        exhaust = exhaust,
        fill_time = fill_time,
      },
      findings = findings,
    }
  end,
}
