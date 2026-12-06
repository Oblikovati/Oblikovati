// SPDX-License-Identifier: GPL-2.0-only
use crate::model::{
    DrawingBaseViewDefinition, DrawingDocument, ProjectedDirection, projected_orientation,
};
use oblikovati_api::types::{
    BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_TOP, DRAFTING_ANSI, DRAFTING_ISO,
};

#[test]
fn break_and_restore_vertical_alignment_toggles_label_and_callout() {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    let base = DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 1., [150., 120.]).unwrap();
    let child = DrawingBaseViewDefinition::new_projected(
        "VIEW:2",
        "VIEW:1",
        BASE_VIEW_TOP,
        1.,
        [175., 200.],
    )
    .unwrap();
    doc.add_base_view_definition(0, base).unwrap();
    doc.add_base_view_definition(0, child).unwrap();

    doc.set_projected_view_alignment(0, "VIEW:2", true, "break", None)
        .unwrap();
    let v = &doc.sheets()[0].views[1];
    assert!(v.alignment_broken);
    assert_eq!(v.alignment_callout.as_deref(), Some("A"));
    assert!(v.show_label());
    assert_eq!(v.label(), "VIEW A-A  SCALE 1:1");

    doc.set_projected_view_alignment(0, "VIEW:2", false, "vertical", Some("VIEW:1"))
        .unwrap();
    let v = &doc.sheets()[0].views[1];
    assert!(!v.alignment_broken);
    assert!(!v.show_label());
    assert_eq!(v.label(), "");
    assert!((v.center_x_mm - 150.).abs() < 1e-6);
}

#[test]
fn diagonal_direction_projects_to_isometric_orientation() {
    assert_eq!(
        ProjectedDirection::from_offset([100., 100.], [180., 30.]),
        ProjectedDirection::Diagonal
    );
    assert_eq!(
        projected_orientation(BASE_VIEW_FRONT, ProjectedDirection::Diagonal, DRAFTING_ISO),
        BASE_VIEW_ISO
    );
    assert_eq!(
        projected_orientation(BASE_VIEW_FRONT, ProjectedDirection::Diagonal, DRAFTING_ANSI),
        BASE_VIEW_ISO
    );
}
