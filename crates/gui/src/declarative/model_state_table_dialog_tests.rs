// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the Model State Table modal dialog (#4429).

use super::*;
use crate::declarative::view_models::part_views::GuiModelStateMember;

fn sample_states() -> GuiModelStateMembers {
    GuiModelStateMembers {
        active_id: 2,
        members: vec![
            GuiModelStateMember {
                id: 1,
                name: "Primary".into(),
                primary: true,
            },
            GuiModelStateMember {
                id: 2,
                name: "Copy State".into(),
                primary: false,
            },
        ],
        ..Default::default()
    }
}

#[test]
fn adding_and_committing_property_column_persists_in_store() {
    let mut store = ModelStateTableStore::default();
    let mut draft = ModelStateTableDraft::open_from(&store, &sample_states());
    draft.available_selected = Some("Category".into());
    draft.add_selected_property();
    assert_eq!(draft.columns, vec!["Category"]);
    draft.category = TableCategory::Suppression;
    draft.category = TableCategory::Properties;
    assert_eq!(draft.columns, vec!["Category"]);
    draft.commit_into(&mut store);
    assert_eq!(store.columns, vec!["Category"]);
}

#[test]
fn cell_edit_and_removal_round_trip() {
    let mut store = ModelStateTableStore::default();
    let mut draft = ModelStateTableDraft::open_from(&store, &sample_states());
    draft.available_selected = Some("Category".into());
    draft.add_selected_property();
    draft.start_cell_edit(2, "Category");
    if let Some(edit) = draft.editing.as_mut() {
        edit.buffer = "Prototype".into();
    }
    draft.commit_cell_edit();
    draft.commit_into(&mut store);
    assert_eq!(
        store.cells.get(&(2, "Category".into())).map(String::as_str),
        Some("Prototype")
    );
    draft.chosen_selected = Some("Category".into());
    draft.remove_selected_property();
    assert!(draft.columns.is_empty());
}
