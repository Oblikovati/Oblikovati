// SPDX-License-Identifier: GPL-2.0-only
//! Tests for the links between a view and its base view (#4434).

use super::BaseLinks;
use crate::model::{DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingDocument};
use oblikovati_api::types::{BASE_VIEW_BACK, BASE_VIEW_FRONT, BASE_VIEW_LEFT, BASE_VIEW_RIGHT};

const LINKED: BaseLinks = BaseLinks {
    align: true,
    orientation: true,
    definition: true,
};

/// A base view with its right side beside it.
fn pair() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let center = [100.0, 150.0];
    let base = DrawingBaseViewDefinition::new("Front", BASE_VIEW_FRONT, 1.0, center).unwrap();
    let (name, at) = ("Side", [200.0, 150.0]);
    let side = DrawingBaseViewDefinition::new_projected(name, "Front", BASE_VIEW_RIGHT, 1.0, at);
    doc.add_base_view_definition(0, base).unwrap();
    doc.add_base_view_definition(0, side.unwrap()).unwrap();
    doc
}

fn side(doc: &DrawingDocument) -> &DrawingBaseViewDefinition {
    &doc.sheets()[0].views[1]
}

fn turn_base(doc: &mut DrawingDocument) {
    let edit = DrawingBaseViewEdit {
        orientation: Some(BASE_VIEW_BACK),
        ..DrawingBaseViewEdit::default()
    };
    doc.edit_base_view(0, "Front", edit).unwrap();
}

#[test]
fn a_view_leaves_its_line_and_comes_back() {
    let mut doc = pair();
    assert_eq!(side(&doc).base_links(), LINKED);
    let free = BaseLinks {
        align: false,
        ..LINKED
    };
    doc.link_to_base(0, "Side", free).unwrap();
    assert_eq!(side(&doc).base_links(), free);
    assert!(side(&doc).show_label() && side(&doc).alignment_callout.is_some());
    doc.place_view(0, "Side", [210.0, 90.0]).unwrap();
    assert_eq!(side(&doc).center_y_mm, 90.0);
    doc.link_to_base(0, "Side", LINKED).unwrap();
    assert_eq!(side(&doc).center_y_mm, 150.0);
}

#[test]
fn a_view_without_a_definition_has_no_letter() {
    let mut doc = pair();
    let hidden = BaseLinks {
        align: false,
        definition: false,
        ..LINKED
    };
    doc.link_to_base(0, "Side", hidden).unwrap();
    assert_eq!(side(&doc).base_links(), hidden);
    assert!(!side(&doc).show_label());
    assert!(!side(&doc).label_template().contains("VIEW A-A"));
    assert!(doc.link_to_base(0, "Front", hidden).is_err());
}

#[test]
fn only_a_linked_view_turns_with_the_base_view() {
    let mut doc = pair();
    let own = BaseLinks {
        orientation: false,
        ..LINKED
    };
    doc.link_to_base(0, "Side", own).unwrap();
    turn_base(&mut doc);
    assert_eq!(side(&doc).orientation, BASE_VIEW_RIGHT);
    doc.link_to_base(0, "Side", LINKED).unwrap();
    // The first angle shows the left of the back view at its right side.
    let expected = [BASE_VIEW_LEFT, BASE_VIEW_RIGHT];
    assert!(expected.contains(&side(&doc).orientation));
}

#[test]
fn a_fixed_view_keeps_its_model_point() {
    let mut doc = pair();
    doc.fix_view(0, "Side", true).unwrap();
    let open: Vec<_> = doc.views_to_hold().collect();
    assert_eq!(open, [1]);
    doc.hold_view(1, [1.0, 2.0, 3.0]).unwrap();
    assert_eq!(doc.views_to_hold().count(), 0);
    assert_eq!(side(&doc).model_center([5.0; 3]), [1.0, 2.0, 3.0]);
    doc.fix_view(0, "Side", false).unwrap();
    assert_eq!(side(&doc).model_center([5.0; 3]), [5.0; 3]);
}
