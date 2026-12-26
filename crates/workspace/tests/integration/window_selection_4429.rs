// SPDX-License-Identifier: GPL-2.0-only
//! Add-ins read the selection of the window, and hear about each change one time (#4429).

use crate::wire_ext_views_styles::part_workspace;
use oblikovati_api::{client::Caller, wire::METHOD_MODEL_SELECTION};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|it| (*it).into()).collect()
}

fn told_counts(ws: &Workspace<MemoryDocumentFiles>) -> Vec<usize> {
    let events = ws.events().events();
    events
        .iter()
        .filter_map(|event| match event {
            DomainEvent::SelectionChanged { count } => Some(*count),
            _ => None,
        })
        .collect()
}

#[test]
fn a_new_selection_of_the_window_is_told_one_time() {
    let (mut ws, _, _) = part_workspace("Part");
    ws.events_mut().clear();
    let two = texts(&["face:1", "edge:2"]);
    assert!(ws.show_window_selection(&two));
    assert!(!ws.show_window_selection(&two), "the same selection again");
    assert_eq!(told_counts(&ws), [2]);
    assert!(ws.show_window_selection(&two[..1]));
    assert_eq!(told_counts(&ws), [2, 1]);
}

#[test]
fn an_empty_selection_of_the_window_clears_the_selection() {
    let (mut ws, _, _) = part_workspace("Part");
    ws.show_window_selection(&texts(&["body:1"]));
    ws.events_mut().clear();
    assert!(ws.show_window_selection(&[]));
    assert!(!ws.show_window_selection(&[]), "nothing is selected");
    assert_eq!(told_counts(&ws), [0]);
}

/// The kind codes of `model.selection`: 1 is a face, 2 is an edge, and 0 has no code of its own.
#[test]
fn a_face_of_a_component_is_told_as_a_face_and_the_component_is_not() {
    let (mut ws, mut guids, _) = part_workspace("Part");
    let items = [
        "occurrence/2",
        "occurrence/2/face:7",
        "occurrence/2/1/edge:3",
        "face:1",
    ];
    ws.show_window_selection(&texts(&items));
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let reply = host.call(METHOD_MODEL_SELECTION, b"{}").expect("selection");
    let told: Value = serde_json::from_slice(&reply).expect("reply");
    assert_eq!(told["refs"], json!(items));
    assert_eq!(told["kinds"], json!([0, 1, 2, 1]));
}
