// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn level(
    owner: u64,
    session_id: u64,
    index: usize,
    name: &str,
    target: u64,
    kind: InPlaceComponentKind,
) -> InPlaceEditLevel {
    InPlaceEditLevel {
        owner_document: owner,
        occurrence_session_id: session_id,
        occurrence_index: index,
        occurrence_name: name.to_owned(),
        target_document: Some(target),
        kind,
    }
}

#[test]
fn availability_disables_return_at_top_and_return_to_top_at_depth_one() {
    let top = InPlaceReturnAvailability::for_depth(0);
    assert!(!top.can_return_to_parent());
    assert!(!top.can_return_to_top());

    let depth_one = InPlaceReturnAvailability::for_depth(1);
    assert!(depth_one.can_return_to_parent());
    assert!(!depth_one.can_return_to_top());

    let depth_two = InPlaceReturnAvailability::for_depth(2);
    assert!(depth_two.can_return_to_parent());
    assert!(depth_two.can_return_to_top());
}

#[test]
fn nested_enter_return_parent_and_return_top_support_undo_redo() {
    let sub = level(1, 10, 0, "SubAssembly:1", 2, InPlaceComponentKind::Assembly);
    let leaf = level(2, 20, 0, "LeafPart:1", 3, InPlaceComponentKind::Part);
    let doc_labels: Vec<String> = vec!["Place Component".to_owned()];

    let mut history = InPlaceEditHistory::default();
    assert!(!history.return_to(InPlaceReturnTarget::Parent, &doc_labels));
    assert!(!history.return_to(InPlaceReturnTarget::Top, &doc_labels));

    assert!(history.enter(vec![sub.clone()], &doc_labels));
    assert_eq!(history.depth(), 1);
    assert!(!history.return_to(InPlaceReturnTarget::Top, &doc_labels));

    assert!(history.enter(vec![sub.clone(), leaf.clone()], &doc_labels));
    assert_eq!(history.depth(), 2);
    assert_eq!(history.current(), Some(&leaf));

    assert!(history.return_to(InPlaceReturnTarget::Parent, &doc_labels));
    assert_eq!(history.depth(), 1);
    assert_eq!(history.current(), Some(&sub));
    assert_eq!(history.undo_label_at(&doc_labels), Some("Return to Parent"));

    assert_eq!(
        history.undo_at(&doc_labels),
        Some([sub.clone(), leaf.clone()].as_slice())
    );
    assert_eq!(history.redo_label_at(&doc_labels), Some("Return to Parent"));

    assert!(history.return_to(InPlaceReturnTarget::Top, &doc_labels));
    assert_eq!(history.depth(), 0);
    assert_eq!(history.undo_label_at(&doc_labels), Some("Return to Top"));
    assert_eq!(history.redo_label_at(&doc_labels), None);

    assert_eq!(
        history.undo_at(&doc_labels),
        Some([sub.clone(), leaf.clone()].as_slice())
    );
    assert_eq!(history.undo_at(&doc_labels), Some([sub.clone()].as_slice()));
    assert_eq!(history.undo_at(&doc_labels), Some([].as_slice()));
    assert_eq!(history.undo_at(&doc_labels), None);

    assert_eq!(history.redo_at(&doc_labels), Some([sub.clone()].as_slice()));
    assert_eq!(
        history.redo_at(&doc_labels),
        Some([sub.clone(), leaf.clone()].as_slice())
    );
    assert_eq!(history.redo_at(&doc_labels), Some([].as_slice()));
    assert_eq!(history.redo_at(&doc_labels), None);
}

#[test]
fn interleaved_document_edits_defer_in_place_undo_until_history_matches() {
    let sub = level(1, 10, 0, "SubAssembly:1", 2, InPlaceComponentKind::Assembly);
    let before_edit = vec!["Place Component".to_owned()];
    let after_edit = vec![
        "Place Component".to_owned(),
        "Set Occurrence BOM Structure".to_owned(),
    ];

    let mut history = InPlaceEditHistory::default();
    assert!(history.enter(vec![sub.clone()], &before_edit));
    assert_eq!(history.undo_label_at(&after_edit), None);
    assert_eq!(history.undo_at(&after_edit), None);
    assert_eq!(
        history.undo_label_at(&before_edit),
        Some("Edit In-Place: SubAssembly:1")
    );
    assert_eq!(history.undo_at(&before_edit), Some([].as_slice()));
}
