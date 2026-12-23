// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{SectionArrowheadStyle, SectionCutEdges, SectionMethod};
use oblikovati_api::types::{BASE_VIEW_FRONT, HIDDEN_LINE_VIEW_STYLE};

fn unit_box_triangles() -> Vec<[[f64; 3]; 3]> {
    // 4cm x 3cm x 2cm box centered at origin: x in [-2, 2], y in [-1.5, 1.5], z in [-1, 1]
    let v = [
        [-2., -1.5, -1.],
        [2., -1.5, -1.],
        [2., 1.5, -1.],
        [-2., 1.5, -1.],
        [-2., -1.5, 1.],
        [2., -1.5, 1.],
        [2., 1.5, 1.],
        [-2., 1.5, 1.],
    ];
    let quads = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ];
    let mut tris = Vec::new();
    for [a, b, c, d] in quads {
        tris.push([v[a], v[b], v[c]]);
        tris.push([v[a], v[c], v[d]]);
    }
    tris
}

fn sample_spec(depth_mode: SectionDepthMode, depth_distance_mm: f64) -> DrawingSectionSpec {
    DrawingSectionSpec {
        identifier: "A".into(),
        sketch_name: "Sketch1".into(),
        line_points_mm: vec![[0., -20.], [0., 20.]],
        reversed: false,
        show_entire_line: true,
        depth_mode,
        depth_distance_mm,
        include_slice: false,
        slice_whole_part: false,
        method: SectionMethod::Projected,
        cut_edges: SectionCutEdges::Smooth,
        view_projection: SectionMethod::Projected,
        first_arrowhead: SectionArrowheadStyle::ByStyle,
        second_arrowhead: SectionArrowheadStyle::ByStyle,
        scale_from_base: true,
    }
}

#[test]
fn finite_depth_clips_back_wall_triangles() {
    let tris = unit_box_triangles();
    let full_spec = sample_spec(SectionDepthMode::Full, 10.0);
    let dist_spec = sample_spec(SectionDepthMode::Distance, 10.0);
    let view = DrawingBaseViewDefinition::new_section(
        "SECTION:1",
        "VIEW:1",
        BASE_VIEW_FRONT,
        1.0,
        HIDDEN_LINE_VIEW_STYLE,
        [220., 120.],
        full_spec.clone(),
        None,
    )
    .unwrap();
    let origin = triangles_center(&tris);
    let frame = section_view_frame(&view, &full_spec).unwrap();
    let plane = cutting_plane_origin(origin, 1.0, &full_spec, &frame);

    let full_proj = SectionProjector::from_frame(
        &view,
        &full_spec,
        HIDDEN_LINE_VIEW_STYLE,
        [origin, plane],
        frame,
    );
    let full = slice_and_project_triangles(&tris, &full_proj);
    let finite_proj = SectionProjector::from_frame(
        &view,
        &dist_spec,
        HIDDEN_LINE_VIEW_STYLE,
        [origin, plane],
        frame,
    );
    let finite = slice_and_project_triangles(&tris, &finite_proj);
    assert!(
        full.max_depth_mm > finite.max_depth_mm + 5.0,
        "expected full depth ({}) > finite depth ({})",
        full.max_depth_mm,
        finite.max_depth_mm
    );
    assert!((finite.max_depth_mm - 10.0).abs() < 1e-6);
    assert!(!full.lines.is_empty());
    assert!(!finite.lines.is_empty());
}
