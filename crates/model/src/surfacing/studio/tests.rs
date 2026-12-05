// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Studio shell layers, bookmarks, turntable orbit, materials, and serialization (#4260).

use super::{
    BookmarkManager, CameraBookmark, DEFAULT_LAYER_ID, DEFAULT_LAYER_NAME, DisplayLayerManager,
    EnvironmentLightRig, LayerPickState, StudioError, StudioMaterialPreset, StudioShellState,
    TurntableAnimationSpec,
};
use crate::surfacing::{SymmetryPlane, diagnostics::DiagnosticShaderMode};
use crate::vec3;
use std::collections::BTreeSet;

fn assert_vec3_close(actual: [f64; 3], expected: [f64; 3], tol: f64) {
    let dist = vec3::dist(actual, expected);
    assert!(
        dist <= tol,
        "expected {expected:?}, got {actual:?} (dist={dist:.3e} > tol={tol:.3e})"
    );
}

#[test]
fn layer_manager_crud_and_default_layer_invariants() {
    let mut mgr = DisplayLayerManager::new();
    assert_eq!(mgr.len(), 1);
    assert_eq!(mgr.active_layer_id(), DEFAULT_LAYER_ID);
    assert_eq!(
        mgr.layer(DEFAULT_LAYER_ID).unwrap().name,
        DEFAULT_LAYER_NAME
    );

    assert_eq!(
        mgr.delete_layer(DEFAULT_LAYER_ID),
        Err(StudioError::CannotDeleteDefaultLayer)
    );

    let hood_id = mgr.create_layer("Hood", [0.1, 0.4, 0.8, 1.0]).unwrap();
    let fender_id = mgr.create_layer("Fender", [0.8, 0.3, 0.2, 1.0]).unwrap();
    assert_eq!(mgr.len(), 3);

    assert!(matches!(
        mgr.create_layer("Hood", [0.0, 0.0, 0.0, 1.0]),
        Err(StudioError::DuplicateLayerName { .. })
    ));
    assert!(matches!(
        mgr.create_layer("BadColor", [1.5, 0.0, 0.0, 1.0]),
        Err(StudioError::InvalidColor { .. })
    ));

    mgr.rename_layer(fender_id, "FrontFender").unwrap();
    assert!(mgr.layer_by_name("FrontFender").is_some());
    assert!(mgr.layer_by_name("Fender").is_none());

    mgr.set_active_layer(hood_id).unwrap();
    mgr.assign_object("surf_hood_01", hood_id).unwrap();
    let removed = mgr.delete_layer(hood_id).unwrap();
    assert_eq!(removed.name, "Hood");
    assert_eq!(mgr.active_layer_id(), DEFAULT_LAYER_ID);
    assert_eq!(
        mgr.layer_of_object("surf_hood_01").unwrap().id,
        DEFAULT_LAYER_ID
    );
}

#[test]
fn layer_visibility_pick_states_and_symmetry_queries() {
    let mut mgr = DisplayLayerManager::new();
    let body_id = mgr.create_layer("Body", [0.2, 0.6, 0.9, 1.0]).unwrap();
    let ref_id = mgr.create_layer("ScanRef", [0.5, 0.5, 0.5, 0.8]).unwrap();
    let inactive_id = mgr.create_layer("Locked", [0.3, 0.3, 0.3, 1.0]).unwrap();

    mgr.assign_object("hood", body_id).unwrap();
    mgr.assign_object("scan_mesh", ref_id).unwrap();
    mgr.assign_object("old_draft", inactive_id).unwrap();

    mgr.set_pick_state(ref_id, LayerPickState::Reference)
        .unwrap();
    mgr.set_pick_state(inactive_id, LayerPickState::Inactive)
        .unwrap();
    assert!(mgr.toggle_symmetry(body_id).unwrap());

    assert!(mgr.is_object_visible("hood"));
    assert!(mgr.is_object_pickable("hood"));
    assert!(mgr.is_object_symmetric("hood"));

    assert!(mgr.is_object_visible("scan_mesh"));
    assert!(!mgr.is_object_pickable("scan_mesh"));

    assert!(mgr.is_object_visible("old_draft"));
    assert!(!mgr.is_object_pickable("old_draft"));

    assert_eq!(
        mgr.visible_objects(),
        BTreeSet::from([
            "hood".to_string(),
            "old_draft".to_string(),
            "scan_mesh".to_string()
        ])
    );
    assert_eq!(mgr.pickable_objects(), BTreeSet::from(["hood".to_string()]));
    assert_eq!(
        mgr.symmetric_objects(),
        BTreeSet::from(["hood".to_string()])
    );

    // Hiding a pickable layer makes its members neither visible nor pickable.
    assert!(!mgr.toggle_visibility(body_id).unwrap());
    assert!(!mgr.is_object_visible("hood"));
    assert!(!mgr.is_object_pickable("hood"));
    assert!(mgr.pickable_objects().is_empty());

    // Reassigning moves an object cleanly without duplicating membership.
    mgr.assign_object("hood", DEFAULT_LAYER_ID).unwrap();
    assert!(mgr.is_object_visible("hood"));
    assert!(mgr.is_object_pickable("hood"));
    assert!(!mgr.is_object_symmetric("hood"));
}

#[test]
fn layer_manager_json_round_trip() {
    let mut mgr = DisplayLayerManager::new();
    mgr.set_symmetry_plane(SymmetryPlane::world_yz());
    let lid = mgr.create_layer("Roof", [0.4, 0.7, 0.3, 1.0]).unwrap();
    mgr.assign_object("roof_patch", lid).unwrap();
    mgr.set_symmetry(lid, true).unwrap();
    mgr.set_pick_state(lid, LayerPickState::Reference).unwrap();

    let json = mgr.to_json().unwrap();
    let restored = DisplayLayerManager::from_json(&json).unwrap();
    assert_eq!(restored, mgr);
    assert_eq!(restored.symmetry_plane(), &SymmetryPlane::world_yz());
}

#[test]
fn camera_bookmark_smoothstep_interpolation() {
    let mut mgr = BookmarkManager::new();
    let front = CameraBookmark::new(
        "Front",
        [0.0, -10.0, 2.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 2.0],
        30.0,
    )
    .unwrap();
    let side = CameraBookmark::new(
        "Side",
        [10.0, 0.0, 6.0],
        [0.0, 2.0, 0.0],
        [0.0, 0.0, 1.0],
        50.0,
    )
    .unwrap();

    mgr.save(front.clone()).unwrap();
    mgr.save(side.clone()).unwrap();
    assert_eq!(mgr.len(), 2);
    assert_eq!(mgr.names(), vec!["Front", "Side"]);

    let at_zero = mgr.interpolate("Front", "Side", 0.0).unwrap();
    assert_vec3_close(at_zero.eye, front.eye, 1e-12);
    assert!((at_zero.fov_deg - 30.0).abs() < 1e-12);

    let at_one = mgr.interpolate("Front", "Side", 1.0).unwrap();
    assert_vec3_close(at_one.eye, side.eye, 1e-12);
    assert!((at_one.fov_deg - 50.0).abs() < 1e-12);

    // At t = 0.25, smoothstep s = 3*(1/16) - 2*(1/64) = 5/32 = 0.15625 (slower ease-in than linear 0.25).
    let at_quarter = mgr.interpolate("Front", "Side", 0.25).unwrap();
    let expected_s = 0.15625;
    assert_vec3_close(
        at_quarter.eye,
        vec3::lerp(front.eye, side.eye, expected_s),
        1e-12,
    );
    assert!((at_quarter.fov_deg - (30.0 + 20.0 * expected_s)).abs() < 1e-12);
    assert!((vec3::norm(at_quarter.up) - 1.0).abs() < 1e-12);

    assert!(matches!(
        mgr.interpolate("Front", "Side", 1.2),
        Err(StudioError::InvalidParameter { name: "t", .. })
    ));
    assert!(mgr.delete("Side").is_some());
    assert!(matches!(
        mgr.interpolate("Front", "Side", 0.5),
        Err(StudioError::BookmarkNotFound { .. })
    ));
}

#[test]
fn turntable_orbit_sampling_preserves_radius_and_exact_quadrants() {
    let center = [1.0, 2.0, 3.0];
    let spec = TurntableAnimationSpec::new(center, [0.0, 0.0, 2.0], 4.0, 30.0, 1.0).unwrap();
    assert_eq!(spec.total_frames(), 120);

    let base_eye = [11.0, 2.0, 5.0]; // offset = [10, 0, 2]
    let base_radius = vec3::dist(base_eye, center);

    let f0 = spec.sample_turntable_frame(base_eye, 0).unwrap();
    let f30 = spec.sample_turntable_frame(base_eye, 30).unwrap();
    let f60 = spec.sample_turntable_frame(base_eye, 60).unwrap();
    let f90 = spec.sample_turntable_frame(base_eye, 90).unwrap();
    let f120 = spec.sample_turntable_frame(base_eye, 120).unwrap();

    assert_vec3_close(f0, [11.0, 2.0, 5.0], 1e-12);
    assert_vec3_close(f30, [1.0, 12.0, 5.0], 1e-12);
    assert_vec3_close(f60, [-9.0, 2.0, 5.0], 1e-12);
    assert_vec3_close(f90, [1.0, -8.0, 5.0], 1e-12);
    assert_vec3_close(f120, base_eye, 1e-12);

    for frame in 0..=120 {
        let pos = spec.sample_turntable_frame(base_eye, frame).unwrap();
        assert!((vec3::dist(pos, center) - base_radius).abs() < 1e-11);
    }
}

#[test]
fn studio_material_presets_have_valid_physical_ranges() {
    for preset in StudioMaterialPreset::ALL {
        let p = preset.properties();
        assert!(p.albedo.iter().all(|c| (0.0..=1.0).contains(c)));
        assert!((0.0..=1.0).contains(&p.roughness));
        assert!((0.0..=1.0).contains(&p.metallic));
        assert!((0.0..=1.0).contains(&p.clearcoat));
        assert!(p.ior >= 1.0);
    }

    assert!(StudioMaterialPreset::GlossyCarPaint.properties().clearcoat > 0.9);
    assert!(StudioMaterialPreset::Chrome.properties().metallic > 0.99);
    assert!(StudioMaterialPreset::Clay.properties().roughness > 0.7);
    assert!(StudioMaterialPreset::Glass.properties().roughness < 0.05);
}

#[test]
fn studio_shell_state_full_json_round_trip() {
    let mut shell = StudioShellState::default();
    let layer_id = shell
        .layers
        .create_layer("ClassA_Fender", [0.15, 0.55, 0.85, 1.0])
        .unwrap();
    shell.layers.assign_object("fender_srf", layer_id).unwrap();
    shell.layers.set_symmetry(layer_id, true).unwrap();

    shell
        .bookmarks
        .save(
            CameraBookmark::new(
                "Hero3Q",
                [12.0, -16.0, 8.0],
                [0.0, 0.0, 2.0],
                [0.0, 0.0, 1.0],
                35.0,
            )
            .unwrap(),
        )
        .unwrap();
    shell.diagnostic_shader = Some(DiagnosticShaderMode::Zebra);
    shell.material_preset = StudioMaterialPreset::GlossyCarPaint;
    shell.light_rig =
        EnvironmentLightRig::new("Showroom", 1.35, 60.0, [0.5, -0.5, 0.8], 0.45).unwrap();
    shell.show_cvs = true;
    shell.show_hulls = true;
    shell.show_grid = false;

    let json = shell.to_json().unwrap();
    let restored = StudioShellState::from_json(&json).unwrap();
    assert_eq!(restored, shell);
    assert_eq!(
        restored.diagnostic_shader,
        Some(DiagnosticShaderMode::Zebra)
    );
    assert!(restored.show_cvs);
    assert!(restored.show_hulls);
    assert!(!restored.show_grid);
}

#[test]
fn camera_bookmarks_and_turntable_unify_with_named_views_preserving_projection() {
    use super::interpolate_named_views;
    use crate::named_view::{NamedViewCamera, NamedViews};
    use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};

    let mut views = NamedViews::default();
    let front = NamedViewCamera {
        eye: [0.0, -10.0, 0.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        fov: 35.0_f64.to_radians(),
        projection: ORTHOGRAPHIC_PROJECTION,
    };
    let side = NamedViewCamera {
        eye: [10.0, 0.0, 0.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        fov: 50.0_f64.to_radians(),
        projection: PERSPECTIVE_PROJECTION,
    };
    views.capture("Front", front).unwrap();
    views.capture("Side", side).unwrap();

    let mgr = BookmarkManager::from_named_views(&views).unwrap();
    assert_eq!(mgr.names(), vec!["Front", "Side"]);
    assert_eq!(
        mgr.restore("Front").unwrap().projection,
        ORTHOGRAPHIC_PROJECTION
    );
    assert!((mgr.restore("Front").unwrap().fov_deg - 35.0).abs() < 1e-9);

    let mut synced = NamedViews::default();
    mgr.sync_to_named_views(&mut synced).unwrap();
    let synced_front = synced.get("Front").unwrap();
    assert_eq!(synced_front.projection, ORTHOGRAPHIC_PROJECTION);
    assert!((synced_front.fov - front.fov).abs() < 1e-12);

    let early = interpolate_named_views(&views, "Front", "Side", 0.25).unwrap();
    assert_eq!(early.projection, ORTHOGRAPHIC_PROJECTION);
    let mid = interpolate_named_views(&views, "Front", "Side", 0.5).unwrap();
    assert_eq!(mid.projection, PERSPECTIVE_PROJECTION);
    assert_vec3_close(mid.eye, [5.0, -5.0, 0.0], 1e-9);

    let spec = TurntableAnimationSpec::new([0.0; 3], [0.0, 0.0, 1.0], 4.0, 1.0, 1.0).unwrap();
    let quarter = spec.sample_named_view_frame(front, 1).unwrap();
    assert_eq!(quarter.projection, ORTHOGRAPHIC_PROJECTION);
    assert!((quarter.fov - front.fov).abs() < 1e-12);
    assert_vec3_close(quarter.eye, [10.0, 0.0, 0.0], 1e-9);
}
