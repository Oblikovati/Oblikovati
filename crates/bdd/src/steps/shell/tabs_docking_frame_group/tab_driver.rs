// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input and live state for the document tab steps (#4308).

use super::ops;
use crate::{a11y::A11yNode, world::BddWorld, world_widgets::widget_center};
use oblikovati_api::wire::ActivateDocumentArgs;
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(4);
const POLL: Duration = Duration::from_millis(60);

/// One open document, as the live application names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OpenTab {
    pub(super) id: u64,
    pub(super) name: String,
}

/// Repeat `probe` until it gives a value; the last refusal becomes the failure text.
///
/// # Example
/// `eventually("the menu opens", || menu_row(world, "Close"))`
pub(super) fn eventually<T>(what: &str, mut probe: impl FnMut() -> Result<T, String>) -> T {
    let deadline = Instant::now() + PATIENCE;
    loop {
        match probe() {
            Ok(found) => return found,
            Err(cause) if Instant::now() >= deadline => panic!("{what}: {cause}"),
            Err(_) => std::thread::sleep(POLL),
        }
    }
}

/// The document that the scenario opened at `position` (0 is the first).
pub(super) fn opened(world: &BddWorld, position: usize) -> OpenTab {
    let known = &world.shell.open_documents;
    let id = known.get(position).map(|(_, id)| *id);
    let id = id.unwrap_or_else(|| panic!("open document {position}: expected it in {known:?}"));
    live_tab(world, id).unwrap_or_else(|| panic!("open document {id}: expected it to be open"))
}

/// The last document of `kind` ("part", "drawing") that the scenario opened.
pub(super) fn opened_kind(world: &BddWorld, kind: &str) -> OpenTab {
    let rows = ops::list_documents(world);
    let is_kind = |id: &u64| rows.iter().any(|row| row.id == *id && row.type_ == kind);
    let ids = world.shell.open_documents.iter().rev().map(|(_, id)| *id);
    let id = ids.into_iter().find(|id| is_kind(id));
    let id = id.unwrap_or_else(|| panic!("open {kind}: expected one in {rows:?}"));
    live_tab(world, id).expect("a listed document")
}

pub(super) fn live_tab(world: &BddWorld, id: u64) -> Option<OpenTab> {
    let row = ops::list_documents(world)
        .into_iter()
        .find(|row| row.id == id)?;
    Some(OpenTab { id, name: row.name })
}

pub(super) fn nodes(world: &BddWorld) -> Vec<A11yNode> {
    world.query_widgets().expect("query accessible widgets")
}

/// Every node of `role`, for a failure text that shows what the window really has.
fn names_with_role(nodes: &[A11yNode], role: &str) -> Vec<String> {
    let same = nodes.iter().filter(|node| node.role.contains(role));
    same.map(|node| node.name.clone()).collect()
}

/// The node with exactly this name and role.
pub(super) fn control(world: &BddWorld, role: &str, name: &str) -> Result<A11yNode, String> {
    let nodes = nodes(world);
    let found = nodes
        .iter()
        .rfind(|node| node.role.contains(role) && node.name == name);
    found.cloned().ok_or_else(|| {
        let shown = names_with_role(&nodes, role);
        format!("{role} {name:?}: expected it in the window, got {shown:?}")
    })
}

pub(super) fn await_control(world: &BddWorld, role: &str, name: &str) -> A11yNode {
    eventually("accessible control", || control(world, role, name))
}

pub(super) fn await_absent(world: &BddWorld, role: &str, name: &str) {
    eventually("closed control", || match control(world, role, name) {
        Ok(node) => Err(format!("expected {role} {name:?} to be gone, got {node:?}")),
        Err(_) => Ok(()),
    });
}

pub(super) fn center(node: &A11yNode) -> [i16; 2] {
    widget_center(node, &node.name).expect("a control with an area")
}

pub(super) fn click_node(world: &mut BddWorld, node: &A11yNode) {
    world.click_at(center(node)).expect("click the control");
    std::thread::sleep(POLL);
}

/// The control after a layout change: Home, for example, moves the tab strip to the left edge.
pub(super) fn still_control(world: &BddWorld, role: &str, name: &str) -> A11yNode {
    let mut before = None;
    eventually("control at rest", || {
        let node = control(world, role, name)?;
        let place = Some(center(&node));
        if before == place {
            return Ok(node);
        }
        Err(format!(
            "{role} {name:?}: expected it at {:?}, got {place:?}",
            std::mem::replace(&mut before, place)
        ))
    })
}

pub(super) fn click(world: &mut BddWorld, role: &str, name: &str) {
    let node = still_control(world, role, name);
    click_node(world, &node);
}

pub(super) fn tab_node(world: &BddWorld, tab: &OpenTab) -> A11yNode {
    await_control(world, "tab", &tab.name)
}

pub(super) fn click_tab(world: &mut BddWorld, tab: &OpenTab) {
    click(world, "tab", &tab.name);
}

/// The host and the drawn tab strip must agree on the active document.
pub(super) fn assert_active(world: &mut BddWorld, tab: &OpenTab) {
    eventually("active document", || {
        let rows = ops::list_documents(world);
        let active = rows.iter().find(|row| row.active).map(|row| row.id);
        if active != Some(tab.id) {
            return Err(format!(
                "expected {tab:?}, got document {active:?} of {rows:?}"
            ));
        }
        let node = control(world, "tab", &tab.name)?;
        let shown = node.checked.then_some(());
        shown.ok_or_else(|| format!("expected the tab {:?} to look active", tab.name))
    });
    world.shell.active_document_id = Some(tab.id);
}

/// The document is still open and its tab is still in the strip.
pub(super) fn assert_open(world: &BddWorld, tab: &OpenTab) {
    assert_eq!(live_tab(world, tab.id).as_ref(), Some(tab), "open document");
    let _ = tab_node(world, tab);
}

/// Make `tab` active through the host; for a "given" that is not the subject of the test.
pub(super) fn make_active(world: &mut BddWorld, tab: &OpenTab) {
    let request = ActivateDocumentArgs { id: tab.id };
    let client = world.client().expect("wire client");
    let done = client.documents().activate(&request);
    done.expect("documents.activate");
    assert_active(world, tab);
}

/// The browser root names the document that the workspace shows.
pub(super) fn assert_browser_shows(world: &mut BddWorld, tab: &OpenTab) {
    let stem = tab
        .name
        .rsplit_once('.')
        .map_or(&*tab.name, |(stem, _)| stem);
    eventually("model browser root", || {
        let nodes = nodes(world);
        let rows = names_with_role(&nodes, "tree item");
        let found = rows.first().is_some_and(|row| row.starts_with(stem));
        found
            .then_some(())
            .ok_or_else(|| format!("expected a first browser row for {stem:?}, got {rows:?}"))
    });
}

/// Dear ImGui shows the close mark of an inactive tab only below the pointer.
pub(super) fn click_close_mark(world: &mut BddWorld, tab: &OpenTab) {
    let name = format!("Close {}", tab.name);
    world.hover_widget(&name).expect("move to the close mark");
    click(world, "button", &name);
}
