// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingDocument,
    auxiliary_frame_from_parent_edge,
};
use oblikovati_api::types::BASE_VIEW_FRONT;

#[test]
fn auxiliary_frame_is_orthonormal_and_flips_with_side() {
    let pos = auxiliary_frame_from_parent_edge(
        crate::view_frame::ViewFrame::standard(BASE_VIEW_FRONT).unwrap(),
        [0., 1.],
        1.,
    )
    .unwrap();
    let neg = auxiliary_frame_from_parent_edge(
        crate::view_frame::ViewFrame::standard(BASE_VIEW_FRONT).unwrap(),
        [0., 1.],
        -1.,
    )
    .unwrap();
    let dot = (0..3)
        .map(|i| pos.normal[i] * pos.x_direction[i])
        .sum::<f64>();
    assert!(dot.abs() < 1e-12 && (pos.normal[0] + neg.normal[0]).abs() < 1e-12);
    assert!(
        auxiliary_frame_from_parent_edge(
            crate::view_frame::ViewFrame::standard(BASE_VIEW_FRONT).unwrap(),
            [0., 0.],
            1.
        )
        .is_err()
    );
}

#[test]
fn auxiliary_scale_link_follows_parent_until_detached() {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    let base =
        DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 0.01, [150., 150.]).unwrap();
    let frame = auxiliary_frame_from_parent_edge(
        crate::view_frame::ViewFrame::standard(BASE_VIEW_FRONT).unwrap(),
        [0., 1.],
        1.,
    )
    .unwrap();
    let aux = DrawingBaseViewDefinition::new_auxiliary(
        "A",
        "VIEW:1",
        BASE_VIEW_FRONT,
        frame,
        0.01,
        [240., 150.],
    )
    .unwrap();
    doc.add_base_view_definition(0, base).unwrap();
    doc.add_base_view_definition(0, aux).unwrap();
    doc.edit_base_view(
        0,
        "VIEW:1",
        DrawingBaseViewEdit {
            scale: Some(0.005),
            ..Default::default()
        },
    )
    .unwrap();
    assert!((doc.sheets()[0].views[1].scale - 0.005).abs() < 1e-9);
    doc.edit_base_view(
        0,
        "A",
        DrawingBaseViewEdit {
            scale: Some(0.02),
            scale_from_base: Some(false),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        !doc.sheets()[0].views[1].scale_from_base()
            && (doc.sheets()[0].views[1].scale - 0.02).abs() < 1e-9
    );
}
