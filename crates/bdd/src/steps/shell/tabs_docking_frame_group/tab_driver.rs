// SPDX-License-Identifier: GPL-2.0-only
//! Real pointer input and live state for the document tab steps (#4308).

use super::ops;
pub(super) use crate::steps::shell::live_controls::*;
use crate::{a11y::A11yNode, world::BddWorld};
use oblikovati_api::wire::ActivateDocumentArgs;

/// One open document, as the live application names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OpenTab {
    pub(super) id: u64,
    pub(super) name: String,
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
    let tab_pt = center(&tab_node(world, tab));
    world
        .hover_at(tab_pt)
        .expect("hover the tab to show close mark");
    std::thread::sleep(std::time::Duration::from_millis(80));
    world.hover_widget(&name).expect("move to the close mark");
    std::thread::sleep(std::time::Duration::from_millis(80));
    click(world, "button", &name);
}
