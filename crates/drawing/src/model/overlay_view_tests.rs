// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::BASE_VIEW_FRONT;

fn doc_with_base_view() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    doc.add_base_view_definition(
        0,
        DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 1.0, [100.0, 100.0]).unwrap(),
    )
    .unwrap();
    doc
}

#[test]
fn add_edit_and_remove_overlay_round_trip() {
    let mut doc = doc_with_base_view();
    let name = doc
        .add_view_overlay(0, "VIEW:1", DrawingOverlaySpec::new(""))
        .unwrap();
    assert_eq!(name, "VIEW:2");
    let ov = &doc.sheets()[0].views[0].overlays[0];
    assert_eq!(ov.model_state, "Primary");
    assert_eq!(ov.design_view, "Primary");
    assert!(!ov.tangent_edges);
    assert!(!ov.foreshortened);
    assert!(!ov.show_label);
    assert_eq!(ov.layer, DrawingOverlayLayer::AsOverlay);
    assert_eq!(ov.rendered_label(), "");

    doc.edit_view_overlay(
        0,
        "VIEW:1",
        &name,
        DrawingOverlayEdit {
            tangent_edges: Some(true),
            foreshortened: Some(true),
            layer: Some(DrawingOverlayLayer::AsParts),
            show_label: Some(true),
            ..Default::default()
        },
    )
    .unwrap();
    let ov = &doc.sheets()[0].views[0].overlays[0];
    assert!(ov.tangent_edges);
    assert!(ov.foreshortened);
    assert_eq!(ov.layer, DrawingOverlayLayer::AsParts);
    assert_eq!(ov.rendered_label(), "[Primary]");

    doc.edit_view_overlay(
        0,
        "VIEW:1",
        &name,
        DrawingOverlayEdit {
            tangent_edges: Some(false),
            show_label: Some(false),
            ..Default::default()
        },
    )
    .unwrap();
    let ov = &doc.sheets()[0].views[0].overlays[0];
    assert!(!ov.tangent_edges);
    assert!(!ov.foreshortened);
    assert_eq!(ov.rendered_label(), "");

    doc.remove_view_overlay(0, "VIEW:1", &name).unwrap();
    assert!(doc.sheets()[0].views[0].overlays.is_empty());
}
