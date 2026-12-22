// SPDX-License-Identifier: GPL-2.0-only
//! Focused integration tests for `Assembly.Replace` and `Assembly.Place` slice tools.

use oblikovati_api::wire::SubmitCommandLineArgs;
use oblikovati_assembly::{AssemblyCommandKind, AssemblyCommandSlice};
use oblikovati_command_core::{
    CommandCatalog, CommandRepl, CommandSlice, CommandToken, InteractiveTool, PanelValue, Surface,
    ToolLaunchMode, ToolPick, ToolStepOutcome,
};

pub(crate) fn seed_required_tool_fields(kind: AssemblyCommandKind, tool: &mut dyn InteractiveTool) {
    match kind {
        AssemblyCommandKind::Transform => {
            let _ = tool.on_command_token(&CommandToken::Value(4.0));
            let _ = tool.on_panel_edit("offset", PanelValue::Expression("4 cm".into()));
        }
        AssemblyCommandKind::Replace => {
            let _ = tool.on_panel_edit("replacement_path", PanelValue::Text("2".into()));
        }
        AssemblyCommandKind::Place => {
            let _ = tool.on_panel_edit("component_path", PanelValue::Text("2".into()));
        }
        _ => {}
    }
}

fn start_tool(kind: AssemblyCommandKind) -> Box<dyn InteractiveTool> {
    let Surface::Provided(tool) =
        AssemblyCommandSlice::new(kind).start_tool(ToolLaunchMode::Create)
    else {
        panic!("expected provided tool for {kind:?}");
    };
    tool
}

#[test]
fn replace_slice_commit_values_includes_occurrence_selector_and_replacement_path() {
    let mut tool = start_tool(AssemblyCommandKind::Replace);
    let pick = ToolPick::Entity {
        id: "7".into(),
        role: "occ".into(),
    };
    let _ = tool.on_viewport_pick(pick);
    let _ = tool.on_panel_edit("replacement_path", PanelValue::Text("42".into()));
    let values = tool.commit_values();
    assert_eq!(
        values.get("occurrence"),
        Some(&PanelValue::Selection(vec!["occ:7".into()]))
    );
    assert_eq!(
        values.get("replacement_path"),
        Some(&PanelValue::Text("42".into()))
    );
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

#[test]
fn replace_slice_panel_selection_edit_syncs_picks_for_enter() {
    let mut tool = start_tool(AssemblyCommandKind::Replace);
    let _ = tool.on_panel_edit("occurrence", PanelValue::Selection(vec!["7".into()]));
    let _ = tool.on_panel_edit("replacement_path", PanelValue::Text("42".into()));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

#[test]
fn place_slice_requires_component_path_and_commits_without_viewport_pick() {
    let mut tool = start_tool(AssemblyCommandKind::Place);
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Rejected { .. }));
    let _ = tool.on_panel_edit("component_path", PanelValue::Text("12".into()));
    let _ = tool.on_panel_edit("grounded", PanelValue::Toggle(true));
    let values = tool.commit_values();
    assert_eq!(
        values.get("component_path"),
        Some(&PanelValue::Text("12".into()))
    );
    assert_eq!(values.get("grounded"), Some(&PanelValue::Toggle(true)));
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

fn repl_with_slice(kind: AssemblyCommandKind) -> CommandRepl {
    let mut repl = CommandRepl::new(CommandCatalog::new());
    let slice = AssemblyCommandSlice::new(kind);
    let Surface::Provided(desc) = slice.command_descriptor() else {
        panic!("expected command descriptor");
    };
    repl.catalog_mut().register(desc).unwrap();
    repl.register_tool_factory(kind.command_id(), move || start_tool(kind));
    repl
}

#[test]
fn command_repl_populates_place_spec_component_path_and_commits() {
    let mut repl = repl_with_slice(AssemblyCommandKind::Place);
    let res = repl.submit(&SubmitCommandLineArgs {
        line: "PLACE /mem/bracket.opd GROUND DONE".into(),
    });
    assert!(res.error.is_empty(), "unexpected error: {}", res.error);
    let values = repl.take_pending_commit().unwrap().commit_values();
    assert_eq!(
        values.get("component_path"),
        Some(&PanelValue::Text("/mem/bracket.opd".into()))
    );
    assert_eq!(values.get("grounded"), Some(&PanelValue::Toggle(true)));
}

#[test]
fn command_repl_replace_fills_occurrence_selector_before_replacement_path() {
    let mut repl = repl_with_slice(AssemblyCommandKind::Replace);
    let res = repl.submit(&SubmitCommandLineArgs {
        line: "REPLACE 1 /mem/b.opd DONE".into(),
    });
    assert!(res.error.is_empty(), "unexpected error: {}", res.error);
    let values = repl.take_pending_commit().unwrap().commit_values();
    assert_eq!(
        values.get("occurrence"),
        Some(&PanelValue::Selection(vec!["1".into()]))
    );
    assert_eq!(
        values.get("replacement_path"),
        Some(&PanelValue::Text("/mem/b.opd".into()))
    );
}

#[test]
fn command_repl_ground_off_updates_grounded_toggle_and_commits() {
    let mut repl = repl_with_slice(AssemblyCommandKind::Ground);
    let res = repl.submit(&SubmitCommandLineArgs {
        line: "GROUND 1 OFF DONE".into(),
    });
    assert!(res.error.is_empty(), "unexpected error: {}", res.error);
    let values = repl.take_pending_commit().unwrap().commit_values();
    assert_eq!(
        values.get("occurrence"),
        Some(&PanelValue::Selection(vec!["1".into()]))
    );
    assert_eq!(values.get("grounded"), Some(&PanelValue::Toggle(false)));
}
