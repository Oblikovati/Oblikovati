// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{DrawingBaseViewDefinition, DrawingBaseViewEdit, DrawingDocument};
use oblikovati_api::types::{BASE_VIEW_TOP, HIDDEN_LINE_VIEW_STYLE};

fn sample_spec(id: &str) -> DrawingDetailSpec {
    DrawingDetailSpec {
        identifier: id.into(),
        fence_shape: DetailFenceShape::Circular,
        cutout_shape: DetailCutoutShape::Smooth,
        fence_center_mm: [5., 4.],
        fence_extents_mm: [12., 12.],
        attach_fence: false,
        full_boundary: true,
        connection_line: true,
        scale_from_base: false,
    }
}

#[test]
fn irregular_cutout_disables_full_boundary_and_connection_line() {
    let mut spec = sample_spec("A");
    spec.cutout_shape = DetailCutoutShape::Irregular;
    let normalized = spec.normalized().unwrap();
    assert!(!normalized.full_boundary);
    assert!(!normalized.connection_line);
}

#[test]
fn duplicate_detail_identifiers_and_scale_link_work() {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    let base = DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_TOP, 0.01, [120., 150.]).unwrap();
    doc.add_base_view_definition(0, base).unwrap();

    let d1 = DrawingBaseViewDefinition::new_detail(
        "DETAIL:1",
        "VIEW:1",
        BASE_VIEW_TOP,
        0.02,
        HIDDEN_LINE_VIEW_STYLE,
        [260., 150.],
        sample_spec("C"),
        None,
    )
    .unwrap();
    let d2 = DrawingBaseViewDefinition::new_detail(
        "DETAIL:2",
        "VIEW:1",
        BASE_VIEW_TOP,
        0.02,
        HIDDEN_LINE_VIEW_STYLE,
        [260., 80.],
        sample_spec("E"),
        None,
    )
    .unwrap();
    doc.add_base_view_definition(0, d1).unwrap();
    doc.add_base_view_definition(0, d2).unwrap();

    // Renaming DETAIL:2's identifier to "C" succeeds without duplicate-name failure.
    doc.edit_base_view(
        0,
        "DETAIL:2",
        DrawingBaseViewEdit {
            name: Some("C"),
            scale_from_base: Some(true),
            ..Default::default()
        },
    )
    .unwrap();
    let sheet = &doc.sheets()[0];
    assert_eq!(sheet.views[1].display_identifier(), "C");
    assert_eq!(sheet.views[2].display_identifier(), "C");
    assert!((sheet.views[2].scale - 0.01).abs() < 1e-9);
    assert_eq!(sheet.views[2].label(), "DETAIL C  SCALE 1:100");
}

#[test]
fn next_detail_identifier_skips_used_letters() {
    assert_eq!(next_detail_identifier(std::iter::empty()), "A");
    assert_eq!(next_detail_identifier(["A", "B"].into_iter()), "C");
}
