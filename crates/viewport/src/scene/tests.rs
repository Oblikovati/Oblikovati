// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn color_admission_requires_opaque_neighbors_with_identical_bits() {
    let triangle = |color| ViewportTriangle {
        positions: [[0.; 3]; 3],
        normals: None,
        color,
        face_index: None,
    };
    let red = triangle([0., 0.5, 1., 1.]);
    let signed_zero = triangle([-0., 0.5, 1., 1.]);
    let translucent = triangle([0., 0.5, 1., 0.5]);
    let order = [red, red, signed_zero, red, red, translucent, translucent];
    let resolved = resolve_triangles(&order, MeshDebug::default(), false);
    let sizes = resolved
        .chunk_by(same_opaque_batch)
        .map(<[_]>::len)
        .collect::<Vec<_>>();
    assert_eq!(sizes, [2, 1, 2, 1, 1]);
}

#[test]
fn one_array_preserves_each_triangles_winding_and_flat_normal() {
    let forward = ViewportTriangle {
        positions: [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
        normals: None,
        color: [1.; 4],
        face_index: None,
    };
    let backward = ViewportTriangle {
        positions: [[0., 0., 1.], [0., 1., 1.], [1., 0., 1.]],
        ..forward
    };
    let batch = [forward, backward];
    let resolved = resolve_triangles(&batch, MeshDebug::default(), false);
    let array = batch_vertices(&resolved).unwrap();
    assert_eq!(array.vertex_number(), 6);
    for (offset, triangle) in batch.into_iter().enumerate() {
        let start = (offset * 3 + 1) as i32;
        let normal = crate::render_normal::triangle_normal(triangle.positions).map(f64::from);
        for rank in start..start + 3 {
            assert_eq!(array.edge(rank).unwrap(), rank);
            assert_eq!(array.vertex_normal_xyz(rank).unwrap(), normal);
        }
    }
}

#[test]
fn diagnostic_shader_emits_calibrated_colors_across_all_modes() {
    use oblikovati_model::surfacing::diagnostics::{
        DiagnosticShaderMode, DraftClassification, ZebraColorScheme, zebra_band_rgba,
    };

    let camera = ViewportCamera {
        eye: [0.0, 0.0, 20.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        ..ViewportCamera::default()
    };

    // 1. Flat triangle under Zebra subdivides into black & white bands.
    let flat = ViewportTriangle {
        positions: [[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 20.0, 0.0]],
        normals: Some([[0.0, 0.0, 1.0]; 3]),
        color: [0.6, 0.6, 0.6, 1.0],
        face_index: Some(0),
    };
    let zebra = ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::Zebra);
    let flat_zebra = zebra.shade_scene(&[flat], camera);
    assert!(flat_zebra.len() >= 4);
    assert!(
        flat_zebra
            .iter()
            .any(|t| t.color == zebra_band_rgba(true, ZebraColorScheme::BlackWhite))
    );
    assert!(
        flat_zebra
            .iter()
            .any(|t| t.color == zebra_band_rgba(false, ZebraColorScheme::BlackWhite))
    );

    // 2. Curved triangle with varying normals under Zebra produces screen-space bands.
    let curved = ViewportTriangle {
        positions: [[0.0, 0.0, 10.0], [2.0, 0.0, 9.8], [0.0, 4.0, 9.2]],
        normals: Some([[0.0, 0.0, 1.0], [0.2, 0.0, 0.98], [0.0, 0.4, 0.9165]]),
        color: [0.6, 0.6, 0.6, 1.0],
        face_index: Some(1),
    };
    let curved_zebra = zebra.shade_scene(&[curved], camera);
    assert!(curved_zebra.len() >= 4);

    // 3. Curvature on flat triangle emits green (hue 150°), on curved convex triangle emits non-green.
    let gauss = ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::GaussianCurvature);
    let flat_gauss = gauss.shade_scene(&[flat], camera);
    let curved_gauss = gauss.shade_scene(&[curved], camera);
    assert!(flat_gauss[0].color[1] > flat_gauss[0].color[0]);
    assert_ne!(flat_gauss[0].color, curved_gauss[0].color);

    // 4. Draft Angle, Orientation, Isophote, LightTunnel, and ClayAO emit distinct calibrated colors.
    let draft = ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::DraftAngle);
    assert_eq!(
        draft.shade_scene(&[flat], camera)[0].color,
        DraftClassification::Positive.alias_rgba()
    );
    let orient = ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::Orientation);
    let back_tri = ViewportTriangle {
        normals: Some([[0.0, 0.0, -1.0]; 3]),
        ..flat
    };
    assert_eq!(
        orient.shade_scene(&[flat], camera)[0].color,
        orient.orientation.front_color
    );
    assert_eq!(
        orient.shade_scene(&[back_tri], camera)[0].color,
        orient.orientation.back_color
    );
    for mode in [
        DiagnosticShaderMode::Isophote,
        DiagnosticShaderMode::LightTunnel,
        DiagnosticShaderMode::ClayAo,
    ] {
        let shader = ViewportDiagnosticShader::from_mode(mode);
        let out = shader.shade_scene(&[curved], camera);
        assert_eq!(out.len(), 1);
        assert!(out[0].color.iter().all(|c| (0.0..=1.0).contains(c)));
        assert_ne!(out[0].color, curved.color);
    }
}

#[test]
fn diagnostic_shader_preserves_unshaded_overlay_colors() {
    use oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode;

    let camera = ViewportCamera {
        eye: [0.0, 0.0, 20.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        ..ViewportCamera::default()
    };
    let surface_tri = ViewportTriangle {
        positions: [[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 20.0, 0.0]],
        normals: Some([[0.0, 0.0, 1.0]; 3]),
        color: [0.6, 0.6, 0.6, 1.0],
        face_index: Some(0),
    };
    let isoparm = ViewportTriangle {
        positions: [[0.0, 0.0, 0.01], [20.0, 0.0, 0.01], [20.0, 0.05, 0.01]],
        normals: None,
        color: [0.10, 0.82, 0.28, 1.0],
        face_index: None,
    };
    let cv_marker = ViewportTriangle {
        positions: [[5.0, 5.0, 0.02], [5.2, 5.0, 0.02], [5.2, 5.2, 0.02]],
        normals: None,
        color: [0.95, 0.20, 0.15, 1.0],
        face_index: None,
    };
    let hull_line = ViewportTriangle {
        positions: [[0.0, 5.0, 0.02], [10.0, 5.0, 0.02], [10.0, 5.05, 0.02]],
        normals: None,
        color: [0.75, 0.55, 0.20, 1.0],
        face_index: None,
    };
    let curve_line = ViewportTriangle {
        positions: [[0.0, 10.0, 0.02], [10.0, 10.0, 0.02], [10.0, 10.05, 0.02]],
        normals: None,
        color: [0.15, 0.72, 0.98, 1.0],
        face_index: None,
    };
    let input = [surface_tri, isoparm, cv_marker, hull_line, curve_line];

    for mode in [
        DiagnosticShaderMode::Zebra,
        DiagnosticShaderMode::GaussianCurvature,
        DiagnosticShaderMode::DraftAngle,
        DiagnosticShaderMode::Isophote,
    ] {
        let out = ViewportDiagnosticShader::from_mode(mode).shade_scene(&input, camera);
        let overlay_colors: Vec<[f32; 4]> = out
            .iter()
            .filter(|t| t.face_index.is_none())
            .map(|t| t.color)
            .collect();
        assert_eq!(
            overlay_colors,
            vec![
                isoparm.color,
                cv_marker.color,
                hull_line.color,
                curve_line.color,
            ],
            "overlay colors must stay untouched under {mode:?}"
        );
        // Surface face triangles must still be shaded by the diagnostic shader.
        let face_tris: Vec<_> = out.iter().filter(|t| t.face_index == Some(0)).collect();
        assert!(
            !face_tris.is_empty(),
            "{mode:?} must keep surface triangles"
        );
        if mode == DiagnosticShaderMode::Zebra {
            assert!(
                face_tris.len() >= 4,
                "Zebra must still slice surface face triangles"
            );
        } else {
            assert_ne!(
                face_tris[0].color, surface_tri.color,
                "{mode:?} must still recolor surface face triangles"
            );
        }
    }
}
