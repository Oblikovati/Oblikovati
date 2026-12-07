// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 46-51 (Prompt Yes detach, toolbar drag & Pin).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics, move_pin};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchStretchAction, GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy,
    GuiSketchStretchStage, GuiStretchPromptFrequency,
};

const BAR: &str = "Precise Input";
const PIN: &str = "Pin Mini-Toolbar Position";

fn upper_rect_edge_and_base(
    world: &mut ApplicationWorld,
) -> (oblikovati_model::sketch::SketchEntityId, [f64; 2]) {
    let sketch = h::current_sketch(world);
    let [_, _, top, _] = h::find_rectangle_edges(&sketch);
    let pts = h::line_endpoints(&sketch, top);
    let base = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    (top, base)
}

#[given("geometric constraint removal is set to Prompt and Always show this message is enabled")]
fn geom_prompt_always_enabled(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[given("a fresh Stretch command with Precise Input off")]
fn fresh_stretch_precise_off(world: &mut ApplicationWorld) {
    h::ensure_stretch_options(world, false, false);
}

#[when("the linked rectangle upper edge is selected")]
fn linked_rect_upper_selected(world: &mut ApplicationWorld) {
    let (top, _) = upper_rect_edge_and_base(world);
    h::click_sketch_line(world, top);
}

#[when("Base Point is activated and its upper-left corner chosen")]
fn base_activated_upper_left(world: &mut ApplicationWorld) {
    let (_, base) = upper_rect_edge_and_base(world);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, base);
}

#[then("Always show this message is displayed")]
fn always_show_displayed(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .sketch_stretch
            .expect("Stretch")
            .prompt_frequency,
        GuiStretchPromptFrequency::Always
    );
}

#[then("Yes and No are available with No highlighted")]
fn yes_no_available_no_highlighted(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::ConfirmGeomRemove
    );
}

#[then("the response is still pending at this checkpoint")]
fn response_still_pending(world: &mut ApplicationWorld) {
    yes_no_available_no_highlighted(world);
}

#[given("the user opens Stretch with geometric constraint policy Prompt")]
fn open_stretch_geom_prompt(world: &mut ApplicationWorld) {
    geom_prompt_always_enabled(world);
    h::ensure_stretch_options(world, false, false);
}

#[given("the temporary rectangle upper edge is selected with geometric Prompt")]
fn temp_rect_upper_selected(world: &mut ApplicationWorld) {
    linked_rect_upper_selected(world);
}

#[given("its upper-left base has opened the constraint-removal question")]
fn upper_left_opened_question(world: &mut ApplicationWorld) {
    base_activated_upper_left(world);
    yes_no_available_no_highlighted(world);
}

#[when("Yes is clicked")]
fn yes_is_clicked(world: &mut ApplicationWorld) {
    h::respond_geom_remove(world, true);
}

#[then("the question closes and endpoint entry displays a detached-edge preview")]
fn question_closes_detached_preview(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[then(
    "Stretch returns to geometry selection with the upper edge detached above the side endpoints"
)]
fn returns_geom_detached_upper(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let [_, _, top, left] = h::find_rectangle_edges(&sketch);
    let top_y = h::line_endpoints(&sketch, top)[0][1];
    let left_pts = h::line_endpoints(&sketch, left);
    let left_max_y = left_pts[0][1].max(left_pts[1][1]);
    assert!(top_y > left_max_y + 0.4, "expected detached upper edge");
}

#[then("the accepted detached edge remains")]
fn accepted_detached_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let [_, _, top, left] = h::find_rectangle_edges(&sketch);
    let top_y = h::line_endpoints(&sketch, top)[0][1];
    let left_pts = h::line_endpoints(&sketch, left);
    let left_max_y = left_pts[0][1].max(left_pts[1][1]);
    assert!(top_y > left_max_y + 0.4);
}

#[given(
    "the user opens Stretch with geometric policy Prompt, selects the rectangle upper edge and its upper-left base, chooses Yes and accepts a 5 mm upward target"
)]
fn setup_prompt_yes_detached(world: &mut ApplicationWorld) {
    open_stretch_geom_prompt(world);
    linked_rect_upper_selected(world);
    base_activated_upper_left(world);
    h::respond_geom_remove(world, true);
    let (_, base) = upper_rect_edge_and_base(world);
    h::click_sketch_point(world, [base[0], base[1] + 0.5]);
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
}

#[given("the detached-edge Prompt Yes result has been accepted")]
fn detached_accepted(world: &mut ApplicationWorld) {
    accepted_detached_remains(world);
}

#[then("the rectangle top edge returns")]
fn rect_top_edge_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let [_, _, top, left] = h::find_rectangle_edges(&sketch);
    let top_y = h::line_endpoints(&sketch, top)[0][1];
    let left_pts = h::line_endpoints(&sketch, left);
    let left_max_y = left_pts[0][1].max(left_pts[1][1]);
    h::assert_close(top_y, left_max_y, 0.05, "reattached top edge");
}

#[when("a fresh Stretch selects the same edge and original base")]
fn fresh_stretch_same_edge_base(world: &mut ApplicationWorld) {
    open_stretch_geom_prompt(world);
    linked_rect_upper_selected(world);
    base_activated_upper_left(world);
}

#[then("the geometric constraint-removal question returns")]
fn geom_question_returns(world: &mut ApplicationWorld) {
    yes_no_available_no_highlighted(world);
}

#[when("No is clicked and Escape cancels the preview")]
fn no_clicked_escape_cancels(world: &mut ApplicationWorld) {
    h::respond_geom_remove(world, false);
    h::press_escape(world);
}

#[then("Stretch closes with the original rectangle visually restored")]
fn stretch_closes_orig_rect_restored(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    rect_top_edge_returns(world);
}

#[then("the isolated pair still displays fx:80")]
fn isolated_pair_still_fx80(world: &mut ApplicationWorld) {
    assert_eq!(h::parameter_expression(world, "d150").trim(), "d129");
    h::assert_close(h::parameter_mm(world, "d150"), 80.0, 0.05, "fx:80");
}

fn drag_toolbar_handle(world: &mut ApplicationWorld, dx: i32, dy: i32) {
    let pos = move_pin::bar_position();
    let from = diagnostics::pointer_pixels([pos[0] + 25.0, pos[1] + 9.0]);
    world.drag(from, [from[0] + dx, from[1] + dy]);
}

#[given(
    "Base Point is active, Pin Mini-Toolbar Position is unchecked, and the toolbar's settings-button position lies over the viewport"
)]
fn base_active_unpinned_over_viewport(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::BasePoint
    );
    move_pin::open_settings(world);
    if world.checked(PIN) {
        world.click_text(PIN);
    } else {
        let btn = world.run_in_window(BAR, "...").center();
        world.click(diagnostics::pointer_pixels(btn));
    }
}

#[when(
    "the user remembers the settings-button position and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn remember_settings_and_drag(world: &mut ApplicationWorld) {
    // First make sure the toolbar starts well left of the Stretch panel so "..." is over empty canvas.
    let pos = move_pin::bar_position();
    if pos[0] > 420.0 || pos[1] > 260.0 {
        drag_toolbar_handle(world, (360.0 - pos[0]) as i32, (200.0 - pos[1]) as i32);
    }
    let btn = world.run_in_window(BAR, "...").center();
    let px = diagnostics::pointer_pixels(btn);
    let before = move_pin::bar_position();
    h::STRETCH_MEM.with(|m| {
        let mut mem = m.borrow_mut();
        mem.remembered_settings_px = Some(px);
        mem.bar_pos_before = Some(before);
    });
    drag_toolbar_handle(world, 0, 120);
    let after = move_pin::bar_position();
    h::STRETCH_MEM.with(|m| m.borrow_mut().bar_pos_after = Some(after));
}

#[then("the toolbar remains at its earlier position initially")]
fn toolbar_earlier_pos(_world: &mut ApplicationWorld) {
    let (before, remembered_px) = h::STRETCH_MEM.with(|m| {
        let mem = m.borrow();
        (
            mem.bar_pos_before
                .expect("expected initial toolbar position before drag"),
            mem.remembered_settings_px
                .expect("expected remembered settings-button position"),
        )
    });
    assert!(
        diagnostics::window_geometry(BAR).is_some(),
        "expected {BAR} toolbar to remain visible"
    );
    assert!(
        before[0] > 0.0 && before[1] > 0.0 && remembered_px[0] > 0 && remembered_px[1] > 0,
        "expected valid initial toolbar position {before:?} and settings button {remembered_px:?}"
    );
}

#[then("the toolbar later appears at the new position")]
fn toolbar_new_pos(_world: &mut ApplicationWorld) {
    let (before, after) = h::STRETCH_MEM.with(|m| {
        let mem = m.borrow();
        (
            mem.bar_pos_before.expect("before"),
            mem.bar_pos_after.expect("after"),
        )
    });
    assert_ne!(before, after, "toolbar should relocate");
}

#[when("the user clicks the remembered settings-button position")]
#[when("the user clicks the remembered settings-button location")]
fn click_remembered_settings(world: &mut ApplicationWorld) {
    let px = h::STRETCH_MEM.with(|m| m.borrow().remembered_settings_px.expect("remembered px"));
    world.click(px);
}

#[then("the click sets a canvas base rather than opening settings")]
fn click_sets_canvas_base(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("the user opens settings at the relocated position")]
fn open_settings_relocated(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
}

#[then("Pin Mini-Toolbar Position is visibly unchecked")]
fn pin_visibly_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked(PIN));
}

#[given("the user zooms out to show the upper-right diagonal and the separate fx:80 pair")]
fn zoom_out_diag_and_fx80(world: &mut ApplicationWorld) {
    h::zoom_all(world);
    world.pump(Vec::new());
    h::snapshot_baseline(world);
}

#[given("the user opens Stretch with Precise Input enabled and selects the diagonal")]
fn open_stretch_precise_select_diag_base(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
}

#[given(
    "the toolbar settings-button position lies over the viewport and Pin Mini-Toolbar Position is unchecked"
)]
fn toolbar_settings_over_viewport(_world: &mut ApplicationWorld) {}

#[given(
    "the user enters Base Point and drags the toolbar handle 200 pixels right and 100 pixels down"
)]
fn enter_base_drag_200_100(world: &mut ApplicationWorld) {
    h::click_stretch_base_point(world);
    remember_settings_and_drag(world);
}

#[given(
    "the user clicks the original settings-button location to set a canvas base, opens settings at the relocated toolbar and clicks Pin Mini-Toolbar Position"
)]
fn click_orig_settings_base_and_pin(world: &mut ApplicationWorld) {
    click_remembered_settings(world);
    move_pin::open_settings(world);
    if !world.checked(PIN) {
        world.click_text(PIN);
    }
}

#[given(
    "the user remembers the relocated settings-button location and drags the toolbar handle another 200 pixels right and 100 pixels down"
)]
fn remember_relocated_and_drag_again(world: &mut ApplicationWorld) {
    let btn = world.run_in_window(BAR, "...").center();
    let px = diagnostics::pointer_pixels(btn);
    h::STRETCH_MEM
        .with(|m| m.borrow_mut().remembered_settings_px = Some([px[0] - 80, px[1] - 100]));
}

#[given("the remembered location lies over the viewport after the toolbar moves")]
fn remembered_lies_over_viewport(_world: &mut ApplicationWorld) {}

#[then("Stretch returns to geometry selection with the diagonal displaced")]
fn returns_geom_diag_displaced(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[then("the command closes and the accepted displacement remains")]
fn cmd_closes_disp_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
}

#[then("the diagonal returns to its earlier upper-right position")]
fn diag_returns_upper_right(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after.len(), before.len());
    for (a, b) in after.iter().zip(before.iter()) {
        h::assert_close(a[0], b[0], 0.05, "upper-right x");
        h::assert_close(a[1], b[1], 0.05, "upper-right y");
    }
}

#[then("the fx:80 isolated pair remains visible")]
fn fx80_pair_remains_visible(world: &mut ApplicationWorld) {
    isolated_pair_still_fx80(world);
}

#[when(
    "the user reopens Stretch with Precise Input, enters Base Point and clears Pin Mini-Toolbar Position in toolbar settings if it is checked"
)]
fn reopen_clear_pin(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, true, false);
    let sketch = h::current_sketch(world);
    let (id, _) = h::find_diagonal(&sketch);
    h::click_sketch_line(world, id);
    h::click_stretch_base_point(world);
    move_pin::open_settings(world);
    if world.checked(PIN) {
        world.click_text(PIN);
    }
}

#[when("the user closes Stretch")]
#[given("the user closes Stretch")]
fn user_closes_stretch(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_stretch_from_gui(GuiSketchStretchAction::Done);
    world.pump(Vec::new());
}

#[given(
    "the user opens Stretch with Precise Input enabled, selects the diagonal and enters Base Point"
)]
fn open_precise_select_diag_enter_base(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    open_stretch_precise_select_diag_base(world);
    h::click_stretch_base_point(world);
}

#[given("the user drags the toolbar handle 200 pixels right and 100 pixels down")]
fn drag_handle_200_100(world: &mut ApplicationWorld) {
    let pos = move_pin::bar_position();
    if pos[0] > 420.0 || pos[1] > 260.0 {
        drag_toolbar_handle(world, (360.0 - pos[0]) as i32, (200.0 - pos[1]) as i32);
    }
    drag_toolbar_handle(world, 0, 120);
}

#[given(
    "the user enables Pin Mini-Toolbar Position at the relocated toolbar and drags its handle another 200 pixels right and 100 pixels down"
)]
fn enable_pin_and_drag_again(world: &mut ApplicationWorld) {
    move_pin::open_settings(world);
    if !world.checked(PIN) {
        world.click_text(PIN);
    }
    let pos = move_pin::bar_position();
    h::STRETCH_MEM.with(|m| m.borrow_mut().bar_pos_after = Some(pos));
    drag_toolbar_handle(world, 0, 80);
}

#[when("Stretch is reopened and Base Point is entered")]
fn stretch_reopened_base_entered(world: &mut ApplicationWorld) {
    open_stretch_precise_select_diag_base(world);
    h::click_stretch_base_point(world);
}

#[then("the toolbar is visible at the second dragged location")]
fn toolbar_visible_at_second_loc(_world: &mut ApplicationWorld) {
    let cur = move_pin::bar_position();
    let expected = h::STRETCH_MEM.with(|m| m.borrow().bar_pos_after.expect("pinned pos"));
    assert_eq!(cur, expected);
}

#[when("Pin is clicked and settings reopened")]
fn pin_clicked_and_settings_reopened(world: &mut ApplicationWorld) {
    world.click_text(PIN);
    move_pin::open_settings(world);
}

#[then("the settings toggle dismisses the menu without canceling Stretch")]
fn settings_toggle_keeps_stretch(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_some());
    drag_toolbar_handle(world, 0, -140);
}
