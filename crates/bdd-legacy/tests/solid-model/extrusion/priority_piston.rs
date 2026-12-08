// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD bindings for `extrusion-25`, `extrusion-28`, and `extrusion-29`.
use super::super::ApplicationWorld;
use super::priority_helpers::*;
use super::viewport_interaction::click_at;
use crate::HeadWindow;
use cucumber::{given, then, when};
use oblikovati_api::client::Client;
use oblikovati_viewport::ViewportCamera;
use std::cell::RefCell;

#[derive(Default)]
struct PistonState {
    base_volume_mm3: f64,
    volumes_mm3: Vec<f64>,
}

thread_local! {
    static PISTON: RefCell<PistonState> = RefCell::new(PistonState::default());
}

// ── extrusion-25: Offset from selected face ────────────────────────────────

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open")]
fn open_planar_sketch_empty_xy(world: &mut ApplicationWorld) {
    PISTON.with(|cell| *cell.borrow_mut() = PistonState::default());
    let src = super::super::scenario_root().join("fixtures/cad/planar-sketch-empty-xy.opd");
    let dst = world.scratch_folder().join("planar-sketch-empty-xy.opd");
    std::fs::copy(&src, &dst).expect("copy planar-sketch-empty-xy.opd");
    world.open_fixture(&dst);
    world.pump(Vec::new());
}

#[given("a 23 mm cylinder is extruded from the XY plane")]
fn extrude_23mm_cylinder(world: &mut ApplicationWorld) {
    add_circle(world, 0, [0.0, 0.0], 30.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": 0,
            "profileIndex": 0,
            "distance": "23 mm",
            "operation": "new",
        }),
    );
}

#[given("a sketch on a plane 23 mm beyond the cylinder base contains a closed profile")]
fn sketch_23mm_beyond_base(world: &mut ApplicationWorld) {
    let wp = create_offset_plane(world, "XY", 23.0);
    let idx = create_sketch_on_work_plane(world, wp);
    add_circle(world, idx, [0.0, 0.0], 15.0);
    world.pump(Vec::new());
}

#[when("the user starts Extrude with that profile")]
fn start_extrude_with_profile(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch2");
    world.click_text("Extrude");
    world.pump(Vec::new());
    world.run_in_window("Extrude", "1Profile");
}

#[when("the user chooses the offset-from-reference termination and selects the cylinder base face")]
fn choose_offset_from_surface_and_pick_base(world: &mut ApplicationWorld) {
    click_extrude_button(world, "Join");
    click_extrude_button(world, "Flipped");
    choose_extrude_combo(world, "Distance", "OffsetfromSurface");
    click_extrude_button(world, "Reverseoffset");
    let camera = ViewportCamera {
        eye: [0.0, 0.0, -20.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        scale: 12.0,
        ..Default::default()
    };
    world
        .app()
        .window
        .set_view_camera(camera)
        .expect("set bottom camera");
    world.pump(Vec::new());
    click_extrude_button(world, "SelectFace");
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel([0.0, 0.0, 0.0])
        .expect("project cylinder base center");
    click_at(world, pixel);
    world.pump(Vec::new());
}

#[when("the user enters an offset of 55 mm")]
fn enter_offset_55mm(world: &mut ApplicationWorld) {
    type_in_extrude_row(world, "Offset", "55 mm");
}

#[then(
    "the preview ends on a plane parallel to the selected face and 55 mm from it, on the side away from the sketch"
)]
fn assert_offset_preview_55mm(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active offset-from-surface preview"
    );
    let (z_lo, z_hi) = preview_z_bounds_mm(world);
    assert!(
        (z_lo - (-55.0)).abs() < 0.2,
        "expected preview end face at z = -55 mm, got [{z_lo:.3}, {z_hi:.3}]"
    );
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[then("accepting creates a Join extrusion whose end face is 55 mm from the selected face")]
fn accept_offset_join_and_verify(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let browser = world.state().browser.expect("browser");
    assert_eq!(browser.bodies.len(), 1, "Join should keep one solid body");
    let client = Client::new(world.app().owner.document_host());
    let refs = client.model().reference_keys().expect("reference_keys");
    let bodies = refs.bodies.expect("bodies");
    let faces = bodies[0].faces.as_ref().expect("faces");
    let has_end_face = faces.iter().any(|face| {
        face.kind == "plane"
            && face
                .point
                .as_deref()
                .and_then(|p| p.get(2))
                .is_some_and(|&z| (z - (-55.0)).abs() < 0.2 || (z - (-5.5)).abs() < 0.02)
    });
    assert!(
        has_end_face,
        "expected planar end face 55 mm from base face; faces={faces:?}"
    );
}

// ── extrusion-28: 50+ successive cuts on one body ──────────────────────────

#[given("a 10 mm cylinder is extruded from the XY plane")]
fn extrude_10mm_cylinder(world: &mut ApplicationWorld) {
    PISTON.with(|cell| *cell.borrow_mut() = PistonState::default());
    new_metric_part(world);
    let sk = create_sketch_on_plane(world, "XY");
    add_circle(world, sk, [0.0, 0.0], 40.0);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }),
    );
    let vol = body_volume_mm3(world, 0);
    PISTON.with(|c| c.borrow_mut().volumes_mm3.push(vol));
}

#[when("the user adds fifty successive 1 mm hole cuts, each sketched on the base plane")]
fn add_fifty_1mm_cuts(world: &mut ApplicationWorld) {
    for i in 0..50usize {
        let row = i / 10;
        let col = i % 10;
        let x_mm = -22.5 + col as f64 * 5.0;
        let y_mm = -10.0 + row as f64 * 5.0;
        let sk = create_sketch_on_plane(world, "XY");
        add_circle(world, sk, [x_mm, y_mm], 1.0);
        add_extrude_json(
            world,
            serde_json::json!({
                "sketchIndex": sk,
                "profileIndex": 0,
                "distance": "5 mm",
                "operation": "cut",
                "direction": "positive",
            }),
        );
        let vol = body_volume_mm3(world, 0);
        PISTON.with(|c| c.borrow_mut().volumes_mm3.push(vol));
    }
}

#[then("every cut is accepted and every earlier feature still reports healthy")]
fn assert_fifty_cuts_healthy(world: &mut ApplicationWorld) {
    assert_model_healthy(world);
    let client = Client::new(world.app().owner.document_host());
    let tree = client.model().tree().expect("model tree");
    let count = tree.features.unwrap_or_default().len();
    assert_eq!(count, 51, "expected 1 base + 50 cuts = 51 features");
}

#[then("the part volume decreases after each cut")]
fn assert_volume_decreases_each_cut(_world: &mut ApplicationWorld) {
    PISTON.with(|c| {
        let vols = &c.borrow().volumes_mm3;
        assert_eq!(vols.len(), 51, "expected 51 recorded volumes");
        for i in 1..vols.len() {
            assert!(
                vols[i] < vols[i - 1],
                "cut {i} did not reduce volume: before={} after={}",
                vols[i - 1],
                vols[i]
            );
        }
    });
}

#[then("reopening the first cut for edit succeeds")]
fn assert_reopen_first_cut_for_edit(world: &mut ApplicationWorld) {
    let position = super::super::diagnostics::pointer_pixels(world.run("Extrusion2").center());
    world.right_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let edit = super::acceptance::edit_menu_position(world);
    world.click(edit);
    world.pump(Vec::new());
    world.run_in_window("Extrude", "DistanceA");
}

// ── extrusion-29: Boundary-face Cut without flipping direction ─────────────

#[given("a solid whose bottom face carries a sketch with a closed profile")]
fn solid_with_bottom_face_sketch(world: &mut ApplicationWorld) {
    PISTON.with(|cell| *cell.borrow_mut() = PistonState::default());
    new_metric_part(world);
    let base_sk = create_sketch_on_plane(world, "XY");
    add_rect_mm(world, base_sk, [-10.0, -10.0], [10.0, 10.0]);
    add_extrude_json(
        world,
        serde_json::json!({
            "sketchIndex": base_sk,
            "profileIndex": 0,
            "distance": "20 mm",
            "operation": "new",
        }),
    );
    let base_vol = body_volume_mm3(world, 0);
    PISTON.with(|c| c.borrow_mut().base_volume_mm3 = base_vol);
    let cut_sk = create_sketch_on_plane(world, "XY");
    add_circle(world, cut_sk, [0.0, 0.0], 4.0);
    world.pump(Vec::new());
}

#[when("the user starts a Cut extrusion with that profile")]
fn start_cut_extrusion_bottom_face(world: &mut ApplicationWorld) {
    select_browser_sketch(world, "Sketch2");
    world.click_text("Extrude");
    world.pump(Vec::new());
    click_extrude_button(world, "Cut");
    world.pump(Vec::new());
}

#[then("the preview removes material into the body without flipping the direction")]
fn assert_cut_preview_without_flip(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(state.extrude_preview_active, "expected active Cut preview");
    let draft = state.extrude_draft_preview.expect("extrude draft preview");
    assert_eq!(
        draft.operation,
        Some(oblikovati_model::feature::sketch_prism::PrismBoolean::Cut)
    );
    assert_eq!(
        draft.direction,
        oblikovati_gui::GuiExtrudeDirection::Positive,
        "expected Cut from bottom face to stay Positive without flipping direction"
    );
    assert!(world.run_is_enabled("OK"));
}

#[then("accepting reduces the part volume")]
fn assert_accept_reduces_volume(world: &mut ApplicationWorld) {
    click_extrude_button(world, "OK");
    world.pump(Vec::new());
    assert_model_healthy(world);
    let after = body_volume_mm3(world, 0);
    let before = PISTON.with(|c| c.borrow().base_volume_mm3);
    assert!(
        after < before - 1.0,
        "expected volume to decrease from {before:.3} mm^3, got {after:.3} mm^3"
    );
}
