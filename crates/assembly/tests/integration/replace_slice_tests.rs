// SPDX-License-Identifier: GPL-2.0-only
//! Focused integration tests for `Assembly.Replace` slice `commit_values()` selector preservation.

use oblikovati_assembly::{AssemblyCommandKind, AssemblyCommandSlice};
use oblikovati_command_core::{
    CommandSlice, PanelValue, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
};

#[test]
fn replace_slice_commit_values_includes_occurrence_selector_and_replacement_path() {
    let slice = AssemblyCommandSlice::new(AssemblyCommandKind::Replace);
    let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else {
        panic!("expected Assembly.Replace tool");
    };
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
