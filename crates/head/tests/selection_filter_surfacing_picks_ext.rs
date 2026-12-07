// SPDX-License-Identifier: GPL-2.0-only
//! Continuation of M49 Product Fix 6 surfacing pick integration tests.

use super::*;

#[test]
fn curve3d_viewport_click_placement_live_preview_rendering_and_browser_folder() {
    use GuiAdvancedSurfacingAction as Act;
    use oblikovati_head::{
        HeadWork, SURFACING_CURVE_COLOR, SURFACING_CURVE_PREVIEW_COLOR, SURFACING_CV_COLOR,
        SURFACING_HULL_COLOR,
    };

    let mut owner = new_part_owner_with_sketches(&[]);
    let doc_id = owner.documents().workspace().active_document().unwrap();

    // 1. Open CV Curve: requires >= 2 placed control points before Accept (unless Demo Defaults).
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::CreateCvCurve)
            .unwrap()
    );
    let initial = owner.gui_command_state().unwrap().advanced_surfacing;
    assert_eq!(
        initial.active_surfacing_tool,
        Some(GuiSurfacingToolKind::CvCurve)
    );
    assert!(initial.active_tool_pick_mode);
    assert!(!initial.active_tool_can_accept);
    assert_eq!(initial.active_tool_required_picks, 2);

    // 2. Click 3 points in the viewport (rays `[origin, dir]` aimed down -Z onto XY plane).
    let ray_at = |x: f64, y: f64| [[x, y, 10.0], [0.0, 0.0, -1.0]];
    assert!(
        owner
            .click_model_with_modifiers(doc_id, ray_at(0.0, 0.0), None, false)
            .unwrap()
    );
    let after_one = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(
        !after_one.active_tool_can_accept,
        "1 point must not enable Accept"
    );
    assert_eq!(after_one.active_tool_picked_labels.len(), 1);

    assert!(
        owner
            .click_model_with_modifiers(doc_id, ray_at(2.0, 1.5), None, false)
            .unwrap()
    );
    let after_two = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(
        after_two.active_tool_can_accept,
        "2 points must enable Accept"
    );
    assert_eq!(after_two.active_tool_picked_labels.len(), 2);

    assert!(
        owner
            .click_model_with_modifiers(doc_id, ray_at(5.0, 0.0), None, false)
            .unwrap()
    );

    // 3. Live viewport preview before Accept must emit CV markers, hull, and preview curve.
    let preview_scene = owner
        .take_scene()
        .unwrap()
        .expect("live curve preview must produce a scene update")
        .scene;
    assert!(
        preview_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CV_COLOR),
        "live preview must draw CV markers"
    );
    assert!(
        preview_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_HULL_COLOR),
        "live preview must draw control-polygon hull"
    );
    assert!(
        preview_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CURVE_PREVIEW_COLOR),
        "live preview must draw evaluated curve polyline"
    );

    // 4. Accept commits CvCurve1 as a Curve3D body, filed under Curves (NOT Solid Bodies).
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
            .unwrap()
    );
    let _ = owner.take_scene().unwrap();
    let browser = owner.gui_command_state().unwrap().browser.unwrap();
    assert!(
        browser.bodies.is_empty(),
        "CvCurve1 must NOT be filed under Solid Bodies, got: {:?}",
        browser.bodies
    );
    assert!(
        browser.surface_bodies.is_empty(),
        "CvCurve1 must NOT be filed under Surface Bodies"
    );
    assert_eq!(
        browser.curve_bodies.len(),
        1,
        "CvCurve1 must be filed under Curves folder"
    );

    // 5. Committed Curve3D must render in the viewport with curve polyline + optional CVs/hulls.
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ToggleCvDisplay)
            .unwrap()
    );
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ToggleHullDisplay)
            .unwrap()
    );
    let committed_scene = owner
        .take_scene()
        .unwrap()
        .expect("committed Curve3D must produce a scene update")
        .scene;
    assert!(
        committed_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CURVE_COLOR && t.face_index.is_none()),
        "committed Curve3D must emit unshaded curve polyline triangles"
    );
    assert!(
        committed_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_CV_COLOR && t.face_index.is_none()),
        "committed Curve3D must emit CV markers when show_cvs is enabled"
    );
    assert!(
        committed_scene
            .triangles
            .iter()
            .any(|t| t.color == SURFACING_HULL_COLOR && t.face_index.is_none()),
        "committed Curve3D must emit hull lines when show_hulls is enabled"
    );
}
