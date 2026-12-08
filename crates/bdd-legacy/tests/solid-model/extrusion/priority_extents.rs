// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD bindings for `extrusion-30`, `extrusion-31`, and `extrusion-32`.
use super::super::ApplicationWorld;
use super::priority_helpers::*;
use super::viewport_interaction::click_at;
use cucumber::{given, then, when};
use oblikovati_api::client::Client;
use std::cell::RefCell;

#[derive(Default)]
struct ExtentState {
    base_volume_mm3: f64,
    expected_volume_mm3: f64,
    face_a: String,
    face_b: String,
    feature_count_before: usize,
}

thread_local! {
    static EXTENT: RefCell<ExtentState> = RefCell::new(ExtentState::default());
}

fn pick_reference_key(world: &mut ApplicationWorld, key: String) {
    let doc = world.active_id();
    world
        .app()
        .window
        .native
        .gui
        .as_mut()
        .expect("native gui")
        .resolve_extrusion_model_pick(|| Some((doc, key)));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

// ── extrusion-30: Asymmetric To + To cylindrical faces ─────────────────────

#[given("a solid whose two opposite sides are cylindrical faces about the same axis")]
fn solid_two_opposite_cylindrical_faces(world: &mut ApplicationWorld) {
    EXTENT.with(|c| *c.borrow_mut() = ExtentState::default());
    new_metric_part(world);
    let cyl_keys = |world: &mut ApplicationWorld| -> Vec<String> {
        let client = Client::new(world.app().owner.document_host());
        let refs = client.model().reference_keys().expect("reference_keys");
        let bodies = refs.bodies.expect("bodies");
        bodies[0]
            .faces
            .as_ref()
            .expect("faces")
            .iter()
            .filter(|f| f.kind == "cylinder")
            .map(|f| f.key.clone())
            .collect()
    };
    let sk0 = create_sketch_on_plane(world, "XY");
    add_circle(world, sk0, [0.0, 0.0], 230.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "distance": "20 mm",
            "operation": "new",
        }),
    );
    let after_outer = cyl_keys(world);
    let top_plane = create_offset_plane(world, "XY", 20.0);
    let sk1 = create_sketch_on_work_plane(world, top_plane);
    add_circle(world, sk1, [0.0, 0.0], 210.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk1,
            "profileIndex": 0,
            "distance": "18 mm",
            "direction": "negative",
            "operation": "cut",
        }),
    );
    let after_cut = cyl_keys(world);
    let cyl_210 = after_cut
        .iter()
        .find(|k| !after_outer.contains(k))
        .expect("r=210mm cylindrical face")
        .clone();
    let floor_plane = create_offset_plane(world, "XY", 2.0);
    let sk2 = create_sketch_on_work_plane(world, floor_plane);
    add_circle(world, sk2, [0.0, 0.0], 180.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk2,
            "profileIndex": 0,
            "distance": "18 mm",
            "operation": "join",
        }),
    );
    let base_vol = body_volume_mm3(world, 0);
    let after_join = cyl_keys(world);
    let cyl_180 = after_join
        .iter()
        .find(|k| !after_cut.contains(k))
        .expect("r=180mm cylindrical face")
        .clone();
    EXTENT.with(|c| {
        let mut s = c.borrow_mut();
        s.base_volume_mm3 = base_vol;
        s.face_a = cyl_210;
        s.face_b = cyl_180;
    });
}

#[given("a sketch on the plane midway between them contains a closed profile")]
fn sketch_midway_between_cylinders(world: &mut ApplicationWorld) {
    let mid_plane = create_offset_plane(world, "YZ", 195.0);
    let sk = create_sketch_on_work_plane(world, mid_plane);
    add_rect_mm(world, sk, [-1.0, 10.0], [1.0, 12.0]);
    world.pump(Vec::new());
    EXTENT.with(|c| c.borrow_mut().expected_volume_mm3 = 4.0 * 30.0);
}

#[when(
    "the user starts Extrude, sets Direction to Asymmetric, and chooses the To termination for both Distance A and Distance B"
)]
fn start_asymmetric_to_to(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch4");
    world.click_text("Extrude");
    world.pump(Vec::new());
    click_extrude_button(world, "Join");
    choose_extrude_combo(world, "Distance", "ToFace");
    click_extrude_button(world, "Direction2");
    choose_extrude_combo(world, "Distance", "ToFace");
}

#[when("the user selects one cylindrical face for each distance")]
fn select_both_cylindrical_faces(world: &mut ApplicationWorld) {
    let (face_a, face_b) = EXTENT.with(|c| {
        let s = c.borrow();
        (s.face_a.clone(), s.face_b.clone())
    });
    let select_buttons: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text == "SelectFace")
        .map(|r| r.center())
        .collect();
    assert!(
        select_buttons.len() >= 2,
        "expected two Select Face buttons for To and To 2, got {}",
        select_buttons.len()
    );
    click_at(
        world,
        super::super::diagnostics::pointer_pixels(select_buttons[0]),
    );
    world.pump(Vec::new());
    pick_reference_key(world, face_a);
    let second_btn = world.run_in_window("Extrude", "SelectFace").center();
    click_at(world, super::super::diagnostics::pointer_pixels(second_btn));
    world.pump(Vec::new());
    pick_reference_key(world, face_b);
}

#[then("the preview extends the profile from the sketch plane to each selected face")]
fn assert_asymmetric_to_to_preview(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active two-direction To preview"
    );
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[then(
    "accepting creates a Join whose volume equals the profile area times the two distances to the faces, within 0.01 percent"
)]
fn accept_asymmetric_to_to_and_check_volume(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let total = body_volume_mm3(world, 0);
    let (base, expected) = EXTENT.with(|c| {
        let s = c.borrow();
        (s.base_volume_mm3, s.expected_volume_mm3)
    });
    let added = total - base;
    let rel_err = ((added - expected) / expected).abs();
    assert!(
        rel_err < 1e-4,
        "expected added volume {expected:.4} mm^3, got {added:.4} mm^3 (rel_err={rel_err:.6})"
    );
}

// ── extrusion-31: To planar face + blind 4 mm in second direction ──────────

#[given(
    "a solid with a planar face and a sketch whose closed profile lies between the face and the sketch plane"
)]
fn solid_planar_face_and_sketch(world: &mut ApplicationWorld) {
    EXTENT.with(|c| *c.borrow_mut() = ExtentState::default());
    new_metric_part(world);
    let plane_10 = create_offset_plane(world, "XY", 10.0);
    let sk0 = create_sketch_on_work_plane(world, plane_10);
    add_rect_mm(world, sk0, [-20.0, -20.0], [20.0, 20.0]);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }),
    );
    let face_z10 = find_face_key(world, 0, |f| {
        f.kind == "plane"
            && f.point
                .as_deref()
                .and_then(|p| p.get(2))
                .is_some_and(|&z| (z - 1.0).abs() < 0.02 || (z - 10.0).abs() < 0.2)
    });
    let sk1 = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, sk1, [-5.0, -5.0], [5.0, 5.0]);
    world.pump(Vec::new());
    let feat_before = world.state().browser.expect("browser").features.len();
    EXTENT.with(|c| {
        let mut s = c.borrow_mut();
        s.face_a = face_z10;
        s.feature_count_before = feat_before;
    });
}

#[when("the user starts Extrude with Distance A set to To and the planar face selected")]
fn start_extrude_to_planar_face(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch2");
    world.click_text("Extrude");
    world.pump(Vec::new());
    click_extrude_button(world, "Join");
    choose_extrude_combo(world, "Distance", "ToFace");
    click_extrude_button(world, "SelectFace");
    let face = EXTENT.with(|c| c.borrow().face_a.clone());
    pick_reference_key(world, face);
}

#[when("the user sets Distance B to a blind 4 mm in the opposite direction")]
fn set_distance_b_blind_4mm(world: &mut ApplicationWorld) {
    click_extrude_button(world, "Direction2");
    type_in_extrude_row(world, "Distance2", "4 mm");
}

#[then("the preview extends to the face in one direction and 4 mm in the other")]
fn assert_to_and_blind_4mm_preview(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active To + blind preview"
    );
    let (z_lo, z_hi) = preview_z_bounds_mm(world);
    assert!(
        (z_lo - (-4.0)).abs() < 0.2 && z_hi >= 19.8,
        "expected preview spanning [-4 mm, 20 mm], got [{z_lo:.3}, {z_hi:.3}]"
    );
    assert!(world.run_is_enabled("OK"));
}

#[then("accepting creates one feature that reports healthy")]
fn accept_one_healthy_feature(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let before = EXTENT.with(|c| c.borrow().feature_count_before);
    let after = world.state().browser.expect("browser").features.len();
    assert_eq!(after, before + 1, "expected exactly one new feature");
}

// ── extrusion-32: Terminate at a cylindrical face ──────────────────────────

#[given("a solid with a cylindrical outer face and a sketch whose profile faces the cylinder axis")]
fn solid_cylindrical_outer_face(world: &mut ApplicationWorld) {
    EXTENT.with(|c| *c.borrow_mut() = ExtentState::default());
    new_metric_part(world);
    let sk0 = create_sketch_on_plane(world, "XY");
    add_circle(world, sk0, [0.0, 0.0], 20.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "distance": "40 mm",
            "operation": "new",
        }),
    );
    let base_vol = body_volume_mm3(world, 0);
    let cyl_key = find_face_key(world, 0, |f| f.kind == "cylinder");
    let plane = create_offset_plane(world, "YZ", 35.0);
    let sk1 = create_sketch_on_work_plane(world, plane);
    add_circle(world, sk1, [0.0, 20.0], 5.0);
    world.pump(Vec::new());
    EXTENT.with(|c| {
        let mut s = c.borrow_mut();
        s.base_volume_mm3 = base_vol;
        s.face_a = cyl_key;
    });
}

#[when("the user starts Extrude and chooses To with the cylindrical face selected")]
fn extrude_to_cylindrical_face(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch2");
    world.click_text("Extrude");
    world.pump(Vec::new());
    click_extrude_button(world, "Join");
    click_extrude_button(world, "Flipped");
    choose_extrude_combo(world, "Distance", "ToFace");
    click_extrude_button(world, "SelectFace");
    let key = EXTENT.with(|c| c.borrow().face_a.clone());
    pick_reference_key(world, key);
}

#[then("the preview ends on the cylinder surface, so the end face of the extrusion is curved")]
fn assert_cylindrical_to_preview(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active To-cylinder preview"
    );
    assert!(world.run_is_enabled("OK"));
}

#[then("accepting creates a Join whose added volume is bounded by the cylinder")]
fn accept_cylindrical_to_join(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let after = body_volume_mm3(world, 0);
    let before = EXTENT.with(|c| c.borrow().base_volume_mm3);
    let added = after - before;
    let min_vol = std::f64::consts::PI * 25.0 * 15.0;
    let max_vol = std::f64::consts::PI * 25.0 * 16.0;
    assert!(
        added > min_vol && added < max_vol,
        "expected added volume bounded by cylinder in ({min_vol:.1}, {max_vol:.1}) mm^3, got {added:.1}"
    );
}
