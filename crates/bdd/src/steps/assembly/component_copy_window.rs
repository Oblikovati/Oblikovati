// SPDX-License-Identifier: GPL-2.0-only
//! The window of Copy Components and Mirror Components, as the user sees and uses it (#4433).

use super::{
    helpers::{click_widget_live, ensure_assembly_document, open_assembly_fixture},
    occurrence_selection::point_inside_bounds,
};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// A row of a list or a menu.
pub(super) const ROW: &str = "row";
pub(super) const PATIENCE: Duration = Duration::from_secs(10);
/// The heads of the File Names table.
const HEADS: [&str; 5] = [
    "Source Name",
    "Output Name",
    "Display Name",
    "Location",
    "Status",
];

/// One row of the File Names table. The first row is the assembly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct FileRow {
    pub(super) source: String,
    pub(super) output: String,
    pub(super) display: String,
    pub(super) location: String,
    pub(super) status: String,
}

impl FileRow {
    pub(super) fn is_new(&self) -> bool {
        self.location == "Source Path" && self.status == "New File"
    }
}

/// Start the command on the ribbon, and wait for its first stage.
pub(super) fn open(world: &mut BddWorld, command: &str) {
    ensure_assembly_document(world);
    let title = format!("{command} Components");
    let _ = click_widget_live(world, command);
    expect::panel_open(world, &[&title], true);
    expect::label_shown(world, "Next");
    world.assembly.active_dialog = Some(title);
}

/// The rows of a list and of a menu have the same roles for a screen reader.
fn has_role(node: &A11yNode, role: &str) -> bool {
    let rows = ["menu item", "check menu item", "list item"];
    node.role == role || (role == ROW && rows.contains(&node.role.as_str()))
}

pub(super) fn node_center(world: &BddWorld, role: &str, name: &str) -> [i16; 2] {
    let center = || {
        let nodes = world.query_widgets().ok()?;
        let mut found = nodes.iter().filter(|node| has_role(node, role));
        found.find(|node| node.name == name)?.center()
    };
    wait_for(PATIENCE, center)
        .unwrap_or_else(|| panic!("{role} {name:?}: expected on the screen, found none"))
}

/// Click the row of the Model Browser, and wait for the component in the open window.
pub(super) fn select_in_browser(world: &mut BddWorld, name: &str) {
    let row = node_center(world, "tree item", name);
    world.click_at(row).expect("click the browser row");
    // The Pattern window takes one component, and it has a text and not a list.
    if world.find_widget("Pattern Component").is_ok() {
        expect::label_shown(world, &format!("Selected: {name}"));
    } else {
        let _ = node_center(world, ROW, name);
    }
    world.assembly.selected_occurrence = Some(name.into());
}

pub(super) fn choose_row(world: &mut BddWorld, name: &str) {
    let row = node_center(world, ROW, name);
    world.click_at(row).expect("click the row of the window");
}

/// Each component of the window has a row with its status.
pub(super) fn statuses(world: &BddWorld, wanted: &[(&str, &str)]) {
    let read = || {
        let nodes = world.query_widgets().unwrap_or_default();
        let rows = nodes.into_iter().filter(|node| has_role(node, ROW));
        let is_wanted = |node: &A11yNode| wanted.iter().any(|(name, _)| node.name == *name);
        let rows = rows.filter(is_wanted).map(|node| (node.name, node.value));
        rows.collect::<Vec<_>>()
    };
    let is_same = |rows: &Vec<(String, String)>| {
        let rows = rows
            .iter()
            .map(|(name, status)| (name.as_str(), status.as_str()));
        rows.eq(wanted.iter().copied())
    };
    if wait_for(PATIENCE, || is_same(&read()).then_some(())).is_none() {
        panic!("rows of the window: expected {wanted:?}, got {:?}", read());
    }
}

/// Open the fixture; the click that shows that the window has the pointer selects a component.
pub(super) fn open_fixture_without_selection(world: &mut BddWorld, fixture: &str) {
    let _ = open_assembly_fixture(world, fixture);
    world.tap_key("Escape").expect("clear the selection");
    nothing_is_selected(world);
}

/// No row of the Model Browser is a selected one.
pub(super) fn nothing_is_selected(world: &BddWorld) {
    let is_free = || {
        let nodes = world.query_widgets().ok()?;
        let mut rows = nodes.iter().filter(|node| node.role == "tree item");
        rows.all(|node| !node.checked).then_some(())
    };
    let found = wait_for(PATIENCE, is_free);
    assert!(found.is_some(), "Model Browser: expected no selected row");
}

/// The button of an origin plane; the Model Browser has a row with the same name.
pub(super) fn plane_button(world: &mut BddWorld, name: &str) {
    let button = node_center(world, "button", name);
    world
        .click_at(button)
        .expect("click the button of the plane");
}

/// Open the branch of a row of the Model Browser when it is closed.
pub(super) fn expand_browser_row(world: &mut BddWorld, name: &str) {
    let _ = node_center(world, "tree item", name);
    if !children_of_row(world, name).is_empty() {
        return;
    }
    let nodes = world.query_widgets().expect("accessible widgets");
    let mut rows = nodes.iter().filter(|node| node.role == "tree item");
    let row = rows
        .find(|node| node.name == name)
        .and_then(|node| node.bounds);
    let [left, top, _, height] = row.expect("the place of the browser row");
    world
        .click_at([left + 8, top + height / 2])
        .expect("click the arrow of the row");
    let opened = || (!children_of_row(world, name).is_empty()).then_some(());
    let opened = wait_for(PATIENCE, opened);
    assert!(
        opened.is_some(),
        "browser row {name:?}: expected rows below it"
    );
}

/// The rows below a row of the Model Browser are farther to the right.
pub(super) fn children_of_row(world: &BddWorld, name: &str) -> Vec<String> {
    let nodes = world.query_widgets().unwrap_or_default();
    let rows = nodes.into_iter().filter(|node| node.role == "tree item");
    let mut rows: Vec<([i16; 4], String)> = rows
        .filter_map(|node| Some((node.bounds?, node.name)))
        .collect();
    rows.sort_by_key(|(bounds, _)| bounds[1]);
    let mut rows = rows.into_iter().skip_while(|(_, row)| row != name);
    let Some((parent, _)) = rows.next() else {
        return Vec::new();
    };
    let below = rows.take_while(|(bounds, _)| bounds[0] > parent[0]);
    below.map(|(_, name)| name).collect()
}

/// The open menu has these rows.
pub(super) fn menu_rows(world: &BddWorld, names: &[&str]) {
    for name in names {
        let _ = node_center(world, ROW, name);
    }
}

pub(super) fn menu_row(world: &mut BddWorld, name: &str) {
    let row = node_center(world, ROW, name);
    world.click_at(row).expect("click the menu row");
}

/// The fixture is a file in the staged folder, thus a new file beside it is there too.
pub(super) fn staged_file(world: &BddWorld, fixture: &str) {
    let folder = world.scratch_dir.as_ref().expect("a staged folder").path();
    let name = std::path::Path::new(fixture).file_name();
    let mut files = files_below(folder).into_iter();
    let is_staged = files.any(|path| path.file_name() == name);
    assert!(is_staged, "{fixture}: expected below {}", folder.display());
}

pub(super) fn files_below(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let entries = std::fs::read_dir(folder).expect("read the staged folder");
    let paths = entries.map(|entry| entry.expect("a folder entry").path());
    let below = |path: std::path::PathBuf| match path.is_dir() {
        true => files_below(&path),
        false => vec![path],
    };
    paths.flat_map(below).collect()
}

/// The selected component is a row below the name of the assembly.
pub(super) fn selected_is_below_assembly(world: &BddWorld) {
    let name = world.assembly.selected_occurrence.as_deref();
    let name = name.expect("a step that selects a component");
    let row = node_center(world, ROW, name);
    let nodes = world.query_widgets().expect("accessible widgets");
    let title = world.assembly.active_dialog.as_deref();
    let dialog = title.and_then(|title| dialog_bounds(&nodes, title));
    let assembly = document_name(world);
    let is_above = nodes.iter().any(|node| {
        let center = node.center();
        node.name == assembly
            && center.is_some_and(|at| at[1] < row[1] && point_inside_bounds(at, dialog))
    });
    assert!(
        is_above,
        "assembly {assembly:?}: expected above {name:?} in the window"
    );
}

fn document_name(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let listed = client.documents().list();
    let documents = listed
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let id = world.shell.active_document_id;
    let front = documents.into_iter().find(|it| Some(it.id) == id);
    front.expect("the active document").name
}

pub(super) fn dialog_bounds(nodes: &[A11yNode], title: &str) -> Option<[i16; 4]> {
    let mut dialogs = nodes.iter().filter(|node| node.role == "dialog");
    dialogs.find(|node| node.name == title)?.bounds
}

/// The rows of the File Names table. A cell belongs to the head above it.
pub(super) fn file_rows(world: &BddWorld) -> Vec<FileRow> {
    let nodes = world.query_widgets().unwrap_or_default();
    let head = |name: &str| {
        let mut found = nodes
            .iter()
            .filter(|node| node.name == name && node.role == "label");
        found.find_map(|node| node.bounds)
    };
    let heads: Vec<[i16; 4]> = HEADS.into_iter().filter_map(head).collect();
    let end = nodes.iter().find(|node| node.name == "Create New Assembly");
    let (true, Some(end)) = (heads.len() == HEADS.len(), end.and_then(|node| node.bounds)) else {
        return Vec::new();
    };
    let cell = |head: &[i16; 4], line: Option<i16>| {
        let in_place = |at: &[i16; 4]| {
            let same_line = line.is_none_or(|line| (at[1] - line).abs() < 4);
            (at[0] - head[0]).abs() < 4 && at[1] > head[1] && at[1] < end[1] && same_line
        };
        let found = nodes
            .iter()
            .filter(move |node| node.bounds.as_ref().is_some_and(in_place));
        found
            .map(|node| (node.bounds.map_or(0, |at| at[1]), node.name.clone()))
            .collect::<Vec<_>>()
    };
    let mut lines = cell(&heads[0], None);
    lines.sort();
    let text = |column: usize, line: i16| {
        cell(&heads[column], Some(line))
            .pop()
            .map_or_else(String::new, |it| it.1)
    };
    let row = |(line, source): (i16, String)| FileRow {
        source,
        output: text(1, line),
        display: text(2, line),
        location: text(3, line),
        status: text(4, line),
    };
    lines.into_iter().map(row).collect()
}

/// Wait until the File Names table has the expected rows.
pub(super) fn expect_files(world: &BddWorld, what: &str, holds: impl Fn(&[FileRow]) -> bool) {
    let shown = || {
        let rows = file_rows(world);
        (!rows.is_empty() && holds(&rows)).then_some(())
    };
    if wait_for(PATIENCE, shown).is_none() {
        panic!(
            "File Names table: expected {what}, got {:?}",
            file_rows(world)
        );
    }
}

/// The new component files; the row of the assembly is not one of them.
pub(super) fn component_files(rows: &[FileRow]) -> Vec<&FileRow> {
    rows.iter().skip(1).filter(|row| row.is_new()).collect()
}

/// Next, then OK with the names that the window proposes.
pub(super) fn accept_names(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
    expect_files(world, "names", |rows| !rows.is_empty());
    let _ = click_widget_live(world, "OK");
}
