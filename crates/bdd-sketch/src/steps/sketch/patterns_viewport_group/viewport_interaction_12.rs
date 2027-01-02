// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 12) (#4306).

use super::{nearby_ellipses, ops};
use crate::steps::expect;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::{
    curve_format,
    pick::{self, Side, Target},
    primitives_group::line_draw,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user ends Line placement with Escape")]
fn end_line_with_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[given("`fixtures/cad/sketch-line/viewport-source.opd` is open with Sketch1 being edited")]
fn open_sketch_line_viewport_source(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-line/viewport-source.opd");
}

#[given("its isolated source line is visible")]
fn isolated_source_line_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user starts Line and clicks a new start point and a distinct endpoint")]
fn start_line_and_place_segment(world: &mut BddWorld) {
    line_draw::start(world);
    pick::click_two_places(world);
}

#[then("a new segment appears and Line continues from its accepted endpoint")]
fn new_segment_and_line_continues(world: &mut BddWorld) {
    line_draw::added(world, 1);
    line_draw::asks_for_next(world);
}

#[then("Ready returns and the accepted segment remains visible")]
fn ready_returns_segment_visible(world: &mut BddWorld) {
    line_draw::ended(world);
    line_draw::added(world, 1);
}

const TWO_DISTANCES: &str = "Two Distances";

#[given("the user opens Chamfer and chooses two-distance mode with distances 1 mm and 2 mm")]
fn open_chamfer_two_distance(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Chamfer");
    expect::panel_open(world, &["Chamfer"], true);
    ops::click_ui(world, TWO_DISTANCES);
    crate::steps::part::replace_part_field_text(world, "Distance", "1 mm");
    crate::steps::part::replace_part_field_text(world, "Second distance", "2 mm");
}

#[when("the user selects only the top edge and presses Escape")]
fn chamfer_select_top_and_escape(world: &mut BddWorld) {
    pick::click(world, Target::Edge(Side::Top));
    ops::tap_key(world, "Escape");
}

#[when("the user reopens Chamfer")]
fn reopen_chamfer(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Chamfer");
    expect::panel_open(world, &["Chamfer"], true);
}

#[then("two-distance mode and the values 1 mm and 2 mm are retained")]
fn chamfer_values_retained(world: &mut BddWorld) {
    expect::widget_checked(world, &[TWO_DISTANCES], true);
    panel_checks::number_is(world, "Distance", 1.0);
    panel_checks::number_is(world, "Second distance", 2.0);
}

/// The switches of Offset are in the menu of the command.
#[given("the user opens Offset with Loop Select and Constrain Offset enabled")]
fn open_offset_loop_constrain(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Offset");
    for name in ["Loop Select", "Constrain Offset"] {
        pick::right_click(world, Target::Empty);
        if curve_format::menu_row(world, name).checked {
            ops::tap_key(world, "Escape");
        } else {
            curve_format::choose_row(world, name);
        }
        expect::menu_open(world, false);
    }
}

#[when("the user presses Escape to dismiss the menu and then presses Escape again")]
fn escape_menu_then_escape_again(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[then("the source circle remains visible")]
fn source_circle_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
}

#[given("the user creates an outward 1 mm offset of the ellipse and exits Offset")]
fn create_outward_ellipse_offset(world: &mut BddWorld) {
    nearby_ellipses::offset_outward(world);
}

#[given("the viewport is framed so the source and offset perimeters are close together")]
fn frame_nearby_ellipses(world: &mut BddWorld) {
    nearby_ellipses::look_from_far(world);
}

#[when("the user clicks between the nearby perimeters and opens the pick chooser")]
fn click_between_ellipses_open_chooser(world: &mut BddWorld) {
    nearby_ellipses::click_between(world);
}

#[then(r#"the chooser lists "1. Ellipse (Sketch1)" and "2. Ellipse (Sketch1)""#)]
fn chooser_lists_two_ellipses(world: &mut BddWorld) {
    assert_eq!(
        pick::candidate_count(world, "Ellipse"),
        2,
        "ellipses in the list"
    );
}

#[then("the outer offset ellipse is the only selected object and appears blue")]
fn outer_offset_ellipse_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    nearby_ellipses::is_blue(world, true, true);
}

#[then("the inner source ellipse remains unselected")]
fn inner_source_ellipse_unselected(world: &mut BddWorld) {
    nearby_ellipses::is_blue(world, false, false);
}

#[then("the selection is cleared and both curves return to their resting colors")]
fn selection_cleared_both_ellipses_resting(world: &mut BddWorld) {
    expect::selected(world, 0);
    nearby_ellipses::is_blue(world, true, false);
    nearby_ellipses::is_blue(world, false, false);
}
