// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for priority Mirror scenarios (#4228).
use super::super::super::*;
use super::priority_fixtures::{
    add_face_draft, add_rect_extrude, add_symmetric_extrude, add_work_plane_frame,
    assert_all_features_healthy, face_centers, open_metric_part, solid_volume,
};
use super::setup::{
    accept_mirror_and_wait, assert_mirror_ready, click_browser_item, click_mirror_control,
    open_mirror_ribbon,
};
use cucumber::{given, then, when};
use std::cell::Cell;

#[derive(Clone, Copy, Default)]
struct MirrorMetrics {
    base_volume: f64,
    before_mirror_volume: f64,
}

thread_local! {
    static METRICS: Cell<MirrorMetrics> = Cell::new(MirrorMetrics::default());
}

fn record_metrics(base_volume: f64, before_mirror_volume: f64) {
    METRICS.with(|m| {
        m.set(MirrorMetrics {
            base_volume,
            before_mirror_volume,
        });
    });
}

fn get_metrics() -> MirrorMetrics {
    METRICS.with(|m| m.get())
}

// --- Scenario 8: Mirror several features about a plane in one operation ---

#[given("a part with three consecutive cut features on one side of the YZ plane")]
fn given_part_with_three_cuts_one_side_yz(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // 100 x 60 x 20 mm block symmetric about YZ plane (X = 0).
    add_rect_extrude(world, None, [-50.0, -30.0], [50.0, 30.0], "20 mm", "new");
    let base_vol = solid_volume(world);
    // Three consecutive cuts on X > 0.
    add_rect_extrude(world, None, [10.0, -20.0], [20.0, -10.0], "20 mm", "cut");
    add_rect_extrude(world, None, [25.0, -5.0], [35.0, 5.0], "20 mm", "cut");
    add_rect_extrude(world, None, [15.0, 10.0], [30.0, 20.0], "20 mm", "cut");
    assert_all_features_healthy(world);
    record_metrics(base_vol, solid_volume(world));
}

#[when("the user opens Mirror, selects the three features and the YZ plane")]
fn when_mirror_three_features_yz(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Extrusion2");
    click_browser_item(world, "Extrusion3");
    click_browser_item(world, "Extrusion4");
    click_mirror_control(world, "YZ Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
}

#[then("the mirrored copies appear on the opposite side")]
fn then_mirrored_copies_appear_opposite_side(world: &mut ApplicationWorld) {
    let centers = face_centers(world);
    let neg_x_interior = centers
        .iter()
        .filter(|c| c[0] < -1.0 && c[0] > -4.9)
        .count();
    assert!(
        neg_x_interior >= 4,
        "expected mirrored feature faces on the X < 0 side, found {neg_x_interior} in {centers:?}"
    );
}

#[then("the mirrored features are one history entry that merges with the body")]
fn then_mirrored_features_one_entry_merged(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let mirror_count = browser
        .features
        .iter()
        .filter(|f| f.name.starts_with("Mirror"))
        .count();
    assert_eq!(mirror_count, 1, "expected exactly one Mirror history entry");
    assert_eq!(
        browser.bodies.len(),
        1,
        "expected single merged solid body, got {:?}",
        browser.bodies
    );
    assert_all_features_healthy(world);
    let m = get_metrics();
    let orig_delta = m.before_mirror_volume - m.base_volume;
    let after = solid_volume(world);
    let mirror_delta = after - m.before_mirror_volume;
    assert!(
        (mirror_delta - orig_delta).abs() < 1e-4,
        "expected mirrored cuts ΔV={orig_delta:.4}, got {mirror_delta:.4}"
    );
}

// --- Scenario 9: Mirror a feature whose sketch is on a work plane ---

#[given("a cut feature sketched on an angled work plane")]
fn given_cut_on_angled_work_plane(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // 80 x 80 x 60 mm block centered symmetrically about XY plane (Z in [-30, +30] mm).
    add_symmetric_extrude(world, "XY", [-40.0, -40.0], [40.0, 40.0], "60 mm");
    let base_vol = solid_volume(world);
    // Angled work plane tilted 30° about X axis, centered at (0, 0, 20 mm) on Z > 0 side.
    let rad = 30.0_f64.to_radians();
    let wp_index = add_work_plane_frame(
        world,
        [0.0, 0.0, 20.0],
        [1.0, 0.0, 0.0],
        [0.0, rad.cos(), rad.sin()],
    );
    // Cut pocket sketched on Work Plane1 into the Z > 0 side of the block (stays strictly Z > 0).
    add_rect_extrude(
        world,
        Some(wp_index),
        [-10.0, -5.0],
        [10.0, 5.0],
        "25 mm",
        "cut",
    );
    assert_all_features_healthy(world);
    let after_cut = solid_volume(world);
    assert!(
        after_cut < base_vol - 0.1,
        "expected angled work-plane cut to remove material ({base_vol:.4} -> {after_cut:.4})"
    );
    record_metrics(base_vol, after_cut);
}

#[when("the user mirrors it about the XY plane")]
fn when_mirror_about_xy_plane(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Extrusion2");
    click_mirror_control(world, "XY Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
}

#[then(
    "the mirrored cut is positioned symmetrically and the part volume decreases by the same amount again"
)]
fn then_mirrored_cut_symmetric_and_same_volume(world: &mut ApplicationWorld) {
    assert_all_features_healthy(world);
    let m = get_metrics();
    let cut_loss = m.base_volume - m.before_mirror_volume;
    let after = solid_volume(world);
    let mirror_loss = m.before_mirror_volume - after;
    assert!(
        (mirror_loss - cut_loss).abs() < 1e-3,
        "expected mirrored cut to remove same volume {cut_loss:.4} cm³, got {mirror_loss:.4} cm³"
    );
    let centers = face_centers(world);
    assert!(
        centers.iter().any(|c| c[2] < -0.5 && c[2] > -2.95),
        "expected symmetric mirrored cut faces on Z < 0 side, centers={centers:?}"
    );
}

// --- Scenario 10: Mirror a boss, a draft and cuts together ---

#[given("a part with a boss, a draft of its side, and two cuts on one side of the YZ plane")]
fn given_part_boss_draft_two_cuts_one_side_yz(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // Base block: X in [-50, 50], Y in [-30, 30], Z in [0, 10] mm.
    add_rect_extrude(world, None, [-50.0, -30.0], [50.0, 30.0], "10 mm", "new");
    let base_vol = solid_volume(world);
    // Offset work plane at top of base block (Z = 10 mm) for sketching the boss.
    let wp_index = add_work_plane_frame(world, [0.0, 0.0, 10.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    // Boss on X > 0: [15..35, -15..15], Z in [10..25] mm.
    add_rect_extrude(
        world,
        Some(wp_index),
        [15.0, -15.0],
        [35.0, 15.0],
        "15 mm",
        "join",
    );
    // Draft outer +X side face of the boss (at X = 35 mm) by 10 deg about the base top face (Z = 10 mm).
    add_face_draft(
        world,
        [0.0, 0.0, 10.0],
        [0.0, 0.0, 1.0],
        [35.0, 0.0, 17.5],
        [1.0, 0.0, 0.0],
        "10 deg",
    );
    // Two cuts through the boss & base on X > 0.
    add_rect_extrude(world, None, [18.0, -10.0], [24.0, -2.0], "25 mm", "cut");
    add_rect_extrude(world, None, [18.0, 2.0], [24.0, 10.0], "25 mm", "cut");
    assert_all_features_healthy(world);
    record_metrics(base_vol, solid_volume(world));
}

#[when("the user opens Mirror, selects those four features and the YZ plane")]
fn when_mirror_four_features_yz(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Extrusion2");
    click_browser_item(world, "FaceDraft1");
    click_browser_item(world, "Extrusion3");
    click_browser_item(world, "Extrusion4");
    click_mirror_control(world, "YZ Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
}

#[then(
    "the model reports healthy and the volume change equals the original features' change on the other side"
)]
fn then_model_healthy_and_volume_change_matches(world: &mut ApplicationWorld) {
    assert_all_features_healthy(world);
    let m = get_metrics();
    let orig_delta = m.before_mirror_volume - m.base_volume;
    let after = solid_volume(world);
    let mirror_delta = after - m.before_mirror_volume;
    assert!(
        (mirror_delta - orig_delta).abs() < 1e-3,
        "expected mirror ΔV == original ΔV ({orig_delta:.4} cm³), got {mirror_delta:.4} cm³"
    );
}

// --- Scenario 11: Mirror a cut that already is symmetric about the plane ---

#[given("a cut feature whose profile is centered on the mirror plane")]
fn given_cut_centered_on_mirror_plane(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // Base block symmetric about YZ plane (X = 0).
    add_rect_extrude(world, None, [-50.0, -30.0], [50.0, 30.0], "20 mm", "new");
    let base_vol = solid_volume(world);
    // Cut centered on YZ plane: X in [-10, 10], Y in [-10, 10].
    add_rect_extrude(world, None, [-10.0, -10.0], [10.0, 10.0], "20 mm", "cut");
    assert_all_features_healthy(world);
    record_metrics(base_vol, solid_volume(world));
}

#[when("the user mirrors it about that plane")]
fn when_mirror_about_that_plane(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Extrusion2");
    click_mirror_control(world, "YZ Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
}

#[then("the mirror is accepted as a no-op or reports which source feature cannot change the body")]
fn then_mirror_accepted_as_noop(world: &mut ApplicationWorld) {
    assert_all_features_healthy(world);
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Mirror1"),
        "expected Mirror1 accepted as no-op in browser"
    );
    let m = get_metrics();
    let after = solid_volume(world);
    assert!(
        (after - m.before_mirror_volume).abs() < 1e-6,
        "expected symmetric cut mirror to be a volume no-op ({:.6} -> {:.6})",
        m.before_mirror_volume,
        after
    );
}
