// SPDX-License-Identifier: GPL-2.0-only
//! Verify viewport diagnostic shading, mesh debug toggles, spatial point picking,
//! datum overlays, and offscreen native-title refusals (#4308).
use super::*;
use crate::{
    ViewportDatumAxis, ViewportDiagnosticShader, ViewportNavigation, ViewportSpatialPreview,
    ViewportTriangle, ViewportWindowAction,
};
use oblikovati_api::types::Rgba;
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_model::spatial_sketch::SpatialSketchPoint;
use oblikovati_model::surfacing::diagnostics::DiagnosticShaderMode;

fn sample_scene(face_index: Option<usize>) -> ViewportScene {
    ViewportScene {
        background: [0.08, 0.09, 0.11],
        triangles: vec![ViewportTriangle {
            positions: [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
            normals: Some([[0.0, 0.0, 1.0]; 3]),
            color: [0.6, 0.65, 0.7, 1.0],
            face_index,
        }],
    }
}

fn offscreen_view() -> (ViewportRuntime, Viewport) {
    // ADR-0008 requires Vulkan validation wherever VK_LAYER_KHRONOS_validation is
    // installed (Linux/Windows CI); macOS MoltenVK runners do not ship the Khronos layer.
    let runtime = ViewportRuntime::new(ViewportOptions {
        validation: !cfg!(target_os = "macos"),
        physical_device: None,
    })
    .expect("viewport runtime");
    let view = runtime.open_offscreen([64, 64]).expect("offscreen view");
    (runtime, view)
}

fn assert_clean_validation(runtime: &ViewportRuntime) {
    if !cfg!(target_os = "macos") {
        let errors = runtime.validation_errors().expect("validation errors");
        assert!(errors.is_empty(), "Vulkan validation errors: {errors:?}");
    }
}

#[test]
fn diagnostic_shader_normal_debug_and_mesh_colors_toggle_cleanly() {
    let (runtime, mut view) = offscreen_view();
    let indexed = sample_scene(Some(0));
    view.submit(&indexed).expect("submit indexed scene");
    let zebra = ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::Zebra);
    assert!(
        view.set_diagnostic_shader(Some(&indexed), Some(zebra))
            .unwrap()
    );
    assert!(
        !view
            .set_diagnostic_shader(Some(&indexed), Some(zebra))
            .unwrap()
    );
    assert!(view.set_diagnostic_shader(Some(&indexed), None).unwrap());
    assert!(view.set_normal_debug(Some(&indexed), true).unwrap());
    assert!(!view.set_normal_debug(Some(&indexed), true).unwrap());
    assert!(view.set_normal_debug(Some(&indexed), false).unwrap());
    view.set_mesh_colors(Some(&indexed), true, false).unwrap();
    view.set_mesh_colors(Some(&indexed), true, true).unwrap();
    view.set_mesh_colors(Some(&indexed), false, false).unwrap();
    assert_clean_validation(&runtime);
}

#[test]
fn face_mesh_colors_refuse_triangles_without_face_indices() {
    let (runtime, mut view) = offscreen_view();
    let unindexed = sample_scene(None);
    let err = view
        .set_mesh_colors(Some(&unindexed), true, false)
        .expect_err("expected refusal for missing B-rep face indices");
    assert!(err.contains("B-rep face indices"), "got {err}");
    view.set_mesh_colors(Some(&unindexed), true, true).unwrap();
    assert_clean_validation(&runtime);
}

#[test]
fn spatial_point_hit_resolves_unique_point_and_refuses_overlap() {
    let (runtime, mut view) = offscreen_view();
    let scene = sample_scene(Some(0));
    view.submit(&scene).unwrap();
    view.navigate(ViewportNavigation::Home { margin: 0.1 })
        .unwrap();
    view.navigate(ViewportNavigation::FitDepth).unwrap();
    assert!(!view.set_spatial_preview(None).unwrap());
    let preview = ViewportSpatialPreview {
        points: vec![[0.5, 0.5, 0.0]],
        segments: vec![[[0.0, 0.0, 0.0], [1.0, 1.0, 0.0]]],
    };
    assert!(view.set_spatial_preview(Some(&preview)).unwrap());
    assert!(view.set_spatial_preview(None).unwrap());
    let pixel = view.model_pixel([0.5, 0.5, 0.0]).expect("projected pixel");
    let unique = [SpatialSketchPoint {
        id: SketchEntityId(1),
        position: [0.5, 0.5, 0.0],
    }];
    assert_eq!(
        view.spatial_point_hit(&unique, pixel).unwrap(),
        Some(unique[0])
    );
    assert_eq!(view.spatial_point_hit(&unique, [-5, -5]).unwrap(), None);
    let overlap = [
        SpatialSketchPoint {
            id: SketchEntityId(1),
            position: [0.5, 0.5, 0.0],
        },
        SpatialSketchPoint {
            id: SketchEntityId(2),
            position: [0.5, 0.5, 0.0],
        },
    ];
    assert_eq!(view.spatial_point_hit(&overlap, pixel).unwrap(), None);
    assert_clean_validation(&runtime);
}

#[test]
fn offscreen_target_refuses_native_window_title_and_frame_queries() {
    let (runtime, mut view) = offscreen_view();
    assert!(view.window_action(ViewportWindowAction::Minimize).is_err());
    assert!(view.request_accessible_focus().is_err());
    assert!(view.window_maximized().is_err());
    #[cfg(target_os = "linux")]
    assert!(view.window_screen_bounds().is_err());
    assert!(view.set_title("Offscreen").is_err());
    assert!(view.publish_owned_title("Offscreen").is_err());
    assert!(view.native_title().is_err());
    #[cfg(target_os = "linux")]
    assert!(!view.uses_wayland());
    #[cfg(target_os = "linux")]
    assert!(view.wayland_clipboard(1024).is_none());
    assert_clean_validation(&runtime);
}

#[test]
fn datum_axes_overlay_renders_selected_and_unselected_lines_and_coalesces() {
    let (runtime, mut view) = offscreen_view();
    let axes = vec![
        ViewportDatumAxis {
            endpoints: [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
            color: Rgba {
                r: 0.9,
                g: 0.2,
                b: 0.2,
                a: 1.0,
            },
            width: 1.5,
            selected: false,
        },
        ViewportDatumAxis {
            endpoints: [[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
            color: Rgba {
                r: 0.2,
                g: 0.9,
                b: 0.2,
                a: 1.0,
            },
            width: 2.0,
            selected: true,
        },
    ];
    assert!(view.set_datum_axes(&axes).unwrap());
    assert!(!view.set_datum_axes(&axes).unwrap());
    assert!(view.set_datum_axes(&[]).unwrap());
    assert_clean_validation(&runtime);
}

#[test]
fn offscreen_fit_region_and_document_projection_update_and_validate() {
    let (runtime, mut view) = offscreen_view();
    assert!(view.visible_presentation_bounds().unwrap().is_none());
    let scene = sample_scene(Some(0));
    view.submit(&scene).unwrap();
    assert!(view.visible_presentation_bounds().unwrap().is_some());
    let bounds = view.fit_visible_bounds().unwrap();
    assert!(bounds[1][0] >= bounds[0][0]);

    // Mismatched extent returns Ok(false) without error.
    assert!(
        !view
            .set_document_projection([128, 128], [0, 0, 128, 128])
            .unwrap()
    );
    assert!(
        view.set_document_projection([64, 64], [4, 4, 60, 60])
            .unwrap()
    );
    assert!(
        !view
            .set_document_projection([64, 64], [4, 4, 60, 60])
            .unwrap()
    );
    assert!(
        view.navigate_in_region(ViewportNavigation::Home { margin: 0.1 }, [4, 4, 60, 60])
            .unwrap()
    );
    assert!(
        view.navigate_in_region(ViewportNavigation::FitDepth, [4, 4, 60, 60])
            .is_err()
    );
    assert_clean_validation(&runtime);
}
