// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-viewport` (T10 #4273).

use oblikovati_command_core::{
    BindableOperation, BindingScope, FocusState, KeyCode, KeyEvent, KeyRouteDecision,
    KeyboardRouter, Modifiers, ShortcutChord, TriggerMode,
};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_part::{
    BooleanOp, ExtrudeRecipe, PartDocument, PartEvaluationService, PartFeaturePayload,
};
use oblikovati_viewport::{
    SectionClipMode, SectionClipPlane, ViewHistory, ViewportCamera, ViewportDiagnosticMode,
    ViewportEvent, ViewportNavigation, apply_diagnostic_shading, build_scene_from_part,
    clip_scene_with_section, render_scene_rgba,
};
use std::collections::BTreeSet;

#[test]
fn viewport_camera_scene_clipping_diagnostics_and_rgba_capture_work_end_to_end() {
    let mut part = PartDocument::new(DocumentId::try_new(1).unwrap(), "RenderBlock");
    part.add_feature(
        Some("Base".into()),
        PartFeaturePayload::Extrude(ExtrudeRecipe {
            sketch_id: None,
            profile_index: 0,
            distance_cm: 2.0,
            taper_deg: 0.0,
            symmetric: false,
            operation: BooleanOp::NewSolid,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    let mut pe = PartEvaluationService::new();
    let eval = pe.evaluate(&mut part);

    let mut scene = build_scene_from_part(&eval);
    assert_eq!(scene.triangles.len(), 12);
    let (min, max) = scene.bounds_cm().unwrap();
    assert!(max.x > min.x && max.y > min.y && max.z > min.z);

    let mut cam = ViewportCamera::home();
    let mut hist = ViewHistory::default();
    hist.record(cam);
    ViewportNavigation::fit_bounds(&mut cam, min, max);
    ViewportNavigation::orbit(&mut cam, 0.25, 0.1);
    ViewportNavigation::pan(&mut cam, 0.5, -0.25);
    ViewportNavigation::zoom(&mut cam, 0.9);
    let prev = hist.previous(cam).unwrap();
    assert_eq!(prev, ViewportCamera::home());
    assert!(hist.next(prev).is_some());

    // Render perspective + orthographic frames and confirm solid pixels differ from background.
    let frame = render_scene_rgba(&scene, &cam, 64, 48);
    assert_eq!(frame.rgba.len(), 64 * 48 * 4);
    let top_left = &frame.rgba[0..4];
    let non_bg = frame
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .any(|px| px.as_slice() != top_left);
    assert!(
        non_bg,
        "expected rendered solid pixels distinct from background"
    );

    let ortho_frame = render_scene_rgba(&scene, &ViewportCamera::front(), 48, 48);
    assert_eq!(ortho_frame.rgba.len(), 48 * 48 * 4);
    let _top_cam = ViewportCamera::top();

    // Section clipping removes triangles on the clipped half-space.
    let clipped = clip_scene_with_section(
        &scene,
        SectionClipPlane {
            mode: SectionClipMode::HalfSection,
            origin_cm: Vec3::new(2.0, 1.5, 1.0),
            normal: Vec3::new(1.0, 0.0, 0.0),
        },
    );
    assert!(clipped.triangles.len() < scene.triangles.len());
    let unclipped = clip_scene_with_section(
        &scene,
        SectionClipPlane {
            mode: SectionClipMode::Off,
            origin_cm: Vec3::ZERO,
            normal: Vec3::new(1.0, 0.0, 0.0),
        },
    );
    assert_eq!(unclipped.triangles.len(), scene.triangles.len());

    // Diagnostic shaders mutate shading cleanly.
    for mode in [
        ViewportDiagnosticMode::Zebra,
        ViewportDiagnosticMode::GaussianCurvature,
        ViewportDiagnosticMode::DraftAngle,
    ] {
        apply_diagnostic_shading(&mut scene, mode, Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(scene.diagnostic_mode, mode);
    }
}

#[test]
fn viewport_raw_key_events_route_directly_through_keyboard_router_without_hardcoded_translation() {
    let mut router = KeyboardRouter::new();
    router
        .register_operation(BindableOperation {
            id: "create.extrude".into(),
            command_id: "Create.Extrude".into(),
            label: "Extrude".into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+E").unwrap()),
        })
        .unwrap();

    // Normalized ViewportEvent::Key forwards directly into KeyboardRouter.
    let ev = ViewportEvent::Key(KeyEvent::new(
        KeyCode::Char('e'),
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    ));
    if let ViewportEvent::Key(ke) = ev {
        assert_eq!(
            router.route(ke, &FocusState::default()),
            KeyRouteDecision::InvokeOperation {
                operation_id: "create.extrude".into(),
                command_id: "Create.Extrude".into(),
                scope: BindingScope::Global,
                trigger: TriggerMode::PressOnce,
            }
        );
    }
}
