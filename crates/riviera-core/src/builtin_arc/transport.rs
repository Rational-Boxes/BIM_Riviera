// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Vertical and horizontal transport commands: elevators, escalators, stairlifts, inclined elevators, funiculars, APM, ropeways, fare gates and egress platforms. Thin registration shims over the domain modules; see `crate::builtin_arc` for the split layout.

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;
use crate::id::ElementId;

use super::{edit_command, read_command};

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add(VtRulePacks),
        registry.add(VtSetRulePacks),
        registry.add(VtAddRulePack),
        registry.add(VtRemoveRulePack),
        registry.add(ElevatorSize),
        registry.add(ElevatorCreate),
        registry.add(ElevatorList),
        registry.add(ElevatorDelete),
        registry.add(ElevatorCheck),
        registry.add(EscalatorSize),
        registry.add(EscalatorCreate),
        registry.add(EscalatorList),
        registry.add(EscalatorDelete),
        registry.add(EscalatorCheck),
        registry.add(StairliftCreate),
        registry.add(StairliftList),
        registry.add(StairliftDelete),
        registry.add(StairliftCheck),
        registry.add(ElevatorTraffic),
        registry.add(EscalatorTraffic),
        registry.add(EgressRoute),
        registry.add(EgressDrawRoute),
        registry.add(EgressPlatformClearing),
        registry.add(ElevatorSetEgressRole),
        registry.add(FareLineCreate),
        registry.add(FareLineList),
        registry.add(ElevatorCheckLobbies),
        registry.add(InclinedElevatorCreate),
        registry.add(InclinedElevatorList),
        registry.add(InclinedElevatorCheck),
        registry.add(FunicularCreate),
        registry.add(FunicularList),
        registry.add(FunicularCheck),
        registry.add(ApmGuideway),
        registry.add(ApmStation),
        registry.add(ApmList),
        registry.add(ApmCheck),
        registry.add(RopewayLine),
        registry.add(RopewayList),
        registry.add(RopewayCheck),
    ];
    for r in results {
        r.expect("architecture commands are valid");
    }
}


read_command!(
    VtRulePacks,
    "vt.rule_packs",
    "List the vertical-transport rule packs",
    "Lists the vertical-transport rule packs the project can use (ARC-VT-001): the ones that ship (`us_ibc_ada`, \
     `us_a17`, `practice_us`, `en81`, `en81_70`, `england_adm`, `practice_en`), each replaced by a project pack \
     of its id, then the project's own; each with its layer, jurisdiction, edition and rules, whether it is in \
     use, and whether it ships with Riviera.",
    Option<crate::elevators::NoParams>,
    Vec<crate::elevators::PackInfo>,
    crate::elevators::list_rule_packs
);

edit_command!(
    VtSetRulePacks,
    "vt.set_rule_packs",
    "Choose the vertical-transport rule packs",
    "Chooses the vertical-transport rule packs the project uses, by id (ARC-VT-001); none to choose them from \
     the building code: the US packs under the IBC or IRC, England's under Approved Document K, the EN packs \
     otherwise.",
    "Vertical Transport Rules",
    crate::elevators::SetPacksParams,
    (),
    crate::elevators::set_rule_packs
);

edit_command!(
    VtAddRulePack,
    "vt.add_rule_pack",
    "Add a vertical-transport rule pack",
    "Adds a rule pack following `riviera.vt-rules-1` to the project (ARC-VT-001), replacing the project's or a \
     shipped pack of the same id. Returns its id.",
    "Add Vertical Transport Rules",
    crate::elevators::AddPackParams,
    String,
    crate::elevators::add_rule_pack
);

edit_command!(
    VtRemoveRulePack,
    "vt.remove_rule_pack",
    "Remove a vertical-transport rule pack",
    "Removes one of the project's own vertical-transport rule packs (ARC-VT-001); a shipped pack it replaced \
     comes back.",
    "Remove Vertical Transport Rules",
    crate::elevators::RemovePackParams,
    (),
    crate::elevators::remove_rule_pack
);

read_command!(
    ElevatorSize,
    "elevator.size",
    "Size an elevator",
    "Gives the sizes an elevator would get under the rule packs in use, without making it (ARC-VT-002): its rated \
     load and persons, car and door, hoistway, pit and overhead, the sizing pack they came from, and anything it \
     had to assume. Left out, the load is the smallest catalogue car that meets the accessibility packs and, \
     where one is needed (`storeys`), takes the stretcher.",
    crate::elevators::SizeParams,
    crate::elevators::Sized,
    crate::elevators::size_command
);

edit_command!(
    ElevatorCreate,
    "elevator.create",
    "Make an elevator",
    "Makes an elevator serving every level from `base_level` to `top_level` (ARC-VT-002), sized as \
     `elevator.size`: its car (an IfcTransportElement ELEVATOR) on the lowest level, a shaft opening from the \
     pit floor to the overhead that cuts every floor between, hoistway walls round it (unless `walls` is \
     false) and a sliding automatic landing entrance at each level. `point` is the middle of the hoistway's \
     inside front face; at rotation 0 the landing is toward -y.",
    "Elevator",
    crate::elevators::CreateParams,
    crate::elevators::Created,
    crate::elevators::create
);

read_command!(
    ElevatorList,
    "elevator.list",
    "List the elevators",
    "Lists the model's elevators (ARC-VT-002): each car, the levels it serves, its sizes and its members.",
    Option<crate::elevators::NoParams>,
    Vec<crate::elevators::ElevatorInfo>,
    crate::elevators::list
);

edit_command!(
    ElevatorDelete,
    "elevator.delete",
    "Delete an elevator",
    "Deletes an elevator, given its car or any member (ARC-VT-002): its landing entrances, hoistway walls, \
     shaft opening and car. Returns how many elements were deleted.",
    "Delete Elevator",
    crate::elevators::ElevatorParams,
    usize,
    crate::elevators::delete
);

read_command!(
    ElevatorCheck,
    "elevator.check",
    "Check elevators against the rule packs",
    "Checks elevators against the vertical-transport rule packs in use (ARC-VT-004): car area against rated \
     load, accessible car and door sizes, and that an elevator serving every floor takes the stretcher. A \
     finding from a recommended pack or an advisory rule is a note. Intrusions into hoistways and landings \
     are reported by `clearance.check`.",
    Option<crate::elevators::CheckParams>,
    Vec<crate::elevators::Finding>,
    crate::elevators::check
);

read_command!(
    EscalatorSize,
    "escalator.size",
    "Size an escalator or moving walk",
    "Gives the sizes an escalator or moving walk would get under the rule packs in use, without making it \
     (ARC-VT-010): inclination, flat steps (the least the rules ask), handrail distances, truss width and depth, \
     pit depth, the lengths of its ends and incline, practical capacity, and planning estimates of its motor \
     power and support reactions. A horizontal walk needs its `length`.",
    crate::escalators::SizeParams,
    crate::escalators::Sized,
    crate::escalators::size_command
);

edit_command!(
    EscalatorCreate,
    "escalator.create",
    "Make an escalator or moving walk",
    "Makes an escalator from `base_level` up to `top_level`, or a moving walk (inclined between two levels, or \
     horizontal on one with its `length`) (ARC-VT-010): one transport element (IfcTransportElement ESCALATOR or \
     MOVINGWALKWAY) shaped from its rise, with a floor opening over its lower pit and another over its upper pit \
     and as far down the incline as the headroom reaches the upper floor. `point` is the middle of the truss's \
     lower end; at rotation 0 it rises toward +x.",
    "Escalator",
    crate::escalators::CreateParams,
    crate::escalators::Created,
    crate::escalators::create
);

read_command!(
    EscalatorList,
    "escalator.list",
    "List the escalators and moving walks",
    "Lists the model's escalators and moving walks with their sizes and openings (ARC-VT-010).",
    Option<crate::elevators::NoParams>,
    Vec<crate::escalators::Listed>,
    crate::escalators::list
);

edit_command!(
    EscalatorDelete,
    "escalator.delete",
    "Delete an escalator or moving walk",
    "Deletes an escalator or moving walk, given it or one of its floor openings, with its openings \
     (ARC-VT-010). Returns how many elements were deleted.",
    "Delete Escalator",
    crate::escalators::EscalatorParams,
    usize,
    crate::escalators::delete
);

read_command!(
    EscalatorCheck,
    "escalator.check",
    "Check escalators and moving walks against the rule packs",
    "Checks escalators and moving walks against the rule packs in use (ARC-VT-012): inclination (with a steeper \
     one allowed only for a low rise and slow speed), speed, flat steps at the landings, and step or pallet \
     width. A finding from an advisory rule is a note. Headroom, side clearance and landing zones are checked \
     by `clearance.check`.",
    Option<crate::escalators::CheckParams>,
    Vec<crate::escalators::Finding>,
    crate::escalators::check
);

edit_command!(
    StairliftCreate,
    "stairlift.create",
    "Make a stairlift or platform stairlift on a stair",
    "Makes a seated stairlift or an inclined wheelchair platform lift on one `side` of a Riviera stair (left or \
     right going up) (ARC-VT-013), sized from the rule packs in use: one transport element (IfcTransportElement \
     USERDEFINED STAIRLIFT or INCLINEDPLATFORMLIFT) with its rail along the stair, down to the floor before \
     the first riser and on past the top nosing, and the unit parked at the bottom. A platform lift takes its \
     `family` (`straight`, or `curved` for a stair that turns, chosen by default) and a `platform` size from it. \
     `stair_use` (dwelling, exit or other) and `occupants` choose the width the stair must keep beside the \
     folded unit; `parks_clear` marks a rail end that parks the unit clear of the stair.",
    "Stairlift",
    crate::stairlifts::CreateParams,
    crate::stairlifts::Created,
    crate::stairlifts::create
);

read_command!(
    StairliftList,
    "stairlift.list",
    "List the stairlifts",
    "Lists the model's stairlifts and platform stairlifts with their stairs and sizes (ARC-VT-013).",
    Option<crate::elevators::NoParams>,
    Vec<crate::stairlifts::Listed>,
    crate::stairlifts::list
);

edit_command!(
    StairliftDelete,
    "stairlift.delete",
    "Delete a stairlift",
    "Deletes a stairlift or platform stairlift with its own type (ARC-VT-013). Returns how many elements were deleted.",
    "Delete Stairlift",
    crate::stairlifts::StairliftParams,
    usize,
    crate::stairlifts::delete
);

read_command!(
    StairliftCheck,
    "stairlift.check",
    "Check stairlifts and their stairs against the rule packs",
    "Checks stairlifts and their stairs against the rule packs in use (ARC-VT-015): the width the stair keeps \
     beside the folded or parked unit (by stair use and occupants), units in exit enclosures, platform size and \
     speed, and the generic model's incline range, longest straight rail, recommended stair width and \
     inside-bend width. A finding from a recommended pack or an advisory rule is a note. The running envelope, \
     head box and landings are checked by `clearance.check`.",
    Option<crate::stairlifts::CheckParams>,
    Vec<crate::stairlifts::Finding>,
    crate::stairlifts::check
);

read_command!(
    ElevatorTraffic,
    "elevator.traffic",
    "Up-peak traffic of the elevator groups",
    "Calculates each group of elevators' up-peak (ARC-VT-018): every group of passenger elevators serving the \
     same levels at the same speed with the same car, or the `elevators` given as one group, from the lowest level served. Average passengers \
     (the pack's loading × the lesser of persons by mass and by car area for the `building_use`), probable \
     stops, highest reversal floor, round-trip time, average interval, handling capacity per 5 minutes and as \
     a share of the `population` (estimated from the floors served for offices when omitted), average waiting \
     time, and whether the use's targets are met (more where another group serves the same floors). Every \
     coefficient can be given; the defaults are the pack's and flagged for expert review.",
    Option<crate::traffic::TrafficParams>,
    Vec<crate::traffic::Group>,
    crate::traffic::elevator_traffic
);

read_command!(
    EscalatorTraffic,
    "escalator.traffic",
    "Escalator and walk capacity against a demand",
    "Compares the practical capacity of the escalators and walks carrying people `up` and `down` with each \
     direction's peak `demand` in persons an hour (ARC-VT-019), by default with the largest unit each way out \
     of service (`one_out`).",
    crate::traffic::EscalatorTrafficParams,
    crate::traffic::EscalatorTraffic,
    crate::traffic::escalator_traffic
);

read_command!(
    EgressRoute,
    "egress.route",
    "Egress route across levels",
    "The quickest route from `start` to `end`, each a point on a level (ANA-ROUTE-004): on each level the \
     shortest walk round its obstacles (the path-of-travel engine and settings), between levels the stairs \
     (at the stair speed along their flights), and escalators too where the egress `mode` counts them \
     (`nfpa130`, `scdf`; ARC-VT-021). Returns the legs walked on each level, the stairs and escalators taken, \
     and the total length and time.",
    crate::egress_route::RouteParams,
    crate::egress_route::Route,
    crate::egress_route::route
);

edit_command!(
    EgressDrawRoute,
    "egress.draw_route",
    "Draw an egress route across levels",
    "Finds the route as `egress.route` does and draws each leg as a path of travel in the first floor plan of \
     its level (ANA-ROUTE-004), with its length and time; `path_of_travel.update` works them out again after \
     the model changes. Returns the route and the paths drawn.",
    "Draw Egress Route",
    crate::egress_route::RouteParams,
    crate::egress_route::Drawn,
    crate::egress_route::draw
);

read_command!(
    EgressPlatformClearing,
    "egress.platform_clearing",
    "Platform clearing times (NFPA 130)",
    "NFPA 130's two tests for a station platform (ANA-ROUTE-005): its occupant load through the stairs (and \
     escalators, worst unit out, at most half) leaving it within 4 minutes, and from its most remote point to a \
     point of safety (walked at 37.7 m/min, stairs 15 m/min up and 18 down, plus the wait at the exits) within 6.",
    crate::egress_route::ClearingParams,
    crate::egress_route::Clearing,
    crate::egress_route::platform_clearing
);

edit_command!(
    ElevatorSetEgressRole,
    "elevator.set_egress_role",
    "Set an elevator's part in an evacuation",
    "Marks an elevator as an occupant evacuation elevator (IBC 3008, EN 81-76), which `egress.route` may take \
     with `lifts`, or a fire service access elevator (IBC 3007, EN 81-72; IFC's FireFightingLift), or neither \
     (ANA-ROUTE-006).",
    "Elevator Egress Role",
    crate::elevators::EgressRoleParams,
    crate::elevators::EgressRole,
    crate::elevators::set_egress_role
);

edit_command!(
    FareLineCreate,
    "fare_line.create",
    "Create a fare line",
    "A row of fare gates on a level (ARC-VT-022), from `start` toward `toward`: `wide` wide gates first \
     (default 1, 0.9 m), `count` gates of `kind` (tripod 0.5 m, paddle 0.6 m, wide, emergency 1.0 m), then \
     `emergency` emergency gates, with 0.3 × 1.6 × 1.0 m cabinets either side of each aisle. Its evacuation \
     capacity is 25 a minute a turnstile, 50 a gate under 850 mm, 80 a minute per metre of a wider one (SCDF \
     CPFPRTS Table 2.2.3i). Paths of travel walk its aisles; platform clearing adds the wait at it.",
    "New Fare Line",
    crate::fare_gates::CreateParams,
    crate::fare_gates::Created,
    crate::fare_gates::create
);

read_command!(
    FareLineList,
    "fare_line.list",
    "List the fare lines",
    "Lists the model's fare lines (ARC-VT-022): each one's level, start, direction, aisles, length and \
     evacuation capacity.",
    Option<crate::fare_gates::NoParams>,
    Vec<crate::fare_gates::Info>,
    crate::fare_gates::list
);

read_command!(
    ElevatorCheckLobbies,
    "elevator.check_lobbies",
    "Check evacuation elevator lobbies",
    "For each occupant evacuation elevator on each floor it serves (ANA-ROUTE-007): the room in front of its \
     landing is its lobby (none is a problem, IBC 3008.6); it holds a quarter of the floor's occupant load \
     (`occupants`, or the floors on the level at `load_factor` m² a person, default 13.94) at 0.28 m² a \
     person and a 0.76 × 1.22 m wheelchair space for each 50 or part of 50 (IBC 3008.6.3); and an exit \
     stair's end on the floor lies within 3 m of it (direct access, IBC 3008.6.2).",
    Option<crate::lift_lobbies::CheckParams>,
    Vec<crate::lift_lobbies::Lobby>,
    crate::lift_lobbies::check
);

edit_command!(
    InclinedElevatorCreate,
    "inclined_elevator.create",
    "Create an inclined elevator",
    "A car on a straight track up a slope from a landing on one level to one on a higher level (ARC-VT-023): \
     the track as an alignment rising between them, and the rails, the car parked at the bottom and the spring \
     buffer as one transport object (ELEVATOR, \"InclinedElevator\"). `size` small (3 × 3 ft) … ada (5 × 5 ft) … \
     hdxl (5 × 8 ft), `use` residential or commercial (its capacity), `enclosure` open (42 in) or enclosed \
     (75 in), `drive` wd, wdx, clx or wdd, track width 914 or 1219 mm, speed 0.25 m/s. Level landings at both \
     gates are virtual volumes for Check Clearances.",
    "New Inclined Elevator",
    crate::inclined_elevators::CreateParams,
    crate::inclined_elevators::Created,
    crate::inclined_elevators::create
);

read_command!(
    InclinedElevatorList,
    "inclined_elevator.list",
    "List the inclined elevators",
    "Lists the model's inclined elevators (ARC-VT-023): their landings, track, car, drive, length, rise, angle \
     and trip time.",
    Option<crate::inclined_elevators::NoParams>,
    Vec<crate::inclined_elevators::Info>,
    crate::inclined_elevators::list
);

read_command!(
    InclinedElevatorCheck,
    "inclined_elevator.check",
    "Check inclined elevators",
    "Checks each inclined elevator (ARC-VT-023): an incline below 70° (A17.1 5.1), the drive's longest track and \
     heaviest load, and the accessible car (5 × 5 ft, 36 in door) on an accessible route. Clearances at its \
     landings are in Check Clearances.",
    Option<crate::inclined_elevators::NoParams>,
    Vec<crate::inclined_elevators::Finding>,
    crate::inclined_elevators::check
);

edit_command!(
    FunicularCreate,
    "funicular.create",
    "Create a funicular",
    "Two counterbalanced cars on one haul rope along an alignment (ARC-VT-024), from its start (the bottom \
     station) to its end (the top station), up its curves and rising profile: `layout` abt_loop (two rails \
     with an Abt passing loop half way, the default) or four_rail; gauge (default 1 m), cars (12 m long, the \
     gauge + 1.2 m wide, 3 m high; 60 persons; level or stepped floors), speed (5 m/s) and the stop at each \
     station (60 s). Reports the track along the slope, the rise, the steepest grade, the trip and the capacity \
     each way. The rails, both cars and the drive house at the top are one transport object.",
    "New Funicular",
    crate::funiculars::CreateParams,
    crate::funiculars::Created,
    crate::funiculars::create
);

read_command!(
    FunicularList,
    "funicular.list",
    "List the funiculars",
    "Lists the model's funiculars (ARC-VT-024): alignment, layout, gauge, cars, track length, rise, steepest \
     grade, passing loop, trip and capacity.",
    Option<crate::inclined_elevators::NoParams>,
    Vec<crate::funiculars::Info>,
    crate::funiculars::list
);

read_command!(
    FunicularCheck,
    "funicular.check",
    "Check funiculars",
    "Checks each funicular (ARC-VT-024): a gauge outside the reference lines' 762–1524 mm (a note), its capacity \
     each way against `demand` persons an hour, and a note where there is no evacuation walkway.",
    Option<crate::funiculars::CheckParams>,
    Vec<crate::funiculars::Finding>,
    crate::funiculars::check
);

edit_command!(
    ApmGuideway,
    "apm.guideway",
    "Create an APM guideway",
    "An automated people mover's guideway along an alignment (ARC-VT-025): a deck of 1 or 2 `lanes` \
     (default 2, `track_separation` 4.75 m apart) with an emergency walkway (default on), each lane's \
     3.66 m wide, 3.6 m high dynamic envelope kept clear for Check Clearances.",
    "New APM Guideway",
    crate::apm::GuidewayParams,
    crate::apm::GuidewayCreated,
    crate::apm::create_guideway
);

edit_command!(
    ApmStation,
    "apm.station",
    "Create an APM station",
    "A station on an APM guideway at a chainage (ARC-VT-026): side platforms outside the lanes or a centre \
     platform between two lanes far enough apart, as long as the train (`cars` × 12.2 m) and 6 m, at the \
     vehicle floor 1 m above the running surface, with the train standing at it; platform screen doors \
     (default on).",
    "New APM Station",
    crate::apm::StationParams,
    crate::apm::StationCreated,
    crate::apm::create_station
);

read_command!(
    ApmList,
    "apm.list",
    "List the APM guideways",
    "Lists the model's APM guideways and their stations in chainage order (ARC-VT-025, ARC-VT-026).",
    Option<crate::apm::NoParams>,
    Vec<crate::apm::GuidewayInfo>,
    crate::apm::list
);

read_command!(
    ApmCheck,
    "apm.check",
    "Check APM guideways and service",
    "Checks each APM guideway (ARC-VT-025/026): curve radii (91 m mainline, 46 m least), grades (6 % between \
     stations, level in them), stations on curves; and the line's capacity each way, 3600 ÷ `headway` × `cars` \
     × `passengers`, against `demand`, with headways under 90 s noted.",
    Option<crate::apm::CheckParams>,
    crate::apm::Check,
    crate::apm::check
);

edit_command!(
    RopewayLine,
    "ropeway.line",
    "Create a ropeway line",
    "A monocable detachable gondola (MGD) along an alignment of straight legs (ARC-VT-027): terminal stations at \
     its ends and an angle station at each corner, towers spaced evenly along each leg at most `tower_spacing` \
     apart (default 152 m) and `tower_height` (18.3 m) above the ground (the site's toposolids, or the level), \
     and the two directions' ropes `gauge` (6.4 m) apart sagging 4 % of each span when loaded. Reports each \
     span's least cabin clearance to the ground, the rope's turn over each tower, the capacity each way \
     (3600 × `cabin_capacity` ÷ `headway`) and the trip time.",
    "New Ropeway",
    crate::ropeways::CreateParams,
    crate::ropeways::Created,
    crate::ropeways::create
);

read_command!(
    RopewayList,
    "ropeway.list",
    "List the ropeways",
    "Lists the model's ropeways (ARC-VT-027): supports, spans with their sag and clearances, the rope's turn \
     over each tower, length, capacity and trip.",
    Option<crate::inclined_elevators::NoParams>,
    Vec<crate::ropeways::Info>,
    crate::ropeways::list
);

read_command!(
    RopewayCheck,
    "ropeway.check",
    "Check ropeways",
    "Checks each ropeway (ARC-VT-027): the loaded cabin's clearance to the ground in every span (RM2: 4 m, \
     2.5 m on spans under 200 m), the highest overflight (a note for the rescue concept) and the capacity each \
     way against `demand`.",
    Option<crate::ropeways::CheckParams>,
    Vec<crate::ropeways::Finding>,
    crate::ropeways::check
);
