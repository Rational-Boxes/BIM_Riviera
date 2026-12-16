// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Core commands: undo and redo (DM-TXN-002), identity and versions (DM-ID-001, DM-ID-002) and
//! registry introspection (DM-CMD-001).
//!
//! `registry.execute` is [`CommandRegistry::execute`] itself; the Lua and MCP layers expose it as
//! `riviera.run` and `run_command`. The `txn.*` primitives are exposed by the Lua layer, which
//! holds a transaction open across script calls.

use std::time::UNIX_EPOCH;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::command::{Command, CommandContext, CommandMeta, CommandRegistry, CommandSpec, Effect};
use crate::document::{ChangedSince, ModelVersion, UndoScope};
use crate::error::{Error, Result};
use crate::id::{ElementId, ElementRef, GlobalId};
use crate::origin::{Caller, Origin, Permission, Source};

mod modify_commands;

pub(crate) fn register(registry: &mut CommandRegistry) {
    let results = [
        registry.add_direct(EditUndo),
        registry.add_direct(EditRedo),
        registry.add(EditHistory),
        registry.add(ModelVersionCmd),
        registry.add(ElementChangedSince),
        registry.add(ElementGetIds),
        registry.add(ElementFindByGuid),
        registry.add(ElementDelete),
        registry.add(RegistryList),
        registry.add(RegistryDescribe),
        registry.add(UnitsGet),
        registry.add(UnitsSetFormat),
        registry.add(UnitsSetPreset),
        registry.add(UnitsSetNumberFormat),
        registry.add(UnitsFormat),
        registry.add(UnitsParse),
        registry.add(ParamGet),
        registry.add(ParamSet),
        registry.add(ParamSetMany),
        registry.add(ParamClear),
        registry.add(ParamList),
        registry.add(ParamDefinition),
        registry.add(ParamProjectAdd),
        registry.add(ParamProjectModify),
        registry.add(ParamProjectRemove),
        registry.add(ParamSetIfcHome),
        registry.add(WallCreate),
        registry.add(WallSetLocation),
        registry.add(WallSetConstraints),
        registry.add(WallSetJoinAllowed),
        registry.add(WallFlip),
        registry.add(ViewCreate3d),
        registry.add(ViewList),
        registry.add(ViewGet),
        registry.add(ViewAnnotations3d),
        registry.add(ViewSet3dAnnotations),
        registry.add(ViewApplyViewpoint),
        registry.add(BcfPutTopic),
        registry.add(BcfUpdateTopic),
        registry.add(BcfAddComment),
        registry.add(BcfPutViewpoint),
        registry.add(BcfDeleteTopic),
        registry.add(BcfList),
        registry.add(BcfGet),
        registry.add(BcfMergeTopics),
        registry.add(BcfLists),
        registry.add(BcfSnapshot),
        registry.add(ViewRename),
        registry.add(ViewDuplicate),
        registry.add(ViewDelete),
        registry.add(ViewSetCamera),
        registry.add(ViewSetSectionBox),
        registry.add(ViewSetSlicePlanes),
        registry.add(WallJoinsQuery),
        registry.add(LevelCreate),
        registry.add(LevelSetElevation),
        registry.add(LevelRename),
        registry.add(LevelList),
        registry.add(GridCreate),
        registry.add(GridRename),
        registry.add(GridSetCurve),
        registry.add(GridList),
        registry.add(TypeList),
        registry.add(TypeDuplicate),
        registry.add(TypeRename),
        registry.add(TypeSetParam),
        registry.add(ElementSetType),
        registry.add(DoorPlace),
        registry.add(WindowPlace),
        registry.add(InsertFlipHand),
        registry.add(InsertFlipFacing),
        registry.add(InsertSetPosition),
        registry.add(InsertSetSill),
        registry.add(InsertSetSize),
    ];
    for r in results {
        r.expect("core commands are valid");
    }
    modify_commands::register(registry);
    crate::builtin_arc::register(registry);
    crate::builtin_mep::register(registry);
}

/// Arguments of a command that takes none.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoParams {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StepsParams {
    #[serde(default = "one")]
    #[schemars(range(min = 1))]
    pub steps: usize,
}

fn one() -> usize {
    1
}

/// MCP sessions below `full_scripting` may only undo their own items (DM-TXN-002).
fn undo_scope(caller: &Caller) -> UndoScope {
    match (&caller.origin.source, &caller.origin.session_id) {
        (Source::Mcp, Some(session)) if caller.permission < Permission::FullScripting => {
            UndoScope::Session(session.clone())
        }
        (Source::Mcp, None) if caller.permission < Permission::FullScripting => {
            UndoScope::Session(String::new())
        }
        _ => UndoScope::All,
    }
}

#[derive(Debug)]
struct EditUndo;

impl Command for EditUndo {
    type Params = StepsParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "edit.undo",
        version: 1,
        summary: "Undo the most recent operations",
        description: "Undoes the newest `steps` items in the undo history as one change.",
        effects: &[Effect::Edit],
        transaction_name: "Undo",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: StepsParams) -> Result<()> {
        let (scope, origin) = (undo_scope(cx.caller()), cx.caller().origin.clone());
        cx.direct_commit = Some(cx.document_mut()?.undo(p.steps, &scope, &origin)?);
        Ok(())
    }
}

#[derive(Debug)]
struct EditRedo;

impl Command for EditRedo {
    type Params = StepsParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "edit.redo",
        version: 1,
        summary: "Redo undone operations",
        description: "Redoes the next `steps` items in the redo history as one change.",
        effects: &[Effect::Edit],
        transaction_name: "Redo",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: StepsParams) -> Result<()> {
        let (scope, origin) = (undo_scope(cx.caller()), cx.caller().origin.clone());
        cx.direct_commit = Some(cx.document_mut()?.redo(p.steps, &scope, &origin)?);
        Ok(())
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct HistoryEntry {
    pub name: String,
    pub origin: Origin,
    /// Milliseconds since the Unix epoch.
    pub time: u64,
}

#[derive(Debug)]
struct EditHistory;

impl Command for EditHistory {
    type Params = NoParams;
    type Output = Vec<HistoryEntry>;
    const META: CommandMeta = CommandMeta {
        name: "edit.history",
        version: 1,
        summary: "List the undo history",
        description: "Lists undo items, newest first, with the origin of each.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, _: NoParams) -> Result<Vec<HistoryEntry>> {
        Ok(cx
            .document()?
            .undo_history()
            .map(|i| HistoryEntry {
                name: i.name.clone(),
                origin: i.origin.clone(),
                time: i
                    .time
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0),
            })
            .collect())
    }
}

#[derive(Debug)]
struct ModelVersionCmd;

impl Command for ModelVersionCmd {
    type Params = NoParams;
    type Output = ModelVersion;
    const META: CommandMeta = CommandMeta {
        name: "model.version",
        version: 1,
        summary: "Get the model version",
        description: "Returns the episode GUID and transaction counter, for cheap change detection.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, _: NoParams) -> Result<ModelVersion> {
        Ok(cx.document()?.version())
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangedSinceParams {
    pub version: ModelVersion,
}

#[derive(Debug)]
struct ElementChangedSince;

impl Command for ElementChangedSince {
    type Params = ChangedSinceParams;
    type Output = ChangedSince;
    const META: CommandMeta = CommandMeta {
        name: "element.changed_since",
        version: 1,
        summary: "List elements changed since a model version",
        description: "Returns changed and deleted elements; `stale_episode` means re-read everything.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ChangedSinceParams) -> Result<ChangedSince> {
        Ok(cx.document()?.changed_since(p.version))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetIdsParams {
    pub element_ids: Vec<ElementRef>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct IdPair {
    pub id: ElementId,
    pub guid: GlobalId,
}

#[derive(Debug)]
struct ElementGetIds;

impl Command for ElementGetIds {
    type Params = GetIdsParams;
    type Output = Vec<IdPair>;
    const META: CommandMeta = CommandMeta {
        name: "element.get_ids",
        version: 1,
        summary: "Get internal IDs and GUIDs",
        description: "Returns the internal ID and GUID of each element, given either form.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: GetIdsParams) -> Result<Vec<IdPair>> {
        let store = cx.store();
        p.element_ids
            .iter()
            .map(|r| {
                let e = store
                    .resolve(r)
                    .and_then(|id| store.get(id))
                    .ok_or_else(|| {
                        Error::new("element.not_found", "no such element")
                            .with_details(serde_json::json!({ "ref": r }))
                    })?;
                Ok(IdPair {
                    id: e.id(),
                    guid: e.guid().clone(),
                })
            })
            .collect()
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FindByGuidParams {
    pub guid: GlobalId,
}

#[derive(Debug)]
struct ElementFindByGuid;

impl Command for ElementFindByGuid {
    type Params = FindByGuidParams;
    type Output = Option<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "element.find_by_guid",
        version: 1,
        summary: "Find an element by GUID",
        description: "Returns the internal ID of the element with this GUID, or null.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: FindByGuidParams) -> Result<Option<ElementId>> {
        Ok(cx.store().find_by_guid(&p.guid))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeleteParams {
    pub element_ids: Vec<ElementRef>,
    /// Also delete the elements that cannot exist without these (instances of a deleted type,
    /// walls on a deleted level). With `false`, the command fails if there are any.
    #[serde(default = "yes")]
    pub confirm_dependents: bool,
}

fn yes() -> bool {
    true
}

/// Elements that depend on `id`: instances of a type, walls based on or bounded by a level, the
/// plan views of a level, the annotation of a view, the doors and windows of a wall and the
/// opening of a door or window.
pub fn dependents_of(store: &crate::store::Store, id: ElementId) -> Vec<ElementId> {
    let Some(guid) = store.get(id).map(|e| e.guid().as_str().to_owned()) else {
        return Vec::new();
    };
    store
        .iter()
        .filter(|e| {
            e.class
                .strip_prefix(crate::annotations::CLASS_PREFIX)
                .is_some_and(|rest| rest.starts_with(&format!("{guid}/")))
                || e.param("@type").and_then(serde_json::Value::as_str) == Some(guid.as_str())
                || e.param(crate::mesh_objects::PART_OF_KEY).and_then(serde_json::Value::as_str) == Some(guid.as_str())
                || crate::inserts::insert_recipe(e).is_some_and(|r| r.host == guid)
                || crate::mep_coverings::covering_recipe(e).is_some_and(|r| r.host == guid)
                || crate::floors::slab_recipe(e).is_some_and(|(_, r)| r.level == guid)
                || crate::system_zones::recipe(e).is_some_and(|r| r.level == guid)
                || crate::rooms::room_recipe(e).or_else(|| crate::mep_spaces::space_recipe(e)).is_some_and(|r| {
                    r.level == guid || r.upper_level.as_deref() == Some(guid.as_str())
                })
                || crate::railings::railing_recipe(e).is_some_and(|r| match r.path {
                    crate::railings::RailPath::Free { level, .. } => level == guid,
                    crate::railings::RailPath::Host { host, .. } => host == guid,
                    crate::railings::RailPath::Stair { stair, .. } => stair == guid,
                })
                || crate::railings::gate_of(e).is_some_and(|(r, _)| r == guid)
                || crate::dormers::dormer_of(e) == Some(guid.as_str())
                || crate::dormers::dormer_recipe(e).is_some_and(|r| r.roof == guid)
                || crate::stairs::stair_recipe(e).is_some_and(|r| {
                    r.base_level == guid || r.top == crate::stairs::StairTop::Level(guid.clone())
                })
                || crate::roofs::roof_recipe(e).is_some_and(|r| {
                    r.level == guid
                        || r.cutoff.as_ref().is_some_and(|c| c.level == guid)
                        || r.extrusion.as_ref().is_some_and(|x| {
                            crate::work_planes::host_of(&x.plane) == Some(guid.as_str())
                        })
                })
                || crate::inserts::opening_of(e).is_some_and(|i| i == guid)
                || crate::slab_openings::opening_recipe(e).is_some_and(|r| r.host == guid)
                || crate::skylights::skylight_recipe(e).is_some_and(|r| r.roof == guid)
                || crate::ramps::ramp_recipe(e).is_some_and(|r| r.extent.uses_level(&guid))
                || crate::curtain::curtain_recipe(e).is_some_and(|r| r.extent.uses_level(&guid))
                || crate::columns::column_recipe(e).is_some_and(|r| r.extent.uses_level(&guid))
                || crate::beams::beam_recipe(e)
                    .is_some_and(|r| r.level == guid || r.system.is_some_and(|s| s.system == guid))
                || crate::beams::system_recipe(e).is_some_and(|r| r.level == guid)
                || crate::beams::truss_recipe(e).is_some_and(|r| r.level == guid)
                || crate::foundations::uses(e, &guid)
                || crate::connections::uses(e, &guid)
                || crate::steel_fab::uses(e, &guid)
                || crate::steel_detail::uses(e, &guid)
                || crate::steel_cuts::uses(e, &guid)
                || crate::custom_connections::uses(e, &guid)
                || crate::precast::uses(e, &guid)
                || crate::precast_rebar::uses(e, &guid)
                || crate::precast_fabric::uses(e, &guid)
                || crate::precast_parts::uses(e, &guid)
                || crate::rebar::uses(e, &guid)
                || crate::rebar_systems::uses(e, &guid)
                || crate::rebar_docs::uses(store, e, &guid)
                || crate::rebar_edit::uses(e, &guid)
                || crate::analytical::uses(e, &guid)
                || crate::analytical_panels::uses(e, &guid)
                || crate::loads::uses(e, &guid)
                || crate::mesh_objects::mesh_object_recipe(e).is_some_and(|r| r.level == guid)
                || crate::model_lines::recipe(e)
                    .is_some_and(|r| crate::model_lines::uses(&r, &guid))
                || crate::slab_edges::recipe(e).is_some_and(|r| crate::slab_edges::uses(&r, &guid))
                || crate::groups::instance_of(e).as_deref() == Some(guid.as_str())
                || crate::in_place::void_recipe(e).is_some_and(|v| v.of == guid)
                || crate::room_separators::recipe(e).is_some_and(|r| r.level == guid)
                || crate::toposolids::recipe(e)
                    .is_some_and(|r| r.parent.as_deref() == Some(guid.as_str()))
                || crate::toposolids::cut_recipe(e).is_some_and(|c| c.of == guid)
                || crate::parts::depends_on(store, e, &guid)
                || crate::stair_marks::numbers_recipe(e)
                    .is_some_and(|n| n.stair == guid || n.view == guid)
                || crate::wall_sweeps::recipe(e).is_some_and(|r| {
                    r.level == guid || (r.walls.len() == 1 && crate::wall_sweeps::uses(&r, &guid))
                })
                || crate::constraints::data(e).is_some_and(|c| crate::constraints::uses(&c, &guid))
                || crate::path_arrays::path_array_recipe(e)
                    .is_some_and(|r| crate::path_arrays::uses(&r, &guid))
                || crate::planar_arrays::recipe(e)
                    .is_some_and(|r| crate::planar_arrays::uses(&r, &guid))
                || crate::pools::uses(e, &guid)
                || crate::slab_openings::shaft_recipe(e).is_some_and(|r| r.extent.uses_level(&guid))
                || crate::wall_openings::wall_opening_recipe(e)
                    .is_some_and(|r| r.host == guid || r.extent.uses_level(&guid))
                || crate::grids::grid_data(e).is_some_and(|g| {
                    g.system == guid || g.type_guid.as_deref() == Some(guid.as_str())
                })
                || crate::views::view_data(e)
                    .is_some_and(|v| v.level.as_deref() == Some(guid.as_str()))
                || crate::walls::wall_recipe(e).is_some_and(|r| {
                    r.base_level == guid
                        || r.top.get("level").and_then(serde_json::Value::as_str)
                            == Some(guid.as_str())
                })
        })
        .map(|e| e.id())
        .collect()
}

/// Everything `element.delete` removes with `ids`: the elements and, transitively, their
/// dependents, and grid systems whose last line goes.
pub fn delete_closure(
    store: &crate::store::Store,
    ids: &[ElementId],
) -> std::collections::BTreeSet<ElementId> {
    let mut queue = ids.to_vec();
    let mut deleted = std::collections::BTreeSet::new();
    loop {
        while let Some(id) = queue.pop() {
            if deleted.insert(id) {
                queue.extend(dependents_of(store, id));
            }
        }
        // A grid system goes with its last line; analytical pipe connections with their
        // equipment or pipe (MEP-PIPE-009).
        queue = crate::grids::emptied_systems(store, &deleted);
        queue.extend(crate::mep_analytical::orphaned(store, &deleted));
        if queue.is_empty() {
            return deleted;
        }
    }
}

/// Deletes `ids` and the openings of any doors and windows among them, for rebuilds that
/// replace their generated parts (an opening left behind voids nothing). Already-deleted IDs are
/// skipped; nothing else that depends on the parts is touched.
pub fn delete_parts(txn: &mut crate::txn::Transaction<'_>, ids: &[ElementId]) -> Result<()> {
    let guids: Vec<String> = ids.iter().filter_map(|i| txn.store().get(*i)).filter(|e| crate::inserts::kind_of(e).is_some()).map(|e| e.guid().to_string()).collect();
    let openings: Vec<ElementId> = txn.store().iter().filter(|e| crate::inserts::opening_of(e).is_some_and(|g| guids.contains(&g))).map(|e| e.id()).collect();
    for id in ids.iter().copied().chain(openings) {
        if txn.store().contains(id) {
            txn.delete(id)?;
        }
    }
    Ok(())
}

#[derive(Debug)]
struct ElementDelete;

impl Command for ElementDelete {
    type Params = DeleteParams;
    type Output = Vec<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "element.delete",
        version: 1,
        summary: "Delete elements",
        description: "Deletes elements and returns every deleted ID, including dependents (instances of a \
                      deleted type, walls on a deleted level). The project and its settings cannot be deleted.",
        effects: &[Effect::Edit, Effect::Destructive],
        transaction_name: "Delete",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: DeleteParams) -> Result<Vec<ElementId>> {
        let txn = cx.edit()?;
        let mut queue = Vec::new();
        for r in &p.element_ids {
            let id = txn
                .store()
                .resolve(r)
                .ok_or_else(|| Error::new("element.not_found", format!("no element {r:?}")))?;
            crate::modify::check_unpinned(txn.store(), id)?;
            if id.0 < ElementId::FIRST.0 {
                return Err(Error::new(
                    "element.protected",
                    format!("element {id} is part of the project and cannot be deleted"),
                ));
            }
            queue.push(id);
        }
        let explicit: std::collections::BTreeSet<ElementId> = queue.iter().copied().collect();
        if !p.confirm_dependents {
            for &id in &explicit {
                if let Some(d) = dependents_of(txn.store(), id)
                    .into_iter()
                    .find(|d| !explicit.contains(d))
                {
                    return Err(Error::new(
                        "element.has_dependents",
                        format!(
                            "element {d} depends on element {id}; pass confirm_dependents to delete it too"
                        ),
                    ));
                }
            }
        }
        let deleted = delete_closure(txn.store(), &queue);
        // Braces attached to what goes keep their ends where they are (STR-BRACE-001).
        crate::beams::release_attachments(txn, &deleted)?;
        crate::foundations::release(txn, &deleted)?;
        crate::steel_detail::release(txn, &deleted)?;
        // Control devices on a wall that goes stay where they are (MEP-DUCT-012).
        crate::mep_controls::release(txn, &deleted)?;
        for id in &deleted {
            txn.delete(*id)?;
        }
        Ok(deleted.into_iter().collect())
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegistryFilter {
    /// Name prefix, for example `wall.`.
    pub prefix: Option<String>,
    pub effect: Option<Effect>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RegistryListParams {
    #[serde(default)]
    pub filter: Option<RegistryFilter>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CommandSummary {
    pub name: String,
    pub version: u32,
    pub summary: String,
}

#[derive(Debug)]
struct RegistryList;

impl Command for RegistryList {
    type Params = RegistryListParams;
    type Output = Vec<CommandSummary>;
    const META: CommandMeta = CommandMeta {
        name: "registry.list",
        version: 1,
        summary: "List commands",
        description: "Lists registered commands, optionally filtered by name prefix or effect.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(
        &self,
        cx: &mut CommandContext<'_>,
        p: RegistryListParams,
    ) -> Result<Vec<CommandSummary>> {
        let f = p.filter.unwrap_or_default();
        Ok(cx
            .registry()
            .iter()
            .filter(|s| {
                f.prefix
                    .as_ref()
                    .is_none_or(|p| s.name.starts_with(p.as_str()))
            })
            .filter(|s| f.effect.is_none_or(|e| s.effects.contains(&e)))
            .map(|s| CommandSummary {
                name: s.name.clone(),
                version: s.version,
                summary: s.summary.clone(),
            })
            .collect())
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DescribeParams {
    pub name: String,
}

#[derive(Debug)]
struct RegistryDescribe;

impl Command for RegistryDescribe {
    type Params = DescribeParams;
    type Output = CommandSpec;
    const META: CommandMeta = CommandMeta {
        name: "registry.describe",
        version: 1,
        summary: "Describe a command",
        description: "Returns a command's full definition, including its parameter and result schemas.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: DescribeParams) -> Result<CommandSpec> {
        cx.registry().get(&p.name).cloned().ok_or_else(|| {
            Error::new(
                "registry.unknown_command",
                format!("no command named `{}`", p.name),
            )
        })
    }
}

// ---- Units (§2.9.5, DM-UNIT-001) ----

use crate::element::NewElement;
use crate::units::{self, Format, Preset, UnitSettings};

/// Stores unit settings on the project-settings element, creating it when needed.
fn write_settings(cx: &mut CommandContext<'_>, settings: UnitSettings) -> Result<()> {
    settings.validate()?;
    let value = serde_json::to_value(&settings).expect("settings serialise");
    let txn = cx.edit()?;
    if txn.store().contains(ElementId::PROJECT_SETTINGS) {
        txn.modify(ElementId::PROJECT_SETTINGS, |e| {
            e.params.insert(units::SETTINGS_KEY.into(), value);
        })
    } else {
        let init = NewElement::new(units::SETTINGS_CLASS)
            .name("Project Settings")
            .param(units::SETTINGS_KEY, value);
        txn.create_with_id(ElementId::PROJECT_SETTINGS, init)
    }
}

const UNITS_EDIT: &[Effect] = &[Effect::Edit, Effect::Settings];

#[derive(Debug)]
struct UnitsGet;

impl Command for UnitsGet {
    type Params = NoParams;
    type Output = UnitSettings;
    const META: CommandMeta = CommandMeta {
        name: "units.get",
        version: 1,
        summary: "Get the project's display units",
        description: "Returns the display format of each data type and the number separators.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, _: NoParams) -> Result<UnitSettings> {
        Ok(units::settings_of(cx.store()))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetFormatParams {
    pub data_type: String,
    pub format: Format,
}

#[derive(Debug)]
struct UnitsSetFormat;

impl Command for UnitsSetFormat {
    type Params = SetFormatParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "units.set_format",
        version: 1,
        summary: "Set the display format of a data type",
        description: "Sets unit, rounding, symbol and flags for one data type. Stored values do not change.",
        effects: UNITS_EDIT,
        transaction_name: "Project Units",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: SetFormatParams) -> Result<()> {
        let t = units::data_type(&p.data_type).ok_or_else(|| {
            Error::new(
                "units.unknown_data_type",
                format!("no data type `{}`", p.data_type),
            )
        })?;
        units::validate_format(t, &p.format)?;
        let mut settings = units::settings_of(cx.store());
        settings.formats.insert(p.data_type, p.format);
        write_settings(cx, settings)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PresetParams {
    pub preset: Preset,
}

#[derive(Debug)]
struct UnitsSetPreset;

impl Command for UnitsSetPreset {
    type Params = PresetParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "units.set_preset",
        version: 1,
        summary: "Apply a units preset",
        description: "Metric (mm), Metric (m), Imperial (ft-in) or Imperial (decimal ft). Separators are kept.",
        effects: UNITS_EDIT,
        transaction_name: "Project Units",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: PresetParams) -> Result<()> {
        let current = units::settings_of(cx.store());
        let settings = UnitSettings {
            decimal_symbol: current.decimal_symbol,
            grouping_symbol: current.grouping_symbol,
            indian_grouping: current.indian_grouping,
            ..UnitSettings::preset(p.preset)
        };
        write_settings(cx, settings)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NumberFormatParams {
    /// `.` or `,`.
    pub decimal_symbol: String,
    /// `,`, `.`, ` ` or `'`.
    pub digit_grouping: String,
    /// Group as `12,34,567`.
    #[serde(default)]
    pub indian_grouping: bool,
}

#[derive(Debug)]
struct UnitsSetNumberFormat;

impl Command for UnitsSetNumberFormat {
    type Params = NumberFormatParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "units.set_number_format",
        version: 1,
        summary: "Set the decimal symbol and digit grouping",
        description: "The two symbols must differ.",
        effects: UNITS_EDIT,
        transaction_name: "Project Units",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: NumberFormatParams) -> Result<()> {
        if ![",", ".", " ", "'"].contains(&p.digit_grouping.as_str()) {
            return Err(Error::new(
                "units.invalid_format",
                "digit grouping is `,`, `.`, a space or `'`",
            ));
        }
        let settings = UnitSettings {
            decimal_symbol: p.decimal_symbol,
            grouping_symbol: p.digit_grouping,
            indian_grouping: p.indian_grouping,
            ..units::settings_of(cx.store())
        };
        write_settings(cx, settings)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FormatParams {
    /// SI value.
    pub value: f64,
    pub data_type: String,
    /// Overrides the project format.
    pub format: Option<Format>,
}

#[derive(Debug)]
struct UnitsFormat;

impl Command for UnitsFormat {
    type Params = FormatParams;
    type Output = String;
    const META: CommandMeta = CommandMeta {
        name: "units.format",
        version: 1,
        summary: "Format an SI value for display",
        description: "Uses the project's format for the data type unless one is given.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: FormatParams) -> Result<String> {
        units::format(
            p.value,
            &p.data_type,
            &units::settings_of(cx.store()),
            p.format.as_ref(),
        )
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParseParams {
    pub text: String,
    pub data_type: String,
}

#[derive(Debug)]
struct UnitsParse;

impl Command for UnitsParse {
    type Params = ParseParams;
    type Output = f64;
    const META: CommandMeta = CommandMeta {
        name: "units.parse",
        version: 1,
        summary: "Parse a value with units into SI",
        description: "Accepts any unit of the data type's dimension; a bare number is in the display unit.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParseParams) -> Result<f64> {
        units::parse(&p.text, &p.data_type, &units::settings_of(cx.store()))
    }
}

// ---- Parameters (§2.9.1–§2.9.3, DM-PARAM-001…003) ----

use crate::parameters::{
    self, Changes, Definition, GroupBehavior, ModifyReport, NewDefinition, ParamValue,
};
use serde_json::Value;

fn resolve_ref(cx: &CommandContext<'_>, r: &ElementRef) -> Result<ElementId> {
    cx.store().resolve(r).ok_or_else(|| {
        Error::new("element.not_found", "no such element")
            .with_details(serde_json::json!({ "ref": r }))
    })
}

fn resolve_refs(cx: &CommandContext<'_>, refs: &[ElementRef]) -> Result<Vec<ElementId>> {
    refs.iter().map(|r| resolve_ref(cx, r)).collect()
}

const PARAM_EDIT: &[Effect] = &[Effect::Edit];
const PROJECT_PARAM_EDIT: &[Effect] = &[Effect::Edit, Effect::Settings];

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamGetParams {
    pub element_id: ElementRef,
    /// Built-in key (`elem.mark`), project parameter name or GUID, or `<Pset>.<Property>`.
    pub param_ref: String,
}

#[derive(Debug)]
struct ParamGet;

impl Command for ParamGet {
    type Params = ParamGetParams;
    type Output = ParamValue;
    const META: CommandMeta = CommandMeta {
        name: "param.get",
        version: 1,
        summary: "Get a parameter value",
        description: "Returns the value (SI for measures), its display text and where it comes from: \
                      instance, type, override (an occurrence masking its type) or computed.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParamGetParams) -> Result<ParamValue> {
        let id = resolve_ref(cx, &p.element_id)?;
        parameters::get(cx.store(), id, &p.param_ref)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamSetParams {
    pub element_ids: Vec<ElementRef>,
    pub param_ref: String,
    /// Text, number, boolean, or a value with units ("2400 mm"); null stores an empty value.
    pub value: Value,
}

#[derive(Debug)]
struct ParamSet;

impl Command for ParamSet {
    type Params = ParamSetParams;
    type Output = Vec<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "param.set",
        version: 1,
        summary: "Set a parameter on elements",
        description: "Type parameters are written to each element's type (once per type). Returns the \
                      elements written. Computed parameters fail with param.read_only.",
        effects: PARAM_EDIT,
        transaction_name: "Modify parameter",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParamSetParams) -> Result<Vec<ElementId>> {
        let ids = resolve_refs(cx, &p.element_ids)?;
        parameters::set(cx.edit()?, &ids, &p.param_ref, Some(&p.value))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamChange {
    pub element_id: ElementRef,
    pub param_ref: String,
    pub value: Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamSetManyParams {
    pub changes: Vec<ParamChange>,
}

#[derive(Debug)]
struct ParamSetMany;

impl Command for ParamSetMany {
    type Params = ParamSetManyParams;
    type Output = Vec<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "param.set_many",
        version: 1,
        summary: "Set several parameter values in one step",
        description: "All changes are one undo item; if any fails, none is applied.",
        effects: PARAM_EDIT,
        transaction_name: "Modify parameters",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParamSetManyParams) -> Result<Vec<ElementId>> {
        let mut written = Vec::new();
        for c in &p.changes {
            let id = resolve_ref(cx, &c.element_id)?;
            written.extend(parameters::set(
                cx.edit()?,
                &[id],
                &c.param_ref,
                Some(&c.value),
            )?);
        }
        written.sort();
        written.dedup();
        Ok(written)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamClearParams {
    pub element_ids: Vec<ElementRef>,
    pub param_ref: String,
}

#[derive(Debug)]
struct ParamClear;

impl Command for ParamClear {
    type Params = ParamClearParams;
    type Output = Vec<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "param.clear",
        version: 1,
        summary: "Clear a parameter on elements",
        description: "Removes the stored value (for type parameters, from the type).",
        effects: PARAM_EDIT,
        transaction_name: "Clear parameter",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParamClearParams) -> Result<Vec<ElementId>> {
        let ids = resolve_refs(cx, &p.element_ids)?;
        parameters::set(cx.edit()?, &ids, &p.param_ref, None)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamListParams {
    /// A category key such as `cat.walls`.
    pub category: Option<String>,
    pub element_id: Option<ElementRef>,
}

#[derive(Debug)]
struct ParamList;

impl Command for ParamList {
    type Params = ParamListParams;
    type Output = Vec<Definition>;
    const META: CommandMeta = CommandMeta {
        name: "param.list",
        version: 1,
        summary: "List parameter definitions",
        description: "Built-in, project and shared parameters for a category or element, with data type and \
                      IFC home; for an element, also its IFC-native properties.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParamListParams) -> Result<Vec<Definition>> {
        let element = p
            .element_id
            .as_ref()
            .map(|r| resolve_ref(cx, r))
            .transpose()?;
        parameters::list(cx.store(), p.category.as_deref(), element)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ParamRefParams {
    pub param_ref: String,
}

#[derive(Debug)]
struct ParamDefinition;

impl Command for ParamDefinition {
    type Params = ParamRefParams;
    type Output = Definition;
    const META: CommandMeta = CommandMeta {
        name: "param.definition",
        version: 1,
        summary: "Get a parameter definition",
        description: "",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ParamRefParams) -> Result<Definition> {
        parameters::definition(cx.store(), &p.param_ref)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectAddParams {
    pub def: NewDefinition,
    pub categories: Vec<String>,
    pub is_instance: bool,
    #[serde(default)]
    pub group_behavior: GroupBehavior,
    /// Defaults to "<Project name> Parameters".
    pub pset_name: Option<String>,
}

#[derive(Debug)]
struct ParamProjectAdd;

impl Command for ParamProjectAdd {
    type Params = ProjectAddParams;
    type Output = String;
    const META: CommandMeta = CommandMeta {
        name: "param.project.add",
        version: 1,
        summary: "Add a project or shared parameter",
        description: "Binds a new parameter to categories as a type or instance parameter; returns its GUID. \
                      A name that clashes with a built-in or existing parameter of those categories is refused.",
        effects: PROJECT_PARAM_EDIT,
        transaction_name: "Project Parameters",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ProjectAddParams) -> Result<String> {
        parameters::project_add(
            cx.edit()?,
            p.def,
            p.categories,
            p.is_instance,
            p.group_behavior,
            p.pset_name,
        )
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectModifyParams {
    pub param_id: String,
    pub changes: Changes,
}

#[derive(Debug)]
struct ParamProjectModify;

impl Command for ParamProjectModify {
    type Params = ProjectModifyParams;
    type Output = ModifyReport;
    const META: CommandMeta = CommandMeta {
        name: "param.project.modify",
        version: 1,
        summary: "Change a project parameter's binding",
        description: "Renames, regroups, rebinds or switches between type and instance, moving values. \
                      Switching to type when instances differ needs a resolution: most_common, first or clear.",
        effects: PROJECT_PARAM_EDIT,
        transaction_name: "Project Parameters",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ProjectModifyParams) -> Result<ModifyReport> {
        parameters::project_modify(cx.edit()?, &p.param_id, p.changes)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectRemoveParams {
    pub param_id: String,
}

#[derive(Debug)]
struct ParamProjectRemove;

impl Command for ParamProjectRemove {
    type Params = ProjectRemoveParams;
    type Output = usize;
    const META: CommandMeta = CommandMeta {
        name: "param.project.remove",
        version: 1,
        summary: "Remove a project parameter and its values",
        description: "Returns the number of values removed.",
        effects: &[Effect::Edit, Effect::Settings, Effect::Destructive],
        transaction_name: "Project Parameters",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ProjectRemoveParams) -> Result<usize> {
        parameters::project_remove(cx.edit()?, &p.param_id)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetIfcHomeParams {
    pub param_ref: String,
    /// Omit to map every bound category.
    pub category: Option<String>,
    pub pset_name: String,
    pub property_name: String,
}

#[derive(Debug)]
struct ParamSetIfcHome;

impl Command for ParamSetIfcHome {
    type Params = SetIfcHomeParams;
    type Output = usize;
    const META: CommandMeta = CommandMeta {
        name: "param.set_ifc_home",
        version: 1,
        summary: "Map a parameter onto an IFC property",
        description: "For example a shared Fire Rating onto Pset_WallCommon.FireRating for walls. Existing \
                      values move; returns how many.",
        effects: PROJECT_PARAM_EDIT,
        transaction_name: "Project Parameters",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: SetIfcHomeParams) -> Result<usize> {
        parameters::set_ifc_home(
            cx.edit()?,
            &p.param_ref,
            p.category.as_deref(),
            &p.pset_name,
            &p.property_name,
        )
    }
}

// ---- Walls (Ch 3 ARC-WALL-002) ----

use crate::walls::{
    self, CreateParams, FlipParams, JoinsQueryParams, SetJoinAllowedParams, SetLocationParams,
};

#[derive(Debug)]
struct WallCreate;

impl Command for WallCreate {
    type Params = CreateParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "wall.create",
        version: 1,
        summary: "Create a wall",
        description: "Creates a straight wall along `curve.line` (plan coordinates in metres), from `base_level` \
                      plus `base_offset` up to a level or an unconnected height. Lengths accept units (\"3 m\").",
        effects: &[Effect::Edit],
        transaction_name: "Wall",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: CreateParams) -> Result<ElementId> {
        let usage = match (p.structural, p.structural_usage) {
            (_, Some(u)) => Some(u),
            (true, None) => Some(crate::structural::WallUsage::Bearing),
            (false, None) => None,
        };
        let txn = cx.edit()?;
        let id = walls::create(txn, p)?;
        if let Some(u) = usage {
            crate::structural::apply_wall_usage(txn, id, u)?;
        }
        Ok(id)
    }
}

#[derive(Debug)]
struct WallSetLocation;

impl Command for WallSetLocation {
    type Params = SetLocationParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "wall.set_location",
        version: 1,
        summary: "Move a wall's location line",
        description: "Replaces the wall's location curve; the wall regenerates.",
        effects: &[Effect::Edit],
        transaction_name: "Move wall",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: SetLocationParams) -> Result<()> {
        walls::set_location(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct WallSetConstraints;

impl Command for WallSetConstraints {
    type Params = walls::SetConstraintsParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "wall.set_constraints",
        version: 1,
        summary: "Change a wall's base and top",
        description: "Sets a wall's base level and offset, and its top: up to a level plus a top offset, or an unconnected height. Omitted fields keep their values; the top must stay above the base.",
        effects: &[Effect::Edit],
        transaction_name: "Wall Constraints",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: walls::SetConstraintsParams) -> Result<()> {
        walls::set_constraints(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct WallSetJoinAllowed;

impl Command for WallSetJoinAllowed {
    type Params = SetJoinAllowedParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "wall.set_join_allowed",
        version: 1,
        summary: "Allow or disallow a wall end's join",
        description: "Sets the Join Status of one end of a wall. A disallowed end stops square at its location point.",
        effects: &[Effect::Edit],
        transaction_name: "Allow/Disallow Join",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: SetJoinAllowedParams) -> Result<()> {
        walls::set_join_allowed(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct WallJoinsQuery;

impl Command for WallJoinsQuery {
    type Params = JoinsQueryParams;
    type Output = Vec<walls::Join>;
    const META: CommandMeta = CommandMeta {
        name: "wall.joins_query",
        version: 1,
        summary: "List a wall's joins",
        description: "Returns the joins of a wall: L joins name the other wall's end, T joins have `other_end` null.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: JoinsQueryParams) -> Result<Vec<walls::Join>> {
        walls::joins_query(cx.store(), p)
    }
}

#[derive(Debug)]
struct WallFlip;

impl Command for WallFlip {
    type Params = FlipParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "wall.flip",
        version: 1,
        summary: "Flip walls",
        description: "Moves the exterior of each wall to the other side of its location line.",
        effects: &[Effect::Edit],
        transaction_name: "Flip Wall",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: FlipParams) -> Result<()> {
        walls::flip(cx.edit()?, p)
    }
}

use crate::views::{
    self, Create3dParams, DuplicateParams, RenameParams, SetCameraParams, ViewIdsParams,
    ViewSummary,
};

#[derive(Debug)]
struct ViewCreate3d;

impl Command for ViewCreate3d {
    type Params = Create3dParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "view.create_3d",
        version: 1,
        summary: "Create a 3D view",
        description: "`kind: default` returns the default 3D view `{3D}`, creating it if needed; `kind: named` \
                      creates a new 3D view (`name`, or `{3D 2}`, `{3D 3}`, …).",
        effects: &[Effect::Edit],
        transaction_name: "3D View",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: Create3dParams) -> Result<ElementId> {
        views::create_3d(cx.edit()?, p)
    }
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ViewListParams {
    /// Only views of this kind (for example `view.3d`).
    pub kind: Option<String>,
}

#[derive(Debug)]
struct ViewList;

impl Command for ViewList {
    type Params = ViewListParams;
    type Output = Vec<ViewSummary>;
    const META: CommandMeta = CommandMeta {
        name: "view.list",
        version: 1,
        summary: "List views",
        description: "Every view of the model, by kind and name.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ViewListParams) -> Result<Vec<ViewSummary>> {
        Ok(views::list(cx.store())
            .into_iter()
            .filter(|v| p.kind.as_ref().is_none_or(|k| *k == v.kind))
            .collect())
    }
}

#[derive(Debug)]
struct ViewGet;

impl Command for ViewGet {
    type Params = views::ViewIdParams;
    type Output = views::ViewDetail;
    const META: CommandMeta = CommandMeta {
        name: "view.get",
        version: 1,
        summary: "Get a view's settings",
        description: "A view in full: its kind, name and GlobalId, camera and Home (3D), level and view range \
                      (plans), section box and slice planes (3D, DOC-VIEW-008, DOC-VIEW-014), section line and \
                      depth (sections and elevations), colour and area schemes, detail level, the scope box it \
                      is assigned to, how it shows virtual volumes and whether it shows parts. Temporary \
                      hide and isolate are not saved, so they are not here (`view.get_temp_state`).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: views::ViewIdParams) -> Result<views::ViewDetail> {
        views::detail(cx.store(), &p.view_id)
    }
}

#[derive(Debug)]
struct BcfPutTopic;

impl Command for BcfPutTopic {
    type Params = crate::issues::PutParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "bcf.put_topic",
        version: 1,
        summary: "Add or replace a BCF topic",
        description: "Stores a whole BCF topic (COL-BCF-001) with the model, new or replacing the one with its GUID: title, description, topic_type, status, priority, labels, assigned_to, due_date, stage, authors and dates, related_topics, reference_links, comments and viewpoints. A missing GUID, creation date or author is filled in. Returns its element id. `bcf.create_topic` makes one from the active view.",
        effects: &[Effect::Edit],
        transaction_name: "Issue",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::PutParams) -> Result<ElementId> {
        crate::issues::put(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct BcfUpdateTopic;

impl Command for BcfUpdateTopic {
    type Params = crate::issues::UpdateParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "bcf.update_topic",
        version: 1,
        summary: "Change a BCF topic",
        description: "Sets a topic's fields (title, description, topic_type, status, priority, labels, assigned_to, due_date, stage, related_topics, reference_links; an empty text clears one) by GUID or element id, recording the modification date and author.",
        effects: &[Effect::Edit],
        transaction_name: "Edit Issue",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::UpdateParams) -> Result<()> {
        crate::issues::update(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct BcfAddComment;

impl Command for BcfAddComment {
    type Params = crate::issues::CommentParams;
    type Output = String;
    const META: CommandMeta = CommandMeta {
        name: "bcf.add_comment",
        version: 1,
        summary: "Comment on a BCF topic",
        description: "Adds a comment to a topic, optionally referring to one of its viewpoints; returns the comment's GUID.",
        effects: &[Effect::Edit],
        transaction_name: "Comment",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::CommentParams) -> Result<String> {
        crate::issues::add_comment(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct BcfPutViewpoint;

impl Command for BcfPutViewpoint {
    type Params = crate::issues::AddViewpointParams;
    type Output = String;
    const META: CommandMeta = CommandMeta {
        name: "bcf.put_viewpoint",
        version: 1,
        summary: "Add a viewpoint to a BCF topic",
        description: "Adds a viewpoint (camera, clipping planes, components, as `view.apply_viewpoint` takes) to a topic, replacing one with the same GUID; returns its GUID. `bcf.add_viewpoint` captures one from a view.",
        effects: &[Effect::Edit],
        transaction_name: "Add Viewpoint",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::AddViewpointParams) -> Result<String> {
        crate::issues::add_viewpoint(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct BcfDeleteTopic;

impl Command for BcfDeleteTopic {
    type Params = crate::issues::DeleteParams;
    type Output = usize;
    const META: CommandMeta = CommandMeta {
        name: "bcf.delete_topic",
        version: 1,
        summary: "Delete BCF topics",
        description: "Deletes topics by GUID or element id; returns how many.",
        effects: &[Effect::Edit],
        transaction_name: "Delete Issues",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::DeleteParams) -> Result<usize> {
        crate::issues::delete(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct BcfList;

impl Command for BcfList {
    type Params = crate::issues::ListParams;
    type Output = Vec<crate::issues::Summary>;
    const META: CommandMeta = CommandMeta {
        name: "bcf.list",
        version: 1,
        summary: "List BCF topics",
        description: "The model's topics by creation date: title, type, status, priority, labels, assignee, due date, stage, last change and counts of comments and viewpoints, filtered by status, type, priority, assignee, label or text.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::ListParams) -> Result<Vec<crate::issues::Summary>> {
        Ok(crate::issues::list(cx.store(), &p))
    }
}

#[derive(Debug)]
struct BcfGet;

impl Command for BcfGet {
    type Params = BcfGetParams;
    type Output = Value;
    const META: CommandMeta = CommandMeta {
        name: "bcf.get",
        version: 1,
        summary: "Get a BCF topic",
        description: "A topic in full: its fields, comments and viewpoints, and its element id.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: BcfGetParams) -> Result<Value> {
        crate::issues::get(cx.store(), &p.topic_id)
    }
}

#[derive(Debug)]
struct BcfMergeTopics;

impl Command for BcfMergeTopics {
    type Params = crate::issues::MergeParams;
    type Output = crate::issues::MergeReport;
    const META: CommandMeta = CommandMeta {
        name: "bcf.merge_topics",
        version: 1,
        summary: "Merge BCF topics",
        description: "Adds topics, or merges them into those with their GUIDs (the fields of whichever changed last; comments and viewpoints joined by GUID, a comment taken when changed later), as one step; `bcf.import` reads them from a .bcf file.",
        effects: &[Effect::Edit],
        transaction_name: "Import Issues",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::issues::MergeParams) -> Result<crate::issues::MergeReport> {
        crate::issues::merge_all(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct BcfLists;

impl Command for BcfLists {
    type Params = NoParams;
    type Output = crate::issues::Lists;
    const META: CommandMeta = CommandMeta {
        name: "bcf.lists",
        version: 1,
        summary: "BCF lists",
        description: "The topic types, statuses, priorities, labels, users and stages the project offers: Riviera's defaults and every value in use.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, _: NoParams) -> Result<crate::issues::Lists> {
        Ok(crate::issues::lists(cx.store()))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BcfSnapshotParams {
    /// The viewpoint's GUID.
    pub viewpoint_id: String,
}

#[derive(Debug)]
struct BcfSnapshot;

impl Command for BcfSnapshot {
    type Params = BcfSnapshotParams;
    type Output = Value;
    const META: CommandMeta = CommandMeta {
        name: "bcf.snapshot",
        version: 1,
        summary: "A BCF viewpoint's snapshot",
        description: "The snapshot kept for a topic's viewpoint (by its GUID): `{ \"png_base64\": … }` (PNG, or JPEG from another tool), or an error when it has none.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: BcfSnapshotParams) -> Result<Value> {
        use base64::Engine;
        let bytes = crate::issues::snapshot(cx.store(), &p.viewpoint_id).ok_or_else(|| Error::new("bcf.no_snapshot", format!("viewpoint {} has no snapshot", p.viewpoint_id)))?;
        Ok(serde_json::json!({ "png_base64": base64::engine::general_purpose::STANDARD.encode(bytes) }))
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BcfGetParams {
    pub topic_id: crate::issues::TopicRef,
}

#[derive(Debug)]
struct ViewAnnotations3d;

impl Command for ViewAnnotations3d {
    type Params = crate::annotations_3d::InfoParams;
    type Output = crate::annotations_3d::Info;
    const META: CommandMeta = CommandMeta {
        name: "view.annotations_3d",
        version: 1,
        summary: "A 3D view's annotation settings",
        description: "Whether a 3D view shows the plans' annotation as floating labels (DOC-ANN-025), and each class \
                      of it (text notes, dimensions, tags by the category they tag) with its count in the model and \
                      whether the view shows it.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::annotations_3d::InfoParams) -> Result<crate::annotations_3d::Info> {
        crate::annotations_3d::info(cx.store(), p)
    }
}

#[derive(Debug)]
struct ViewSet3dAnnotations;

impl Command for ViewSet3dAnnotations {
    type Params = crate::annotations_3d::SetParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.set_3d_annotations",
        version: 1,
        summary: "Show or hide annotation in a 3D view",
        description: "Turns a 3D view's floating annotation labels on or off (`shown`) and shows or hides each class \
                      independently (`classes`: `text`, `dimensions`, `tags:Doors`, `tags:Windows`, `tags:Rooms`, … \
                      to true or false), kept with the view (DOC-ANN-025).",
        effects: &[Effect::Edit],
        transaction_name: "Annotation in 3D",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::annotations_3d::SetParams) -> Result<()> {
        crate::annotations_3d::set(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewApplyViewpoint;

impl Command for ViewApplyViewpoint {
    type Params = crate::bcf::ApplyParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "view.apply_viewpoint",
        version: 1,
        summary: "Set a 3D view's camera and cut from a BCF viewpoint",
        description: "Sets a 3D view's camera, section box and slice planes from a BCF viewpoint (COL-BCF-003): \
                      `camera` (perspective: eye, direction, up, vertical field of view in degrees, aspect \
                      ratio; orthogonal: view_to_world_scale, the view's height in metres) and \
                      `clipping_planes` (each a location and a direction pointing to the hidden side): six \
                      that form a box become its section box, the rest slice planes (at most eight). The \
                      viewpoint's components are not applied here: `bcf.import_viewpoint` reads a .bcfv \
                      file and hides, isolates and selects them too.",
        effects: &[Effect::Edit],
        transaction_name: "Apply Viewpoint",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: crate::bcf::ApplyParams) -> Result<ElementId> {
        crate::bcf::apply(cx.edit()?, &p.view_id, &p.viewpoint)
    }
}

#[derive(Debug)]
struct ViewRename;

impl Command for ViewRename {
    type Params = RenameParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.rename",
        version: 1,
        summary: "Rename a view",
        description: "View names are unique within a view kind; a duplicate name is refused. Schedules and sheets are renamed \
                      the same way.",
        effects: &[Effect::Edit],
        transaction_name: "Rename View",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: RenameParams) -> Result<()> {
        views::rename(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewDuplicate;

impl Command for ViewDuplicate {
    type Params = DuplicateParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "view.duplicate",
        version: 1,
        summary: "Duplicate a view",
        description: "Copies a view with its settings and saved camera, as `<name> Copy` unless named.",
        effects: &[Effect::Edit],
        transaction_name: "Duplicate View",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: DuplicateParams) -> Result<ElementId> {
        views::duplicate(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewDelete;

impl Command for ViewDelete {
    type Params = ViewIdsParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.delete",
        version: 1,
        summary: "Delete views",
        description: "Deletes views, schedules and sheets (not model elements). The viewports of a deleted view go with it.",
        effects: &[Effect::Edit, Effect::Destructive],
        transaction_name: "Delete View",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: ViewIdsParams) -> Result<()> {
        views::delete(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewSetCamera;

impl Command for ViewSetCamera {
    type Params = SetCameraParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.set_camera",
        version: 1,
        summary: "Set a view's saved camera",
        description: "Stores the view's camera (eye and target in metres, projection, horizontal field of \
                      view). Unlike navigation, this is an undoable edit that marks the model modified.",
        effects: &[Effect::Edit],
        transaction_name: "View Camera",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: SetCameraParams) -> Result<()> {
        views::set_camera(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewSetSectionBox;

impl Command for ViewSetSectionBox {
    type Params = views::SetSectionBoxParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.set_section_box",
        version: 1,
        summary: "Turn a 3D view's section box on or off, or change its extents",
        description: "Sets the section box of a 3D view (DOC-VIEW-008): enabled, its corners min and max \
                      in the box's coordinates (metres) and an optional transform (x, y, z axes, origin). \
                      Omitted values are kept; turning the box off keeps its extents.",
        effects: &[Effect::Edit],
        transaction_name: "Section Box",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: views::SetSectionBoxParams) -> Result<()> {
        views::set_section_box(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ViewSetSlicePlanes;

impl Command for ViewSetSlicePlanes {
    type Params = views::SetSlicePlanesParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "view.set_slice_planes",
        version: 1,
        summary: "Set the slice planes of a 3D view",
        description: "Replaces the slice planes of a 3D view (DOC-VIEW-014), at most eight. Each plane has \
                      an origin and a normal pointing to the side that is kept (metres), and may be \
                      disabled. An empty list removes them.",
        effects: &[Effect::Edit],
        transaction_name: "Slice Planes",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: views::SetSlicePlanesParams) -> Result<()> {
        views::set_slice_planes(cx.edit()?, p)
    }
}

// ---- Levels (Ch 3 ARC-LVL-001) ----

use crate::levels::{self, LevelInfo};

#[derive(Debug)]
struct LevelCreate;

impl Command for LevelCreate {
    type Params = levels::CreateParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "level.create",
        version: 1,
        summary: "Create a level",
        description: "Creates a story level at `elevation` (accepts units, \"3 m\"). Without a name it continues \
                      the series of the level below (Level 2 → Level 3). With `make_plan_view` (default) \
                      a floor plan named after the level is created too.",
        effects: &[Effect::Edit],
        transaction_name: "Level",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: levels::CreateParams) -> Result<ElementId> {
        levels::create(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct LevelSetElevation;

impl Command for LevelSetElevation {
    type Params = levels::SetElevationParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "level.set_elevation",
        version: 1,
        summary: "Change a level's elevation",
        description: "Moves the level. Walls based on it move with it and walls whose top is the level \
                      change height, keeping their offsets; refused if a wall's top would reach its base.",
        effects: &[Effect::Edit],
        transaction_name: "Level Elevation",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: levels::SetElevationParams) -> Result<()> {
        levels::set_elevation(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct LevelRename;

impl Command for LevelRename {
    type Params = levels::RenameParams;
    type Output = Vec<ElementId>;
    const META: CommandMeta = CommandMeta {
        name: "level.rename",
        version: 1,
        summary: "Rename a level",
        description: "Renames a level (names are unique among levels). With `rename_views` (default) its \
                      plan views named after it are renamed too; returns those views.",
        effects: &[Effect::Edit],
        transaction_name: "Rename Level",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: levels::RenameParams) -> Result<Vec<ElementId>> {
        levels::rename(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct LevelList;

impl Command for LevelList {
    type Params = NoParams;
    type Output = Vec<LevelInfo>;
    const META: CommandMeta = CommandMeta {
        name: "level.list",
        version: 1,
        summary: "List levels",
        description: "Lists the model's levels, lowest first, with elevations in metres.",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, _: NoParams) -> Result<Vec<LevelInfo>> {
        Ok(levels::list(cx.store()))
    }
}

// ---- Grids (Ch 3 ARC-GRID-001) ----

use crate::grids::{self, GridInfo};

#[derive(Debug)]
struct GridCreate;

impl Command for GridCreate {
    type Params = grids::CreateParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "grid.create",
        version: 1,
        summary: "Create a grid",
        description: "Creates a straight grid line along `curve.line` (plan, metres). Without a name it \
                      continues the series of the last grid (1 → 2, A → B). Names are unique among grids.",
        effects: &[Effect::Edit],
        transaction_name: "Grid",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: grids::CreateParams) -> Result<ElementId> {
        grids::create(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct GridRename;

impl Command for GridRename {
    type Params = grids::RenameParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "grid.rename",
        version: 1,
        summary: "Rename a grid",
        description: "Renames a grid line (its IFC axis tag); the grid keeps its GlobalId and dimensions.",
        effects: &[Effect::Edit],
        transaction_name: "Rename Grid",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: grids::RenameParams) -> Result<()> {
        grids::rename(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct GridSetCurve;

impl Command for GridSetCurve {
    type Params = grids::SetCurveParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "grid.set_curve",
        version: 1,
        summary: "Move a grid",
        description: "Replaces the grid's line; dimensions to it follow.",
        effects: &[Effect::Edit],
        transaction_name: "Move Grid",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: grids::SetCurveParams) -> Result<()> {
        grids::set_curve(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct GridList;

impl Command for GridList {
    type Params = NoParams;
    type Output = Vec<GridInfo>;
    const META: CommandMeta = CommandMeta {
        name: "grid.list",
        version: 1,
        summary: "List grids",
        description: "Lists the grid lines in creation order, with their lines in plan (metres).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, _: NoParams) -> Result<Vec<GridInfo>> {
        Ok(grids::list(cx.store()))
    }
}

// ---- Types (Ch 2 DM-TYPE-001, Ch 3 ARC-TOOL-002) ----

use crate::types::{self, TypeInfo};

#[derive(Debug)]
struct TypeList;

impl Command for TypeList {
    type Params = types::ListParams;
    type Output = Vec<TypeInfo>;
    const META: CommandMeta = CommandMeta {
        name: "type.list",
        version: 1,
        summary: "List types",
        description: "Lists the model's types with how many elements use each, optionally only one class \
                      or Riviera recipe kind (`recipe.grid_type`, `recipe.wall_type`).",
        effects: &[Effect::Read],
        transaction_name: "",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: types::ListParams) -> Result<Vec<TypeInfo>> {
        Ok(types::list(cx.store(), p))
    }
}

#[derive(Debug)]
struct TypeDuplicate;

impl Command for TypeDuplicate {
    type Params = types::DuplicateParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "type.duplicate",
        version: 1,
        summary: "Duplicate a type",
        description: "Copies a type with every value under a new name (unique in its family; default \
                      `<name> 2`).",
        effects: &[Effect::Edit],
        transaction_name: "Duplicate Type",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: types::DuplicateParams) -> Result<ElementId> {
        types::duplicate(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct TypeRename;

impl Command for TypeRename {
    type Params = types::RenameParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "type.rename",
        version: 1,
        summary: "Rename a type",
        description: "Renames a type; names are unique within its family.",
        effects: &[Effect::Edit],
        transaction_name: "Rename Type",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: types::RenameParams) -> Result<()> {
        types::rename(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct TypeSetParam;

impl Command for TypeSetParam {
    type Params = types::SetParamParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "type.set_param",
        version: 1,
        summary: "Set a type parameter",
        description: "Sets a value of a type; all its instances change. Grid types: symbol (bubble, none), \
                      center_segment (continuous, none, custom), center_pen / end_pen (1-16), \
                      center_colour / end_colour (#RRGGBB), center_pattern / end_pattern (solid, dash, \
                      center, dash_dot, dot), end_length (paper mm), bubble_start, bubble_end. Wall \
                      types: width. Other parameters as param.set.",
        effects: &[Effect::Edit],
        transaction_name: "Edit Type",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: types::SetParamParams) -> Result<()> {
        types::set_param(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct ElementSetType;

impl Command for ElementSetType {
    type Params = types::SetTypeParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "element.set_type",
        version: 1,
        summary: "Change elements' type",
        description: "Gives elements another type of their family: grids a grid type, Riviera walls a wall \
                      type (they keep their location line).",
        effects: &[Effect::Edit],
        transaction_name: "Change Type",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: types::SetTypeParams) -> Result<()> {
        types::set_type(cx.edit()?, p)
    }
}

// ---- Doors and windows (Ch 3 ARC-DOOR-001, ARC-WIN-001, ARC-HOST-001) ----

use crate::inserts::{self, Kind};

#[derive(Debug)]
struct DoorPlace;

impl Command for DoorPlace {
    type Params = inserts::PlaceParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "door.place",
        version: 1,
        summary: "Place a door",
        description: "Places a door in a Riviera wall: its centre `point_along` the wall from its start (or \
                      at `point` projected onto it), its bottom `sill_height` above the wall's base level \
                      (default 0). Facing is the wall's exterior unless `flip_facing`. The door cuts the wall \
                      and gets the next Mark. `width` and `height` give it its own size. Unless `fit` is \
                      false it fits the wall where it lands: it slides or shrinks to the free gap, and rises \
                      onto the wall's open face and shrinks under its top (a dormer's front wall).",
        effects: &[Effect::Edit],
        transaction_name: "Door",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::PlaceParams) -> Result<ElementId> {
        inserts::place(cx.edit()?, Kind::Door, p)
    }
}

#[derive(Debug)]
struct WindowPlace;

impl Command for WindowPlace {
    type Params = inserts::PlaceParams;
    type Output = ElementId;
    const META: CommandMeta = CommandMeta {
        name: "window.place",
        version: 1,
        summary: "Place a window",
        description: "Places a window in a Riviera wall, like door.place; the sill defaults to the type's \
                      Default Sill Height.",
        effects: &[Effect::Edit],
        transaction_name: "Window",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::PlaceParams) -> Result<ElementId> {
        inserts::place(cx.edit()?, Kind::Window, p)
    }
}

#[derive(Debug)]
struct InsertFlipHand;

impl Command for InsertFlipHand {
    type Params = inserts::FlipParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "insert.flip_hand",
        version: 1,
        summary: "Flip hand",
        description: "Moves the hinge of doors to the other side.",
        effects: &[Effect::Edit],
        transaction_name: "Flip Hand",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::FlipParams) -> Result<()> {
        inserts::flip(cx.edit()?, p, true)
    }
}

#[derive(Debug)]
struct InsertFlipFacing;

impl Command for InsertFlipFacing {
    type Params = inserts::FlipParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "insert.flip_facing",
        version: 1,
        summary: "Flip facing",
        description: "Turns doors and windows to face the wall's other side (a door's swing side).",
        effects: &[Effect::Edit],
        transaction_name: "Flip Facing",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::FlipParams) -> Result<()> {
        inserts::flip(cx.edit()?, p, false)
    }
}

#[derive(Debug)]
struct InsertSetPosition;

impl Command for InsertSetPosition {
    type Params = inserts::SetPositionParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "insert.set_position",
        version: 1,
        summary: "Place a door or window along its wall",
        description: "Moves a door or window along its host wall so that its centre is `along` from the wall's \
                      start (or `from_end` from its end), measured along the wall (curved walls: along the \
                      curve). It must still fit in the wall.",
        effects: &[Effect::Edit],
        transaction_name: "Insert Position",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::SetPositionParams) -> Result<()> {
        inserts::set_position(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct InsertSetSill;

impl Command for InsertSetSill {
    type Params = inserts::SetSillParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "insert.set_sill_height",
        version: 1,
        summary: "Set sill height",
        description: "Moves doors and windows up or down: their bottom is `sill_height` above the host's base \
                      level. They are not resized.",
        effects: &[Effect::Edit],
        transaction_name: "Sill Height",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::SetSillParams) -> Result<()> {
        inserts::set_sill(cx.edit()?, p)
    }
}

#[derive(Debug)]
struct InsertSetSize;

impl Command for InsertSetSize {
    type Params = inserts::SetSizeParams;
    type Output = ();
    const META: CommandMeta = CommandMeta {
        name: "insert.set_size",
        version: 1,
        summary: "Resize doors and windows",
        description: "Sets doors' and windows' own `width` and `height` (`null` returns one to the type's), \
                      centred where they are. With `fit`, each then fits its wall: it slides or shrinks to \
                      the free gap between its neighbours and the wall's ends, and onto the wall's open face \
                      (above a roof the wall rises from, under the roof it is attached to).",
        effects: &[Effect::Edit],
        transaction_name: "Resize",
    };

    fn run(&self, cx: &mut CommandContext<'_>, p: inserts::SetSizeParams) -> Result<()> {
        inserts::set_size(cx.edit()?, p)
    }
}

