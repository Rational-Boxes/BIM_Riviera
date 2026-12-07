// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Architecture and later-added commands, split by discipline.
//!
//! This module was one 8,900-line file of thin registration shims — one
//! `edit_command!`/`read_command!` invocation per command, each delegating to a
//! function in the owning domain module (`crate::walls`, `crate::beams`, …).
//! The shims now live in per-discipline submodules so a change lands next to
//! the other commands of its discipline instead of inside one monolith:
//!
//! - `structure_frames`, `structure_analysis`, `structure_steel`,
//!   `structure_reinforcement` — structure (DM-STR discipline)
//! - `architecture_walls`, `architecture_roofs`, `architecture_enclosures` —
//!   architectural shell and glazed enclosures
//! - `interiors` — bathrooms, pools and fit-out
//! - `transport` — lifts, escalators and guideway transport
//! - `site` — toposolids, alignments, locations, masses
//! - `organisation` — groups, datums, libraries and model organisation
//! - `documentation` — views, areas, publish sets and checking rules
//!
//! Registration order is not observable (the registry is keyed by command name
//! in a `BTreeMap`), so each submodule registers only its own commands and
//! [`register`] calls them in turn. Registered with the core commands by
//! [`crate::builtin::register`]. The first commands added here were wall
//! openings and shafts (ARC-OPEN-003, ARC-OPEN-004).

use crate::command::{CommandContext, CommandMeta, CommandRegistry, Effect};
use crate::error::Result;

macro_rules! edit_command {
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, $txn:literal, [$($eff:expr),*], $params:ty, $out:ty, $f:expr) => {
        #[derive(Debug)]
        struct $ty;

        impl Command for $ty {
            type Params = $params;
            type Output = $out;
            const META: CommandMeta = CommandMeta {
                name: $name,
                version: 1,
                summary: $summary,
                description: $desc,
                effects: &[$($eff),*],
                transaction_name: $txn,
            };

            fn run(&self, cx: &mut CommandContext<'_>, p: $params) -> Result<$out> {
                let f: fn(&mut crate::txn::Transaction<'_>, $params) -> Result<$out> = $f;
                f(cx.edit()?, p)
            }
        }
    };
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, $txn:literal, $params:ty, $out:ty, $f:expr) => {
        edit_command!($ty, $name, $summary, $desc, $txn, [Effect::Edit], $params, $out, $f);
    };
}

pub(crate) use edit_command;

macro_rules! read_command {
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, [$($eff:expr),*], $params:ty, $out:ty, $f:expr) => {
        #[derive(Debug)]
        struct $ty;

        impl Command for $ty {
            type Params = $params;
            type Output = $out;
            const META: CommandMeta = CommandMeta {
                name: $name,
                version: 1,
                summary: $summary,
                description: $desc,
                effects: &[$($eff),*],
                transaction_name: "",
            };

            fn run(&self, cx: &mut CommandContext<'_>, p: $params) -> Result<$out> {
                let f: fn(&crate::store::Store, $params) -> Result<$out> = $f;
                f(cx.store(), p)
            }
        }
    };
    ($ty:ident, $name:literal, $summary:literal, $desc:literal, $params:ty, $out:ty, $f:expr) => {
        read_command!($ty, $name, $summary, $desc, [Effect::Read], $params, $out, $f);
    };
}

pub(crate) use read_command;

mod structure_frames;
mod structure_analysis;
mod structure_steel;
mod structure_reinforcement;
mod architecture_walls;
mod architecture_roofs;
mod architecture_enclosures;
mod interiors;
mod transport;
mod site;
mod organisation;
mod documentation;

pub(crate) fn register(registry: &mut CommandRegistry) {
    structure_frames::register(registry);
    structure_analysis::register(registry);
    structure_steel::register(registry);
    structure_reinforcement::register(registry);
    architecture_walls::register(registry);
    architecture_roofs::register(registry);
    architecture_enclosures::register(registry);
    interiors::register(registry);
    transport::register(registry);
    site::register(registry);
    organisation::register(registry);
    documentation::register(registry);
}
