// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4 surfacing coverage tests: large-mesh spatial clustering decimation, CV UVN sculpting,
//! fair/rebuild surface reports, Studio viewport navigation, Studio preferences, and construction
//! plane/vector/point aids (Milestone M50).

use crate::feature::surfacing_feature::{
    CvSculptOffset, SurfacingFeatureDefinition, SurfacingOperation, local_cv_uvn_frame,
};
use crate::feature::work_plane::WorkPlaneDefinition;
use crate::sketch::SketchPlane;
use crate::surfacing::align_rebuild::{
    FairSurfaceReport, RebuildSurfaceReport, compute_fair_surface_report, fair_surface_with_report,
    rebuild_surface_with_report,
};
use crate::surfacing::construction::{
    ConstructionAidRegistry, ConstructionPlaneAid, ConstructionPlaneMode, ConstructionPointAid,
    ConstructionVectorAid,
};
use crate::surfacing::mesh::{TriangleMesh, decimate_mesh_shortest_edge};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_plane, primitive_plane_with_options,
};
use crate::surfacing::studio::{
    GridPreset, MIN_DOLLY_DISTANCE_MM, MIN_NEAR_CLIP_MM, StudioCameraController,
    StudioPreferenceSet, StudioPreferencesState, ViewportDisplaySettings, rotate_around_axis,
};
use crate::vec3;
use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
use serde::{Serialize, de::DeserializeOwned};

const O: [f64; 3] = [0.0; 3];
const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

fn near(a: [f64; 3], b: [f64; 3]) {
    assert!(vec3::dist(a, b) <= 1e-6, "{a:?} != {b:?}");
}

fn json_rt<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(val: &T) -> String {
    let s = serde_json::to_string(val).expect("serialize");
    assert_eq!(&serde_json::from_str::<T>(&s).expect("deserialize"), val);
    s
}

fn bilinear_patch(r0: [[f64; 3]; 2], r1: [[f64; 3]; 2]) -> NurbsSurfacePatch {
    let k = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(1, 1, k.clone(), k, vec![r0.to_vec(), r1.to_vec()], None).unwrap()
}

fn make_grid_mesh(nx: usize, ny: usize, w: f64, h: f64) -> TriangleMesh {
    let mut verts = Vec::with_capacity((nx + 1) * (ny + 1));
    for iy in 0..=ny {
        let y = h * (iy as f64) / (ny as f64);
        for ix in 0..=nx {
            verts.push([w * (ix as f64) / (nx as f64), y, 0.0]);
        }
    }
    let row = nx + 1;
    let mut tris = Vec::with_capacity(nx * ny * 2);
    for iy in 0..ny {
        for ix in 0..nx {
            let v00 = iy * row + ix;
            let v01 = v00 + row;
            tris.push([v00, v00 + 1, v01 + 1]);
            tris.push([v00, v01 + 1, v01]);
        }
    }
    TriangleMesh::new(verts, tris).expect("grid mesh")
}

fn bumpy_bicubic_patch() -> NurbsSurfacePatch {
    let mut p = primitive_plane_with_options(O, X, Y, 10.0, 10.0, Some(3), Some(1)).unwrap();
    p.cv_grid[1][1][2] = 2.0;
    p.cv_grid[2][2][2] = -2.0;
    p
}

fn cv_off(u_index: usize, v_index: usize, delta_uvn: [f64; 3]) -> CvSculptOffset {
    CvSculptOffset {
        u_index,
        v_index,
        delta_uvn,
    }
}

fn sculpt(
    base: &NurbsSurfacePatch,
    offsets: Vec<CvSculptOffset>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    SurfacingOperation::CvSculpt {
        base_surface: base.clone(),
        offsets,
    }
    .build_patch()
}

#[test]
fn decimate_large_mesh_grid_refinement_hashmap_and_guards() {
    // 72x72x2 = 10_368 triangles triggers spatial vertex clustering (> 10_000 threshold).
    let strip = make_grid_mesh(72, 72, 100.0, 1.0);
    assert_eq!(strip.triangles.len(), 10_368);
    let z0 = decimate_mesh_shortest_edge(&strip, 0).unwrap();
    assert_eq!(z0.triangles.len(), 10_368);
    // Thin strip exceeds 12% first-pass ratio deviation so the refinement pass runs.
    let refined = decimate_mesh_shortest_edge(&strip, 400).unwrap();
    assert!(!refined.triangles.is_empty() && refined.triangles.len() < strip.triangles.len());
    refined.validate().unwrap();

    let square = make_grid_mesh(72, 72, 10.0, 10.0);
    let reduced = decimate_mesh_shortest_edge(&square, 500).unwrap();
    assert!(!reduced.triangles.is_empty() && reduced.triangles.len() < 1500);
    let (lo, hi) = reduced.bounding_box().unwrap();
    assert!(lo[0] >= -1e-9 && hi[0] <= 10.0 + 1e-9 && lo[1] >= -1e-9 && hi[1] <= 10.0 + 1e-9);

    // Zero-area >10_000-triangle mesh returns unchanged via area <= SQUARED_LENGTH_TOL guard.
    let zverts = vec![O, X, [2.0, 0.0, 0.0]];
    let zero_area = TriangleMesh::new(zverts, vec![[0, 1, 2]; 10_001]).unwrap();
    let keep = decimate_mesh_shortest_edge(&zero_area, 100).unwrap();
    assert_eq!(keep.triangles.len(), 10_001);

    // Outlier triangle expands bbox to 100^3 -> total_cells > 8_000_000 (HashMap branch).
    let mut sparse = square;
    let b = sparse.vertices.len();
    sparse.vertices.push([100.0, 100.0, 100.0]);
    sparse.vertices.push([100.01, 100.0, 100.0]);
    sparse.vertices.push([100.0, 100.01, 100.0]);
    sparse.triangles.push([b, b + 1, b + 2]);
    let hashed = decimate_mesh_shortest_edge(&sparse, 4000).unwrap();
    assert!(!hashed.triangles.is_empty() && hashed.triangles.len() < sparse.triangles.len());
    hashed.validate().unwrap();
}

#[test]
fn cv_sculpt_offsets_frames_poles_and_refusals() {
    let base = bumpy_bicubic_patch();
    let off = cv_off(1, 2, [0.5, -0.25, 1.25]);
    assert!(json_rt(&off).contains("deltaUvn"));

    let op = SurfacingOperation::CvSculpt {
        base_surface: base.clone(),
        offsets: vec![off],
    };
    assert!(op.is_in_place_edit());
    let sculpted = op.build_patch().unwrap();
    let (eu, ev, en) = local_cv_uvn_frame(&base, 1, 2);
    let d_uv = vec3::add(vec3::scale(eu, 0.5), vec3::scale(ev, -0.25));
    let expected = vec3::add(base.cv_grid[1][2], vec3::add(d_uv, vec3::scale(en, 1.25)));
    near(sculpted.cv_grid[1][2], expected);
    near(sculpted.cv_grid[0][0], base.cv_grid[0][0]);
    assert!(SurfacingFeatureDefinition::new(op).is_ok());
    assert_eq!(sculpt(&base, vec![]).unwrap().cv_grid, base.cv_grid);

    // Refusals: <2x2 CV grid, out-of-bounds u/v, and non-finite displacements.
    let mut tiny = bilinear_patch([O, O], [O, O]);
    tiny.cv_grid.truncate(1);
    let e = sculpt(&tiny, vec![]).unwrap_err();
    assert!(matches!(e, PrimarySurfaceError::InvalidInput(ref m) if m.contains("2x2")));
    for bad in [
        cv_off(4, 0, O),
        cv_off(0, 4, O),
        cv_off(0, 0, [f64::NAN, 0.0, 0.0]),
        cv_off(0, 0, [0.0, f64::INFINITY, 0.0]),
    ] {
        let r = sculpt(&base, vec![bad]);
        assert!(matches!(r, Err(PrimarySurfaceError::InvalidInput(_))));
    }

    // local_cv_uvn_frame: regular, out-of-range greville, pole alpha fallback, and hull fallbacks.
    let plane = primitive_plane(O, X, Y, 4.0, 4.0).unwrap();
    let (u0, v0, n0) = local_cv_uvn_frame(&plane, 0, 0);
    near(u0, X);
    near(v0, Y);
    near(n0, Z);
    near(local_cv_uvn_frame(&plane, 10, 0).2, Z);

    let fan = bilinear_patch([O, O], [[2.0, 0.0, 0.0], [2.0, 2.0, 0.0]]);
    near(local_cv_uvn_frame(&fan, 0, 0).2, Z);
    let collapsed = bilinear_patch([[1.0, 2.0, 3.0]; 2], [[1.0, 2.0, 3.0]; 2]);
    let (cu, cv, cn) = local_cv_uvn_frame(&collapsed, 0, 0);
    near(cu, X);
    assert!(vec3::dot(cu, cv).abs() < 1e-9 && (vec3::norm(cn) - 1.0).abs() < 1e-9);
    let z_line = bilinear_patch([O, O], [[0.0, 0.0, 5.0]; 2]);
    let (zu, zv, zn) = local_cv_uvn_frame(&z_line, 0, 0);
    near(zu, Z);
    assert!(vec3::dot(zu, zv).abs() < 1e-9 && (vec3::norm(zn) - 1.0).abs() < 1e-9);
    let par = bilinear_patch([O, X], [X, [2.0, 0.0, 0.0]]);
    let (pu, pv, pn) = local_cv_uvn_frame(&par, 0, 0);
    near(pu, X);
    near(pv, X);
    assert!(vec3::dot(pu, pn).abs() < 1e-9 && (vec3::norm(pn) - 1.0).abs() < 1e-9);
}

#[test]
fn align_rebuild_fair_and_rebuild_reports_and_errors() {
    let bumpy = bumpy_bicubic_patch();
    let zero = compute_fair_surface_report(&bumpy, &bumpy, 0, 0.5);
    assert_eq!((zero.max_cv_delta, zero.max_deviation), (0.0, 0.0));

    let (faired, frep) = fair_surface_with_report(&bumpy, 0.5, 6, true, true, true, 0.8).unwrap();
    assert!(frep.iterations == 6 && (frep.smoothing_factor - 0.5).abs() < 1e-12);
    assert!(frep.max_cv_delta > 0.0 && frep.max_deviation > 0.0);
    assert_eq!(compute_fair_surface_report(&bumpy, &faired, 6, 0.5), frep);
    assert!(json_rt::<FairSurfaceReport>(&frep).contains("maxCvDelta"));
    assert!(fair_surface_with_report(&bumpy, 0.0, 5, true, true, true, 1.0).is_err());
    assert!(fair_surface_with_report(&bumpy, 0.5, 0, true, true, true, 1.0).is_err());
    assert!(fair_surface_with_report(&bumpy, 0.5, 5, true, true, true, -0.1).is_err());

    let (rebuilt, r) = rebuild_surface_with_report(&bumpy, 3, 2, 2, 3, true, None).unwrap();
    assert_eq!((r.u_degree, r.v_degree, r.u_spans, r.v_spans), (3, 2, 2, 3));
    assert_eq!((rebuilt.poles_u(), rebuilt.poles_v()), (5, 5));
    let rj = json_rt::<RebuildSurfaceReport>(&r);
    assert!(r.max_deviation.is_finite() && rj.contains("uSpans"));

    let (_, adapt) = rebuild_surface_with_report(&bumpy, 2, 2, 1, 1, true, Some(1e-2)).unwrap();
    assert!(adapt.max_deviation <= 1e-2);
    assert!(rebuild_surface_with_report(&bumpy, 0, 3, 2, 2, true, None).is_err());
    assert!(rebuild_surface_with_report(&bumpy, 3, 3, 0, 2, true, None).is_err());
    assert!(rebuild_surface_with_report(&bumpy, 3, 3, 2, 2, true, Some(-1.0)).is_err());
}

#[test]
fn viewport_nav_display_settings_grid_and_camera_controller() {
    let q = std::f64::consts::FRAC_PI_2;
    near(rotate_around_axis(X, [0.0, 0.0, 2.0], q), Y);
    near(rotate_around_axis(Y, O, q), [-1.0, 0.0, 0.0]);

    let def_grid = GridPreset::default();
    assert_eq!((def_grid.spacing_mm, def_grid.subdivisions), (100.0, 4));
    let _ = json_rt(&GridPreset::new(50.0, 5).unwrap());
    assert!(GridPreset::new(0.0, 4).is_err() && GridPreset::new(f64::NAN, 4).is_err());
    assert!(GridPreset::new(10.0, 0).is_err());

    let mut d = ViewportDisplaySettings::default();
    d.set_near_clip_mm(0.0);
    assert!((d.near_clip_mm - MIN_NEAR_CLIP_MM).abs() < 1e-12);
    d.set_near_clip_mm(5.0);
    d.set_far_clip_mm(1.0);
    assert!((d.far_clip_mm - (5.0 + MIN_NEAR_CLIP_MM)).abs() < 1e-12);
    d.set_far_clip_mm(900.0);
    assert!((d.far_clip_mm - 900.0).abs() < 1e-12);
    assert!(d.toggle_view_both() && !d.toggle_view_both());
    assert!(d.toggle_view_flip() && !d.toggle_view_flip());
    assert!(d.toggle_non_proportional().is_err());
    assert!(d.set_non_proportional_scale(false, 2.0, 2.0).is_err());
    for (hx, vy) in [(0.0, 1.0), (1.0, -2.0), (f64::INFINITY, 1.0)] {
        assert!(d.set_non_proportional_scale(true, hx, vy).is_err());
    }
    d.set_non_proportional_scale(true, 1.5, 2.5).unwrap();
    assert!(!d.toggle_non_proportional().unwrap() && d.toggle_non_proportional().unwrap());
    assert!(d.toggle_true_scale(240.0).is_err());
    d.calibrate_display(3.78);
    assert!(d.toggle_true_scale(240.0).unwrap() && (d.ortho_height_mm - 240.0).abs() < 1e-9);
    assert!(!d.toggle_true_scale(240.0).unwrap() && (d.ortho_height_mm - 500.0).abs() < 1e-9);
    assert!(d.switch_display("B").is_err());
    d.calibrate_display(4.2);
    assert!(d.switch_display("A").is_ok() && d.switch_display("B").is_ok());
    let _ = json_rt(&d);
    let mut c = StudioCameraController::default();
    assert!(!c.previous_view());
    c.set_side_ortho();
    assert!(c.camera.projection == ORTHOGRAPHIC_PROJECTION && c.tumble(10.0).is_err());
    c.set_top_ortho();
    assert!(c.is_ortho_top && c.tumble(10.0).is_err());
    c.reset_view();
    assert_eq!(c.camera.projection, PERSPECTIVE_PROJECTION);
    let e0 = c.camera.eye;
    c.track_right(20.0);
    assert!((vec3::dist(c.camera.eye, e0) - 20.0).abs() < 1e-9);
    c.dolly(0.5);
    assert!((vec3::dist(c.camera.eye, c.camera.target) - 190.0).abs() < 1e-6);
    c.dolly(1e-9);
    assert!((vec3::dist(c.camera.eye, c.camera.target) - MIN_DOLLY_DISTANCE_MM).abs() < 1e-9);
    assert!(c.previous_view());
    c.tumble(30.0).unwrap();
    let h = c.history.len();
    c.zoom_fov_deg(60.0, true);
    assert_eq!(c.history.len(), h + 1);
    c.zoom_fov_deg(0.1, false);
    assert!((c.camera.fov - 1.0_f64.to_radians()).abs() < 1e-9);
    c.zoom_fov_deg(250.0, false);
    assert!((c.camera.fov - 170.0_f64.to_radians()).abs() < 1e-9 && c.history.len() == h + 1);
    let up0 = c.camera.up;
    c.twist(45.0);
    assert!(vec3::dist(c.camera.up, up0) > 0.1);
    c.set_azimuth_elevation(90.0, 0.0);
    near(c.camera.up, Z);
    let eye_fixed = c.camera.eye;
    c.yaw(25.0);
    near(c.camera.eye, eye_fixed);
    c.look_around([10.0, 20.0, 30.0]);
    assert_eq!(c.look_around_point, Some([10.0, 20.0, 30.0]));
    let (se, st) = (c.camera.eye, c.camera.target);
    c.swap_eye_and_target();
    assert_eq!((c.camera.eye, c.camera.target), (st, se));
    assert!(c.look_at_bounds(None).is_err());
    let msg = c.look_at_bounds(Some((O, [10.0, 20.0, 30.0]))).unwrap();
    assert_eq!(msg, "Looking at all objects.");
    near(c.camera.target, [5.0, 10.0, 15.0]);
    assert!(c.look_at_snapshot.is_some());
    c.look_at_bounds(Some(([1.0; 3], [1.0; 3]))).unwrap();
    assert!((vec3::dist(c.camera.eye, c.camera.target) - 20.0).abs() < 1e-9);
    c.toggle_perspective();
    assert!(c.camera.projection == ORTHOGRAPHIC_PROJECTION && c.display.ortho_height_mm > 0.0);
    c.toggle_perspective();
    assert_eq!(c.camera.projection, PERSPECTIVE_PROJECTION);
    // Degenerate eye == target fallbacks.
    c.camera.eye = c.camera.target;
    c.track_right(5.0);
    c.camera.eye = c.camera.target;
    c.dolly(2.0);
    c.camera.eye = c.camera.target;
    c.twist(15.0);
    c.camera.eye = c.camera.target;
    c.look_at_bounds(Some((O, [2.0, 0.0, 0.0]))).unwrap();
    while c.previous_view() {}
    assert!(!c.previous_view());
}

#[test]
fn studio_preferences_covers_all_options_and_workflows() {
    let mut p = StudioPreferencesState::default();
    p.open_help_index();
    assert_eq!(p.opened_help_topic.as_deref(), Some("index"));
    p.opened_help_topic = None;
    p.open_context_help();
    assert_eq!(p.opened_help_topic.as_deref(), Some("index"));
    p.active_option_window = Some("SkinOptions".into());
    p.open_context_help();
    assert_eq!(p.opened_help_topic.as_deref(), Some("SkinOptions"));

    assert!(!p.assign_clutch_key("Track", "Shift+Alt+LMB"));
    assert!(p.clutch_conflict_field_red && p.clutch_conflict_choices == vec!["Swap", "Cancel"]);
    assert!(p.assign_clutch_key("Tumble", "Shift+Alt+LMB"));
    assert!(!p.clutch_conflict_field_red && p.clutch_conflict_choices.is_empty());
    assert!(p.assign_clutch_key("Track", "Ctrl+Alt+MMB"));
    p.active_theme = "Dark".into();
    assert_eq!(p.customize_active_theme().as_deref(), Some("Dark (Custom)"));
    assert!(p.customize_active_theme().is_none());
    p.curve_fit_dist_value = 0.2;
    p.set_main_units("cm");
    assert!((p.curve_fit_dist_value - 0.02).abs() < 1e-12);
    p.set_main_units("mm");
    assert!((p.curve_fit_dist_value - 0.2).abs() < 1e-12);
    p.set_main_units("in");
    assert_eq!(p.main_units, "in");
    assert!(!p.release_cv_drag());
    p.dragging_cv = true;
    p.autosave_deferred = true;
    assert!(p.release_cv_drag() && !p.dragging_cv && p.autosave_writes == 1);
    p.hotkeys.insert("b".into(), "Blend".into());
    p.text_field_focused = true;
    assert_eq!(p.press_hotkey("b"), None);
    p.text_field_focused = false;
    assert_eq!(p.press_hotkey("b").as_deref(), Some("Blend"));
    assert_eq!(p.press_hotkey("z"), None);
    assert!(!p.delete_active_marking_menu());
    p.marking_menus
        .insert("ClassA".into(), vec!["Align".into()]);
    p.active_marking_menu = "ClassA".into();
    assert!(p.delete_active_marking_menu() && p.active_marking_menu == "Default");
    p.enable_short_menus();
    assert!(p.short_menus && p.hidden_in_short_menu.contains("Freeform Blend"));
    p.restrict_pick_to_kind("curve");
    assert_eq!(p.pick_allowed_kinds.len(), 1);
    assert!(!p.hit_test_trimmed_surface([5.0, 5.0]) && p.hit_test_trimmed_surface([7.0, 5.0]));
    p.active_theme = "Dark".into();
    p.autosave_interval_min = 5;
    p.save_preference_set_and_reset("MySet");
    assert!(p.active_theme == "Light" && p.autosave_interval_min == 15);
    let exp = StudioPreferenceSet {
        theme: "Dark".into(),
        autosave_interval_min: 5,
    };
    assert_eq!(p.saved_pref_sets.get("MySet"), Some(&exp));
    assert!(!p.restore_preference_set("Missing") && p.restore_preference_set("MySet"));
    assert!(p.active_theme == "Dark" && p.autosave_interval_min == 5);
    p.restart_session();
    assert_eq!(p.active_theme, "Dark");
    p.guest_profile_active = true;
    p.restart_session();
    assert_eq!(p.active_theme, "Light");
    p.switch_workspace("Subdivision");
    assert!(p.workspace_palettes.len() == 3 && !p.request_save_workspace());
    assert!(p.prompted_for_new_workspace_name);
    p.switch_workspace("Visualization");
    assert!(p.workspace_palettes.contains(&"Shaders".to_string()));
    p.switch_workspace("CustomStudio");
    assert_eq!(p.workspace_palettes, vec!["Surfaces", "Curves"]);
    assert!(p.request_save_workspace() && !p.prompted_for_new_workspace_name);
}

#[test]
fn construction_aids_planes_vectors_points_and_registry() {
    type P = ConstructionPlaneAid;
    type V = ConstructionVectorAid;
    type M = ConstructionPlaneMode;
    assert_eq!(M::default(), M::View);

    let world = P::world("w#1");
    let expected_def = WorkPlaneDefinition::Fixed(world.frame);
    assert!(world.mode == M::World && world.to_work_plane_definition() == expected_def);
    let geom = P::from_sketch_plane("g#1", SketchPlane::xy(), M::Geom);
    assert_eq!(geom.mode, M::Geom);
    let p3 = P::from_three_points("p3", [1.0, 2.0, 3.0], [4.0, 2.0, 3.0], [1.0, 5.0, 3.0]).unwrap();
    let p234 = [2.0, 3.0, 4.0];
    let wpt = p3.local_to_world(p234);
    near(wpt, [3.0, 5.0, 7.0]);
    near(p3.world_to_local(wpt), p234);
    assert!(P::from_three_points("e1", O, O, Y).is_err());
    assert!(P::from_three_points("e2", O, X, [2.0, 0.0, 0.0]).is_err());
    let pv = P::from_view("pv", X, Y, Z).unwrap();
    assert_eq!(pv.mode, M::View);
    assert!(P::from_view("bad", O, O, Y).is_err());
    assert!(P::from_view("col", O, X, [2.0, 0.0, 0.0]).is_err());
    let neg_z = [0.0, 0.0, -1.0];
    let ps = P::from_slice("ps", O, [0.0, 3.0, 0.0], neg_z, X).unwrap();
    assert_eq!(ps.mode, M::Slice);
    let fb = P::from_slice("fb", O, O, neg_z, X).unwrap();
    near(fb.frame.recipe().x_axis, X);
    assert!(P::from_slice("z1", O, X, O, X).is_err());
    assert!(P::from_slice("z2", O, O, neg_z, O).is_err());
    assert!(P::from_slice("z3", O, [0.0, 0.0, 2.0], neg_z, X).is_err());
    let v1 = V::from_points("v1", X, [1.0, 0.0, 5.0]).unwrap();
    near(v1.unit_direction(), Z);
    near(v1.end_point(), [1.0, 0.0, 5.0]);
    assert!(V::from_points("bad", X, X).is_err());
    let v2 = V::from_origin_direction("v2", O, [0.0, 3.0, 4.0], 10.0).unwrap();
    near(v2.end_point(), [0.0, 6.0, 8.0]);
    let _ = json_rt(&v2);
    assert!(V::from_origin_direction("b1", O, X, 0.0).is_err());
    assert!(V::from_origin_direction("b2", O, X, f64::NAN).is_err());
    assert!(V::from_origin_direction("b3", O, O, 5.0).is_err());
    let pt = ConstructionPointAid {
        name: "pt#1".into(),
        position: [1.0, 2.0, 3.0],
    };
    let _ = json_rt(&pt);
    let mut reg = ConstructionAidRegistry::default();
    assert_eq!(reg.toggle_active_plane(), None);
    assert!(reg.next_plane_name() == "cplane#1" && reg.next_plane_name() == "cplane#2");
    let pidx = reg.add_plane(p3);
    assert_eq!((reg.add_vector(v1), reg.add_point(pt)), (0, 0));
    assert!(reg.planes().len() == 1 && reg.vectors().len() == 1 && reg.points().len() == 1);
    assert!(reg.set_active_plane(Some(5)).is_err());
    assert_eq!(reg.resolve_input_point(p234, false), p234);
    reg.set_active_plane(Some(pidx)).unwrap();
    near(reg.resolve_input_point(p234, false), [3.0, 5.0, 7.0]);
    assert_eq!(reg.resolve_input_point(p234, true), p234);
    assert!(reg.toggle_active_plane().is_none() && reg.active_plane().is_none());
    assert_eq!(reg.toggle_active_plane(), Some(pidx));
    assert_eq!(reg.active_plane().unwrap().name, "p3");
    reg.set_active_plane(None).unwrap();
    assert!(reg.active_plane().is_none());
}
