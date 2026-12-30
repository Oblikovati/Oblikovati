// SPDX-License-Identifier: GPL-2.0-only
//! What the Customize dialog shows now, read from the accessible widgets.

use crate::{a11y::A11yNode, steps::shell::live_controls::eventually, world::BddWorld};

/// One row of the available commands.
#[derive(Clone, Debug)]
pub(super) struct SourceRow {
    pub(super) name: String,
    pub(super) node: A11yNode,
}

/// One staged row of the custom panel with its two options.
#[derive(Clone, Debug)]
pub(super) struct TargetRow {
    pub(super) name: String,
    pub(super) node: A11yNode,
    pub(super) large: A11yNode,
    pub(super) text: A11yNode,
}

#[derive(Clone, Debug)]
pub(super) struct CustomizeView {
    pub(super) nodes: Vec<A11yNode>,
    pub(super) dialog: A11yNode,
    pub(super) category: String,
    pub(super) target: String,
    /// The mark "*" after the name of the custom panel.
    pub(super) pending: bool,
    pub(super) source: Vec<SourceRow>,
    pub(super) staged: Vec<TargetRow>,
}

impl CustomizeView {
    /// The nodes follow the order in which the dialog draws its columns.
    pub(super) fn read(world: &BddWorld) -> Result<Self, String> {
        let nodes = dialog_nodes(world)?;
        let shown = list_value(&nodes, "Custom panel")?;
        let staged = between(&nodes, ("label", "Text"), "Up");
        Ok(Self {
            dialog: nodes[0].clone(),
            category: list_value(&nodes, "Available commands")?.to_owned(),
            target: shown.trim_end_matches('*').trim().to_owned(),
            pending: shown.ends_with('*'),
            source: source_rows(between(&nodes, ("button", "Name"), "Add to panel")),
            staged: staged_rows(staged)?,
            nodes,
        })
    }

    pub(super) fn source_names(&self) -> Vec<&str> {
        self.source.iter().map(|row| &*row.name).collect()
    }

    pub(super) fn staged_names(&self) -> Vec<&str> {
        self.staged.iter().map(|row| &*row.name).collect()
    }

    pub(super) fn source_row(&self, name: &str) -> Result<&SourceRow, String> {
        let found = self.source.iter().find(|row| row.name == name);
        found.ok_or_else(|| absent("available commands", name, &self.source_names()))
    }

    pub(super) fn staged_row(&self, name: &str) -> Result<&TargetRow, String> {
        let found = self.staged.iter().find(|row| row.name == name);
        found.ok_or_else(|| absent("custom panel", name, &self.staged_names()))
    }

    /// The rows that the list shows without a turn of the wheel.
    pub(super) fn source_on_screen(&self) -> Vec<&SourceRow> {
        let shown = |row: &&SourceRow| row.node.bounds.is_some();
        self.source.iter().filter(shown).collect()
    }
}

/// The dialog and its content, on each of its pages.
pub(super) fn dialog_nodes(world: &BddWorld) -> Result<Vec<A11yNode>, String> {
    let mut nodes = world.query_widgets()?;
    let titles = ["Customize", "Document Settings"];
    let is_open = |node: &A11yNode| titles.iter().any(|it| is(node, "dialog", it));
    let start = nodes.iter().position(is_open);
    let start = start.ok_or_else(|| format!("expected one of the dialogs {titles:?}"))?;
    Ok(nodes.split_off(start))
}

/// A button of the dialog, on each of its pages; "Close" is also the name of a window control.
pub(super) fn dialog_button(world: &BddWorld, name: &str) -> Result<A11yNode, String> {
    if let Ok(nodes) = dialog_nodes(world) {
        let found = nodes.into_iter().find(|node| is(node, "button", name));
        return found.ok_or_else(|| format!("button {name:?}: expected it in the dialog"));
    }
    if name != "Close" {
        let nodes = world.query_widgets()?;
        if let Some(found) = nodes.into_iter().rfind(|node| is(node, "button", name)) {
            return Ok(found);
        }
    }
    Err(format!(
        "button {name:?}: expected it in an active dialog or panel"
    ))
}

fn absent(list: &str, name: &str, rows: &[&str]) -> String {
    format!("{list}: expected the row {name:?}, got {rows:?}")
}

fn is(node: &A11yNode, role: &str, name: &str) -> bool {
    node.role == role && node.name == name
}

/// A closed list tells its chosen row as its value.
fn list_value<'a>(nodes: &'a [A11yNode], name: &str) -> Result<&'a str, String> {
    let list = |node: &&A11yNode| is(node, "list item", name) && !node.value.is_empty();
    let found = nodes.iter().find(list).map(|node| &*node.value);
    found.ok_or_else(|| format!("list {name:?}: expected it on the Ribbon tab of the dialog"))
}

fn between<'a>(nodes: &'a [A11yNode], from: (&str, &str), to: &str) -> &'a [A11yNode] {
    let Some(start) = nodes.iter().position(|node| is(node, from.0, from.1)) else {
        return &[];
    };
    let rest = &nodes[start + 1..];
    let end = rest.iter().position(|node| is(node, "button", to));
    &rest[..end.unwrap_or(0)]
}

fn source_rows(nodes: &[A11yNode]) -> Vec<SourceRow> {
    let rows = nodes.iter().filter(|node| node.role == "list item");
    let row = |node: &A11yNode| SourceRow {
        name: node.name.clone(),
        node: node.clone(),
    };
    rows.map(row).collect()
}

/// Each staged row draws its name, the check box Large, and the check box Text.
fn staged_rows(nodes: &[A11yNode]) -> Result<Vec<TargetRow>, String> {
    let names = nodes.iter().enumerate();
    let names = names.filter(|(_, node)| node.role == "list item");
    names
        .map(|(at, node)| staged_row(node, &nodes[at + 1..]))
        .collect()
}

fn staged_row(node: &A11yNode, after: &[A11yNode]) -> Result<TargetRow, String> {
    let option = |at: usize, option: &str| {
        let wanted = format!("{option}: {}", node.name);
        let found = after.get(at).filter(|node| node.name == wanted);
        found
            .cloned()
            .ok_or(format!("check box {wanted:?}: expected it after its row"))
    };
    Ok(TargetRow {
        name: node.name.clone(),
        node: node.clone(),
        large: option(0, "Large")?,
        text: option(1, "Text")?,
    })
}

/// Repeat the check while the dialog follows the last input.
///
/// # Example
/// `check(world, "custom panel", |view| same(&view.staged_names(), &["2D Sketches"]))`
pub(super) fn check(
    world: &BddWorld,
    what: &str,
    probe: impl Fn(&CustomizeView) -> Result<(), String>,
) {
    eventually(what, || probe(&CustomizeView::read(world)?));
}

/// Compare a value of the dialog with the value in the step.
pub(super) fn same<T: PartialEq + std::fmt::Debug>(shown: T, expected: T) -> Result<(), String> {
    if shown == expected {
        return Ok(());
    }
    Err(format!("expected {expected:?}, got {shown:?}"))
}
