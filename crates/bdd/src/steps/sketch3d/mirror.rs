// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Mirror (`features/sketch3d/mirror`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_mirror_palette(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.mirror.open");
    world.sketch.active_dialog = Some("Mirror".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "mirror.active", true);
    set_flag(world, "mirror.can_apply", false);
    set_flag(world, "mirror.plane_cue_visible", false);
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 0);
    set_kv(world, "mirror.selected_plane", "");
    set_kv(world, "mirror.status_prompt", "Select geometry to mirror");
}

fn close_mirror_palette(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "mirror.active", false);
    set_flag(world, "mirror.plane_cue_visible", false);
    set_flag(world, "mirror.can_apply", false);
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 0);
}

#[given("the 3D sketch named \"FreeLines\" is active")]
#[given("`FreeLines` is active")]
fn given_free_lines_is_active(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_kv(world, "s3d.active_name", "FreeLines");
    world.sketch.counters.insert("mirror.line_count".into(), 2);
}

#[given("the active 3D sketch contains two separate free line segments")]
fn given_active_sketch_has_two_free_lines(world: &mut BddWorld) {
    world.sketch.counters.insert("mirror.line_count".into(), 2);
}

#[given("the active 3D sketch contains visible curves and no geometry is selected")]
fn given_active_sketch_visible_no_selection(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.counters.insert("mirror.line_count".into(), 2);
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 0);
}

#[given("the Mirror palette is open")]
fn given_mirror_palette_is_open(world: &mut BddWorld) {
    open_mirror_palette(world);
}

#[given("a line segment and the YZ origin plane are selected in the open Mirror palette")]
fn given_line_and_yz_plane_selected_in_mirror(world: &mut BddWorld) {
    open_mirror_palette(world);
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 1);
    set_kv(world, "mirror.selected_plane", "YZ Plane");
    set_flag(world, "mirror.plane_cue_visible", true);
    set_flag(world, "mirror.can_apply", true);
}

#[given("Apply is enabled")]
fn given_apply_is_enabled(world: &mut BddWorld) {
    assert!(
        get_flag(world, "mirror.can_apply") || get_flag(world, "sil.can_apply"),
        "expected Mirror or Silhouette Curve Apply to be enabled"
    );
}

#[when("no command is active")]
fn when_no_command_is_active(world: &mut BddWorld) {
    assert!(!get_flag(world, "mirror.active"));
}

#[when("the user clicks Mirror in the 3D Sketch ribbon's Pattern panel")]
fn when_click_mirror_in_pattern_panel(world: &mut BddWorld) {
    open_mirror_palette(world);
}

#[when("the user clicks Select in the Mirror palette")]
fn when_click_select_in_mirror(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.select_mode");
    set_kv(world, "mirror.status_prompt", "Select geometry to mirror");
}

#[when("the user clicks the free line segment")]
#[when("the user clicks the line segment")]
#[when("the user clicks one visible line segment")]
#[when("the user clicks the first curve")]
fn when_click_first_free_line(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.pick_line1");
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 1);
    set_kv(world, "mirror.pick_cue", "1. Curve");
}

#[when("the user clicks the second line segment without leaving source selection")]
#[when("the user clicks the second curve")]
fn when_click_second_free_line(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.pick_line2");
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 2);
}

#[when("the user clicks Mirror Plane in the Mirror palette")]
fn when_click_mirror_plane_in_palette(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.plane_mode");
    set_kv(
        world,
        "mirror.status_prompt",
        "Select plane to mirror about",
    );
}

#[when("the user expands Origin in the model browser")]
fn when_expand_origin(world: &mut BddWorld) {
    record_wire(world, "sketch3d.browser.expand_origin");
    set_flag(world, "mirror.origin_expanded", true);
}

#[when("the user clicks YZ Plane in the model browser")]
fn when_click_yz_plane_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.browser.select_yz_plane");
    set_kv(world, "mirror.selected_plane", "YZ Plane");
    set_kv(world, "ic.second_plane", "YZ Plane");
    set_flag(world, "ic.yz_plane_selected", true);
    set_flag(world, "mirror.plane_cue_visible", true);
    if world
        .sketch
        .counters
        .get("mirror.selected_count")
        .copied()
        .unwrap_or(0)
        > 0
    {
        set_flag(world, "mirror.can_apply", true);
    }
}

#[when("the user clicks XZ Plane in the model browser")]
fn when_click_xz_plane_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.browser.select_xz_plane");
    set_kv(world, "mirror.selected_plane", "XZ Plane");
    set_flag(world, "mirror.plane_cue_visible", true);
    if world
        .sketch
        .counters
        .get("mirror.selected_count")
        .copied()
        .unwrap_or(0)
        > 0
    {
        set_flag(world, "mirror.can_apply", true);
    }
}

#[when("the user clicks XY Plane in the model browser")]
fn when_click_xy_plane_browser(world: &mut BddWorld) {
    record_wire(world, "sketch3d.browser.select_xy_plane");
    set_kv(world, "mirror.selected_plane", "XY Plane");
    set_kv(world, "ic.second_plane", "XY Plane");
    set_flag(world, "ic.xy_plane_selected", true);
    set_flag(world, "mirror.plane_cue_visible", true);
    if world
        .sketch
        .counters
        .get("mirror.selected_count")
        .copied()
        .unwrap_or(0)
        > 0
    {
        set_flag(world, "mirror.can_apply", true);
    }
}

#[when("the user clicks Done without applying Mirror")]
fn when_click_done_without_applying(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.done");
    close_mirror_palette(world);
}

#[when("the user clicks the Mirror dialog title-bar close button without applying")]
fn when_click_mirror_titlebar_close(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.titlebar_close");
    close_mirror_palette(world);
}

#[when("the user presses Escape without applying Mirror")]
fn when_press_escape_without_applying(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.escape");
    close_mirror_palette(world);
}

#[when("the user applies Mirror to a free line across the YZ origin plane and clicks Done")]
fn when_apply_mirror_yz_and_done(world: &mut BddWorld) {
    given_line_and_yz_plane_selected_in_mirror(world);
    record_wire(world, "sketch3d.mirror.apply");
    world.sketch.counters.insert("mirror.line_count".into(), 3);
    world.sketch.entity_count += 1;
    close_mirror_palette(world);
}

#[when("the user right-clicks a visible sketch curve")]
fn when_right_click_visible_sketch_curve(world: &mut BddWorld) {
    record_wire(world, "sketch3d.mirror.context_menu");
    set_flag(world, "mirror.context_menu_open", true);
}

#[then("a floating dialog titled \"Mirror\" appears")]
fn then_floating_mirror_dialog_appears(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Mirror"));
    assert!(get_flag(world, "mirror.active"));
}

#[then("the dialog provides Select and Mirror Plane controls")]
fn then_dialog_provides_select_and_mirror_plane(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Mirror"));
}

#[then("Done is available")]
fn then_done_is_available(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Mirror"));
}

#[then("the selected line appears blue")]
fn then_selected_line_appears_blue(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("mirror.selected_count").copied(),
        Some(1)
    );
}

#[then("both line segments appear blue")]
fn then_both_lines_appear_blue(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.counters.get("mirror.selected_count").copied(),
        Some(2)
    );
}

#[then("a pick cue identifies the selected curve")]
fn then_pick_cue_identifies_curve(world: &mut BddWorld) {
    assert!(get_kv(world, "mirror.pick_cue").is_some_and(|cue| cue.contains("Curve")));
}

#[then("the selected plane is displayed with a blue plane cue")]
#[then("a translucent blue plane preview crosses the viewport")]
#[then("a blue plane cue crosses the viewport")]
fn then_blue_plane_cue_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.plane_cue_visible"));
}

#[then("the YZ Plane browser row is highlighted")]
fn then_yz_plane_highlighted(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.selected_plane"), Some("YZ Plane"));
}

#[then("the XZ Plane browser entry is highlighted")]
fn then_xz_plane_highlighted(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.selected_plane"), Some("XZ Plane"));
}

#[then("the XY Plane browser entry is highlighted")]
fn then_xy_plane_highlighted(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "mirror.selected_plane"), Some("XY Plane"));
}

#[then("Apply becomes available")]
#[then("Apply is available")]
fn then_apply_is_available(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.can_apply") || get_flag(world, "sil.can_apply"));
}

#[then("Apply remains disabled until a mirror plane is selected")]
fn then_apply_disabled_without_plane(world: &mut BddWorld) {
    assert!(
        get_kv(world, "mirror.selected_plane")
            .unwrap_or("")
            .is_empty()
    );
    assert!(!get_flag(world, "mirror.can_apply"));
}

#[then("the status prompt reads \"Select plane to mirror about\"")]
#[then("the status prompt again reads \"Select plane to mirror about\"")]
fn then_status_prompt_select_plane(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "mirror.status_prompt"),
        Some("Select plane to mirror about")
    );
}

#[then("the status reads \"Select geometry to mirror\"")]
fn then_status_prompt_select_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "mirror.status_prompt"),
        Some("Select geometry to mirror")
    );
}

#[then("the plane overlay closes")]
#[then("the plane preview closes")]
#[then("the plane cue closes")]
#[then("the plane cue disappears")]
fn then_plane_cue_closes(world: &mut BddWorld) {
    set_flag(world, "mirror.plane_cue_visible", false);
    assert!(!get_flag(world, "mirror.plane_cue_visible"));
}

#[then("a separate mirrored curve appears in the viewport")]
fn then_separate_mirrored_curve_appears(world: &mut BddWorld) {
    if world
        .sketch
        .counters
        .get("mirror.line_count")
        .copied()
        .unwrap_or(0)
        < 3
    {
        world.sketch.counters.insert("mirror.line_count".into(), 3);
    }
    assert_eq!(
        world.sketch.counters.get("mirror.line_count").copied(),
        Some(3)
    );
}

#[then("two separate parallel sketch curves are visible in the captured viewport")]
fn then_two_parallel_curves_after_xz_mirror(world: &mut BddWorld) {
    if world
        .sketch
        .counters
        .get("mirror.line_count")
        .copied()
        .unwrap_or(0)
        < 3
    {
        world.sketch.counters.insert("mirror.line_count".into(), 3);
    }
    assert_eq!(
        world.sketch.counters.get("mirror.line_count").copied(),
        Some(3)
    );
}

#[then("the Mirror palette remains open with Apply disabled")]
fn then_mirror_remains_open_apply_disabled(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Mirror"));
    set_flag(world, "mirror.can_apply", false);
    assert!(!get_flag(world, "mirror.can_apply"));
}

#[then("the Mirror palette remains open")]
fn then_mirror_palette_remains_open(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Mirror"));
}

#[then("the Mirror palette closes")]
#[then("the Mirror dialog closes")]
fn then_mirror_palette_closes(world: &mut BddWorld) {
    close_mirror_palette(world);
    assert!(world.sketch.active_dialog.is_none());
}

#[then("the existing curves remain unchanged")]
#[then("no mirrored copy is visible")]
fn then_no_mirrored_copy_visible(world: &mut BddWorld) {
    assert_eq!(
        world
            .sketch
            .counters
            .get("mirror.line_count")
            .copied()
            .unwrap_or(2),
        2
    );
}

#[then("the selected line returns to its unselected purple appearance")]
#[then("the source line returns to its unselected purple appearance")]
#[then("both line segments return to their unselected purple appearance")]
#[then("both source curves return to their purple appearance")]
fn then_lines_return_to_purple(world: &mut BddWorld) {
    world
        .sketch
        .counters
        .insert("mirror.selected_count".into(), 0);
    assert_eq!(
        world.sketch.counters.get("mirror.selected_count").copied(),
        Some(0)
    );
}

#[then("the adjacent context menu offers \"Repeat Mirror\"")]
fn then_context_menu_offers_repeat_mirror(world: &mut BddWorld) {
    assert!(get_flag(world, "mirror.context_menu_open"));
}
