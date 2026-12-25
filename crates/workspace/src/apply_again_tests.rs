// SPDX-License-Identifier: GPL-2.0-only
//! Apply never leaves a tool open that would make the same feature again (#4432).
use crate::workspace_tool_commit::clear_selections;
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolPick, ToolStepOutcome,
};
use std::collections::BTreeMap;

/// A tool with two selections; it keeps the one with the name in `refuses`.
struct KeepsItems {
    values: BTreeMap<String, PanelValue>,
    refuses: &'static str,
}

fn tool(refuses: &'static str) -> KeepsItems {
    let items = || PanelValue::Selection(vec!["edge:01".into()]);
    let mut values = BTreeMap::from([("edges".to_owned(), items()), ("hidden".into(), items())]);
    values.insert("radius".into(), PanelValue::Expression("2 mm".into()));
    KeepsItems { values, refuses }
}

impl InteractiveTool for KeepsItems {
    fn command_id(&self) -> &str {
        "Test.KeepsItems"
    }

    fn prompt(&self) -> &str {
        ""
    }

    fn options(&self) -> &[&str] {
        &[]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        PropertyPanelSpec::new("Test.KeepsItems", "Keeps Items")
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        self.values.clone()
    }

    fn on_viewport_pick(&mut self, _pick: ToolPick) -> ToolStepOutcome {
        self.on_escape()
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if field_id == self.refuses {
            let reason = format!("{field_id} needs an item");
            return ToolStepOutcome::Rejected { reason };
        }
        self.values.insert(field_id.into(), value);
        ToolStepOutcome::Continue {
            prompt: String::new(),
            message: None,
        }
    }

    fn on_command_token(&mut self, _token: &CommandToken) -> ToolStepOutcome {
        self.on_escape()
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        self.on_escape()
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: String::new(),
        }
    }
}

#[test]
fn all_selections_go_away_and_the_sizes_stay() {
    let mut tool = tool("");
    clear_selections(&mut tool).unwrap();
    let empty = PanelValue::Selection(Vec::new());
    assert_eq!(
        (&tool.values["edges"], &tool.values["hidden"]),
        (&empty, &empty)
    );
    assert_eq!(tool.values["radius"], PanelValue::Expression("2 mm".into()));
}

#[test]
fn a_field_that_keeps_its_items_is_reported_by_name() {
    let refused = clear_selections(&mut tool("edges")).unwrap_err();
    assert!(
        refused.contains("\"edges\" keeps its selection"),
        "{refused}"
    );
    assert!(refused.contains("needs an item"), "{refused}");
}
