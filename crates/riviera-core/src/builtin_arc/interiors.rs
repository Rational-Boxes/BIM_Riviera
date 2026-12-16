// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Interior-fitout commands: bathrooms, pools, cabinets, kitchens, gyms, retail, hotels and layout equipment. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;


pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(FurnishingCatalogue),
        registry.add(FurnishingLoad),
        registry.add(InteriorLayouts),
        registry.add(InteriorLayout),
        registry.add(HotelSetRoom),
        registry.add(HotelRooms),
        registry.add(HotelRoomMatrix),
        registry.add(RetailRun),
        registry.add(RetailRuns),
        registry.add(RetailSetArea),
        registry.add(RetailCheck),
        registry.add(FrontendLayout),
        registry.add(CheckoutCheck),
        registry.add(CheckoutLanesEstimate),
        registry.add(ScoPlacePod),
        registry.add(ScoSetProfile),
        registry.add(ScoCheck),
        registry.add(GymMirror),
        registry.add(GymCheck),
        registry.add(GymLayout),
        registry.add(GymStudio),
        registry.add(PoolCreate),
        registry.add(PoolSet),
        registry.add(PoolInfo),
        registry.add(PoolList),
        registry.add(PoolCheck),
        registry.add(PoolNatatorium),
        registry.add(PoolTreatment),
        registry.add(PoolPlant),
        registry.add(PoolStructure),
        registry.add(PoolApplyLoads),
        registry.add(PoolBonding),
        registry.add(PoolAddEntry),
        registry.add(PoolRemoveEntry),
        registry.add(PoolLanes),
        registry.add(PoolDepthMarkings),
        registry.add(PoolBarriers),
        registry.add(LightingChandelier),
        registry.add(LightingPendants),
        registry.add(LightingSconces),
        registry.add(CabinetRun),
        registry.add(CabinetRuns),
        registry.add(CountertopFromRuns),
        registry.add(CounterRun),
        registry.add(FoodserviceLineup),
        registry.add(FoodserviceCheck),
        registry.add(ClosetCreate),
        registry.add(UnitCreateType),
        registry.add(UnitArray),
        registry.add(UnitSetArray),
        registry.add(UnitSetHanding),
        registry.add(UnitList),
        registry.add(UnitTypes),
        registry.add(UnitConnect),
        registry.add(UnitEdit),
        registry.add(LayoutGet),
        registry.add(LayoutRedo),
        registry.add(SeatingLayout),
        registry.add(SumpCreate),
        registry.add(BathRulePacks),
        registry.add(BathSetRulePacks),
        registry.add(BathAddRulePack),
        registry.add(BathRemoveRulePack),
        registry.add(BathSetHand),
        registry.add(BathPlaceGrabBars),
        registry.add(GrabBarCreate),
        registry.add(GrabBarSet),
        registry.add(BathLoadComponents),
        registry.add(BathPlaceComponent),
        registry.add(BathLayouts),
        registry.add(BathLayout),
        registry.add(BathMakeProduct),
        registry.add(BathFixtureCount),
        registry.add(BathToiletCore),
        registry.add(BathSetAccessible),
        registry.add(BathLockerRoom),
        registry.add(BathShowerFalls),
        registry.add(BathWaterproofing),
        registry.add(BathSauna),
        registry.add(BathSteamRoom),
        registry.add(BathElevations),
        registry.add(BathSchedules),
        registry.add(TileCreate),
        registry.add(TileSummary),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


read_command!(
    FurnishingCatalogue,
    "furnishing.catalogue",
    "List the generic furniture and equipment",
    "Lists the generic furniture and equipment the bundled libraries are made from (ARC-FURN-001), or one \
     library's (`interiors`, `gym`, `retail`, `pools`, `foodservice`): each item's folder, name, IFC predefined type and kind, \
     Uniclass code, size, description and sources.",
    Option<crate::furnishings::CatalogueParams>,
    Vec<crate::furnishings::ItemInfo>,
    crate::furnishings::list
);

edit_command!(
    FurnishingLoad,
    "furnishing.load",
    "Load generic furniture and equipment",
    "Loads generic furniture and equipment into the project as types, by name, or all (ARC-FURN-001): \
     each with its IFC predefined type or kind, so the rule packs choose it, and power connectors where it \
     has a supply (treadmills, checkstands). A type of the same name already there is reused. Place \
     copies with mesh_object.place. Returns the types by name.",
    "Load Furnishings",
    crate::furnishings::LoadParams,
    std::collections::BTreeMap<String, ElementId>,
    crate::furnishings::load
);

read_command!(
    InteriorLayouts,
    "interior.layouts",
    "List the room layout templates",
    "Lists the room layout templates (ARC-INT-001): bedrooms (queen, king, two twins, a UK double), a living \
     room, dining rooms for 4 and 6, a home office, a private office, a meeting room for 8, and hotel \
     guest rooms (king, two queens, accessible king, junior suite; ARC-INT-002), each with the furnishings \
     it places.",
    Option<crate::interior_layouts::NoParams>,
    Vec<crate::interior_layouts::Template>,
    crate::interior_layouts::list
);

edit_command!(
    InteriorLayout,
    "interior.layout",
    "Lay out a room from a template",
    "Furnishes the rectangular room round `point` from a template (ARC-INT-001): its main piece (a bed's \
     head, a sofa's back, a desk) against `wall_id` or one of the longer walls, the rest round it. It fits \
     when every piece, and every use zone the rule packs in use give it, stays in the room and clear of the \
     other pieces. When it does not, nothing is placed and the shortfall along and across the room is \
     reported. `replace` removes an earlier layout in the room first; `fit_only` reports without placing. \
     A hotel template also marks the Riviera room there as a guest room (placing one when there is none) \
     and returns it as `guest_room`; a standard room's pieces are marked not accessible.",
    "Room Layout",
    crate::interior_layouts::LayoutParams,
    crate::interior_layouts::Layout,
    crate::interior_layouts::layout
);

edit_command!(
    HotelSetRoom,
    "hotel.set_room",
    "Mark guest rooms",
    "Marks Riviera rooms as hotel guest rooms (ARC-INT-002) or changes them: their class for dispersion \
     (`room_type`: king, double_queen, junior_suite or any name), `beds`, `mobility` (none, mobility, or \
     roll_in for a roll-in shower; 2010 ADA §806.2) and `communication` features (§806.3). Values not \
     given are kept. `clear` stops counting them as guest rooms.",
    "Guest Room",
    crate::hotels::SetRoomParams,
    (),
    crate::hotels::set_room
);

read_command!(
    HotelRooms,
    "hotel.rooms",
    "List the guest rooms",
    "Lists the guest rooms (ARC-INT-002) floor by floor, in room-number order, with their class, beds and \
     accessible features; `level_ids` limits the list.",
    Option<crate::hotels::RoomsParams>,
    Vec<crate::hotels::Listed>,
    crate::hotels::rooms
);

read_command!(
    HotelRoomMatrix,
    "hotel.room_matrix",
    "Count and check the guest rooms",
    "Counts the guest rooms (ARC-INT-002) by floor and by class, with those with mobility features, roll-in \
     showers and communication features, and checks them: under the 2010 ADA Standards against Table 224.2, \
     Table 224.4 and §224.5 (a mobility room with communication features, at most 10 % of the mobility \
     rooms required counting toward communication, and dispersion across classes, as notes); under \
     Approved Document M vol. 2 (§4.24), one wheelchair-accessible bedroom per 20. The standards default \
     to Approved Document M when the building code is England's, else the ADA. `total` bases the counts \
     on another number of rooms (an alteration's, §224.1.1). Errors come first, each with its shortfall.",
    Option<crate::hotels::MatrixParams>,
    crate::hotels::Matrix,
    crate::hotels::matrix
);

edit_command!(
    RetailRun,
    "retail.run",
    "Lay out a run of gondolas",
    "Lays out a run of gondola shelving from `start` to `end` (ARC-RETAIL-001): an `island` run on its \
     centre line with shelves both sides and an end cap at each end as wide as the island is deep, or a \
     `wall` run on its back line facing away from the wall. The run is filled with the `section` width \
     (default 48 in) and the other standard widths (48, 36, 30, 24 in), the rest left over at the ends; \
     decks 16 in deep and 72 in (island) or 84 in (wall) high unless given. Sections are IfcFurniture SHELF \
     with ElementType Gondola or WallGondola, end caps EndCap: the rule packs keep the aisles in front of \
     them clear (ADA §403.5's 36 in route and 48 in turn, the IBC Group M aisle, practice cart aisles).",
    "Gondola Run",
    crate::retail::RunParams,
    crate::retail::Run,
    crate::retail::run
);

edit_command!(
    RetailSetArea,
    "retail.set_area",
    "Mark store areas",
    "Marks Riviera rooms as a store's `sales` floor or `stock` rooms (ARC-RETAIL-002), for the occupant load \
     and the checks that apply in public areas; no `area` unmarks them.",
    "Store Area",
    crate::retail::SetAreaParams,
    (),
    crate::retail::set_area
);

read_command!(
    RetailCheck,
    "retail.check",
    "Check a store",
    "Checks a store (ARC-RETAIL-002): the occupant load of its marked rooms (sales floor 60 ft² a person, \
     or `sales_factor`; stock 300 ft²; IBC Table 1004.5), by room and level; and its storage fixtures \
     (gondolas, end caps, pallet racks): their tops at least 18 in under the sprinkler deflectors over them, \
     36 in under ESFR heads (NFPA 13, an error); high-piled storage over 12 ft (IFC ch. 32), and \
     anchoring for gondolas over 96 in or wall uprights over six leveller spacings (Madix) and pallet racks \
     storing 8 ft up on the sales floor (FEMA 460), as notes. Errors come first.",
    Option<crate::retail::CheckParams>,
    crate::retail::StoreCheck,
    crate::retail::check
);

edit_command!(
    FrontendLayout,
    "frontend.layout",
    "Lay out a bank of checkouts",
    "Lays out a bank of checkstands or self-checkout lanes (ARC-RETAIL-003) with their exit ends on the line \
     from `start` to `end`, reaching toward the sales floor at `toward`: `count` lanes (default as many as \
     fit) at `pitch` (default 84 in: a 48 in stand and a 36 in aisle), handed `right`, `left` or `paired` \
     (tandem pairs cashier to cashier). The lanes ADA Table 227.2 asks of the bank are made accessible, \
     spread across it, unless `accessible` names them; the others are marked not accessible, so the ADA's \
     36 in aisle (§904.3.1) is kept beside the accessible ones. `item` is a catalogue checkstand or \
     self-checkout lane; `function` names what the bank serves (a self-checkout bank is its own).",
    "Checkout Bank",
    crate::checkouts::LayoutParams,
    crate::checkouts::Bank,
    crate::checkouts::layout
);

read_command!(
    CheckoutCheck,
    "checkout.check",
    "Check the check-out aisles",
    "Checks the check-out lanes (ARC-RETAIL-003) against ADA Table 227.2 for each function (1–4 lanes need \
     1 accessible, 5–8 need 2, 9–15 need 3, then 20 % of those over 15), each self-checkout bank counted \
     on its own: one is enough under 5,000 ft² of selling space (`selling_area`, default the marked sales \
     floor) or in an `alteration` (§227.2.1). Accessible lanes side by side in a bank are a note.",
    Option<crate::checkouts::CheckParams>,
    crate::checkouts::CheckoutCheck,
    crate::checkouts::check
);

read_command!(
    CheckoutLanesEstimate,
    "checkout.lanes_estimate",
    "Estimate the lanes a peak hour needs",
    "Estimates the staffed lanes a peak hour needs (ARC-RETAIL-003) with an M/M/c queue: the fewest lanes \
     whose average wait is under `target_wait` minutes (default 3), from the peak hour's customers, items \
     per basket and items a lane scans an hour (default 900). An estimate, never a check.",
    crate::checkouts::EstimateParams,
    crate::checkouts::Estimate,
    crate::checkouts::lanes_estimate
);

edit_command!(
    ScoPlacePod,
    "sco.place_pod",
    "Place a self-checkout pod",
    "Places a self-checkout pod (ARC-RETAIL-004): `units` (default 4, NCR's quad pod) in two rows facing \
     each other across a `courtyard` (default 11 ft, the middle of NCR's 10–12 ft), reaching from the open \
     `entry` toward `toward`, at `pitch` along each row (default a unit's length and 1 ft), with an \
     attendant station at the closed end facing the entry (`attendant`, default true) and a shared queue \
     `queue` deep beyond the entry (default 3 m). The pod is a self-checkout bank of its own: the units \
     Table 227.2 asks are accessible, spread, unless `accessible` names them. `item` is a catalogue \
     self-checkout (default the pedestal).",
    "Self-checkout Pod",
    crate::sco::PodParams,
    crate::sco::Pod,
    crate::sco::place_pod
);

edit_command!(
    ScoSetProfile,
    "sco.set_profile",
    "State a self-checkout's accessibility features",
    "States the accessibility features of self-checkout units (ARC-RETAIL-004), as their maker gives them: \
     the lowest and highest operable part (`operable`, metres), the `approach` (forward or side) and how \
     deep the reach passes over the unit (`obstruction_depth`), the screen's centre height, and speech \
     output, a tactile keypad and Braille instructions. `sco.check` measures them against EN 301 549 \
     cl. 8.3 and the Access Board's 2022 ANPRM.",
    "Self-checkout Profile",
    crate::sco::SetProfileParams,
    (),
    crate::sco::set_profile
);

read_command!(
    ScoCheck,
    "sco.check",
    "Check the self-checkout pods",
    "Checks the self-checkout pods (ARC-RETAIL-004). Practice notes (NCR): the courtyard 10–12 ft across, \
     an attendant station for every 4–8 units with a clear sightline to every unit's screen at \
     `sight_height` (default 1.4 m), the shared queue clear, and 96 in clear over each unit for its lane \
     light. Advisory findings from the accessibility profile (EN 301 549 cl. 8.3, the 2022 ANPRM): operable \
     parts 380–1220 mm (lower over a deep reach), a 760 × 1220 mm clear floor space, speech, a tactile \
     keypad and Braille, the screen at 1200–1400 mm (recommended); at least one unit in each pod should \
     meet it. There is no fixed US rule for self-checkout, so nothing is an error.",
    Option<crate::sco::CheckParams>,
    crate::sco::ScoCheck,
    crate::sco::check
);

edit_command!(
    GymMirror,
    "gym.mirror",
    "Place a wall mirror",
    "Places a wall mirror (ARC-GYM-001) along a wall's face from `start` to `end`, facing the room at \
     `toward`: an IfcCovering USERDEFINED (MIRROR), from `bottom` (default 0.4 m, the top of the makers' \
     12–16 in) to `top` (default 2.1 m), of safety glazing unless `safety_glazing` is false. Returns its id.",
    "Wall Mirror",
    crate::gym::MirrorParams,
    ElementId,
    crate::gym::mirror
);

read_command!(
    GymCheck,
    "gym.check",
    "Check the gym",
    "Checks a gym's equipment (ARC-GYM-001). With the ADA rule set, one of each type of exercise machine \
     must be accessible with a clear 30 × 48 in space beside it (§236.1, §1004.1; strength machines by \
     function, each cardio machine its own type): an error. Notes: the lowest thing over each piece against \
     the height its use needs (a treadmill 2.5 m, a stair climber 2.9 m, racks 2.7 m, a lifting platform \
     3.7 m), mirrors in line with a treadmill (Sport England), mirrors without safety glazing. The use \
     zones (treadmill sides and rear, rower, dumbbell rack) are `rules.check`'s.",
    Option<crate::gym::CheckParams>,
    crate::gym::GymCheck,
    crate::gym::check
);

edit_command!(
    GymLayout,
    "gym.layout",
    "Lay out a gym",
    "Lays gym equipment out in a room (ARC-GYM-002) in rows from its head wall (the edge nearest `head`, \
     default the longest), the `pieces` in order: each piece's back toward the head wall, its front into the \
     room, kept clear of its neighbours and walls by its own zones (a treadmill 0.5 m at the sides and 2 m \
     at its step-on end; a rower its use area; strength stations 0.9 m; circuit machines 0.6 m), with \
     `aisle` between rows where the zones leave less (default 36 in, an accessible route). Pieces that do \
     not fit are reported, not placed.",
    "Gym Layout",
    crate::gym::LayoutParams,
    crate::gym::Layout,
    crate::gym::layout
);

edit_command!(
    GymStudio,
    "gym.studio",
    "Size a studio",
    "Sizes a group-exercise studio (ARC-GYM-002) from its room's area: indoor cycling at 1.5 × 2.0 m a \
     bike (Spinning), mat classes at 25 ft² a person, HIIT at 50 ft² a person. For cycling it also places \
     the bikes in rows facing the instructor's wall (the edge nearest `head`), 2 m clear in front of it, \
     unless `place` is false.",
    "Studio",
    crate::gym::StudioParams,
    crate::gym::StudioResult,
    crate::gym::studio
);

edit_command!(
    PoolCreate,
    "pool.create",
    "Make a swimming pool",
    "Makes a swimming pool (ARC-POOL-001) on `level` from a closed `outline` (its first edge the shallow \
     end) or a `template` (rectangle, lap, competition_25yd, competition_25m, competition_50m with lanes \
     and lane width, teaching, wading) placed by its centre and rotation. The water is `water_level` below \
     the `deck` (default 0.15 m; 0 with deck-level gutters); the floor follows the `profile`'s stations \
     along the `axis` (depth below the water at each distance; default 1.0 m to 5 ft at 60 % to 2.0 m, \
     or the template's). Its shell (walls and a base slab, default 0.3 m of cast concrete), coping (0.3 m \
     wide, 40 mm over the water) and water are generated, and its outline is cut out of the level's \
     floors. `edges`: skimmer, deck_level, infinity or raised, one for all or one per outline edge. \
     Returns its id.",
    "Swimming Pool",
    crate::pools::CreateParams,
    ElementId,
    crate::pools::create
);

edit_command!(
    PoolSet,
    "pool.set",
    "Change a swimming pool",
    "Changes a swimming pool (ARC-POOL-001): its outline, deck, water level, axis, profile, cove, edges, \
     coping or shell. Its shell, water and floor openings follow.",
    "Edit Pool",
    crate::pools::SetParams,
    (),
    crate::pools::set
);

read_command!(
    PoolInfo,
    "pool.info",
    "A swimming pool's numbers",
    "A swimming pool's water area, perimeter and volume, the depth below the water at `points`, each \
     profile segment's slope (as 1:n), its deepest and shallowest depths, the shell's concrete volume and \
     the water level (ARC-POOL-001).",
    crate::pools::InfoParams,
    crate::pools::Info,
    crate::pools::info
);

read_command!(
    PoolList,
    "pool.list",
    "List the swimming pools",
    "Lists the model's swimming pools with their water area and volume (ARC-POOL-001).",
    Option<serde_json::Value>,
    Vec<crate::pools::Listed>,
    crate::pools::list
);

edit_command!(
    PoolAddEntry,
    "pool.add_entry",
    "Build an entry into a pool",
    "Builds stairs, a sloped entry, an underwater bench, recessed steps, a beach entry or a swimout into a \
     swimming pool (ARC-POOL-003, ARC-POOL-013, ARC-POOL-015), against the outline edge nearest `point` with its middle there, or on `edge` \
     (from 1, the shallow end's wall) `at` a distance along it. `kind`: `stairs` step down from the deck in \
     equal risers no higher than `riser` (default 0.25 m) on `tread`-deep treads (default 0.305 m), 1.5 m wide; \
     a `sloped_entry` falls at `slope` (default 1:12) to `reach` below the water (default 27 in), 1.0 m wide; a \
     `bench`'s seat is `seat` below the water (default 0.45 m), `depth` out from the wall, 2.0 m long; \
     `recessed_steps` are treads `width` wide (default 18 in) cut `depth` into the wall (default 5½ in), the top \
     one `top` below the deck (default 10 in) and the rest `riser` apart (default 10 in); a `beach` entry rises \
     at `slope` (default 1:12) from the floor to the deck along the whole edge unless given a `width`; a \
     `swimout` is a seat `seat` below the water (default 0.45 m) in an alcove `depth` out behind the wall \
     (default 0.6 m), 1.5 m wide. `nosing` is the contrasting stripe on each tread's or seat's front edge \
     (default 1.5 in on stairs and swimouts, none on the rest; 0 for none). \
     `handrails` (default 2 for stairs, sloped entries and recessed steps' grab rails; 0 otherwise) stand \
     `handrail_height` above the nosings or ramp (default 36 in; grab rails 0.85 m above the deck) with \
     `handrail_gap` clear between the outer two (default the width less 30 mm a side; grab rails 21 in). Each is \
     part of the pool, its water's volume less what it displaces; `pool.check` counts stairs, recessed steps \
     and beach entries as entries and a sloped entry as an accessible one. Returns its numbers.",
    "Pool Entry",
    crate::pools::AddEntryParams,
    crate::pools::EntryInfo,
    crate::pools::add_entry
);

edit_command!(
    PoolLanes,
    "pool.lanes",
    "Set a pool's competition lanes",
    "Sets a swimming pool's competition lanes (ARC-POOL-005): `count` lanes, the middle ones `width` wide \
     (default 2.5 m), the outer two taking what is left after a `gap` at each side wall (default 0.1 m, World \
     Aquatics 2026), with touch pads at `pads` ends (default 2, 10 mm each). With `markings` (default true) \
     the lane lines, their 1.0 m T-ends 2.0 m from the end walls, the 0.5 m cross lines 15 m from each end and \
     the end-wall targets are drawn into the pool. `count` 0 takes them away. The competition templates have \
     their lanes already. Returns the layout: wall-to-wall and course lengths, the width, each lane's width \
     and centre.",
    "Pool Lanes",
    crate::pools::LanesParams,
    Option<crate::pools::LaneLayout>,
    crate::pools::set_lanes
);

edit_command!(
    PoolRemoveEntry,
    "pool.remove_entry",
    "Take an entry out of a pool",
    "Removes a pool's entry by its index (from 1, as `pool.info` lists them) (ARC-POOL-003).",
    "Remove Pool Entry",
    crate::pools::RemoveEntryParams,
    (),
    crate::pools::remove_entry
);

read_command!(
    PoolNatatorium,
    "pool.natatorium",
    "Work out a pool hall's air and water heat",
    "Works out each swimming pool's hall air and water heat balance, or `pool_id`'s (ARC-POOL-008), from its \
     hall conditions (`pool.set(hall)`, or `hall` to try others; defaults by class: water 29 °C public, 27 °C \
     competition, 28 °C residential, 31 °C wading, air a degree warmer to 30 °C, 55 % RH, ASHRAE's activity \
     factors 1.0, 0.65 and 0.5). Gives the evaporation by ASHRAE's equation (kg/h in use, unoccupied and \
     covered), its latent load, the water's heat losses (evaporation, convection, make-up water), the water \
     lost a day, the outdoor air (ASHRAE 62.1's 0.48 cfm/ft² of water and wet deck plus 7.5 cfm a spectator, \
     as the MAHC adopts them), the purge (twice that) and the exhaust that keeps the hall negative (5 % more), \
     the hall air's dew point, the hall room's volume and air changes, and, with `outdoor_dew_point`, the \
     outdoor air that would remove the evaporation alone. The design loads (`analysis.loads`) take each \
     pool's latent load into the space that holds it.",
    Option<crate::natatorium::NatatoriumParams>,
    Vec<crate::natatorium::Natatorium>,
    crate::natatorium::natatorium
);

read_command!(
    PoolTreatment,
    "pool.treatment",
    "Size a pool's water treatment",
    "Sizes each swimming pool's water treatment, or `pool_id`'s (ARC-POOL-009), on the US basis (the MAHC) \
     or the UK's (Sport England and PWTAG; default under the UK code setting): the turnover for its type \
     (MAHC Table 4.7.1.10's maximum: wading 1 h, diving 8 h, others 6 h; Sport England's: swimming 2.5–4 h, \
     learner 0.5–1.5 h, diving 4–8 h) or `turnover`; the filtered flow over the pool's water and surge; the \
     filter area at `filter_rate` (36.7 m/h US, 25 m/h UK) over `filters` (default 2); the backwash flow and \
     volume; the surge or balance tank (40.7 L/m² US; half the bathing load at 80 L plus a backwash UK); \
     skimmers (one per 46 m²) or the gutters' 125 %; the suction and discharge pipes' least diameters \
     (1.8 and 2.4 m/s US, 1.5 and 2.0 m/s UK); the flow each counted main drain carries; the plant room's \
     15–30 % of the water area; PWTAG's bathers an hour; and the daily dilution.",
    Option<crate::pool_treatment::TreatmentParams>,
    Vec<crate::pool_treatment::Treatment>,
    crate::pool_treatment::treatment
);

edit_command!(
    PoolPlant,
    "pool.plant",
    "Place a pool's treatment plant",
    "Places a swimming pool's treatment plant as equipment (ARC-POOL-014), sized by `pool.treatment` on \
     `basis` with `filters`: a balance tank for the surge or balance volume (1.2 m deep, 1.5 m high), a duty \
     and a standby circulation pump each for the whole flow against `head` (default 15 m) at 60 % efficiency, \
     the motor the next standard size up, the filters as vertical vessels 1.8 m high from their share of the \
     filter area, and 200 L sodium hypochlorite and acid tanks in bunds 2 m apart. They stand in a row 0.5 m \
     off the back wall, 0.8 m apart and 0.6 m from the ends, with 1.0 m in front: in `room` along its longer \
     side from its lower corner (its area checked against the 15–30 % of the water and the row's fit), or on \
     `level` from `point` at `rotation` (a point inside a room takes that room). Each is a generated `IfcTank`, `IfcPump` or `IfcFilter` type; running \
     it again replaces the pool's plant. Returns the flow, head, pump power and motor, the items, the row's \
     footprint and notes.",
    "Pool Plant",
    crate::pool_plant::PlantParams,
    crate::pool_plant::Plant,
    crate::pool_plant::plant
);

edit_command!(
    PoolDepthMarkings,
    "pool.depth_markings",
    "Mark a pool's depths",
    "Sets a swimming pool's depth markings (ARC-POOL-011): markers at each edge's least and greatest \
     depth, every slope change, the 5 ft break and every `increment` of depth up to 5 ft (default 1 ft, \
     the MAHC's; 0.5 m in metres), more wherever two are over `spacing` apart round the perimeter \
     (default 25 ft); each the depth 3 ft out from the wall in `units` (feet, metres or both; metres by \
     default under the UK code), with NO DIVING where the water is 5 ft deep or less (`no_diving`). Drawn \
     as deck tiles within 18 in of the edge, wall tiles under the coping and NO DIVING tiles; in pools \
     deeper than 5 ft, the 4 in break-point band on the floor and up the walls, the float line 1 ft \
     shallower (`break_line`). `remove` takes them away. Returns the markers and lines.",
    "Pool Depth Markings",
    crate::pool_markings::MarkingsParams,
    crate::pool_markings::Markings,
    crate::pool_markings::set
);

read_command!(
    PoolBarriers,
    "pool.barriers",
    "Find the barrier round a pool",
    "Finds the barrier round each swimming pool, or `pool_id`'s (ARC-POOL-012): the railings (their openings \
     open, their gates shut) and walls at its level are drawn on a 0.1 m grid and the ground round its water \
     filled outward. Returns whether it is enclosed and the area inside; each railing and wall bounding it \
     with its height and, for railings, the gap under it, the balusters' clear gap and how far apart its rails \
     are; each gate and whether it swings away from the pool; the railing openings the fill passed; and the \
     doors and windows in its walls. `pool.check` judges them by the packs' barrier rules.",
    Option<crate::pool_barriers::BarriersParams>,
    Vec<crate::pool_barriers::Enclosure>,
    crate::pool_barriers::barriers
);

read_command!(
    PoolStructure,
    "pool.structure",
    "Work out a pool's structural loads",
    "Works out each swimming pool's structural loads, or `pool_id`'s (ARC-POOL-010): the water's weight \
     (9.81 kN/m³), the shell's (24.5 kN/m³ concrete, 18 a one-piece shell) and tiling's (1.25 kN/m²), as kN \
     and as kN/m² over its footprint full and empty, and under its deepest point; the walls' base pressure, \
     shear and moment a metre as cantilevers of water; with the water table `groundwater` m above its level, \
     the uplift on the empty shell against its weight by `factor` (default 1.1); advisory point loads of the \
     pool equipment by it; and, for a pool on a structure (`elevated`, by default when a level is below its \
     own), the slab's span/360 deflection limit and the rooftop notes.",
    Option<crate::pool_structure::StructureParams>,
    Vec<crate::pool_structure::Structure>,
    crate::pool_structure::structure
);

edit_command!(
    PoolApplyLoads,
    "pool.apply_loads",
    "Put a pool's weight on a slab",
    "Puts a pool's weight on the analytical panel of the slab under it (ARC-POOL-010): two uniform area \
     loads, the shell and finishes in `dead_case_id` and the water in `water_case_id`, each its total spread \
     over the panel. A panel under half the pool's footprint is refused. Returns the loads and pressures.",
    "Pool Loads",
    crate::pool_structure::ApplyParams,
    crate::pool_structure::Applied,
    crate::pool_structure::apply
);

read_command!(
    PoolBonding,
    "pool.bonding",
    "Check a pool's electrical zones and bonding",
    "Checks the electrical devices, luminaires, switchgear and motors round each swimming pool, or \
     `pool_id`'s (ARC-POOL-010), under NEC Article 680 or IEC 60364-7-702 (`basis`; IEC by default under the \
     UK, German or Australian code setting), from public summaries: NEC receptacles 6 ft from the inside \
     wall and GFCI within 20 ft, switches and disconnects 5 ft, luminaires within 5 ft 12 ft over the water \
     (7 ft 6 in indoors with GFCI), underwater lenses 18 in down and GFCI over 15 V; IEC zones 0, 1 (2.0 m, \
     2.5 m up) and 2 (3.5 m), no sockets or switches in zones 0 and 1, no switchgear in 0–2, SELV 12 V in \
     zone 0. Returns the zones' outlines, the NEC bonding grid (perimeter surface, conductor, ring, four \
     ties, water contact), the metal parts and equipment to bond, each device's distance, height and zone, \
     and findings.",
    Option<crate::pool_bonding::BondingParams>,
    Vec<crate::pool_bonding::Bonding>,
    crate::pool_bonding::bonding
);

read_command!(
    PoolCheck,
    "pool.check",
    "Check the swimming pools",
    "Checks each swimming pool, or `pool_id`, against the pool rule packs in use (ARC-POOL-002): the floor's \
     slopes above and below the 5 ft break, the shallow end's and the deepest depth, the wall–floor cove, the \
     coping, a clear deck round the edge, vanishing edges, entries and exits, accessible means of entry by the \
     pool wall's length (ADA §242), and main drains (VGB); and gives each pack's bather or occupant load. The \
     ISPSC and VGB packs apply under the IBC and the ADA's pool rules with the ADA rule set; the MAHC is chosen \
     with `rules.set_packs`. Each finding names its pack, clause, source and confidence: secondary values came \
     from a checklist or summary, so check them against the code's text.",
    Option<crate::pools::CheckParams>,
    crate::pools::PoolCheck,
    crate::pools::check
);

read_command!(
    RetailRuns,
    "retail.runs",
    "List the fixture runs",
    "Lists the gondola runs (ARC-RETAIL-001), each with its kind and fixtures in order, end caps last.",
    Option<crate::retail::RunsParams>,
    Vec<crate::retail::RunInfo>,
    crate::retail::runs
);

edit_command!(
    LightingChandelier,
    "lighting.chandelier",
    "Hang a chandelier",
    "Hangs a chandelier (ARC-INT-003) at `point`, or centred over the table `over_id`. Its size comes \
     from the room and the table: the room's width plus length in feet is its largest diameter in \
     inches, and over a table at most ⅔ of the table's length. Its bottom is 32 in over a table; \
     elsewhere it hangs as high as the ceiling allows, keeping ADA's 80 in headroom where it can. Returns \
     what was placed, its bottom and any notes.",
    "Chandelier",
    crate::decorative_lighting::ChandelierParams,
    crate::decorative_lighting::Hung,
    crate::decorative_lighting::chandelier
);

edit_command!(
    LightingPendants,
    "lighting.pendants",
    "Hang pendants over a table or counter",
    "Hangs 12 in pendants in a row along a table, island or counter (ARC-INT-003): 27 in between \
     them, 6 in short of each end, unless `count` is given; their bottoms are 33 in above its top.",
    "Pendants",
    crate::decorative_lighting::PendantsParams,
    crate::decorative_lighting::Hung,
    crate::decorative_lighting::pendants
);

edit_command!(
    LightingSconces,
    "lighting.sconces",
    "Put sconces along a wall",
    "Puts wall sconces on a wall's face (ARC-INT-003): one every 8 ft, centred, unless `count` is \
     given; their centres are 63 in above the level, or at `height`. A sconce projects 4 in, ADA \
     §307.2's limit.",
    "Sconces",
    crate::decorative_lighting::SconcesParams,
    crate::decorative_lighting::Hung,
    crate::decorative_lighting::sconces
);

edit_command!(
    CabinetRun,
    "cabinet.run",
    "Lay out a run of cabinets",
    "Lays out a run of base, wall or tall cabinets along a back line from `start` to `end` (ARC-KIT-001), \
     facing away from the wall behind it (or toward `toward`). The run is filled with the region's \
     standard widths: US (36 in units, then the widest of 9–48 in in 3 in steps that fits) or EU (600 mm \
     modules, then the widest of 150–1200 mm), or the `widths` given; a filler takes the rest. US base \
     units are 34½ in high and 24 in deep on a 4 × 3 in toe kick; wall units 12 in deep and 30 in high, \
     18 in over a 36 in counter; tall units 84 in. The region defaults from the building code. Units are \
     built-in IfcFurniture (BaseCabinet, WallCabinet, TallCabinet, Filler) in the Casework category.",
    "Cabinet Run",
    crate::cabinets::RunParams,
    crate::cabinets::Run,
    crate::cabinets::run
);

read_command!(
    CabinetRuns,
    "cabinet.runs",
    "List the cabinet runs",
    "Lists the model's cabinet runs (ARC-KIT-001): each run's id, kind and units, and its countertop.",
    Option<crate::cabinets::RunsParams>,
    Vec<crate::cabinets::RunInfo>,
    crate::cabinets::runs
);

edit_command!(
    CountertopFromRuns,
    "countertop.from_runs",
    "Put countertops on cabinet runs",
    "Puts a countertop on each run of base units given (by run id or any unit), or on every run (ARC-KIT-002): \
     one top from the first unit to the last, on the units' backs and overhanging their fronts (1 in US, \
     20 mm EU, or `overhang`), 1½ in or 40 mm thick, an IfcSystemFurnitureElement WORKSURFACE.",
    "Countertop",
    crate::cabinets::TopsParams,
    Vec<crate::cabinets::Top>,
    crate::cabinets::tops
);

edit_command!(
    FoodserviceLineup,
    "foodservice.lineup",
    "Line up kitchen equipment",
    "Lines up commercial kitchen equipment from the Riviera Foodservice Equipment library along a back line \
     from `start` to `end` (ARC-KIT-003), each piece's back on the line and its front away from the wall \
     behind it (or toward `toward`), side by side unless `gap` is given; `order` `duty` puts the cooking \
     equipment first with the heaviest duty in the middle. A fryer beside an open flame gets a steel baffle \
     (NFPA 96's 16 in), unless `baffles` is false. With `hoods` `auto` (the default) a wall-canopy hood \
     (IfcAirTerminal USERDEFINED KitchenHood) hangs over the cooking equipment, its lip at `lip` (default 78 \
     in), 6 in past it at the ends and the front (IMC 507.12): Type I over grease-producing equipment, with \
     its exhaust from the CMC 508.10 wall-canopy table for its heaviest duty class (light 200, medium 300, \
     heavy 400, extra-heavy 550 cfm a foot) and makeup air at 100 % (80 % when `listed`); a Type II hood \
     goes over a dish machine. Each hood has an exhaust collar sized for 1,500 fpm and a lights circuit. \
     Fails, placing nothing, when the pieces are longer than the line.",
    "Equipment Line-up",
    crate::foodservice::LineupParams,
    crate::foodservice::Lineup,
    crate::foodservice::lineup
);

read_command!(
    FoodserviceCheck,
    "foodservice.check",
    "Check the commercial kitchens",
    "Checks commercial kitchen equipment (ARC-KIT-004): a Type I hood over each grease-producing appliance, \
     passing it by 6 in on its open sides, its lip at most 4 ft over the cooking surface (IMC 507.2, 507.11, \
     507.12), and a Type II hood over a dish machine (Maricopa); fryers 16 in from open flames or behind a \
     baffle (NFPA 96); a hand sink (Food Code 5-203.11) within `hand_sink_distance` of every workstation \
     (default 25 ft, Maricopa; straight line, not yet by path); a Class K extinguisher within 30 ft of \
     cooking (IFC 904.12.5; straight line); a floor sink within 5 ft of each indirect waste; a mop sink \
     (Food Code 5-203.13); and a work aisle (default 42 in) clear in front of the cooking equipment. Also \
     totals the hoods' exhaust and makeup air.",
    Option<crate::foodservice::CheckParams>,
    crate::foodservice::KitchenCheck,
    crate::foodservice::check
);

edit_command!(
    CounterRun,
    "counter.run",
    "Lay out a counter",
    "Lays out a counter along a back line from `start` to `end` (ARC-INT-004), facing away from the wall \
     behind it (or toward `toward`): a casework body on a 4 × 3 in toe kick under a 1½ in top that passes it \
     by 1 in. Its height comes from its `kind`: transaction or bar 42 in, service 36 in, or work 29 in (open \
     below). An `accessible` portion is lowered to 36 in (ADA 2010 §904.4) at the start, the end or an \
     offset: 36 in long for a parallel approach, or 30 in long and open below for a forward one. Its top is \
     typed AccessibleCounterParallel or AccessibleCounterForward, which the interiors packs check: its \
     length and height, its 30 × 48 in clear floor space and, for a forward approach, its knee clearance.",
    "Counter",
    crate::counters::CounterParams,
    crate::counters::Counter,
    crate::counters::run
);

edit_command!(
    ClosetCreate,
    "closet.create",
    "Fit out a closet",
    "Fits rods and a shelf along a closet's back wall from `start` to `end` (ARC-INT-005): `single` (a rod \
     at 66 in, a shelf at 68 in), `double` (rods at 40 and 80 in, a shelf at 84 in) or `accessible` (a rod \
     at 42 in and a shelf at 46 in, within ADA 2010 §308.3.2's side reach over the closet's 24 in), or the \
     heights given. Rods are centred in the closet's `depth`; the 12 in shelf is on the back wall. Parts are \
     IfcSystemFurnitureElement USERDEFINED ClosetRod / ClosetShelf (AccessibleClosetRod / \
     AccessibleClosetShelf, which the interiors packs check), in the Casework category.",
    "Closet",
    crate::closets::ClosetParams,
    crate::closets::Closet,
    crate::closets::create
);

edit_command!(
    SumpCreate,
    "sump.create",
    "Place a basement sump and its drainage",
    "Groundwater control for a basement (MEP-PIPE-011): a 100 mm perimeter drain `drain_offset` (0.6 m) outside the level's floor and `drain_depth` (0.5 m) down, branched under the footings into a sump pit at `point`; duplex submersible pumps sized for 1.5 times the inflow (`inflow` L/s, or `seepage` 0.01 L/s a metre of drain) against the lift plus 3 m, at 50 %; the pit's working volume Q·T/4 for `starts` (10) an hour, `depth` (1.2 m) deep with 150 mm concrete walls, the floor opened over it; and a rising main up `rise` (3.0 m) and out to the drain's line, all in the storm drainage system. Returns the pit, pumps, sizes, flows, head, motor, pipes, the outfall and notes.",
    "Sump",
    crate::sumps::CreateParams,
    crate::sumps::Sump,
    crate::sumps::create
);

edit_command!(
    SeatingLayout,
    "seating.layout",
    "Set out a room for an event or dining",
    "Sets out a room (ARC-INT-006) in `style` banquet (72 or 60 in `round`s with stack chairs), theatre (rows of chairs in blocks of 14, `stage` clear at the `front`), classroom (seminar tables for three), boardroom, dining (four-tops) or reception (cocktail tables), kept `perimeter` (44 in) from its walls, replacing its last set-up (`clear` takes it away). Returns the tables, chairs and seats, the area per seat, IBC 1004.5's occupant load and the load designed for, the exits needed against the doors in its walls, and the egress width against theirs (0.15 in an occupant sprinklered, else 0.2), with findings.",
    "Seating Layout",
    crate::seating::LayoutParams,
    crate::seating::Layout,
    crate::seating::layout
);

edit_command!(
    UnitCreateType,
    "unit.create_type",
    "Create a unit type",
    "Makes a modular unit type (ARC-GRP-004) from elements (rooms, walls, floors, furniture, terminals; the doors and windows of its walls come with them) and its bay: `width` along its corridor face from the corner `origin`, in the direction `rotation`, and `depth` back to its left. The elements are taken away unless `keep`. Returns the type's key, its group type and what it took by class.",
    "Create Unit Type",
    crate::modular_units::CreateTypeParams,
    crate::modular_units::CreatedType,
    crate::modular_units::create_type
);

edit_command!(
    UnitArray,
    "unit.array",
    "Array units along a corridor",
    "Copies of a unit type bay to bay along `path` (the corridor's centre line), or along `follow` (drawn `points` as a polyline, arc or spline; a wall or grid `element`, followed as it changes; or a floor's `host_edges`), on each of `levels`, on the `left`, `right` or `both` sides `corridor` apart, from `start` at `pitch` (default the bay's width), at most `count` a side, skipping `exclusions` (stretches along the path), every other copy mirrored (`handing` alternate), with `variants` (another unit type every n-th copy) and numbered by floor (`numbering`). Each copy's walls that lie on the building's walls or a neighbour's are built once, its doors and windows cut into the wall it merges with, and balconies joined to the floor they meet. Returns the array and the copies by level and type, any faces that found nothing to merge with, and `fits`: how each free stretch of the path divides into bays, with fit suggestions (stretch, adjust pitch, adjust count, margins) where it does not divide evenly.",
    "Unit Array",
    crate::modular_units::ArrayParams,
    crate::modular_units::ArrayReport,
    crate::modular_units::array
);

edit_command!(
    UnitSetArray,
    "unit.set_array",
    "Change a unit array",
    "Changes a unit array's path (or the path it follows), levels, sides, pitch, count, exclusions, handing, variants, numbering or unit type. Each bay's copy is moved and remade in place, keeping its GlobalIds and those of its members; bays that are new get new copies and those gone are deleted (`identity` counts them). An array that follows a wall, grid or host is also placed again whenever that element changes.",
    "Change Unit Array",
    crate::modular_units::SetArrayParams,
    crate::modular_units::ArrayReport,
    crate::modular_units::set_array
);

edit_command!(
    UnitSetHanding,
    "unit.set_handing",
    "Set one unit's handing",
    "Forces one unit copy (`element_id`: the copy or any of its members) mirrored (`mirrored` true) or not (false), overriding the array's every-other-copy handing for that copy alone; the others keep their parity. Omit `mirrored` (or null) to put it back to its place's handing. The override stays with the copy's bay when the array changes. Returns the array's copies.",
    "Set Unit Handing",
    crate::modular_units::SetHandingParams,
    crate::modular_units::ArrayReport,
    crate::modular_units::set_handing
);

read_command!(
    LayoutGet,
    "layout.get",
    "What made a layout",
    "The layout command (a kitchen line-up, cabinet or counter run, closet, gym or studio, seating, interior layout, retail run, sun-control baffles, tile, locker room or self-checkout pod) and the arguments that placed a piece, with all the pieces it placed (EDIT_AUDIT phase 5).",
    [Effect::Read],
    crate::layouts::GetParams,
    crate::layouts::Layout,
    crate::layouts::get
);

#[derive(Debug)]
struct LayoutRedo;

impl Command for LayoutRedo {
    type Params = crate::layouts::RedoParams;
    type Output = crate::layouts::Redone;
    const META: CommandMeta = CommandMeta {
        name: "layout.redo",
        version: 1,
        summary: "Make a layout again",
        description: "Deletes the pieces a layout command placed (found from any one of them) and runs the command again with its arguments, `params` changed over them (`null` removes one), as one undo step. Returns the command and what it returned, and how many pieces were removed.",
        effects: &[Effect::Edit],
        transaction_name: "Edit Layout",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::layouts::RedoParams) -> Result<crate::layouts::Redone> {
        crate::layouts::redo(cx, p)
    }
}

edit_command!(
    UnitEdit,
    "unit.edit",
    "Edit a unit type in isolation",
    "Opens a unit copy in the group editor so its type can be edited on its own (ARC-GRP-004): the copy given (`element_id`: a copy or one of its members), or the first copy of a unit array (`element_id`) or of a `unit_type` (not mirrored, then the lowest number). The walls it merged into the building's are made again so the whole unit is there; its doors and windows go back into them. Change its members in place, add or remove with `group.add_members` and `group.remove_members`, then `group.finish` remakes every copy of the type from it (merged with the building again), or `group.cancel` puts it back. The window isolates the copy while it is edited. Returns the copy, its number, its type, how many copies follow it and its members.",
    "Edit Unit",
    crate::modular_units::EditParams,
    crate::modular_units::Editing,
    crate::modular_units::edit
);

read_command!(
    UnitList,
    "unit.list",
    "List units",
    "The unit copies (of one array, or all) by number: level, type, side, handing, open duct and pipe connectors, and their merges.",
    [Effect::Read],
    crate::modular_units::ListParams,
    Vec<crate::modular_units::Listed>,
    |store, p| crate::modular_units::list(store, Some(p))
);

read_command!(
    UnitTypes,
    "unit.types",
    "List unit types",
    "Unit types with their bays, members and copies.",
    [Effect::Read],
    crate::modular_units::ListParams,
    Vec<crate::modular_units::TypeListed>,
    |store, p| crate::modular_units::list_types(store, Some(p))
);

edit_command!(
    UnitConnect,
    "unit.connect",
    "Connect units to services",
    "Runs a branch from every open duct and pipe connector of an array's copies (or the copies given) into the nearest of `spines` (straight level mains) of the same system on the copy's level, as Connect Into does, joining the main's system. Returns the branches, what could not be connected and why, and each main's branches and the flow they carry.",
    "Connect Units",
    crate::modular_units::ConnectParams,
    crate::modular_units::Connected,
    crate::modular_units::connect
);

read_command!(
    BathRulePacks,
    "bath.rule_packs",
    "List the bathroom rule packs",
    "Lists the bathroom rule packs the project can use (ARC-BATH-001): the four that ship (`us_plumbing`, \
     `us_nkba`, `ada_2010`, `england_adm`), each replaced by a project pack of its id, then the project's \
     own; each with its layer, jurisdiction, edition, zones and distance rules, whether it is in use, and \
     whether it ships with Riviera.",
    Option<crate::bath_rules::NoParams>,
    Vec<crate::bath_rules::PackInfo>,
    crate::bath_rules::list_rule_packs
);

edit_command!(
    BathSetRulePacks,
    "bath.set_rule_packs",
    "Choose the bathroom rule packs",
    "Chooses the bathroom rule packs in use, by id (ARC-BATH-001). With no `packs`, they are chosen from the \
     building code and accessibility rule set: `us_plumbing` for the IBC or IRC, `england_adm` for England, \
     and `ada_2010` with the ADA rule set.",
    "Bathroom Rules",
    crate::bath_rules::SetPacksParams,
    (),
    crate::bath_rules::set_rule_packs
);

edit_command!(
    BathAddRulePack,
    "bath.add_rule_pack",
    "Add a bathroom rule pack to the project",
    "Adds a rule pack following `schemas/bath/riviera.bath-rules-1.schema.json` to the project, kept with the \
     model (ARC-BATH-001). A pack with the id of a shipped one, or of one the project has, replaces it. \
     Returns its id.",
    "Add Bathroom Rules",
    crate::bath_rules::AddPackParams,
    String,
    crate::bath_rules::add_rule_pack
);

edit_command!(
    BathRemoveRulePack,
    "bath.remove_rule_pack",
    "Remove a project's bathroom rule pack",
    "Removes one of the project's own bathroom rule packs (ARC-BATH-001); a shipped pack it replaced comes \
     back.",
    "Remove Bathroom Rules",
    crate::bath_rules::RemovePackParams,
    (),
    crate::bath_rules::remove_rule_pack
);

edit_command!(
    BathSetHand,
    "bath.set_hand",
    "Set which side a fixture's side wall is on",
    "Fixes which side bathroom fixtures' side walls are on, as you face them (ARC-BATH-002): `left` or \
     `right`, or `auto` to take the nearer wall within 1.2 m. Clearances measured from the side wall (an ADA \
     WC's 60 in) are laid out from it, for when the partition is not modelled yet.",
    "Fixture Hand",
    crate::bath_rules::SetHandParams,
    (),
    crate::bath_rules::set_hand
);

edit_command!(
    BathPlaceGrabBars,
    "bath.place_grab_bars",
    "Place grab bars by the bathroom rule packs",
    "Places the grab bars the bathroom rule packs in use ask for at fixtures, or at those given \
     (ARC-BATH-003): for the ADA, a WC's side-wall bar (42 in, from 12 in to 54 in off the rear wall) and \
     rear-wall bar (36 in, 12 in to the wall side of the centreline and 24 in to the open side), tops at \
     34 in. Bars placed before for the same fixture and rule are replaced. Returns the bars placed, and \
     those skipped with the reason (no side wall, a wall too short).",
    "Place Grab Bars",
    crate::bath_rules::PlaceBarsParams,
    crate::bath_rules::Placed,
    crate::bath_rules::place_grab_bars
);

edit_command!(
    GrabBarCreate,
    "grab_bar.create",
    "Put a grab bar on a wall",
    "Puts a round grab bar on a wall face (ARC-BATH-003), from points on or near the face, each with the \
     height of the top of the bar above the level: a straight bar from two, an L or U from more. It stands \
     `gap` off the wall (default 38 mm) on a bracket at each point, is `diameter` thick (default 38 mm), \
     follows its wall, and is an IfcRailing HANDRAIL. The wall is the one given, or the face nearest the \
     first point.",
    "Grab Bar",
    crate::grab_bars::CreateParams,
    crate::id::ElementId,
    crate::grab_bars::create
);

edit_command!(
    GrabBarSet,
    "grab_bar.set",
    "Change grab bars",
    "Changes grab bars' diameter (keeping their tops where they are), gap from the wall, or the height of \
     their top above their level (ARC-BATH-003).",
    "Grab Bar",
    crate::grab_bars::SetParams,
    (),
    crate::grab_bars::set
);

edit_command!(
    BathLoadComponents,
    "bath.load_components",
    "Load the generic bathroom components",
    "Loads generic bathroom fixtures and accessories into the project as component types (ARC-BATH-004), or \
     those named: WCs (close-coupled, wall-hung, accessible height), a urinal, lavatories (wall-hung, pedestal, \
     hand-rinse, vanity), a bidet, baths, shower trays and a roll-in shower, a mirror, toilet roll holder, \
     soap and paper towel dispensers, a hand dryer, a baby changing unit, a sanitary bin, a coat hook, a \
     folding shower seat and a heated towel rail; each at its usual size and mounting height, with its IFC \
     class and pipe or power connectors. A type of the same name already there is reused. Returns the types \
     by name.",
    "Bathroom Components",
    crate::bath_components::LoadParams,
    std::collections::BTreeMap<String, crate::id::ElementId>,
    crate::bath_components::load
);

edit_command!(
    BathPlaceComponent,
    "bath.place_component",
    "Place a bathroom component",
    "Places a generic bathroom component (ARC-BATH-004) on the nearest wall face within 300 mm, its back to the \
     wall and following it, or on `host_wall`, or free with `work_plane`. Its mounting height is in its \
     geometry, so it stands on the level unless `offset` says otherwise.",
    "Place Bathroom Component",
    crate::mep_controls::PlaceParams,
    crate::id::ElementId,
    crate::bath_components::place
);

read_command!(
    BathLayouts,
    "bath.layouts",
    "List the bathroom layout templates",
    "Lists the bathroom layout templates (ARC-BATH-005): each one's id, title, the bath across its start end if \
     any, and the components along its wet wall.",
    Option<crate::bath_rules::NoParams>,
    Vec<crate::bath_layouts::Template>,
    crate::bath_layouts::list
);

edit_command!(
    BathLayout,
    "bath.layout",
    "Lay out a bathroom from a template",
    "Lays out a bathroom from a template in the rectangular room around `point`, closed by walls (ARC-BATH-005): \
     a bath across the start end where the template has one, then the fixtures along the wet wall (the one \
     given, else the longer side) from its left end as you face it (or `right`), each spaced so its side clear \
     space under the rule packs in use misses its neighbours, the first kept within a side-wall distance rule. \
     If the room is too small nothing is placed and the shortfall in millimetres is reported (`bath.no_fit`); \
     `fit_only` reports the fit alone. `replace` first removes an earlier layout's components in the same \
     room. The accessible template also places its grab bars.",
    "Bathroom Layout",
    crate::bath_layouts::LayoutParams,
    crate::bath_layouts::Layout,
    crate::bath_layouts::layout
);

edit_command!(
    BathMakeProduct,
    "bath.make_product",
    "Make a product from a manufacturer's model",
    "Imports a manufacturer's mesh (OBJ, STL, PLY, glTF, GLB) as a product type of a generic bathroom \
     component's kind (ARC-BATH-006): its category, IFC predefined and element type, and the generic's \
     connectors kept on its back, unless it brings its own. `turn` puts its back toward +y (the wall); its \
     geometry is centred in plan and raised to the generic's lowest point, its mounting height. Manufacturer, \
     model reference and label, article number and GTIN go in Pset_ManufacturerTypeInformation. Swap \
     placeholders for it with `bath.swap_product`.",
    "Make Product",
    crate::bath_components::MakeProductParams,
    crate::id::ElementId,
    crate::bath_components::make_product
);

read_command!(
    BathFixtureCount,
    "bath.fixture_count",
    "Count the sanitary fixtures an occupancy needs",
    "Counts the WCs, urinals, lavatories, drinking fountains, showers and service sinks an occupancy needs for \
     its occupant load under the bathroom rule packs in use (ARC-BATH-007): IPC Table 403.1 in `us_plumbing`, \
     HSE L24 in `uk_workplace`. The load is split by sex (half each unless `male_share` says otherwise), or \
     counted whole with `all_gender` (IPC 2021 403.1.1); rows per unit use `units`. Returns each fixture's \
     requirement (for WCs, by sex), the fixtures modelled on `level_id` or in the model, the shortfall, and how \
     many of the males' WCs urinals may replace.",
    crate::bath_rules::CountParams,
    crate::bath_rules::Counted,
    crate::bath_rules::fixture_count
);

edit_command!(
    BathToiletCore,
    "bath.toilet_core",
    "Lay out a toilet core along a wall",
    "Lays out toilet compartments, urinals and lavatories along a wall face from `start` to `end` (ARC-BATH-008): \
     an accessible compartment first (60 × 59 in, its WC 18 in from the side partition, with its grab bars), \
     standard compartments (36 × 60 in; Approved Document T's types under `england_adm`), an ambulatory one \
     when asked, then urinals 30 in apart with screens between, then lavatories. Partitions are walls of a \
     Toilet Partition type standing 12 in off the floor, 58 in tall; each compartment's door is an ordinary \
     door in its front panel, swinging out. The numbers are given, or counted for an occupancy and load \
     (one sex's room, or all-gender). If the run does not fit, nothing is placed and the shortfall is \
     reported; `replace` removes an earlier core on the wall first.",
    "Toilet Core",
    crate::bath_cores::CoreParams,
    crate::bath_cores::Core,
    crate::bath_cores::toilet_core
);

edit_command!(
    BathSetAccessible,
    "bath.set_accessible",
    "Mark fixtures accessible or not",
    "Marks bathroom fixtures as ones the accessibility packs (ADA, Approved Document M) apply to, or not \
     (ARC-BATH-002): a toilet core's standard compartments, or the second of two lavatories, need not meet \
     them. Fixtures are accessible until marked otherwise; code and guidance packs apply to all.",
    "Accessible Fixtures",
    crate::bath_rules::SetAccessibleParams,
    (),
    crate::bath_rules::set_accessible
);

edit_command!(
    BathLockerRoom,
    "bath.locker_room",
    "Lay out a locker room",
    "Lays out a changing room in the room around `point`, closed by walls (ARC-BATH-009): gang showers along the \
     start end wall with a drying zone in front, locker runs along both long walls (full height or two tier), \
     benches down the middle with the aisle the rule packs ask for in front of lockers (760 mm under the ADA, \
     1500 mm under Approved Document M, else 900 mm), and an accessible bench against the far end; at least \
     5 % of the lockers (at least one) kept accessible. If the lockers do not fit, nothing is placed and the \
     result says how many fit; too narrow a room is reported with the shortfall.",
    "Locker Room",
    crate::bath_layouts::LockerRoomParams,
    crate::bath_layouts::LockerRoom,
    crate::bath_layouts::locker_room
);

edit_command!(
    BathShowerFalls,
    "bath.shower_falls",
    "Lay a shower's falls to a drain",
    "Lays the falls of level-access showers (a roll-in former, a gang head: no raised tray) to a new floor drain \
     (ARC-BATH-011): a drain at the shower area's centre, or a linear drain along its back, and the floor's top \
     warped (ARC-SHAPE-001) so the area falls to it, its edge kept at the floor's level. The fall is the one \
     given (a gradient: 0.02 is 2 %), else the rule packs' default, kept no steeper than their steepest. \
     `bath.check` then reports showers that fall too little, too much, or not at all.",
    "Shower Falls",
    crate::bath_rules::ShowerFallsParams,
    crate::bath_rules::ShowerFallsOut,
    crate::bath_rules::shower_falls
);

read_command!(
    BathWaterproofing,
    "bath.waterproofing",
    "Schedule the waterproofing round bathroom fixtures",
    "Lists where walls and floors round baths, showers and urinals are to be waterproof or nonabsorbent under \
     the bathroom rule packs in use (ARC-BATH-012): a strip up each wall bounding the fixture (6 ft round IPC \
     showers and tubs; 4 ft up and 2 ft either side of a urinal), the floor where the rule asks (a shower's \
     floor, 2 ft in front of a urinal, a wet room's whole floor under Approved Document M), each with its wall \
     or floor, size, area, rule and water-exposure class, and the total wall and floor areas. The same \
     extents are shown with the virtual volumes and listed by `clearance.list`.",
    crate::bath_rules::WaterproofingParams,
    crate::bath_rules::WaterproofingSchedule,
    crate::bath_rules::waterproofing_schedule
);

edit_command!(
    BathSauna,
    "bath.sauna",
    "Lay out a sauna",
    "Lays out a sauna in the room around `point`, closed by walls (ARC-BATH-014): bench modules 600 mm long \
     along the bench wall in one or two tiers (upper 600 mm deep about 1.15 m below the ceiling, lower 450 mm \
     deep 450 mm below it) and a wall heater on the start end wall, sized from the room's volume by the heater \
     table in the rule packs (1.2 m³ added per m² of uninsulated surface, × 1.5 for log walls) unless \
     `heater_kw` is given. The heater's safety distances come from its product data and are kept clear; \
     `bath.check` reports a heater too small or too large for the room, too little ceiling above it, a room \
     height outside 2.1–2.44 m and a door opening into the sauna. Too narrow a room is reported with the \
     shortfall.",
    "Sauna",
    crate::bath_layouts::SaunaParams,
    crate::bath_layouts::Sauna,
    crate::bath_layouts::sauna
);

edit_command!(
    BathSteamRoom,
    "bath.steam_room",
    "Lay out a steam room",
    "Lays out a steam room in the room around `point`, closed by walls (ARC-BATH-015): a ceiling over the \
     room sloped at the rule packs' 2 in per ft (1:6) so condensate runs to the walls, highest over the bench \
     wall (at `height`, default 7 ft); a tiled bench in 600 mm modules along that wall; a steam head low on the \
     start end wall across the room from the bench, and its control 1.5 m up on the far wall; and, where a \
     Riviera floor is under the room, its falls to a centre drain (¼ in per ft). Returns the generator's design \
     volume by one maker's factors (`material`: tile, acrylic, glass or stone; `exterior_wall`). `bath.check` \
     reports a ceiling flatter than 1:6 or missing, a room higher than 8 ft and a steam head near a bench.",
    "Steam Room",
    crate::bath_layouts::SteamRoomParams,
    crate::bath_layouts::SteamRoom,
    crate::bath_layouts::steam_room
);

edit_command!(
    BathElevations,
    "bath.elevations",
    "Make a bathroom's wall elevations",
    "Makes an interior elevation of each wall of the room around `point`, closed by walls (ARC-BATH-018): each \
     view stands just inside the opposite wall, looks at its wall, is as wide as the room and cropped to it from \
     the floor to the walls' top, at 1:`scale` (default 1:25), named `name - North` and so on by the way it \
     looks. With `sheet` (default true) the four go on a new A3 sheet, two by two.",
    "Bathroom Elevations",
    crate::bath_layouts::ElevationsParams,
    crate::bath_layouts::Elevations,
    crate::bath_layouts::elevations
);

edit_command!(
    BathSchedules,
    "bath.schedules",
    "Make the bathroom schedules",
    "Makes a plumbing fixture schedule (each room's fixtures by type, with their drainage and water supply \
     fixture units from their connectors, and totals) and a bathroom accessories schedule (furniture and \
     accessories by room and type) (ARC-BATH-018); with `sheet_id` they are placed on that sheet as well.",
    "Bathroom Schedules",
    crate::bath_layouts::SchedulesParams,
    crate::bath_layouts::Schedules,
    crate::bath_layouts::schedules
);

edit_command!(
    TileCreate,
    "tile.create",
    "Set out tiles on a wall or floor",
    "Lays tiles on a wall's face (`wall_id`, the side `point` is on, default the interior; `from`/`to` along \
     its location line and `bottom`/`top` above its level, default the whole face) or a floor's top \
     (`floor_id`, square to its outline's first edge) (ARC-BATH-020). Tiles are `tile` wide and high \
     (default 300 × 600 mm on walls, 600 × 600 on floors) with `joint` between them (3 mm, 5 mm), set out \
     from `datum`: `centred` (a tile on the middle, equal cuts both ends), `corner` (a full tile at the start \
     and bottom) or `end_corner`; `pattern` `stack` or `half_bond`. Pieces under 10 mm are left out. The \
     layout is an IfcCovering (CLADDING or FLOORING) that follows its wall or floor; its full and cut tiles \
     show in plans, elevations and 3D, and `tile.summary` counts them.",
    "Tile Layout",
    crate::tiles::CreateParams,
    ElementId,
    crate::tiles::create
);

read_command!(
    TileSummary,
    "tile.summary",
    "Count tile layouts' tiles",
    "For each tile layout (or those given): its tile and size, full and cut tiles, the tiles to order with \
     its waste allowance (every piece takes a tile, then the allowance, rounded up) and the area tiled \
     (ARC-BATH-020).",
    crate::tiles::SummaryParams,
    Vec<crate::tiles::SummaryRow>,
    crate::tiles::summary
);
