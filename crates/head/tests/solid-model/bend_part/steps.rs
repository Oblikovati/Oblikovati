// SPDX-License-Identifier: GPL-2.0-only
//! Live native Wayland BDD steps for Part Modify Bend Part (bend-part.feature, #3918).
#[path = "setup.rs"]
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::feature::bend_part::{BendDirection, BendSide};
use setup::{
    BEND_WINDOW, click_bend_control, click_crossing_sketch_line, click_solid_in_viewport,
    double_click_browser_feature, open_bend_part_from_ribbon, open_disposable_bend_fixture,
    scene_bounds, scene_centroid, wait_for_ready_preview,
};
use std::sync::Mutex;

static BEFORE_BOUNDS: Mutex<Option<([f32; 3], [f32; 3])>> = Mutex::new(None);
static COMMITTED_CENTROID: Mutex<Option<[f64; 3]>> = Mutex::new(None);
static EDIT_PREVIEW_HISTORY: Mutex<Vec<[f64; 3]>> = Mutex::new(Vec::new());

#[given(expr = "the native fixture {string} is open in 3D Model")]
fn native_fixture_open_in_3d_model(world: &mut ApplicationWorld, relative: String) {
    open_disposable_bend_fixture(world, &relative);
}

#[given(expr = "a writable copy of `{word}` is open in 3D Model")]
fn writable_copy_open_in_3d_model(world: &mut ApplicationWorld, relative: String) {
    open_disposable_bend_fixture(world, &relative);
}

#[when("Bend Part is selected from the expanded Modify panel")]
#[given("Bend Part is open")]
#[given("the user opens Bend Part without selecting a bend line")]
fn open_bend_part(world: &mut ApplicationWorld) {
    open_bend_part_from_ribbon(world);
}

#[given("Bend Part is open with the Solid selector active")]
fn open_bend_part_solid_active(world: &mut ApplicationWorld) {
    open_bend_part_from_ribbon(world);
    click_bend_control(world, "Solid");
}

#[given("the user opens Bend Part and expands Advanced Properties")]
fn open_bend_part_expand_advanced(world: &mut ApplicationWorld) {
    open_bend_part_from_ribbon(world);
    click_bend_control(world, ">AdvancedProperties");
}

#[then("Bend Line and Solid selectors and bend settings are displayed")]
fn bend_selectors_and_settings_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    for expected in [
        "BendLine",
        "Solid",
        "Side",
        "Direction",
        "Method",
        "Radius",
        "Angle",
        "AdvancedProperties",
    ] {
        assert!(
            text.contains(expected),
            "expected {expected:?} in Bend Part panel, saw {text}"
        );
    }
}

#[then("OK is disabled before the required selections.")]
#[then("OK remains disabled while Bend Line is empty.")]
fn ok_disabled_in_bend_part(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled in Bend Part panel"
    );
}

#[when("the cylindrical solid is selected")]
fn select_cylindrical_solid(world: &mut ApplicationWorld) {
    click_solid_in_viewport(world);
}

#[then("the panel displays “1 Solid”")]
fn panel_displays_one_solid(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(
        text.contains("1Solid"),
        "expected '1 Solid' in Bend Part panel, saw {text}"
    );
}

#[when("Radius and Arc Length is selected")]
fn select_radius_and_arc_length(world: &mut ApplicationWorld) {
    click_bend_control(world, "RadiusandArcLength");
}

#[then("Radius and Arc Length fields are displayed")]
fn radius_and_arc_length_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(text.contains("Radius"), "expected Radius field, saw {text}");
    assert!(
        text.contains("ArcLength"),
        "expected Arc Length field, saw {text}"
    );
}

#[when("Arc Length and Angle is selected")]
fn select_arc_length_and_angle(world: &mut ApplicationWorld) {
    click_bend_control(world, "ArcLengthandAngle");
}

#[then("Arc Length and Angle fields are displayed.")]
fn arc_length_and_angle_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(
        text.contains("ArcLength"),
        "expected Arc Length field, saw {text}"
    );
    assert!(text.contains("Angle"), "expected Angle field, saw {text}");
}

#[when("Bend Minimum is cleared")]
fn clear_bend_minimum(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .bend_part_preview
            .as_ref()
            .is_some_and(|p| p.request.bend_minimum),
        "expected Bend Minimum checked initially"
    );
    click_bend_control(world, "BendMinimum");
}

#[then("its checkbox is unchecked.")]
fn bend_minimum_unchecked(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .bend_part_preview
            .as_ref()
            .is_some_and(|p| !p.request.bend_minimum),
        "expected Bend Minimum unchecked after clicking checkbox"
    );
}

#[given("its sketch line crossing the top planar face of the solid is selectable")]
fn crossing_sketch_line_is_selectable(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected active part browser");
    assert!(
        browser.sketches.iter().any(|s| s.visible),
        "expected a visible crossing sketch line in block-crossing-line.opd"
    );
    *BEFORE_BOUNDS.lock().unwrap() = Some(scene_bounds(world));
}

#[when("Bend Part is opened and that line is selected")]
fn open_bend_part_and_select_line(world: &mut ApplicationWorld) {
    open_bend_part_from_ribbon(world);
    click_crossing_sketch_line(world);
    wait_for_ready_preview(world);
}

#[then("the panel displays “1 Line” and “1 Solid” and enables OK")]
fn panel_displays_line_and_solid_and_enables_ok(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(text.contains("1Line"), "expected '1 Line', saw {text}");
    assert!(text.contains("1Solid"), "expected '1 Solid', saw {text}");
    assert!(
        world.run_is_enabled("OK"),
        "expected OK enabled once Bend Line and Solid are selected"
    );
}

#[when("OK is clicked with the 10 mm radius and 90 deg angle")]
fn commit_bend_part_default_radius_angle(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .bend_part_preview
        .expect("expected Bend Part preview before commit");
    assert!(
        (preview.request.radius_cm - 1.0).abs() < 1e-4,
        "expected 10 mm (1.0 cm) radius, got {}",
        preview.request.radius_cm
    );
    assert!(
        (preview.request.angle_rad.to_degrees() - 90.0).abs() < 1e-3,
        "expected 90 deg angle, got {}",
        preview.request.angle_rad.to_degrees()
    );
    click_bend_control(world, "OK");
    world.pump(Vec::new());
}

#[then("the panel closes and Bend Part1 appears in the model browser with changed geometry.")]
fn bend_part_committed_with_changed_geometry(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(BEND_WINDOW).is_none(),
        "expected Bend Part panel to close after OK"
    );
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Bend Part1"),
        "expected Bend Part1 in browser, saw {:?}",
        browser.features.iter().map(|f| &f.name).collect::<Vec<_>>()
    );
    let before = BEFORE_BOUNDS.lock().unwrap().unwrap();
    let after = scene_bounds(world);
    let diff = (0..3)
        .map(|i| (after.0[i] - before.0[i]).abs() + (after.1[i] - before.1[i]).abs())
        .sum::<f32>();
    assert!(
        diff > 0.1,
        "expected changed geometry after Bend Part1, before={before:?} after={after:?}"
    );
}

#[given(
    "the user creates Bend Part1 from its crossing sketch line and solid with a 10 mm radius and 90 degree angle"
)]
fn create_bend_part1_for_edit(world: &mut ApplicationWorld) {
    open_bend_part_from_ribbon(world);
    click_crossing_sketch_line(world);
    wait_for_ready_preview(world);
    click_bend_control(world, "OK");
    world.pump(Vec::new());
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Bend Part1"),
        "expected Bend Part1 created before edit"
    );
    *COMMITTED_CENTROID.lock().unwrap() = Some(scene_centroid(world));
}

#[when("it is double-clicked in the browser")]
fn double_click_bend_part1_in_browser(world: &mut ApplicationWorld) {
    double_click_browser_feature(world, "BendPart1");
    assert!(
        super::super::diagnostics::window_geometry(BEND_WINDOW).is_some(),
        "expected Bend Part panel to reopen on double-click"
    );
}

#[then("the panel reopens with those selections and the radius and angle")]
fn panel_reopened_with_authored_values(world: &mut ApplicationWorld) {
    wait_for_ready_preview(world);
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(
        text.contains("1Line"),
        "expected 1 Line on reopen, saw {text}"
    );
    assert!(
        text.contains("1Solid"),
        "expected 1 Solid on reopen, saw {text}"
    );
    let preview = world
        .state()
        .bend_part_preview
        .expect("expected hydrated Bend Part preview");
    assert!((preview.request.radius_cm - 1.0).abs() < 1e-4);
    assert!((preview.request.angle_rad.to_degrees() - 90.0).abs() < 1e-3);
    assert!(preview.request.bend_minimum);
    let mut history = EDIT_PREVIEW_HISTORY.lock().unwrap();
    history.clear();
    history.push(scene_centroid(world));
}

#[when("the second Side and Direction options are chosen")]
fn choose_second_side_and_direction(world: &mut ApplicationWorld) {
    click_bend_control(world, "Side2");
    wait_for_ready_preview(world);
    assert_eq!(
        world.state().bend_part_preview.unwrap().request.side,
        BendSide::Second
    );
    EDIT_PREVIEW_HISTORY
        .lock()
        .unwrap()
        .push(scene_centroid(world));

    click_bend_control(world, "Direction2");
    wait_for_ready_preview(world);
    assert_eq!(
        world.state().bend_part_preview.unwrap().request.direction,
        BendDirection::Down
    );
    EDIT_PREVIEW_HISTORY
        .lock()
        .unwrap()
        .push(scene_centroid(world));
}

#[then("the preview changes after each selection")]
fn preview_changes_after_each_selection(_world: &mut ApplicationWorld) {
    let history = EDIT_PREVIEW_HISTORY.lock().unwrap();
    assert_eq!(
        history.len(),
        3,
        "expected initial + Side 2 + Direction 2 snapshots"
    );
    let dist = |a: [f64; 3], b: [f64; 3]| -> f64 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    assert!(
        dist(history[0], history[1]) > 0.05,
        "expected Side 2 to change preview geometry: {:?} vs {:?}",
        history[0],
        history[1]
    );
    assert!(
        dist(history[1], history[2]) > 0.05,
        "expected Direction 2 to change preview geometry: {:?} vs {:?}",
        history[1],
        history[2]
    );
}

#[then("the panel closes and the previously committed bend is displayed.")]
fn panel_closes_and_committed_bend_displayed(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(BEND_WINDOW).is_none(),
        "expected Bend Part panel closed after Cancel"
    );
    let committed = COMMITTED_CENTROID.lock().unwrap().unwrap();
    let current = scene_centroid(world);
    let dist = ((committed[0] - current[0]).powi(2)
        + (committed[1] - current[1]).powi(2)
        + (committed[2] - current[2]).powi(2))
    .sqrt();
    assert!(
        dist < 1e-3,
        "expected previously committed bend restored after Cancel: committed={committed:?}, current={current:?}"
    );
}
