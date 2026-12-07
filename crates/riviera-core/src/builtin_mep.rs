// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! MEP commands, split by sub-discipline.
//!
//! This module was one 2,849-line file of thin registration shims — one
//! `edit_command!`/`read_command!` invocation per command over the MEP domain
//! modules. The shims now live in per-discipline submodules:
//!
//! - `mep_systems` — connectors, system types/systems, networks, equipment
//! - `mep_runs` — duct/pipe run routing, sizing, slopes, flex, coverings
//! - `mep_electrical` — distribution, panels, circuits, cables, lighting
//! - `mep_hvac` — mechanical settings/spaces, hydronics, sprinklers, loads
//! - `mep_environment` — energy, daylight, solar, carbon, gbXML
//! - `project_data` — globals, classification, space types, product docs
//!
//! Registration order is not observable (the registry is keyed by command
//! name in a `BTreeMap`), so each submodule registers only its own commands
//! and [`register`] calls them in turn. Registered with the core commands by
//! [`crate::builtin::register`].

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

mod mep_systems;
mod mep_runs;
mod mep_electrical;
mod mep_hvac;
mod mep_environment;
mod project_data;

pub(crate) fn register(registry: &mut CommandRegistry) {
    mep_systems::register(registry);
    mep_runs::register(registry);
    mep_electrical::register(registry);
    mep_hvac::register(registry);
    mep_environment::register(registry);
    project_data::register(registry);
}
