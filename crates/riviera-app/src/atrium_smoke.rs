// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Atrium smoke providers (survey §6.3): Lua plugins with `capability = "atrium_smoke"` and a
//! `smoke(input)` function, dispatched from `atrium.check` when the caller names one
//! (`smoke_by`). Without a provider the built-in NFPA 92B plume answers, unchanged.
//!
//! A provider runs against the same read-only host as connection design providers: it gets
//! the distilled [`SmokeInput`] and returns a typed [`SmokeOutput`], validated in Rust.

use riviera_core::atriums::{self, CheckParams as AtriumCheckParams, Report, SmokeOutput};
use riviera_core::{Caller, CommandMeta, Effect, Error, HostCommand, Result};
use riviera_lua::{Form, Host, Plugin};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::App;

/// The host a smoke provider runs against: nothing in the model can be changed or read.
struct ReadOnly {
    output: Vec<String>,
}

impl Host for ReadOnly {
    fn execute(&mut self, command: &str, _: Value) -> std::result::Result<Value, Error> {
        Err(Error::new(
            "atrium_smoke.read_only",
            format!("an atrium smoke provider cannot run commands ({command})"),
        ))
    }
    fn commands(&self) -> Vec<String> {
        Vec::new()
    }
    fn form(&mut self, _: &Form, _: &Map<String, Value>, _: Option<&str>) -> Option<Map<String, Value>> {
        None
    }
    fn parse_length(&self, _: &str) -> std::result::Result<f64, String> {
        Err("no units in a provider".into())
    }
    fn print(&mut self, text: &str) {
        self.output.push(text.to_owned());
    }
}

fn providers(app: &App) -> Vec<Plugin> {
    app.plugins().into_iter().filter(|p| p.capability.as_deref() == Some("atrium_smoke")).collect()
}

fn provider(app: &App, id: &str) -> Result<Plugin> {
    providers(app).into_iter().find(|p| p.name == id).ok_or_else(|| Error::new("atrium_smoke.no_provider", format!("no atrium smoke provider `{id}`")))
}

fn ask(p: &Plugin, input: &atriums::SmokeInput) -> Result<SmokeOutput> {
    let mut host = ReadOnly { output: Vec::new() };
    let arg = serde_json::to_value(input).expect("serialises");
    let dir = p.path.as_ref().and_then(|f| f.parent());
    let v = riviera_lua::call(&mut host, &p.source, &p.name, dir, "smoke", &arg)
        .map_err(|e| Error::new("atrium_smoke.provider_failed", format!("{}: {}", p.name, e.message)))?;
    serde_json::from_value(v).map_err(|e| Error::new("atrium_smoke.bad_answer", format!("{} answered in an unexpected form: {e}", p.name)))
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ProviderInfo {
    pub id: String,
    pub title: String,
    pub description: String,
    pub codes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

pub(crate) struct ProvidersList;

impl HostCommand for ProvidersList {
    type Host = App;
    type Params = Option<Value>;
    type Output = Vec<ProviderInfo>;
    const META: CommandMeta = CommandMeta {
        name: "atrium_smoke.providers",
        version: 1,
        summary: "Atrium smoke providers",
        description: "The atrium smoke providers: Lua plugins with `capability = \"atrium_smoke\"` and a \
                      `smoke(input)` function (the built-in sample among them), with the methods each offers. \
                      `atrium.check` with `smoke_by` checked by one instead of the built-in NFPA 92B plume.",
        effects: &[Effect::Read],
        transaction_name: "",
    };
    fn run(&self, app: &mut App, _: &Caller, _: Option<Value>) -> Result<Vec<ProviderInfo>> {
        Ok(providers(app)
            .into_iter()
            .map(|p| ProviderInfo { id: p.name, title: p.title, description: p.description, codes: p.codes, version: p.version })
            .collect())
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct CheckWithProviderParams {
    #[serde(flatten)]
    pub base: AtriumCheckParams,
    /// A smoke provider from `atrium_smoke.providers` (built-in sample by default when set);
    /// omitted, the built-in plume answers (the ordinary `atrium.check`).
    #[serde(default)]
    pub smoke_by: Option<String>,
}

/// `atrium.check` goes through this host command when `smoke_by` is given: same reports,
/// smoke numbers and provider findings from the named Lua provider.
pub(crate) struct Check;

impl HostCommand for Check {
    type Host = App;
    type Params = CheckWithProviderParams;
    type Output = Vec<Report>;
    const META: CommandMeta = CommandMeta {
        name: "atrium.check",
        version: 1,
        summary: "Check atriums",
        description: "For each atrium (or one): the storeys open to it, its height, area and volume, IBC 404's \
                      requirements, and the smoke plume for a design `fire` (default 5,000 kW) with the layer held \
                      `clearance` (6 ft) above the highest walkway open to it. With `smoke_by`, a Lua atrium \
                      smoke provider (`atrium_smoke.providers`) answers the plume instead of the built-in \
                      NFPA 92B (1991) method.",
        effects: &[Effect::Read],
        transaction_name: "",
    };
    fn run(&self, app: &mut App, _: &Caller, p: CheckWithProviderParams) -> Result<Vec<Report>> {
        let Some(id) = &p.smoke_by else {
            // Built-in method (registered as the core command too; routed here so one
            // command owns both paths).
            let doc = app.active().ok_or_else(|| Error::new("document.none", "no document is open"))?;
            let store = app.get(doc)?.doc.store().clone();
            return atriums::check(&store, Some(p.base));
        };
        let plugin = provider(app, id)?;
        let doc = app.active().ok_or_else(|| Error::new("document.none", "no document is open"))?;
        let store = app.get(doc)?.doc.store().clone();
        let mut reports = atriums::check(&store, Some(p.base.clone()))?;
        let inputs = atriums::smoke_inputs(&store, Some(p.base))?;
        for report in &mut reports {
            let Some((_, input)) = inputs.iter().find(|(eid, _)| *eid == report.atrium) else { continue };
            let out = ask(&plugin, input)?;
            // Replace the built-in smoke section (its findings are the trailing ones the
            // provider now answers).
            let built = atriums::builtin_smoke(input);
            let built_rules: Vec<&str> = built.findings.iter().map(|f| f.rule.as_str()).collect();
            while report.findings.last().is_some_and(|f| built_rules.contains(&f.rule.as_str())) {
                report.findings.pop();
            }
            report.smoke = out.smoke;
            report.findings.extend(out.findings);
        }
        Ok(reports)
    }
}
