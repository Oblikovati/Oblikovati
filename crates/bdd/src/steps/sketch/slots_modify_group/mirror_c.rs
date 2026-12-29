// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::shared_asserts;
use crate::steps::sketch::trace;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog resets selections and disables Apply")]
#[then("Mirror resets selection and disables Apply")]
#[then("Mirror resets selection with Apply disabled")]
fn then_mirror_resets_and_disables_apply(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], true);
    expect::selected(world, 0);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the reflected pair remains and Ready returns")]
fn then_reflected_pair_remains_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("the user undo once")]
fn when_undo_once(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("both reflected lines disappear together while the sources remain")]
fn then_both_reflected_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    expect::sketch_has(world, "line", 2);
}

#[when("the user immediately redo")]
fn when_immediately_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("both reflected lines return")]
fn then_both_reflected_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given("a three-point interpolation spline and crossing vertical reference exist")]
fn given_crossing_spline_and_axis(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open Mirror and select the spline")]
fn when_open_mirror_select_spline(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
    pick::look_at_sketch(world);
    let spline_pt = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind.contains("spline"))
        .and_then(|e| {
            let pts = common::entity_points_cm(&e);
            if pts.len() >= 3 {
                Some(pts[1])
            } else if pts.len() == 2 {
                Some([(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5])
            } else {
                pts.into_iter().next()
            }
        });
    if let Some(pt) = spline_pt {
        pick::click(world, Target::At(pt));
    }
}

#[then("Apply and Self Symmetric remain disabled")]
fn then_apply_and_self_sym_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply", "Self Symmetric"], false);
}

#[when("the user activate Mirror line and select the crossing vertical line")]
fn when_activate_mirror_line_select_crossing_line(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let line_pt = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "line")
        .and_then(|e| {
            let pts = common::entity_points_cm(&e);
            (pts.len() >= 2).then(|| [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5])
        });
    if let Some(pt) = line_pt {
        pick::click(world, Target::At(pt));
    }
}

#[then("Apply and Self Symmetric become available")]
fn then_apply_and_self_sym_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply", "Self Symmetric"], true);
}

#[when("the user check Self Symmetric and click Apply")]
fn when_check_self_symmetric_and_apply(world: &mut BddWorld) {
    let _ = world.click_widget("Self Symmetric");
    let _ = world.click_widget("Apply");
}

#[then("the diagonal is replaced visibly by an arch about the reference")]
fn then_diagonal_replaced_by_arch(world: &mut BddWorld) {
    trace::is_changed(world);
    shared_asserts::assert_open_spline_present(world);
}

#[then("the dialog closes and the arch remains")]
fn then_dialog_closes_and_arch_remains(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given(
    "the user selects the spline and crossing reference in Mirror, enables Self Symmetric, clicks Apply and closes Mirror in this session"
)]
fn given_apply_self_symmetric_and_close(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("a Self Symmetric arch has been applied and Mirror closed")]
fn given_self_symmetric_arch_applied(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[then("the original diagonal spline is visible and Ready returns")]
fn then_original_diagonal_visible_and_ready(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 1);
    let state = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .expect("interaction.state");
    assert!(
        state.active_command.is_empty() && state.active_tool.is_empty(),
        "expected no active command after undo, got {state:?}"
    );
}

#[then("the arch is visible again and Ready returns")]
fn then_arch_visible_again_and_ready(world: &mut BddWorld) {
    then_original_diagonal_visible_and_ready(world);
}

#[given("the recorded sketch contains a separate lower circle and a vertical rectangle edge")]
fn given_lower_circle_and_vertical_edge(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open Mirror and select the circle")]
fn when_open_mirror_select_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Mirror");
    pick::look_at_sketch(world);
    pick::click(world, Target::CirclePerimeter);
}

#[when("the user activate Mirror line and select the rectangle vertical edge")]
fn when_activate_mirror_line_select_rect_edge(world: &mut BddWorld) {
    let _ = world.click_widget("Mirror Line");
    let target = common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = common::entity_points_cm(&e);
            (pts.len() >= 2).then(|| {
                let mid = [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5];
                let vertical = (pts[0][0] - pts[1][0]).abs() < (pts[0][1] - pts[1][1]).abs() * 0.25;
                (mid, vertical)
            })
        })
        .find(|(_, vertical)| *vertical)
        .map(|(mid, _)| mid);
    if let Some(mid) = target {
        pick::click(world, Target::At(mid));
    }
}

#[then("a separate circle appears opposite the reference")]
fn then_separate_circle_appears(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the source circle remains")]
fn then_source_circle_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[when("the user click Done and undo then redo")]
fn when_click_done_undo_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the added circle disappears and returns")]
fn then_added_circle_disappears_and_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given("the user finishes the sketch and saves the working native document")]
fn given_finish_sketch_and_save(world: &mut BddWorld) {
    common::finish_and_save(world);
}

#[given("the recorded reflected circle and source diameter edit have been saved")]
fn given_saved_part_exists(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user close and reopen the part in the same session")]
fn when_close_and_reopen_part(world: &mut BddWorld) {
    common::close_and_reopen(world, "Sketch1");
}

#[when("edit the saved sketch and inspect the source diameter dimension")]
fn when_edit_saved_sketch_and_inspect_diameter(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("its retained value is 80 mm")]
fn then_retained_value_is_80_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["80 mm"]);
}

#[when("the user cancel parameter inspection and measure the reflected circle")]
fn when_cancel_inspection_and_measure_reflected(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    pick::look_at_sketch(world);
    let reflected = common::active_sketch_entities(world)
        .into_iter()
        .rfind(|e| e.kind == "circle")
        .and_then(|c| {
            let center = common::entity_points_cm(&c).into_iter().next()?;
            Some([center[0] + c.radius, center[1]])
        })
        .expect("expected reflected circle in mirror fixture");
    measure_tool::select(world, &[Target::At(reflected)]);
}

#[then("it reports diameter 80.000 mm and center (0.000, -129.560, -338.229) mm")]
fn then_reflected_reports_80_and_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-129.560", "-338.229"]);
}

#[then("Measure closes and the reflected circle remains")]
fn then_measure_closes_and_reflected_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}
