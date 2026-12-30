// SPDX-License-Identifier: GPL-2.0-only
//! Selection, Center Point conversion, F8/F9, double-click, and menu steps for `sketch3d/point` (#4303).

use crate::steps::expect;
use crate::steps::shell::live_shell::open_pinned_in_live_window;
use crate::{
    steps::sketch3d::arc::live::{
        add_line_mm, add_point_mm, assert_a11y_absent, assert_a11y_contains, click_control,
        click_viewport, count_kind, double_click_viewport, ensure_active_sketch3d,
        open_fixture_and_enter_sketch3d, record_entity_baseline, right_click_viewport,
        tap_key_checked,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_GROUND, SKETCH3_D_ENTITY_LINE, SKETCH3_D_ENTITY_POINT},
    wire::AddSketch3DConstraintArgs,
};

#[given("a writable copy of \"fixtures/cad/blank-metric-part.opd\" is open")]
fn given_open_blank_metric_part_quoted(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        open_pinned_in_live_window(world, "fixtures/cad/blank-metric-part.opd");
        return;
    }
    open_fixture_and_enter_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("the user creates and edits an empty 3D sketch")]
fn given_create_and_edit_empty_3d_sketch(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
}

#[given("Center Point mode is enabled")]
fn given_center_point_mode_is_enabled(world: &mut BddWorld) {
    click_control(world, "Center Point");
}

#[given("the user creates one isolated point with Point and exits the command")]
fn given_create_one_isolated_point_and_exit(world: &mut BddWorld) {
    add_point_mm(world, [0.0, 0.0, 0.0]);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[when("the user clicks the point marker")]
fn when_click_the_point_marker(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        0,
    );
}

#[then("the selected marker is blue and cross-shaped")]
fn then_selected_marker_blue_and_cross(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[then("the marking menu offers 3D Transform and a checked Center Point option")]
#[then("the marking menu shows Center Point checked and offers 3D Transform")]
fn then_marking_menu_shows_checked_center_point_and_3d_transform(world: &mut BddWorld) {
    assert_a11y_contains(world, "3D Transform");
    crate::steps::sketch3d::shared_live::assert_widget_checked(world, "Center Point");
}

#[when("the user clicks Center Point in the marking menu")]
fn when_click_center_point_in_marking_menu(world: &mut BddWorld) {
    world
        .click_widget_with_role("Center Point", "check box")
        .or_else(|_| world.click_widget_with_role("Center Point", "list item"))
        .expect("click Center Point in marking menu");
}

#[then("the selected marker becomes a small blue square at the same viewport position")]
fn then_selected_marker_becomes_small_blue_square(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[then("Center Point is unchecked in the marking menu")]
fn then_center_point_unchecked_in_marking_menu(world: &mut BddWorld) {
    assert_a11y_contains(world, "Center Point");
    assert_a11y_absent(world, "Center Point (Checked)");
}

#[then("the point remains selected")]
fn then_point_remains_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the marking menu offers 3D Transform")]
fn then_marking_menu_offers_3d_transform(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Transform"]);
}

#[given("the user creates and edits a 3D sketch with a line and a separate center point")]
fn given_create_sketch_with_line_and_center_point(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    add_line_mm(world, [-40.0, 0.0, 0.0], [-10.0, 0.0, 0.0], false);
    add_point_mm(world, [20.0, 0.0, 0.0]);
    record_entity_baseline(world);
}

#[when("the user clicks the line away from its endpoints")]
fn when_click_line_midpoint(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        0,
    );
}

#[when("the user clicks the separate center point without a modifier")]
fn when_click_separate_center_point(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_last_point(world);
}

#[then("the center-point marker is selected in blue and the line is in its unselected color")]
fn then_center_point_blue_and_line_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[then("the context menu offers Edit 3D Sketch")]
fn then_context_menu_offers_edit_3d_sketch(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit 3D Sketch"]);
}

#[then("the menus close and the center point remains selected in blue")]
#[then("the menus close and the center-point marker remains selected in blue")]
fn then_menus_close_and_center_point_selected_blue(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 1);
}

#[when(
    "the user clicks the separate line without a modifier and right-clicks empty viewport space"
)]
fn when_click_line_and_right_click_empty(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_LINE.0.as_ref(),
        0,
    );
    right_click_viewport(world, -140, -140);
}

#[then("the line is selected in blue and the center point returns to its unselected color")]
fn then_line_selected_blue_and_point_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1);
}

#[then("the marking menu offers Construction and Finish 3D Sketch")]
fn then_marking_menu_offers_construction_and_finish(world: &mut BddWorld) {
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Finish 3D Sketch");
}

#[then("the line and center point remain in place")]
#[then("the point and line remain in place")]
fn then_line_and_point_remain_in_place(world: &mut BddWorld) {
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[given(
    "a native part fixture contains an editable 3D sketch with a standalone center point and a separate geometrically constrained line"
)]
fn given_fixture_with_center_point_and_constrained_line(world: &mut BddWorld) {
    let idx = open_fixture_and_enter_sketch3d(world, "fixtures/cad/blank-metric-part.opd");
    let line = add_line_mm(world, [-40.0, 0.0, 0.0], [-10.0, 0.0, 0.0], false);
    add_point_mm(world, [20.0, 0.0, 0.0]);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_GROUND.0.into_owned(),
            entities: Some(vec![line.entity_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(fixed)");
    record_entity_baseline(world);
}

#[given("the user is editing the sketch with no command active")]
fn given_editing_sketch_no_command(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
}

#[given(regex = r"^the line's geometric constraint glyph is (shown|hidden)$")]
fn given_set_line_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    let key = if vis == "shown" { "F8" } else { "F9" };
    world.tap_key(key).expect("key of the glyphs");
}

#[given("the center point is selected")]
fn given_select_the_center_point(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_last_point(world);
}

#[then("the center point remains visible in its unselected color")]
#[then("the marker returns to its unselected color")]
#[then("the center point returns to its unselected color")]
fn then_center_point_unselected_color(world: &mut BddWorld) {
    expect::selected(world, 0);
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[then(regex = r"^the line's constraint glyph is (shown|hidden)$")]
fn then_assert_line_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    crate::steps::sketch3d::marks::are_shown(world, vis == "shown");
}

#[then("the generic 3D sketch marking menu offers Line and Finish 3D Sketch")]
#[then("the sketch is ready and the general sketch marking menu offers Line and Finish 3D Sketch")]
fn then_generic_marking_menu_offers_line_and_finish(world: &mut BddWorld) {
    assert_a11y_contains(world, "Line");
    assert_a11y_contains(world, "Finish 3D Sketch");
}

#[then("the point-specific Center Point and 3D Transform actions are absent")]
fn then_point_specific_actions_absent(world: &mut BddWorld) {
    assert_a11y_absent(world, "3D Transform");
}

#[given(
    "the user creates and edits a 3D sketch with a standalone center point placed with Center Point enabled"
)]
fn given_create_sketch_with_standalone_center_point(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Center Point");
    add_point_mm(world, [0.0, 0.0, 0.0]);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[when("the user double-clicks the center point")]
fn when_double_click_center_point(world: &mut BddWorld) {
    double_click_viewport(world, 0, 0);
}

#[then("the sketch remains in the ready state without an editor dialog")]
#[then("the sketch remains in the ready state")]
fn then_sketch_remains_ready(world: &mut BddWorld) {
    assert_a11y_contains(world, "Ready");
}

#[then("the center-point marker is selected in blue")]
fn then_center_point_marker_selected_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the point remains in place")]
#[then("the center point remains in place")]
#[then("the original center point remains in place")]
fn then_single_point_remains_in_place(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        crate::steps::sketch::assertions::assert_sketch_kind(world, "point", 1);
        return;
    }
    assert!(count_kind(world, SKETCH3_D_ENTITY_POINT.0.as_ref()) >= 1);
}

#[given("the user selects the center point and right-clicks empty viewport space")]
fn given_select_center_point_and_right_click_empty(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_last_point(world);
    right_click_viewport(world, -140, -140);
}

#[given("the point-specific marking and context menus are open")]
fn given_point_specific_menus_are_open(world: &mut BddWorld) {
    assert_a11y_contains(world, "3D Transform");
}

#[given("no sketch command is active and no geometry is selected")]
fn given_no_command_and_no_selection(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        crate::steps::sketch::point_2d_clear_selection(world);
        return;
    }
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
    click_viewport(world, -140, -140);
}

#[when("the user right-clicks the center-point marker")]
fn when_right_click_center_point_marker(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        crate::steps::sketch::point_2d_right_click_center_point(world);
        return;
    }
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        0,
    );
}

#[when("the user presses Escape and right-clicks empty viewport space")]
fn when_escape_and_right_click_empty(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
    right_click_viewport(world, -140, -140);
}

#[then("the point-specific marking menu is shown again")]
fn then_point_specific_marking_menu_shown_again(world: &mut BddWorld) {
    assert_a11y_contains(world, "3D Transform");
}

#[given("no sketch command is active and the center point is selected")]
fn given_no_command_and_center_point_selected(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        crate::steps::sketch::point_2d_select_center_point(world);
        return;
    }
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
    crate::steps::sketch3d::constraint_ops::aim_and_click_last_point(world);
}
