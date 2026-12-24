// SPDX-License-Identifier: GPL-2.0-only
//! Add-ins read the selection of the window, and hear about each change one time (#4429).

use crate::wire_ext_views_styles::part_workspace;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace};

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
