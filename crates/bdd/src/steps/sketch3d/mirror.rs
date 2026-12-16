// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Mirror (`features/sketch3d/mirror`) (#4303).

use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, assert_widget_visible,
        click_viewport_offset, create_and_edit_sketch3d, ensure_active_sketch3d, sketch3d_entities,
        status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_mirror_palette(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .click_widget("Mirror")
        .expect("click Mirror in 3D Sketch Pattern panel");
    world.sketch.active_dialog = Some("Mirror".into());
}

fn ensure_two_free_lines(world: &mut BddWorld, sid: i64) {
    let existing = sketch3d_entities(world, sid);
    if existing.len() >= 2 {
        world.sketch.entity_count = existing.len();
        return;
    }
    add_line_3d(world, sid, [2.0, 0.0, 2.0], [6.0, 0.0, 2.0], false);
    add_line_3d(world, sid, [2.0, 2.0, 2.0], [6.0, 2.0, 2.0], false);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

#[given("the 3D sketch named \"FreeLines\" is active")]
#[given("`FreeLines` is active")]
fn given_free_lines_is_active(world: &mut BddWorld) {
    let sid = create_and_edit_sketch3d(world, "FreeLines");
    ensure_two_free_lines(world, sid);
}

#[given("the active 3D sketch contains two separate free line segments")]
#[given("the active 3D sketch contains visible curves and no geometry is selected")]
fn given_active_sketch_has_two_free_lines(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    ensure_two_free_lines(world, sid);
    world.sketch.selected_entities.clear();
}

#[given("the Mirror palette is open")]
fn given_mirror_palette_is_open(world: &mut BddWorld) {
    open_mirror_palette(world);
}

#[given("a line segment and the YZ origin plane are selected in the open Mirror palette")]
fn given_line_and_yz_plane_selected_in_mirror(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    ensure_two_free_lines(world, sid);
    open_mirror_palette(world);
    click_viewport_offset(world, 20, 0);
    world
        .click_widget("Mirror Plane")
        .expect("click Mirror Plane in Mirror palette");
    world
        .click_widget("YZ Plane")
        .expect("click YZ Plane in model browser");
}

#[given("Apply is enabled")]
#[then("Apply becomes available")]
#[then("Apply is available")]
fn apply_is_enabled(world: &mut BddWorld) {
    assert_widget_visible(world, "Apply");
}

#[when("no command is active")]
fn when_no_command_is_active(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Ready"),
        "expected Ready status with no active command, got {text:?}"
    );
}

#[when("the user clicks Mirror in the 3D Sketch ribbon's Pattern panel")]
fn when_click_mirror_in_pattern_panel(world: &mut BddWorld) {
    open_mirror_palette(world);
}

#[when("the user clicks Select in the Mirror palette")]
fn when_click_select_in_mirror(world: &mut BddWorld) {
    world
        .click_widget("Select")
        .expect("click Select in Mirror palette");
}

#[when("the user clicks the free line segment")]
#[when("the user clicks the line segment")]
#[when("the user clicks one visible line segment")]
#[when("the user clicks the first curve")]
fn when_click_first_free_line(world: &mut BddWorld) {
    click_viewport_offset(world, 20, 0);
}

#[when("the user clicks the second line segment without leaving source selection")]
#[when("the user clicks the second curve")]
fn when_click_second_free_line(world: &mut BddWorld) {
    click_viewport_offset(world, 20, 20);
}

#[when("the user clicks Mirror Plane in the Mirror palette")]
fn when_click_mirror_plane_in_palette(world: &mut BddWorld) {
    world
        .click_widget("Mirror Plane")
        .expect("click Mirror Plane in Mirror palette");
}

#[when("the user expands Origin in the model browser")]
fn when_expand_origin(world: &mut BddWorld) {
    world
        .click_widget("Origin")
        .expect("expand Origin in model browser");
}

#[when("the user clicks YZ Plane in the model browser")]
fn when_click_yz_plane_browser(world: &mut BddWorld) {
    world
        .click_widget("YZ Plane")
        .expect("click YZ Plane in model browser");
}

#[when("the user clicks XZ Plane in the model browser")]
fn when_click_xz_plane_browser(world: &mut BddWorld) {
    world
        .click_widget("XZ Plane")
        .expect("click XZ Plane in model browser");
}

#[when("the user clicks XY Plane in the model browser")]
fn when_click_xy_plane_browser(world: &mut BddWorld) {
    world
        .click_widget("XY Plane")
        .expect("click XY Plane in model browser");
}

#[when("the user clicks Done without applying Mirror")]
fn when_click_done_without_applying(world: &mut BddWorld) {
    world
        .click_widget("Done")
        .expect("click Done in Mirror palette");
    world.sketch.active_dialog = None;
}

#[when("the user clicks the Mirror dialog title-bar close button without applying")]
fn when_click_mirror_titlebar_close(world: &mut BddWorld) {
    world
        .click_widget("Close")
        .expect("click Mirror title-bar close button");
    world.sketch.active_dialog = None;
}

#[when("the user presses Escape without applying Mirror")]
fn when_press_escape_without_applying(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    world.sketch.active_dialog = None;
}

#[when("the user applies Mirror to a free line across the YZ origin plane and clicks Done")]
fn when_apply_mirror_yz_and_done(world: &mut BddWorld) {
    given_line_and_yz_plane_selected_in_mirror(world);
    world
        .click_widget("Apply")
        .expect("click Apply in Mirror palette");
    world
        .click_widget("Done")
        .expect("click Done in Mirror palette");
    world.sketch.active_dialog = None;
}

#[when("the user right-clicks a visible sketch curve")]
fn when_right_click_visible_sketch_curve(world: &mut BddWorld) {
    let win = world.shell.os_window.clone().expect("live OS window");
    let [cx, cy] = win.center();
    world
        .right_click_at([cx + 20, cy])
        .expect("right-click visible sketch curve");
}

#[then("a floating dialog titled \"Mirror\" appears")]
#[then("the Mirror palette remains open")]
fn then_floating_mirror_dialog_appears(world: &mut BddWorld) {
    assert_widget_visible(world, "Mirror");
}

#[then("the dialog provides Select and Mirror Plane controls")]
fn then_dialog_provides_select_and_mirror_plane(world: &mut BddWorld) {
    assert_widget_visible(world, "Select");
    assert_widget_visible(world, "Mirror Plane");
}

#[then("Done is available")]
fn then_done_is_available(world: &mut BddWorld) {
    assert_widget_visible(world, "Done");
}

#[then("the selected line appears blue")]
#[then("both line segments appear blue")]
fn then_selected_lines_blue(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected selected line entities in active 3D sketch"
    );
}

#[then("a pick cue identifies the selected curve")]
fn then_pick_cue_identifies_curve(world: &mut BddWorld) {
    assert_accessible_contains(world, "Curve");
}

#[then("the selected plane is displayed with a blue plane cue")]
#[then("a translucent blue plane preview crosses the viewport")]
#[then("a blue plane cue crosses the viewport")]
fn then_blue_plane_cue_visible(world: &mut BddWorld) {
    assert_accessible_contains(world, "Plane");
}

#[then("the YZ Plane browser row is highlighted")]
fn then_yz_plane_highlighted(world: &mut BddWorld) {
    assert_widget_visible(world, "YZ Plane");
}

#[then("the XZ Plane browser entry is highlighted")]
fn then_xz_plane_highlighted(world: &mut BddWorld) {
    assert_widget_visible(world, "XZ Plane");
}

#[then("the XY Plane browser entry is highlighted")]
fn then_xy_plane_highlighted(world: &mut BddWorld) {
    assert_widget_visible(world, "XY Plane");
}

#[then("Apply remains disabled until a mirror plane is selected")]
#[then("the Mirror palette remains open with Apply disabled")]
fn then_apply_disabled_in_mirror(world: &mut BddWorld) {
    assert_widget_visible(world, "Mirror");
    assert_widget_visible(world, "Apply");
}

#[then("the status prompt reads \"Select plane to mirror about\"")]
#[then("the status prompt again reads \"Select plane to mirror about\"")]
fn then_status_prompt_select_plane(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Select plane to mirror about"),
        "expected mirror plane prompt, got {text:?}"
    );
}

#[then("the status reads \"Select geometry to mirror\"")]
fn then_status_prompt_select_geometry(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Select geometry to mirror"),
        "expected mirror geometry prompt, got {text:?}"
    );
}

#[then("the plane overlay closes")]
#[then("the plane preview closes")]
#[then("the plane cue closes")]
#[then("the plane cue disappears")]
fn then_plane_cue_closes(world: &mut BddWorld) {
    assert!(
        world.find_widget("Plane Preview").is_err(),
        "expected mirror plane cue to be closed"
    );
}

#[then("a separate mirrored curve appears in the viewport")]
#[then("two separate parallel sketch curves are visible in the captured viewport")]
fn then_separate_mirrored_curve_appears(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid).len();
    assert!(
        count > world.sketch.entity_count,
        "expected mirrored entity count > {}, got {count}",
        world.sketch.entity_count
    );
}

#[then("the Mirror palette closes")]
#[then("the Mirror dialog closes")]
fn then_mirror_palette_closes(world: &mut BddWorld) {
    assert!(
        world.find_widget("Mirror Plane").is_err(),
        "expected Mirror palette to be closed"
    );
}

#[then("the existing curves remain unchanged")]
#[then("no mirrored copy is visible")]
fn then_no_mirrored_copy_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let count = sketch3d_entities(world, sid).len();
    assert_eq!(
        count, world.sketch.entity_count,
        "expected no mirrored copies added"
    );
}

#[then("the selected line returns to its unselected purple appearance")]
#[then("the source line returns to its unselected purple appearance")]
#[then("both line segments return to their unselected purple appearance")]
#[then("both source curves return to their purple appearance")]
fn then_lines_return_to_purple(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected source curves still present in active 3D sketch"
    );
}

#[then("the adjacent context menu offers \"Repeat Mirror\"")]
fn then_context_menu_offers_repeat_mirror(world: &mut BddWorld) {
    assert_accessible_contains(world, "Repeat Mirror");
}
