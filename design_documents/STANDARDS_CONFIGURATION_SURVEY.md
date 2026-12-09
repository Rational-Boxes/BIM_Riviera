# Construction-Code Standards in Configuration — Survey

**Status:** Survey, 2026-12-08. No code changed; this inventories where code
standards live today and sets out the migration to a configuration/scripting
layer.
**Branch surveyed:** `refactor/split-god-modules-2026-12-07` (6171e75).

## 1. The governing principle (owner requirements)

1. **Specific rules must not be hard-compiled.** A dimension, capacity,
   threshold, per-jurisdiction table or clause figure that a building code
   dictates is not program logic; it is data a human must be able to refine
   and correct.
2. **Simple text tables are already good** where they exist. Flat rows belong
   in text tables (JSON packs/data files), validated, with per-row provenance.
3. **Or the rule constants in Lua tables, where appropriate** — where the
   constants are inseparable from formula or selection logic, a Lua module
   returning a constants table is the right home.
4. **The goal is human refinement and correction without recompiling.**
   Editing a shipped value must take effect without a `cargo build`. That
   makes *runtime loading* of shipped text as important as the text itself
   (§4).

Everything else — the machinery that *applies* rules (pack schemas and
validators, geometry generation, solvers, the command/transaction system) —
correctly stays compiled Rust. Unit definitions (`IN = 0.0254`) and numeric
tolerances are engine constants, not code rules, and also stay.

### Classification used throughout

| Class | Meaning | Action |
|---|---|---|
| **[B] Good** | Already in external text: JSON packs, JSON data files, or project `rxd:*` values settable by command | Keep the medium; fix loading (§4) where shipped copies need a rebuild |
| **[A→JSON]** | Specific values compiled as Rust literals/match arms, but tabular | Move to a JSON pack/data file, following the existing pack pattern |
| **[A→Lua]** | Specific values compiled in Rust and inseparable from formula/selection logic | Move to a runtime-loaded Lua constants/provider module |
| **[C] Stays** | Generic interpreter, validator, geometry, solver, transaction machinery | No action (its coefficients may still move per above) |

## 2. Headline findings

1. **The pack pattern already exists and works per-project.** Three pack
   families ship as JSON text (`schemas/bath`, `schemas/vt`, `schemas/rules`),
   schema-validated, each rule carrying clause/source/confidence, replaceable
   per-project by id (`rxd:*_rule_packs`, `*.add_rule_pack`), selected by the
   model (`rxd:*_rules`), and tested against `SOURCE_REGISTER.md`. A project
   can correct any of these values today without recompiling.
2. **But every shipped copy is `include_str!`-embedded** (29 packs, plus all
   `data/*.json`), so correcting a *shipped* value still needs a rebuild.
   This is the single prerequisite defect (§4).
3. **A large tail of specific rules is still Rust literals** — whole modules
   (inclined elevators, lift lobbies, fare gates, APM/funiculars/ropeways),
   fallback literals inside otherwise pack-driven sizing (`elevators.rs`,
   `escalators.rs`), selection maps (`automatic()` in three modules), and
   catalogues/templates (401 catalogue items across two files).
4. **Lua can hold constants today** (a module returning pure data round-trips
   through `riviera_lua::run`/`call`), and the connection-check provider is a
   working template for rule *logic* in Lua. But Lua has no Store/geometry
   access, no project storage, and per-run fresh state — so Lua's correct
   scope is narrow (§6): constants authored in Lua, materialised once into
   validated data, plus the two places where the rule *is* a formula.
5. **Corrupt stored packs fail silently.** `project_packs()` reads stored
   JSON with `.ok().unwrap_or_default()` (`rules.rs:463`, likewise
   `bath_rules.rs`, `modular_units.rs:70`, `color_schemes.rs:107`): a
   hand-corrupted `rxd:*_rule_packs` makes packs vanish with no error. For a
   human-edited layer this must become a loud, coded error.

## 3. What is already good [B] — keep, fix loading

| Family | Shipped text | Rules | Runtime surface today |
|---|---|---|---|
| Bath (`schemas/bath/packs/`, `bath_rules.rs:44-53`) | 8 packs, 1,520 lines | 52 rule blocks (`us_plumbing` 23, `ada_2010` 11, `england_adm` 6, …) | `bath.rule_packs/set_rule_packs/add_rule_pack/remove_rule_pack` → `rxd:bath_rule_packs`, `rxd:bath_rules`; selection falls back to `automatic()` (§5.2) |
| Vertical transport (`schemas/vt/packs/`, `elevators.rs:45-55`) | 9 packs, 1,917 lines | 32 rule objects; row data far larger (35 car-area rows, 26 catalogue cars, …) | `vt.*_rule_pack(s)` → `rxd:vt_rule_packs`/`rxd:vt_rules`; includes `practice_us`/`practice_en` sizing catalogues (byte-identical except `sizing` block) |
| Shared interiors/pools (`schemas/rules/packs/`, `rules.rs:42-55`) | 12 packs, 2,613 lines | 131 blocks; pool domain = 94 pool rules | `rules.*` routed by `format` to all three families → `rxd:rule_packs`, `rxd:rule_choice` |

Validation today: JSON-Schema on `parse()` plus a few semantic range checks
(`bath_rules.rs:347-382`, `rules.rs:430-445`, `elevators.rs:532-557`); add-path
errors report the first schema problems with instance paths
(`*.pack_schema`). Findings carry pack id, rule id, source and confidence —
the model to copy for every new pack.

Adjacent [B] data with the same embedding defect: `data/sections/*.json`
(14 catalogues, 325 sections; generated into the binary by
`crates/riviera-core/build.rs`), `data/materials.json` (35),
`data/load_templates.json`, `data/rebar/{bar_sizes,shapes_bs8666,fabric}.json`,
`data/steel/weld_types.json`. Their parsers fail differently on bad text —
silent empty (`loads.rs:109`, `materials_library.rs:47`), silent per-file
drop (`steel_sections.rs:47`), or panic (rebar/weld `.expect("…parses")`) —
none of which is acceptable for a human-edited layer.

## 4. Prerequisite: runtime loading of shipped text (no-recompile refinement)

Today, editing `schemas/bath/packs/ada_2010.json` on disk changes nothing in
a built binary. The fix is a small search-path layer, for which the codebase
already has the pattern:

- `library::bundled_root()` (`crates/riviera-core/src/library.rs:334-353`):
  `$RIVIERA_LIBRARIES` → `<exe>/libraries` → `<exe>/../share/riviera/libraries`
  → macOS `../Resources/libraries` → source-tree fallback; manifests there are
  read, parsed and version-checked from disk at runtime. The Flatpak manifest
  already installs runtime text to `/app/share/riviera/…`
  (`packaging/flatpak/io.github.rational_boxes.Riviera.yml:217-225`).
- Lua plugins already shadow by name at runtime: `discover()`
  (`riviera-lua/src/lib.rs:564-597`) replaces a builtin with a same-name
  folder/file plugin from `$RIVIERA_PLUGINS` or the user library
  (`plugin_dirs()`, `lib.rs:615-621`), re-evaluated on every call so edits
  apply with no restart.

**Proposed precedence for every shipped text table** (packs and data files):

```
project rxd:* (stored in the model, travels with it)
  > user configuration (~/.config/riviera/rules/…, RIVIERA_RULES)
  > installed share dir (<exe>/../share/riviera/rules/…, bundled_root pattern)
  > embedded include_str! fallback (development builds, no install)
```

Requirements that come with it:

- **Loud errors.** A malformed runtime file or corrupt project pack is a
  coded error naming the file/rule (`<domain>.pack_schema` style), never a
  silent empty/default (§2.5). Embedded reconciliation: keep validation at
  load, not only at `add_pack`.
- **Packaging.** Install `schemas/*/packs`, schemas, `data/*.json` (and later
  Lua rule modules) under the share dir in Flatpak/Windows/macOS packaging,
  beside the samples/libraries already installed.
- **Cache keyed by content.** Parse once per (path, SHA-256) like the current
  `OnceLock` shipped-pack caches (`rules.rs:448-451`); a human edit is picked
  up on next load/project open without restart where the surface allows.

With this layer, §3's families become fully correctable without recompiling,
and every [A→JSON] item below inherits the property by joining the pattern.

## 5. Category A — specific rules still compiled in Rust

### 5.1→JSON: whole domains with no pack at all (all literals)

| Domain (file) | Hard-compiled specifics | Proposed home |
|---|---|---|
| Inclined elevators (`inclined_elevators.rs:31-44,74-87,122-132,272-275,444`) | Max angle 70° (A17.1 §5.1), landing/headroom, 8-row car-size table, 4 drive limits, wall heights, validation ranges; accessible check "ADA by analogy", not from any pack | New block in vt pack format (or `inclined` pack) |
| Evacuation-elevator lobbies (`lift_lobbies.rs:20-29`) | IBC 3008.6: 0.2787 m²/person, ¼ load share, 1 wheelchair/50, 13.94 m²/person load factor, invented 3 m stair reach | vt/fire pack rows |
| Fare gates (`fare_gates.rs:27-69`; SCDF Table 2.2.3i) | Cabinet 0.3×1.6×1.0; per-kind aisle widths and capacities 25/50/80·aisle/min; 200-gate max | Station pack rows (geometry stays [C]; cabinets feed every path solve) |
| NFPA 130 egress (`egress_route.rs:54-56,345-354,394,433,464,515-517,642-726`) | Stair capacity 0.0555 p/min·mm, walk/stair speeds, 4 min/6 min limits, densities 0.65/1.39 m²pp, lift wait/door/accel defaults, capacity-thinning rules (worst unit out; escalators ≤ stairs; lifts ≤ stairs+counted) | Fire/vt pack constants + mode policy rows; Dijkstra/visibility engine stays [C] |
| Traffic egress counting (`traffic.rs:289-300,339-418`) | `EVACUATION_RATE 120`, `UNIT_FLOW 100` p/min·m; `EgressMode` IBC⇒0 / NFPA 130 &φ SCDF⇒min(working, required/2) | Pack fields per mode (targets already [B] in `traffic` block) |
| APM (`apm.rs:30-44,180-244,403`) | Separation 4.75, envelope, radii 91/46 m, grades 6%/0.5%, headway 90 s (ACRP 37) | Station pack (advisory layer) |
| Funiculars (`funiculars.rs:27-31,158-167`), ropeways (`ropeways.rs:31-43,235`) | Switch length, clearances, gauge/car/speed defaults, tower spacing/sag, RM2 clearances | Station pack |
| Atrium thresholds (`atriums.rs:378-412`) | IBC 404 notes: >2 storeys smoke control, >3 storeys 1 h/glass, 55 ft sprinklers, 200 ft travel; plus three unconditional assertions presented as findings (verified against nothing) | New `fire` pack domain, vt-style rows (clause/source/confidence/threshold); assertions must become checked-or-labelled |
| Path of travel (`path_of_travel.rs:59-63,147-149`) | Defaults (zone 0.2–2.0, 1.3 m/s, clearance 0.3) are "provisional E-35"; `HEADROOM 1.8` (IBC 1003.2) not settable at all | Settings already [B] (`rxd:route`); move defaults + headroom into the same settings surface/pack |

### 5.2→JSON: selection maps and fallback literals in pack-driven domains

- **Code→pack selection** is compiled in three places and should be one
  config table keyed by code id: `elevators::automatic`
  (`elevators.rs:594-602`, incl. the quirk that non-England codes drop
  `england_adm`), `bath_rules::automatic` (`bath_rules.rs:416-435`),
  `rules::automatic` (`rules.rs:499-524`). Per-project choice already
  overrides (`rxd:*_rules`/`rxd:rule_choice`) [B].
- **Elevator sizing fallbacks** (`elevators.rs:42,863-869,919-936,965-969,
  1141-1143,1435-1445,1510-1523`): usual-speed table by kind, door/car
  defaults 0.9/2.2/2.1, `space_below` 0.2, 75 kg/person, freight default
  class, controller/power-unit sizes (not from pack `Services`), machine-room
  placement rule. → pack `sizing` fields.
- **Escalator fallbacks** (`escalators.rs:299-365,453,543-593,824-826`):
  inclination/speed/step defaults duplicating pack maxima, reaction/power
  fallbacks, balustrade glass 0.03, slab fallback 0.3, ">6° ⇒ step limits"
  applicability. → pack fields; first-pack-wins selection (`:168-177`) made
  explicit in the pack.
- **Stairlift/panoramic fallbacks** (`stairlifts.rs:373,393`;
  `panoramic.rs:134,147,156`): head_box 1.5 (silently ≠ A18's 1.524), glass
  thickness/density/counterweight defaults duplicating pack values — drift
  risk if packs change. → read from pack, no literals.
- **Severity policy** (`elevators.rs:1774-1778`: Recommended/Advisory ⇒ Note)
  is a presentation policy; keep [C] or name it in pack metadata.

### 5.3→JSON: `codes.rs` — the model's building code itself

`codes.rs` (437 lines) is the keystone: `Code::headroom` per code/occupancy
(`:190-231`, clause strings already per-row) and `Code::structural`
(`:109-178`, per-region catalogue order, default grades, named standards
ASCE 7/AISC 360/ACI 318/NDS, EN 1990–1995, CSA S16/A23.3/O86, AS/NZS 1170/
AS 4100/AS 3600/AS 1720) are flat per-jurisdiction rows in the wrong medium.
The model's own overrides already work (`rxd:building_code` headroom [B]).
→ one `codes` pack block (JSON, runtime-loaded per §4); the `Code` enum and
selection stay [C]. This also gives the three `automatic()` maps (§5.2) their
natural home: rows keyed by the same code ids.

### 5.4→JSON: catalogues and templates (the largest [A] surface)

No schema, no per-project override, correction = source edit today:

- **`furnishings.rs:446-586`** — 113 items (Interiors 46, Gym 16, Retail 18,
  Pools 9, Foodservice 24): dimensions, connectors, foodservice payloads.
  Provenance is a description/source string, test-checked against the
  register but with no confidence field. → runtime JSON catalogue
  (schema like the packs); shape builders (`:130-445`) stay [C] keyed by
  builder name.
- **`bath_components.rs:123-623`** — 48 bath/spa components, spa loads,
  special-case props (IPX4 rail, pump 0.6, sauna heater 6 kW…). → same
  catalogue file/format.
- **`bath_layouts.rs`** — 7 templates (`:44-54`), locker constants and the
  5% accessible-bench formula (`:435-440,519`), sauna module/bench clamps,
  steam constants and TCNA layer table (`:623-626,663-669,824-831,861-883`).
  → template/defaults JSON; placement algorithms [C].
- **`bath_cores.rs:23-31,172-181,266-276`** — toilet-core compartment sizes
  branch on `pack.id == "england_adm"` (England 0.91×1.74 / 0.92×1.465 vs US
  0.915×1.525): jurisdiction data exists as packs but this table ignores
  them. → new `compartments` block in the bath pack.
- **`clearances.rs:41-54,~260-300`** — accessibility is a closed Rust enum
  (`None | Ada2010`); door-manoeuvring depths (pull 1.525+0.455, push 1.22,
  height 2.03) are literals on the hot path. → small accessibility pack
  (door block); consumed as cached data only (hot path, §7).
- **`interior_layouts.rs:109-220`** — 14 room templates as Rust closures with
  baked offsets. → template JSON; place-then-measure fitter [C].
- **`type_catalogue.rs`** — starter tables as const arrays: `STAIRS`
  (commercial 178/279/1118 IBC 1011.5.2, residential 196/254/914 IRC
  R311.7.5, monumental, generic, `:220-225`), `RAILINGS` (1067/1100/900/1219
  with the IBC 1015.4 sphere note, `:210-215`), `RAMPS`, `ROOFS`. Type
  *defaults* likewise: `StairType::default` 180/280/1000
  (`stairs.rs:55-65`), `RailingType::default` height 1.0, baluster spacing
  0.12 (`railings.rs:60-73`). Created types are user-editable elements [B];
  only the seeds/starters are compiled. → starter-types JSON (or Lua table;
  flat rows ⇒ JSON).

### 5.5→JSON: interiors rule tables outside the packs

Each below has checks/formulas that consume the values; the values are the
[A] part, the consuming engine stays [C]:

- **Foodservice** (`foodservice.rs:39-72,247-344,483-537`): duty cfm
  200/300/400/550, hood overhang/lip/canopy/fryer gaps, extinguisher 30 ft,
  floor-sink 5 ft, makeup 0.8, collar 1500 fpm. → new `foodservice` pack
  (duty table + check thresholds with provenance). Per-item payloads already
  [B] via the furnishings catalogue once it is text.
- **Retail/checkouts/SCO** (`retail.rs:30-54,133-145,275-287,394-405,509`;
  `checkouts.rs:33,54-62,134,290-312`; `sco.rs`): gondola sizes, 60/300 ft²
  factors, NFPA 13 clearances 18″/36″, high-piled 12 ft, ADA Table 227.2
  rows, 5000 ft² small-store. → pack/data rows (NFPA rows belong in the fire
  pack, §5.1); Erlang-C and layouts [C].
- **Gym** (`gym.rs:45-65,192,284-327,549-553`): 14 equipment kinds with
  heights, `margins()`, 36″ aisle, densities, check thresholds — while the
  `gym_equipment` pack's zones exist but `gym.layout` ignores them. → move
  KINDS/margins/densities into that pack; one source of truth.
- **Seating/events** (`seating.rs:63-69,219-345,370-388`): IBC occupant-load
  factors 7/5/15 ft², per-style dimensions, egress widths — including an
  internal inconsistency (standing calc uses 7 ft² where the factor table
  says 5), exactly what a reviewed text table fixes. → seating pack/data.
- **Pools (checks already [B])**: templates/defaults
  (`pools.rs:40,71-139,361-375,1365-1397`), markings constants
  (`pool_markings.rs:32-34,193-261,323-329`), treatment tables
  (`pool_treatment.rs:117,142-182,230-242`), structure factors
  (`pool_structure.rs:26-47,237-272`), plant sizes (`pool_plant.rs:33-40,
  131-200`), natatorium factors (`natatorium.rs:35-39,86-106,276-277`) → pool
  pack blocks / data file. Pool *bonding* (`pool_bonding.rs:193-196,273-337`,
  NEC/IEC tables, hardcoded `Confidence::Secondary`, no override) → new pack
  (`nec_680`/`iec_702` blocks). Regen/geometry [C] throughout.

### 5.6→JSON: structure

| Item (file:line) | Notes |
|---|---|
| Column slenderness limits 200/22/50 (`columns.rs:1051-1076`) | Per material×region rows (AISC 360 E2, ACI 318, NDS/CSA O86); λ formula [C] |
| Rebar bend diameters & hooks (`rebar.rs:137-159,190-213`) | Add columns/block to existing `bar_sizes.json` (file already cites ACI T25.3 / EN T8.1N tables); consumed on hot geometry path ⇒ cached JSON, never Lua calls |
| Cover defaults seed (`rebar.rs:323-340`) | Runtime already [B] (`rxd:rebar` CRUD validated `:464`); only the seed is compiled → JSON seed |
| Steel-fab library, bolt proportions, presize ladders (`steel_fab.rs:69-138`; `steel_detail.rs:664-678,951`; `connection_check.rs:341-355`) | Flat standard rows, currently *no* provenance ("from first principles", `steel_fab.rs:5`). Generators [C] — they run inside `bodies.rs` regen over `&Store`, unreachable from Lua (§6) |
| Connection fallback grades/strengths (`connection_check.rs:177-261`) | Needed by Rust *distillation before* the Lua provider runs ⇒ JSON (bolt-grades block; strengths from `materials.json`), not Lua-side |
| Steel automation ranges (`steel_auto.rs:74-113`) | Shear 0.15–0.92 m, end-plate 0.20–0.92 m; default rules → JSON ranges + seed into existing `rxd:connection_rules` |
| Foundation type defaults (`foundations.rs:411-700`), settings seeds (`structural.rs:372-390`, `analytical_checks.rs:1142`, `connections.rs:24`) | Runtime already [B] via validated CRUD; seeds → JSON defaults block |
| Duplicated physical fallbacks (`structural_model.rs:96`, `steel_numbering.rs:749`, `rebar_systems.rs:46`) | Shear `E/2.6`, density 7850 ×2 ⇒ add `G_MPa`/density rows to `materials.json`, delete constants |

### 5.7→JSON: MEP, energy, daylight, greenhouse

Pattern: runtime behaviour is already [B] (validated `rxd:mep_settings`,
`rxd:electrical`, `rxd:daylight`, per-enclosure/climate storage); what is
compiled is the *seed/default table*. Each becomes a JSON defaults block
seeding the same store — no consumer changes beyond the seed source.

- **MEP**: water ρ/μ table and sizing targets (`mep_sizing.rs:42-58,420,
  470-475`), mech seeds (19+19 duct sizes, roughness, slopes
  `mep_mech_settings.rs:126-128,330`, `mep_slopes.rs:38`), electrical seeds
  (voltages ±10%, IEC 61386/EMT/NEC bend radii, 3% wiring
  `mep_electrical.rs:163-230`, `mep_cables.rs:125-210`), demand factors, LLF
  0.8, sprinkler heights/bulb colours (`mep_sprinklers.rs:38-40,120-133` →
  fire pack), gutter coefficients (`mep_gutters.rs:602-640`), sump cluster
  incl. 12-row motor ladder (`sumps.rs:37-232`). Friction/psychrometric
  *equations* stay [C] (published-equation constants inseparable from the
  algorithm, like Manning/Magnus).
- **Energy/daylight/weather**: default U-values/SHGC (`energy_model.rs:62-77`),
  HVAC scalars & infiltration rows (`hvac_loads.rs:48-72`), annual-energy
  constants and mass table (`annual_energy.rs:47-57,125-180`), daylight
  coefficients (`daylight.rs:63,256,378`), weather percentiles
  (`weather.rs:205-206`). Deciding factor: these run in the compute runner
  over distilled inputs with 8,760 h loops — coefficients must cross as plain
  data in the input structs, so JSON blocks, not a Lua host in the compute
  process. EnergyPlus version strings are an external-engine contract [C].
- **Greenhouse/glazing**: form/part defaults (`enclosures.rs:82-101,
  235-248,1096-1130,1414`), glazing library ×12 and frame library ×5
  (`glazing_library.rs:82-145`, `frame_library.rs:82-100` — today only
  internal G-numbers, no per-row source), crops ×7, screens ×6, heat-loss
  factor tables (a published table method ⇒ JSON lookup),
  ventilation/CO₂/heating rows (`hothouse.rs` passim), vent/sun-control
  defaults (`vents.rs:47-75`, `sun_control.rs:229-385`). Per-enclosure
  instances already [B]; seeds/libraries → JSON with per-row provenance.

## 6. Category A→Lua — narrow, and the mechanism

### 6.1 What Lua can and cannot reach today (`crates/riviera-lua/src/lib.rs`)

- Scripts call registered commands only (`riviera.<domain>.<verb>` /
  `riviera.call`, JSON in/out, `:359-453`); safe libs only (math/string/
  table/bit; no `ffi/io/debug`, `:22-23,242-246`); **no direct Store or
  geometry access** — no regen, polygon ops, room containment, mesh bodies.
  Anything whose inputs are internal geometry is therefore not migratable to
  Lua logic today, only to Lua/JSON *constants* feeding the Rust engine.
- A module returning pure data already round-trips as JSON (`run_entry`
  returns the chunk's table when it has no `run`, `:468-475`); `call()`
  (`:339-348`) can invoke a `constants` *function*. `describe()` (discovery)
  requires `run` and discards everything else (`:511-531`); `Plugin` has no
  version field (`:482-497`). Conversion stringifies non-data (`:290`) —
  hence a constants contract must be pure data (numbers/strings/bools/
  arrays/objects), strictly typed on the Rust side, as provider output
  already is (`connection_check.rs:71-73`).
- **No project storage for Lua source.** `script.import` copies to the user
  library only (`scripts.rs:362-407`); nothing stores Lua in a project or
  loads it on open. JSON packs *do* travel (`rxd:*`). Interim pattern:
  evaluate a Lua constants module once, store the resulting JSON via the
  existing pack commands — logic editable in the library, data travels.
- **Cost shape:** fresh Lua state + full JSON conversion per run
  (`:357,454,257-292`). Constants must be evaluated **once** (project open /
  session), validated into typed structs, and cached keyed by
  (module id, source SHA-256) — mirroring the pack `OnceLock` caches but
  content-keyed so edits apply without restart. Per-element calls on hot
  paths (`clearances::all`, `bodies.rs` regen) are excluded; `riviera-core`
  cannot depend on Lua at all (dependency direction — the app layer already
  brokers `connection_check` this way).

### 6.2 Proposed constants-module contract (when Lua is used)

```lua
return {
  title = "…", version = "2010.1",          -- version: new Plugin field
  jurisdiction = "US", edition = "2010 ADA Standards §§…",
  constants = function() return { …pure data… } end,
  run = function() end,                      -- dummy until discovery learns the shape
}
```

Carried by a small `load_module()` variant (`run_entry` without the auto-`run`
dispatch) or `call(…, "constants", …)` today; read-only host (the
`ReadOnly` pattern in app `connection_check.rs:26-50`); Rust stamps
provenance itself (source path + SHA-256 + declared version/edition, cf.
`CheckRecord` in core `connection_check.rs:85-97`) and validates through a
pack-style `parse()`.

### 6.3 The only two places rule *logic* (not just constants) belongs in Lua

1. **Connection design — already correct.** `connection_check_sample/
   plugin.lua` branches on `input.code` (AISC 360 J2/J3 vs EN 1993-1-8
   limit states) over distilled SI input, runtime-replaceable by a same-name
   user plugin. This is the template. Note its *fallback grades/strengths*
   stay JSON (§5.6) because Rust needs them before invoking the provider.
2. **Atrium smoke method (proposed).** The NFPA 92B plume in
   `atriums.rs:391-412` (Qc fraction, flame-height/mass-flow branches,
   fill-time validity bands) is edition-specific *formula selection*, not
   lookup rows; a JSON table would leave the 1991 correlations compiled in
   Rust anyway. → new Lua provider capability analogous to
   `connection_check`, fed distilled atrium inputs, one-shot per check.
   The IBC 404 *thresholds* around it go to the fire pack (§5.1).

Everything else that looks formula-like (friction equations, plume
*arithmetic*, solvers, Erlang-C, lobby/platform arithmetic) is a generic
engine [C] whose coefficients move to JSON; writing it in Lua would leave it
unreachable (Store/geometry) or add a host to compute loops for no
refinement gain.

### 6.4 Decision matrix

| Criterion | JSON pack/data | Lua table/module |
|---|---|---|
| Flat provenanced rows (clause, edition, confidence per row) | **Yes** — schema + register test exist | Weak (strings only) |
| Schema validation / editor tooling / diff review | **Yes** (`rules.schema` publishes it) | Must be added; discovery failures are silent |
| Computed defaults, conditional selection at load | No | **Yes** |
| Constants consumed together with branching logic | Split-brain/drift risk | **Yes** (co-located, provider pattern) |
| Hot-path or compute-runner consumption | **Yes** (cached structs; serialised inputs) | Only after one-time materialisation to data |
| Travels inside the project file | **Yes** (`rxd:*`) | Not today (library-local; needs new storage + trust rule) |

**Recommended hybrid:** JSON packs remain the at-rest, hot-path format.
Where constants are computed or logic-bound, author them as a Lua module
returning pack-shaped pure data; evaluate once at load, validate via the
existing `parse()` path, persist via existing pack storage.

## 7. Stays compiled [C] — explicitly not migration targets

- Pack schema structs, `parse()` validators, `available()`/`active()`
  resolution machinery (the *selection data* moves, §5.2; the mechanism
  stays), severity presentation policy.
- All geometry generation and regen: `pools::regenerate`, layouts,
  steel-fab/custom-connection parts, stair following, barrier flood-fill,
  arrangement/planar ops — they operate on `&Store` inside transactions.
- Solvers and published-equation engines: frame/structural checks graph
  walks, Colebrook/Haaland friction, Manning/orifice, Magnus
  psychrometrics, daylight ray integration, Dijkstra/visibility-graph
  routing, plume arithmetic — with JSON coefficients per §5.
- Command registry, transactions/undo, permissions, snapshot storage
  (`rxd:elevator` etc.), IFC/RXD writing.
- Engine constants that are not code rules: unit definitions, geometric
  tolerances/epsilons, `G = 9.81`.

**Snapshot caveat (applies everywhere):** elevator/escalator/stairlift
geometry and capacities are frozen at creation from then-active packs;
checks/zones re-read live data. Correcting a rule will not resize existing
elements unless a regen hook is later added (none exists for VT today) —
the migration must state this per domain rather than imply live updating.

## 8. Phased migration plan

**Phase 0 — Runtime text loading + loud validation (prerequisite).**
Search-path loader (§4) for the 29 packs and `data/*.json`; install text
under `share/riviera/rules|data` in all packaging; embedded copies become
fallback. Replace silent stored-pack fallback with coded errors. *Tests:*
edit an installed pack value → next run uses it, no rebuild; corrupt file →
named error, shipped fallback not silently substituted for project packs.
*Unblocks:* human correction of everything already [B].

**Phase 1 — `codes.rs` + selection maps.** `codes` JSON block: headroom and
structural defaults keyed by code id; the three `automatic()` maps become
config rows keyed by the same ids. Small, high-leverage (every domain's
selection reads it).

**Phase 2 — Whole-module [A] domains → packs.** Inclined elevators, lift
lobbies, fare gates, NFPA 130/traffic constants, APM/funicular/ropeway,
path-of-travel defaults, atrium/smoke-control thresholds into a new `fire`
pack domain; pool bonding pack; foodservice pack. New schemas follow
`riviera.*-rules-1` with per-row source/confidence and register tests;
project override by id from day one.

**Phase 3 — Catalogues, templates, starters → runtime JSON.** Furnishings
(113) + bath components (48) unified catalogue; bath templates/cores/
locker/sauna/steam tables (incl. the `compartments` pack block); interior
templates; `type_catalogue` starters and type-default seeds; sections/
materials/loads/rebar/weld data onto the Phase 0 loader (retire build-time
embedding as the only source).

**Phase 4 — Seeds → JSON defaults blocks.** Structure (slenderness, rebar
bends/hooks/covers, steel-fab/bolt/presize-connection data, automation
ranges, foundation defaults), MEP/electrical/mech seeds, energy/daylight/
weather blocks feeding compute inputs, greenhouse/glazing/frame/crop/
screen libraries with per-row provenance. Consumers unchanged except seed
source; `rxd:*` CRUD already validates the runtime side.

**Phase 5 — Lua where appropriate (narrow).** Constants-module contract
(§6.2) + content-keyed cache; atrium-smoke provider on the
`connection_check` pattern; fuller connection-design providers as needed.
Optional, separately decided: project-stored Lua modules
(`rxd:lua_rule_modules`) — requires a trust rule (never auto-evaluate on
open; explicit command or per-hash pin) before any consumer reads them.

**Per-phase acceptance criteria** (the owner principle, made checkable):
editing the text value changes behaviour with no rebuild; a bad edit fails
with a coded error naming the rule; every row carries clause + source id
(present in `SOURCE_REGISTER.md`) + confidence; a project can override by id
and the override travels in the file; no new specific value lands in Rust
(review rule to state in `CONTRIBUTING`/spec).

## 9. Risks and open decisions

- **Hot paths.** `clearances::all` and `bodies.rs` regen consume rules
  per-check/per-element; migrated constants must arrive as cached typed
  structs (materialised at load), never per-call Lua or per-element file
  reads.
- **Compute boundary.** Energy/daylight coefficients must serialise into
  runner inputs; a Lua host in the compute process is rejected (§5.7).
- **Trust model for project Lua** (Phase 5 option only): script permission
  levels exist for user-invoked scripts; *stored* code that could run on
  open is a new decision — default position in this survey: **never
  auto-evaluate**; JSON-at-rest (§6.4 hybrid) avoids the question entirely.
- **Provenance discipline** is unchanged by the medium: figures and clause
  numbers from public sources only, registered in `SOURCE_REGISTER.md`
  (clean-room statement, README) — text tables make this *easier* to audit,
  which is a further argument for JSON rows over literals buried in match
  arms.
- **Versioning.** Pack `format` strings exist; Lua modules need the
  `version` field (§6.2) and pack edits that change meaning should bump
  edition strings, as today.

---

### Appendix — quantitative notes

- Pack text: bath 8 packs / 1,520 lines; vt 9 / 1,917; shared 12 / 2,613
  (`schemas/{bath,vt,rules}/packs/*.json`, ~6,050 lines total).
- `include_str!` embeddings of shipped standards text: 29 pack files +
  3 schemas, `load_templates.json`, `materials.json`, 14 section catalogues
  (325 sections, via `build.rs`), 3 rebar files, `weld_types.json`,
  glazing/pset definitions, 2 builtin Lua plugins. (Help HTML and the
  ribbon TOML are also embedded but are not standards.)
- `riviera-core` holds 312 `f64` constants; most are tolerances/unit
  definitions/engine tuning [C] — the [A] subset is identified per-domain in
  §5, not by counting literals.
- ~397 standard/clause mentions across 57 core files (regex census) —
  indicative of spread, not of [A] count; §5 is the normative list.
- Interpreters that stay: `bath_rules.rs` 2,360 LOC, `elevators.rs` 2,003,
  `rules.rs` 1,055 — mostly [C] machinery over [B] data.
