// SPDX-License-Identifier: GPL-2.0-only
//! The search finds each tool that the 3D Sketch tab has.

use crate::GuiShellAction;
use crate::command_search::catalog::{COMMANDS, SearchableCommand};
use crate::declarative::command_search_sketch3d::TOOLS;
use std::collections::BTreeSet;

fn ids(rows: &[SearchableCommand]) -> Vec<&'static str> {
    let actions = rows.iter().map(|row| (row.action)());
    let id = |action| match action {
        GuiShellAction::Command(id) => Some(id),
        _ => None,
    };
    actions.filter_map(id).collect()
}

#[test]
fn a_tool_has_the_path_of_its_ribbon_panel() {
    let row = TOOLS.iter().find(|row| row.label == "Equation Curve");
    let path = row.map(|row| row.category);
    assert_eq!(path, Some("3D Sketch > Draw > Equation Curve"));
}

#[test]
fn no_tool_has_two_rows() {
    let all = [ids(TOOLS), ids(COMMANDS)].concat();
    let tools = all.iter().filter(|id| id.starts_with("Sketch3D."));
    let count = tools.clone().count();
    assert_eq!(tools.collect::<BTreeSet<_>>().len(), count, "{all:?}");
}
