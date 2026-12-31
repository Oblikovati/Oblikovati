// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing black-box helpers (#4304).

use super::surface_ribbon::click_surface_tool;
use crate::world::BddWorld;
use oblikovati_api::wire::{
    ActivateDocumentArgs, CommandInfo, CommandLineResult, CreateDocumentArgs, ExecuteCommandArgs,
    SearchCommandsArgs, SubmitCommandLineArgs,
};

/// Ensure a live `oblikovati` process and an active Part document are open.
pub fn ensure_part_doc(world: &mut BddWorld) {
    ensure_live_process(world);
    let client = world.client().expect("wire client");
    let open = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    if open
        .iter()
        .any(|doc| doc.active && doc.type_.eq_ignore_ascii_case("part"))
    {
        return;
    }
    if let Some(part) = open
        .iter()
        .find(|doc| doc.type_.eq_ignore_ascii_case("part"))
    {
        client
            .documents()
            .activate(&ActivateDocumentArgs { id: part.id })
            .expect("documents.activate(part)");
        world.shell.active_document_id = Some(part.id);
        world.shell.active_document_name = Some(part.name.clone());
        return;
    }
    create_default_surfacing_part(world);
}

pub fn ensure_live_process(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
}

pub fn create_default_surfacing_part(world: &mut BddWorld) {
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "SurfacingPart".into(),
            sub_type: String::new(),
        })
        .expect("documents.create(part)");
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
}

/// Execute a named surfacing command via `commands.execute`.
pub fn exec_cmd(world: &mut BddWorld, id: &str) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id}) failed: {e}"));
}

/// Submit a command-line instruction via `commands.submit_line` and verify no error occurred.
pub fn submit_line(world: &mut BddWorld, line: &str) -> CommandLineResult {
    ensure_part_doc(world);
    let res = world
        .client()
        .expect("wire client")
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: line.into() })
        .unwrap_or_else(|e| panic!("commands.submit_line({line:?}) failed: {e}"));
    assert!(
        res.error.is_empty(),
        "commands.submit_line({line:?}) returned error: {}",
        res.error
    );
    res
}

/// Start a surfacing tool by canonical command ID (or single-token REPL alias), never routing
/// multi-word UI phrases into whitespace-tokenized `commands.submit_line`.
pub fn start_named_tool(world: &mut BddWorld, tool: &str) {
    let trimmed = tool.trim();
    if let Some(cmd_id) = explicit_surfacing_command_id(trimmed) {
        exec_cmd(world, cmd_id);
        return;
    }
    if !trimmed.contains(char::is_whitespace) {
        submit_line(world, trimmed);
        return;
    }
    let hits = search_live_commands(world, trimmed);
    match select_command_id(trimmed, &hits) {
        Ok(cmd_id) => exec_cmd(world, cmd_id),
        // The label of a ribbon button can be different from the name in the command catalog.
        Err(_) => click_surface_tool(world, trimmed),
    }
}

pub fn explicit_surfacing_command_id(tool: &str) -> Option<&'static str> {
    match tool {
        "New CV Curve" => Some("Surface.CvCurve"),
        "New Edit Point Curve" => Some("Surface.EditPointCurve"),
        "Lines" => Some("Surface.KeypointCurve"),
        "Project" => Some("Surface.ProjectCos"),
        "Round" => Some("Surface.Fillet"),
        "Curve Curvature" => Some("Inspect.CurveCurvature"),
        "Look At" => Some("View.LookAt"),
        "NURBS to Mesh" => Some("Surface.NurbsToMesh"),
        "Mesh Hole Fill" => Some("Surface.MeshHoleFill"),
        "Mesh Smooth" => Some("Surface.MeshSmooth"),
        "Mesh Reduce" => Some("Surface.MeshReduce"),
        "Mesh Offset" => Some("Surface.MeshOffset"),
        _ => None,
    }
}

pub fn search_live_commands(world: &mut BddWorld, query: &str) -> Vec<CommandInfo> {
    world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.to_owned(),
        })
        .unwrap_or_else(|e| panic!("ui.search({query:?}) failed: {e}"))
        .commands
        .unwrap_or_default()
}

/// Select the canonical command ID matching `query` from live `ui.search` hits.
pub fn select_command_id<'a>(query: &str, hits: &'a [CommandInfo]) -> Result<&'a str, String> {
    let q = query.trim();
    if let Some(exact) = hits.iter().find(|h| {
        h.display_name.eq_ignore_ascii_case(q)
            || h.id.eq_ignore_ascii_case(q)
            || (!h.alias.is_empty() && h.alias.eq_ignore_ascii_case(q))
    }) {
        return Ok(exact.id.as_str());
    }
    let names: Vec<&str> = hits.iter().map(|h| h.display_name.as_str()).collect();
    Err(format!(
        "no exact live command for {query:?}; expected an exact display_name, id, or alias match among {names:?}"
    ))
}
