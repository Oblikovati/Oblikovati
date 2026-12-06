// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{DrawingBaseViewDefinition, DrawingDocument};
use oblikovati_api::types::{BASE_VIEW_FRONT, HIDDEN_LINE_VIEW_STYLE};

fn sample_spec(id: &str) -> DrawingSectionSpec {
    DrawingSectionSpec {
        identifier: id.into(),
        sketch_name: "Sketch1".into(),
        line_points_mm: vec![[0., -20.], [0., 20.]],
        reversed: false,
        show_entire_line: true,
        depth_mode: SectionDepthMode::Full,
        depth_distance_mm: 10.0,
        include_slice: false,
        slice_whole_part: true,
        method: SectionMethod::Projected,
        cut_edges: SectionCutEdges::Smooth,
        view_projection: SectionMethod::Projected,
        first_arrowhead: SectionArrowheadStyle::ByStyle,
        second_arrowhead: SectionArrowheadStyle::ByStyle,
        scale_from_base: true,
    }
}

#[test]
fn normalizing_clears_slice_whole_part_when_slice_disabled() {
    let spec = sample_spec("A").normalized().unwrap();
    assert!(!spec.include_slice);
    assert!(!spec.slice_whole_part);
}

#[test]
fn section_view_lifecycle_and_property_edits_work() {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("part.opd").unwrap();
    let base =
        DrawingBaseViewDefinition::new("VIEW:1", BASE_VIEW_FRONT, 1.0, [100., 120.]).unwrap();
    doc.add_base_view_definition(0, base).unwrap();

    let section = DrawingBaseViewDefinition::new_section(
        "SECTION:1",
        "VIEW:1",
        BASE_VIEW_FRONT,
        1.0,
        HIDDEN_LINE_VIEW_STYLE,
        [220., 120.],
        sample_spec("A"),
        None,
    )
    .unwrap();
    doc.add_base_view_definition(0, section).unwrap();
    assert_eq!(doc.sheets()[0].views[1].label(), "SECTION A-A  SCALE 1:1");

    doc.edit_section_properties(
        0,
        "SECTION:1",
        DrawingSectionPropertiesEdit {
            reversed: Some(true),
            show_entire_line: Some(false),
            depth_mode: Some(SectionDepthMode::Distance),
            depth_distance_mm: Some(12.5),
            first_arrowhead: Some(SectionArrowheadStyle::Open),
            ..Default::default()
        },
    )
    .unwrap();
    let updated = doc.sheets()[0].views[1].section.as_ref().unwrap();
    assert!(updated.reversed);
    assert!(!updated.show_entire_line);
    assert_eq!(updated.depth_mode, SectionDepthMode::Distance);
    assert!((updated.depth_distance_mm - 12.5).abs() < 1e-9);
    assert_eq!(updated.first_arrowhead, SectionArrowheadStyle::Open);
}
