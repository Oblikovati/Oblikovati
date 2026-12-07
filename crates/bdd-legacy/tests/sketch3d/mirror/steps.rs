// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Mirror (`sketch3d/mirror`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiOriginPlaneKind;

#[given("the 3D sketch named \"FreeLines\" is active")]
#[given("`FreeLines` is active")]
fn free_lines_is_active(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).name(), Some("FreeLines"));
}

#[given("the active 3D sketch contains two separate free line segments")]
fn active_sketch_has_two_free_lines(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[given("the active 3D sketch contains visible curves and no geometry is selected")]
fn active_sketch_visible_no_selection(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible());
    assert!(sketch.lines().len() >= 2);
    let st = spatial_state(world);
    assert!(st.selected_line.is_none());
    assert_eq!(st.mirror.selected_source_count, 0);
}

#[given("the Mirror palette is open")]
fn mirror_palette_is_open(world: &mut ApplicationWorld) {
    click_mirror_ribbon_button(world);
    assert_mirror_open(world);
}

#[given("a line segment and the YZ origin plane are selected in the open Mirror palette")]
fn line_and_yz_plane_selected_in_mirror(world: &mut ApplicationWorld) {
    click_mirror_ribbon_button(world);
    assert_mirror_open(world);
    click_mirror_palette_button(world, "Select");
    let px = project_model_pixel(world, LINE_ONE_MID);
    click_pixel(world, px);
    click_mirror_palette_button(world, "Mirror Plane");
    expand_origin_in_browser(world);
    click_origin_plane_in_browser(world, "YZ Plane");
    assert_plane_selected(world, GuiOriginPlaneKind::Yz);
    assert!(spatial_state(world).mirror.can_apply);
}

#[given("Apply is enabled")]
fn given_apply_is_enabled(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.mirror.can_apply || st.silhouette.can_apply,
        "expected Mirror or Silhouette Curve Apply to be enabled"
    );
}

#[when("no command is active")]
fn when_no_command_is_active(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.mirror.active, "expected no active Mirror command");
    assert!(!st.active, "expected no active Line command");
}

#[when("the user clicks Mirror in the 3D Sketch ribbon's Pattern panel")]
fn click_mirror_in_pattern_panel(world: &mut ApplicationWorld) {
    click_mirror_ribbon_button(world);
}

#[when("the user clicks Select in the Mirror palette")]
fn click_select_in_mirror(world: &mut ApplicationWorld) {
    click_mirror_palette_button(world, "Select");
}

#[when("the user clicks the free line segment")]
#[when("the user clicks the line segment")]
#[when("the user clicks one visible line segment")]
#[when("the user clicks the first curve")]
fn click_first_free_line(world: &mut ApplicationWorld) {
    let mid = active_spatial_sketch(world)
        .lines()
        .first()
        .and_then(|line| {
            let sketch = active_spatial_sketch(world);
            let (a, b) = sketch.line_endpoints(line)?;
            Some([
                (a[0] + b[0]) * 0.5,
                (a[1] + b[1]) * 0.5,
                (a[2] + b[2]) * 0.5,
            ])
        })
        .unwrap_or(LINE_ONE_MID);
    let px = project_model_pixel(world, mid);
    click_pixel(world, px);
}

#[when("the user clicks the second line segment without leaving source selection")]
#[when("the user clicks the second curve")]
fn click_second_free_line(world: &mut ApplicationWorld) {
    let px = project_model_pixel(world, LINE_TWO_MID);
    click_pixel(world, px);
}

#[when("the user clicks Mirror Plane in the Mirror palette")]
fn click_mirror_plane_in_palette(world: &mut ApplicationWorld) {
    click_mirror_palette_button(world, "Mirror Plane");
}

#[when("the user expands Origin in the model browser")]
fn expand_origin(world: &mut ApplicationWorld) {
    expand_origin_in_browser(world);
}

#[when("the user clicks YZ Plane in the model browser")]
fn click_yz_plane_browser(world: &mut ApplicationWorld) {
    click_origin_plane_in_browser(world, "YZ Plane");
}

#[when("the user clicks XZ Plane in the model browser")]
fn click_xz_plane_browser(world: &mut ApplicationWorld) {
    click_origin_plane_in_browser(world, "XZ Plane");
}

#[when("the user clicks XY Plane in the model browser")]
fn click_xy_plane_browser(world: &mut ApplicationWorld) {
    click_origin_plane_in_browser(world, "XY Plane");
}

#[when("the user clicks Done without applying Mirror")]
fn click_done_without_applying(world: &mut ApplicationWorld) {
    click_mirror_palette_button(world, "Done");
}

#[when("the user clicks the Mirror dialog title-bar close button without applying")]
fn click_mirror_titlebar_close(world: &mut ApplicationWorld) {
    let (pos, size) =
        diagnostics::window_geometry("Mirror").expect("expected Mirror dialog window");
    let close_x = pos[0] + size[0] - 12.0;
    let close_y = pos[1] + 10.0;
    click_pixel(world, diagnostics::pointer_pixels([close_x, close_y]));
    world.pump(Vec::new());
}

#[when("the user presses Escape without applying Mirror")]
fn press_escape_without_applying(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[when("the user applies Mirror to a free line across the YZ origin plane and clicks Done")]
fn apply_mirror_yz_and_done(world: &mut ApplicationWorld) {
    line_and_yz_plane_selected_in_mirror(world);
    click_mirror_palette_button(world, "Apply");
    assert_eq!(active_spatial_sketch(world).lines().len(), 3);
    click_mirror_palette_button(world, "Done");
    assert_mirror_closed(world);
}

#[when("the user right-clicks a visible sketch curve")]
fn right_click_visible_sketch_curve(world: &mut ApplicationWorld) {
    let px = project_model_pixel(world, LINE_ONE_MID);
    right_click_pixel(world, px);
}

#[then("a floating dialog titled \"Mirror\" appears")]
fn floating_mirror_dialog_appears(world: &mut ApplicationWorld) {
    assert_mirror_open(world);
}

#[then("the dialog provides Select and Mirror Plane controls")]
fn dialog_provides_select_and_mirror_plane(world: &mut ApplicationWorld) {
    let text = world.window_text("Mirror");
    assert!(
        text.contains("Select") && text.contains("MirrorPlane"),
        "expected Select and Mirror Plane controls in Mirror dialog, saw {text:?}"
    );
}

#[then("Done is available")]
fn done_is_available(world: &mut ApplicationWorld) {
    let run = world.run_in_window("Mirror", "Done");
    assert_eq!(run.alpha, u8::MAX, "expected Done button enabled");
}

#[then("the selected line appears blue")]
fn selected_line_appears_blue(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).mirror.selected_source_count, 1);
    assert!(
        blue_spatial_line_count(world) >= 1,
        "expected at least one blue selected line"
    );
}

#[then("both line segments appear blue")]
fn both_lines_appear_blue(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).mirror.selected_source_count, 2);
    assert!(
        blue_spatial_line_count(world) >= 2,
        "expected two blue selected lines"
    );
}

#[then("a pick cue identifies the selected curve")]
fn pick_cue_identifies_curve(world: &mut ApplicationWorld) {
    let cue = spatial_state(world)
        .pick_cue
        .expect("expected a pick cue for the selected curve");
    assert!(
        cue.contains("Curve"),
        "expected curve pick cue, got {cue:?}"
    );
}

#[then("the selected plane is displayed with a blue plane cue")]
#[then("a translucent blue plane preview crosses the viewport")]
#[then("a blue plane cue crosses the viewport")]
fn blue_plane_cue_visible(world: &mut ApplicationWorld) {
    assert!(
        has_blue_mirror_plane_cue(world),
        "expected translucent blue mirror plane cue in viewport"
    );
}

#[then("the YZ Plane browser row is highlighted")]
fn yz_plane_highlighted(world: &mut ApplicationWorld) {
    assert_plane_selected(world, GuiOriginPlaneKind::Yz);
    world.expect_text("YZ Plane");
}

#[then("the XZ Plane browser entry is highlighted")]
fn xz_plane_highlighted(world: &mut ApplicationWorld) {
    assert_plane_selected(world, GuiOriginPlaneKind::Xz);
    world.expect_text("XZ Plane");
}

#[then("the XY Plane browser entry is highlighted")]
fn xy_plane_highlighted(world: &mut ApplicationWorld) {
    assert_plane_selected(world, GuiOriginPlaneKind::Xy);
    world.expect_text("XY Plane");
}

#[then("Apply becomes available")]
#[then("Apply is available")]
fn apply_is_available(world: &mut ApplicationWorld) {
    if let Some(mirror) = world.state().sketch_mirror {
        assert!(
            mirror.apply_enabled,
            "expected Sketch Mirror Apply to be enabled"
        );
        return;
    }
    assert!(
        spatial_state(world).mirror.can_apply,
        "expected Mirror Apply to be enabled"
    );
}

#[then("Apply remains disabled until a mirror plane is selected")]
fn apply_disabled_without_plane(world: &mut ApplicationWorld) {
    let m = spatial_state(world).mirror;
    assert!(m.selected_plane.is_none());
    assert!(!m.can_apply);
}

#[then("the status prompt reads \"Select plane to mirror about\"")]
#[then("the status prompt again reads \"Select plane to mirror about\"")]
fn status_prompt_select_plane(world: &mut ApplicationWorld) {
    let text = world.window_text("##status-bar");
    assert!(
        text.contains("Selectplanetomirrorabout"),
        "expected plane status prompt, saw {text:?}"
    );
}

#[then("the status reads \"Select geometry to mirror\"")]
fn status_prompt_select_geometry(world: &mut ApplicationWorld) {
    let text = world.window_text("##status-bar");
    assert!(
        text.contains("Selectgeometrytomirror"),
        "expected geometry status prompt, saw {text:?}"
    );
}

#[then("the plane overlay closes")]
#[then("the plane preview closes")]
#[then("the plane cue closes")]
#[then("the plane cue disappears")]
fn plane_cue_closes(world: &mut ApplicationWorld) {
    assert!(
        !has_blue_mirror_plane_cue(world),
        "expected mirror plane cue to disappear"
    );
}

#[then("a separate mirrored curve appears in the viewport")]
fn separate_mirrored_curve_appears(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 3, "expected 3 lines after YZ mirror");
    assert!(
        purple_spatial_line_count(world) >= 3,
        "expected mirrored curve rendered in viewport"
    );
}

#[then("two separate parallel sketch curves are visible in the captured viewport")]
fn two_parallel_curves_after_xz_mirror(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), 3, "expected 3 lines after XZ mirror");
    let has_mirrored_parallel = sketch.lines().iter().any(|line| {
        let Some((a, b)) = sketch.line_endpoints(line) else {
            return false;
        };
        (a[1] - 2.0).abs() < 1e-4 && (b[1] - 2.0).abs() < 1e-4
    });
    assert!(
        has_mirrored_parallel,
        "expected mirrored parallel line at y = +2 cm after XZ mirror"
    );
}

#[then("the Mirror palette remains open with Apply disabled")]
fn mirror_remains_open_apply_disabled(world: &mut ApplicationWorld) {
    assert_mirror_open(world);
    assert!(!spatial_state(world).mirror.can_apply);
}

#[then("the Mirror palette remains open")]
fn mirror_palette_remains_open(world: &mut ApplicationWorld) {
    assert_mirror_open(world);
}

#[then("the Mirror palette closes")]
#[then("the Mirror dialog closes")]
fn mirror_palette_closes(world: &mut ApplicationWorld) {
    assert_mirror_closed(world);
}

#[then("the existing curves remain unchanged")]
#[then("no mirrored copy is visible")]
fn no_mirrored_copy_visible(world: &mut ApplicationWorld) {
    assert_eq!(
        active_spatial_sketch(world).lines().len(),
        2,
        "expected original two lines with no mirrored copy"
    );
}

#[then("the selected line returns to its unselected purple appearance")]
#[then("the source line returns to its unselected purple appearance")]
#[then("both line segments return to their unselected purple appearance")]
#[then("both source curves return to their purple appearance")]
fn lines_return_to_purple(world: &mut ApplicationWorld) {
    assert_eq!(
        blue_spatial_line_count(world),
        0,
        "expected no lines highlighted blue"
    );
    assert!(
        purple_spatial_line_count(world) >= 2,
        "expected lines rendered in purple"
    );
}

#[then("the adjacent context menu offers \"Repeat Mirror\"")]
fn context_menu_offers_repeat_mirror(world: &mut ApplicationWorld) {
    assert!(
        world.shows("Repeat Mirror"),
        "expected 'Repeat Mirror' in context menu, saw {:?}",
        world.frame.runs
    );
}
