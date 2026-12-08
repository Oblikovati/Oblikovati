// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD bindings for `extrusion-33`, `extrusion-34`, `extrusion-35`, and `extrusion-36`.
use super::super::ApplicationWorld;
use super::priority_helpers::*;
use super::viewport_interaction::click_at;
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportCamera;
use std::cell::RefCell;

thread_local! {
    static BASE_VOL_MM3: RefCell<f64> = const { RefCell::new(0.0) };
}

// ── extrusion-33: Terminate at a selected body ─────────────────────────────

#[given("a part with two bodies and a sketch profile that points from one body toward the other")]
fn part_with_two_bodies_and_sketch(world: &mut ApplicationWorld) {
    new_metric_part(world);
    let sk0 = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, sk0, [-15.0, -15.0], [15.0, 15.0]);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }),
    );
    let plane_25 = create_offset_plane(world, "XY", 25.0);
    let sk1 = create_sketch_on_work_plane(world, plane_25);
    add_rect_mm(world, sk1, [-15.0, -15.0], [15.0, 15.0]);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk1,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }),
    );
    let plane_10 = create_offset_plane(world, "XY", 10.0);
    let sk2 = create_sketch_on_work_plane(world, plane_10);
    add_circle(world, sk2, [0.0, 0.0], 5.0);
    world.pump(Vec::new());
}

#[when("the user starts Extrude and chooses the To body termination with the second body selected")]
fn extrude_up_to_second_body(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch3");
    world.click_text("Extrude");
    world.pump(Vec::new());
    choose_extrude_combo(world, "Distance", "UptoBody");
    choose_extrude_combo(world, "SelectBody", "Solid2");
}

#[then("the preview ends on the surface of the selected body")]
fn assert_up_to_body_preview(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active Up-to-Body preview"
    );
    assert!(world.run_is_enabled("OK"));
}

#[then("accepting creates the feature and the model reports healthy")]
fn accept_up_to_body_and_check_healthy(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let browser = world.state().browser.expect("browser");
    assert!(
        browser.features.len() >= 3,
        "expected created Up-to-Body feature"
    );
}

// ── extrusion-34: Flip side to cut + 20 degree taper ───────────────────────

#[given("a solid and a sketch with one closed profile that lies inside the solid footprint")]
fn solid_and_interior_profile(world: &mut ApplicationWorld) {
    new_metric_part(world);
    let sk0 = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, sk0, [-20.0, -20.0], [20.0, 20.0]);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "distance": "20 mm",
            "operation": "new",
        }),
    );
    let base_vol = body_volume_mm3(world, 0);
    let top = create_offset_plane(world, "XY", 20.0);
    let sk1 = create_sketch_on_work_plane(world, top);
    add_rect_mm(world, sk1, [-6.0, -6.0], [6.0, 6.0]);
    world.pump(Vec::new());
    BASE_VOL_MM3.with(|c| *c.borrow_mut() = base_vol);
}

#[when(
    "the user starts a Cut extrusion, turns on Flip side to cut, and sets a 10 mm depth with a 20 degree taper"
)]
fn start_flip_side_cut_with_taper(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch2");
    world.click_text("Extrude");
    world.pump(Vec::new());
    click_extrude_button(world, "Cut");
    click_extrude_button(world, "Flipsidetocut");
    type_in_extrude_row(world, "DistanceA", "10");
    type_in_extrude_row(world, "TaperA", "20 deg");
}

#[then(
    "the preview removes the material outside the profile within the depth and keeps the material inside"
)]
fn assert_flip_side_cut_preview(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.extrude_preview_active,
        "expected active flip-side-to-cut preview"
    );
    let draft = state.extrude_draft_preview.expect("draft preview");
    assert!(draft.flip_side_to_cut, "expected flip_side_to_cut true");
    assert_eq!(draft.taper.as_deref(), Some("20 deg"));
    assert!(world.run_is_enabled("OK"));
}

#[then("accepting reduces the part volume by the outside region only")]
fn accept_flip_side_cut_check_volume(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let after = body_volume_mm3(world, 0);
    let before = BASE_VOL_MM3.with(|c| *c.borrow());
    assert!(
        after < before && after > 17000.0 && after < 21000.0,
        "expected outside-only cut leaving lower half + tapered interior (~18472 mm^3), got {after:.1} (before={before:.1})"
    );
}

// ── extrusion-35: Multi-loop 2 Profiles as a single feature ────────────────

#[given("a sketch with an outer loop and two inner loops that form three closed regions")]
fn sketch_three_closed_regions(world: &mut ApplicationWorld) {
    new_metric_part(world);
    let sk = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, sk, [-20.0, -15.0], [20.0, 15.0]);
    add_rect_mm(world, sk, [-14.0, -6.0], [-4.0, 6.0]);
    add_rect_mm(world, sk, [4.0, -6.0], [14.0, 6.0]);
    let camera = ViewportCamera {
        eye: [-2.0, 0.0, 20.0],
        target: [-2.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        scale: 8.0,
        ..Default::default()
    };
    world
        .app()
        .window
        .set_view_camera(camera)
        .expect("set top camera");
    world.pump(Vec::new());
}

#[when("the user starts Extrude and picks only the outer region and one inner region")]
fn extrude_pick_outer_and_one_inner(world: &mut ApplicationWorld) {
    world.click_text("Extrude");
    world.pump(Vec::new());
    if world.state().extrude_draft_preview.is_some() {
        click_extrude_button(world, "Clear");
    }
    for pt in [[0.0, 1.2, 0.0], [-0.9, 0.0, 0.0]] {
        let pixel = world
            .app()
            .window
            .native
            .view
            .model_pixel(pt)
            .expect("project region pick point");
        click_at(world, pixel);
        world.pump(Vec::new());
    }
}

#[then("Profiles shows 2 Profiles and the third region is not extruded")]
fn assert_two_profiles_third_excluded(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "2Profiles");
    let draft = world
        .state()
        .extrude_draft_preview
        .expect("two-profile draft");
    assert_eq!(draft.additional_profiles.len(), 1);
    assert!(world.run_is_enabled("OK"));
}

#[then("accepting creates one feature, not one per region")]
fn accept_single_feature_for_two_profiles(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let browser = world.state().browser.expect("browser");
    assert_eq!(
        browser.features.len(),
        1,
        "expected a single feature for 2 picked profiles, got {}",
        browser.features.len()
    );
    let total_vol: f64 = (0..browser.bodies.len())
        .map(|i| body_volume_mm3(world, i as i64))
        .sum();
    assert!(
        (total_vol - 10800.0).abs() < 50.0,
        "expected total volume ~10800 mm^3 (excluding third region), got {total_vol:.1}"
    );
}

// ── extrusion-36: Symmetric extrude with taper (#4231) ─────────────────────

#[given("a sketch with one closed profile on the XY plane")]
fn sketch_closed_profile_on_xy(world: &mut ApplicationWorld) {
    new_metric_part(world);
    let sk = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, sk, [-20.0, -10.0], [20.0, 10.0]);
    world.pump(Vec::new());
}

#[when(
    "the user starts Extrude, sets Direction to Symmetric with a total distance of 19.4 mm, and enters a taper of 4 degrees"
)]
fn start_symmetric_tapered_extrude(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch1");
    world.click_text("Extrude");
    world.pump(Vec::new());
    click_extrude_button(world, "Symmetric");
    type_in_extrude_row(world, "DistanceA", "19.4 mm");
    type_in_extrude_row(world, "TaperA", "4 deg");
}

#[then(
    "the preview extends 9.7 mm to each side of the sketch plane with both walls leaning inward by 4 degrees"
)]
fn assert_symmetric_tapered_preview(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.extrude_preview_active,
        "expected active symmetric tapered extrude preview"
    );
    let draft = state.extrude_draft_preview.expect("draft preview");
    assert_eq!(
        draft.direction,
        oblikovati_gui::GuiExtrudeDirection::Symmetric
    );
    assert_eq!(draft.taper.as_deref(), Some("4 deg"));
    assert!(world.run_is_enabled("OK"));

    let mut min_z = f64::INFINITY;
    let mut max_z = f64::NEG_INFINITY;
    for tri in &world.app().window.scene_triangles {
        if tri.color == oblikovati_viewport::EXTRUDE_ARROW_COLOR {
            continue;
        }
        for pt in tri.positions {
            min_z = min_z.min(f64::from(pt[2]));
            max_z = max_z.max(f64::from(pt[2]));
        }
    }
    assert!(
        (min_z - (-0.97)).abs() < 1e-3 && (max_z - 0.97).abs() < 1e-3,
        "expected preview Z span [-0.97, 0.97] cm, got [{min_z:.4}, {max_z:.4}]"
    );
}

#[then("accepting creates one feature whose volume equals the volume of the two tapered halves")]
fn accept_symmetric_tapered_and_check_volume(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let browser = world.state().browser.expect("browser");
    assert_eq!(
        browser.features.len(),
        1,
        "expected one symmetric tapered feature, got {}",
        browser.features.len()
    );
    let actual_mm3 = body_volume_mm3(world, 0);
    let (w, h, half_d) = (40.0_f64, 20.0_f64, 9.7_f64);
    let s = 2.0 * half_d * 4.0_f64.to_radians().tan();
    let half_vol = half_d * (w * h + (w + h) * s * 0.5 + s * s / 3.0);
    let expected_mm3 = 2.0 * half_vol;
    let rel_err = (actual_mm3 - expected_mm3).abs() / expected_mm3;
    assert!(
        rel_err < 1e-4,
        "symmetric tapered volume mismatch: got {actual_mm3:.4} mm^3, expected {expected_mm3:.4} mm^3 (rel_err={rel_err:.6})"
    );
}
