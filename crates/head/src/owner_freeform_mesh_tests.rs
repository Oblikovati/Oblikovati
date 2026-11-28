// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for smooth vs faceted Freeform Box display meshes (#3918).
use super::*;
use oblikovati_model::feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference};

fn default_spec() -> FreeformBoxSpec {
    FreeformBoxSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        center_cm: [0.0, 0.0],
        length_cm: 7.5,
        width_cm: 5.0,
        height_cm: 2.5,
        length_faces: 2,
        width_faces: 2,
        height_faces: 2,
        direction: FreeformBoxDirection::OneSide,
        symmetry_length: false,
        symmetry_width: false,
        symmetry_height: false,
    }
}

#[test]
fn smooth_and_faceted_meshes_distinguish_subdivided_and_control_cage_geometry() {
    let plane = SketchPlane::xy();
    let spec = default_spec();
    let smooth = build_freeform_box_display_triangles(&plane, &spec, true);
    let faceted = build_freeform_box_display_triangles(&plane, &spec, false);

    let smooth_surface: Vec<_> = smooth
        .iter()
        .filter(|t| t.color == FREEFORM_PURPLE)
        .collect();
    let faceted_surface: Vec<_> = faceted
        .iter()
        .filter(|t| t.color == FREEFORM_PURPLE)
        .collect();
    // 2x2x2 cage: 24 quads = 48 faceted tris; 2x Catmull-Clark: 384 quads = 768 smooth tris.
    assert_eq!(faceted_surface.len(), 48);
    assert_eq!(smooth_surface.len(), 768);

    let max_corner_radius = |tris: &[&ViewportTriangle]| {
        tris.iter()
            .flat_map(|t| {
                t.positions.iter().map(|p| {
                    let dx = p[0];
                    let dy = p[1];
                    let dz = p[2] - 1.25;
                    (dx * dx + dy * dy + dz * dz).sqrt()
                })
            })
            .fold(0.0_f32, f32::max)
    };
    let box_corner_r = (3.75_f32.powi(2) + 2.5_f32.powi(2) + 1.25_f32.powi(2)).sqrt();
    // Faceted cage reaches exact sharp box corners; Catmull-Clark rounds corners inward.
    assert!((max_corner_radius(&faceted_surface) - box_corner_r).abs() < 1e-4);
    assert!(max_corner_radius(&smooth_surface) < box_corner_r - 0.25);
}
