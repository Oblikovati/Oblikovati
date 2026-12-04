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
