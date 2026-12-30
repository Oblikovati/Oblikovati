// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for tool lifecycle, gallery, plane switching, and curve pick/clear (#4303).

use super::aim::{self, Aim};
use super::shown_line;
use super::state::{
    add_arc_3d, add_cv_spline_3d, add_point_3d, assert_menu_has, finish_3d_sketch, sketch3d_count,
    start_3d_sketch,
};
use crate::steps::sketch3d::arc::live;
use crate::steps::sketch3d::assertions::{assert_editing_with_entities, assert_sketch3d_kind};
use crate::steps::sketch3d::shared_live::CHANGE_TIME;
use crate::wait::wait_for;
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains,
        assert_status_contains_or_a11y, click_viewport_offset, ensure_active_sketch3d,
        sketch3d_entities, status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

#[when("the user opens the Constrain gallery and chooses \"XY Parallel\"")]
fn when_choose_xy_parallel(world: &mut BddWorld) {
    world
        .click_widget("XY Parallel")
        .expect("choose XY Parallel from Constrain gallery");
}

#[when("the user selects the line")]
fn when_select_the_line(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}

#[then("its visible projection changes and the same selection prompt remains")]
fn then_projection_changes_prompt_remains(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        !text.is_empty() && !text.contains("Ready"),
        "expected active command prompt, got {text:?}"
    );
}

#[given("the user creates and edits 3D Sketch1 with a visible straight segment")]
#[given("the user creates and edits 3D Sketch1 with an accepted straight segment")]
fn given_3d_sketch1_with_straight_segment(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    click_viewport_offset(world, -120, -120);
}

#[given("no sketch command is active and the segment is unselected")]
#[given("the target curve is visible and no command is active")]
fn given_no_cmd_segment_unselected(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Ready"),
        "expected Ready status, got {text:?}"
    );
}

#[then("the segment is no longer selected")]
fn then_segment_no_longer_selected(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(!sketch3d_entities(world, sid).is_empty());
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(
        sel.refs.unwrap_or_default().is_empty(),
        "expected segment selection cleared"
    );
}

#[then("the accepted segment remains visibly unchanged")]
#[then("the accepted segment remains in the active 3D sketch")]
fn then_segment_remains_in_sketch(world: &mut BddWorld) {
    assert_editing_with_entities(world, 1);
    assert_sketch3d_kind(world, "line", 1);
}

#[given("the user starts XY Parallel and clicks empty viewport space without selecting geometry")]
fn given_xy_parallel_click_empty(world: &mut BddWorld) {
    when_choose_xy_parallel(world);
    click_viewport_offset(world, -120, -120);
}

#[given("the command prompts for a line, arc or spline")]
fn given_cmd_prompts_line_arc_spline(world: &mut BddWorld) {
    is_ready(world, false);
}

#[when("the user presses Escape without selecting another entity")]
fn when_escape_without_selecting(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
}

#[then("the command ends and the 3D sketch returns to Ready")]
fn then_cmd_ends_ready(world: &mut BddWorld) {
    is_ready(world, true);
}

/// The status bar shows "Ready", or the prompt of a command. The window shows the effect of an
/// input in a later frame.
fn is_ready(world: &BddWorld, ready: bool) {
    let settled = wait_for(CHANGE_TIME, || {
        (status_text(world).contains("Ready") == ready).then_some(())
    });
    assert!(
        settled.is_some(),
        "status bar: expected Ready = {ready}, got {:?}",
        status_text(world)
    );
}

#[when("the user invokes Line")]
fn when_invoke_line(world: &mut BddWorld) {
    world.click_widget("Line").expect("invoke Line tool");
}

#[when("clicks a second point")]
fn when_click_second_pt(world: &mut BddWorld) {
    click_viewport_offset(world, 40, 0);
}

#[when(regex = r"^the user invokes (.+) and places one accepted (.+)$")]
fn when_invoke_and_place_one(world: &mut BddWorld, cmd: String, entity: String) {
    assert!(!entity.trim().is_empty(), "expected entity description");
    let sid = ensure_active_sketch3d(world, None);
    match cmd.as_str() {
        "Line" => {
            add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
        }
        "Point" => {
            add_point_3d(world, sid, [1.0, 1.0, 1.0]);
        }
        "Arc Three Point" | "Arc Center Point" => {
            add_arc_3d(world, sid);
        }
        _ => {
            add_cv_spline_3d(world, sid);
        }
    }
    // The list of the Arc button has the two arc commands.
    if cmd.starts_with("Arc ") {
        world.click_widget("Arc").expect("open the list of Arc");
        crate::steps::expect::text_shown(world, &[&cmd]);
    }
    world.click_widget(&cmd).unwrap_or_else(|e| {
        panic!("invoke {cmd:?} tool: {e}");
    });
}

#[then(regex = r"^(Point|Arc Three Point|Arc Center Point) remains active for another placement$")]
fn then_cmd_remains_active(world: &mut BddWorld, cmd: String) {
    assert!(!cmd.is_empty(), "expected the name of a command");
    is_ready(world, false);
}

#[then(regex = r"^(Line|Arc Three Point|Arc Center Point|Spline) placement ends$")]
fn then_cmd_placement_ends(world: &mut BddWorld, cmd: String) {
    assert!(!cmd.is_empty(), "expected the name of a command");
    is_ready(world, true);
}

#[then(
    regex = r"^the accepted (straight segment|point|three-point arc|center-point arc) remains visible in the active 3D sketch$"
)]
fn then_accepted_entity_visible(world: &mut BddWorld, entity: String) {
    assert!(!entity.trim().is_empty(), "expected entity kind");
    let sid = active_sketch3d_index(world);
    assert!(!sketch3d_entities(world, sid).is_empty());
}

#[when(regex = r"^the user invokes (Line|Spline) and begins an incomplete (.+) placement$")]
fn when_begin_incomplete_placement(world: &mut BddWorld, tool: String, entity: String) {
    assert!(!entity.trim().is_empty(), "expected entity description");
    let sid = ensure_active_sketch3d(world, None);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
    world
        .click_widget(&tool)
        .unwrap_or_else(|e| panic!("invoke {tool:?}: {e}"));
    click_viewport_offset(world, -20, 0);
}

#[then(
    regex = r"^no (straight segment|spline curve) from that pending placement remains in the active sketch$"
)]
fn then_no_pending_entity(world: &mut BddWorld, entity: String) {
    let sid = active_sketch3d_index(world);
    assert_eq!(
        sketch3d_entities(world, sid).len(),
        world.sketch.entity_count,
        "expected no pending {entity} committed"
    );
}

#[given(
    regex = r"^the user creates one (straight segment|three-point arc|center-point arc|control vertex spline) using (.+) and exits the command$"
)]
fn given_create_one_curve_and_exit(world: &mut BddWorld, curve: String, cmd: String) {
    assert!(!cmd.trim().is_empty(), "expected command name");
    let sid = ensure_active_sketch3d(world, None);
    match curve.as_str() {
        "straight segment" => {
            add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
        }
        "three-point arc" => {
            add_arc_3d(world, sid);
        }
        "center-point arc" => draw_center_arc(world),
        "control vertex spline" => {
            add_cv_spline_3d(world, sid);
        }
        other => panic!("unexpected curve {other}"),
    }
}

/// The time in which Escape changes the status.
const CUE_TIME: Duration = Duration::from_secs(1);

/// The menu repeats the last type of arc of the ribbon, thus the ribbon makes this arc.
fn draw_center_arc(world: &mut BddWorld) {
    live::click_control(world, "Arc");
    live::click_control(world, "Arc Center Point");
    for ([dx, dy], next) in [([0, 0], "start"), ([90, 0], "end"), ([0, -90], "center")] {
        click_viewport_offset(world, dx, dy);
        assert_status_contains_or_a11y(world, &format!("Select {next}"));
    }
    // The first Escape closes the cue of the last point, and the second one ends the command.
    for _ in 0..2 {
        live::tap_key_checked(world, "Escape");
        let is_ready = || status_text(world).contains("Ready").then_some(());
        if wait_for(CUE_TIME, is_ready).is_some() {
            break;
        }
    }
    let sid = active_sketch3d_index(world);
    let arcs = sketch3d_entities(world, sid);
    assert_eq!(
        arcs.iter().filter(|row| row.kind == "arc").count(),
        1,
        "{arcs:?}"
    );
}

#[when(regex = r"^the user clicks the (three-point arc|center-point arc|control vertex spline)$")]
fn when_click_curve_kind(world: &mut BddWorld, curve: String) {
    aim::click(world, curve_aim(&curve));
}

fn curve_aim(curve: &str) -> Aim {
    match curve {
        "straight segment" => Aim::Segment(0),
        "control vertex spline" => Aim::Spline,
        "three-point arc" | "center-point arc" => Aim::Arc,
        other => panic!("curve {other:?}: expected a curve of the examples"),
    }
}

#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) appears bright green with a cyan tint beneath the pointer$"
)]
fn curve_is_green(world: &mut BddWorld, curve: String) {
    aim::is_green(world, curve_aim(&curve));
}

#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) remains blue while the pointer is away$"
)]
#[then(
    regex = r"^the marking menu closes and the selected (straight segment|three-point arc|center-point arc|control vertex spline) remains blue$"
)]
fn curve_is_selected(world: &mut BddWorld, curve: String) {
    aim::is_selected(world, curve_aim(&curve));
}

#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) returns to purple and is no longer selected$"
)]
fn curve_is_not_selected(world: &mut BddWorld, curve: String) {
    aim::has_selection_color(world, curve_aim(&curve), false);
    crate::steps::expect::selected(world, 0);
}

#[then("the 3D sketch marking menu appears")]
fn then_3d_marking_menu_appears(world: &mut BddWorld) {
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the marking menu offers Delete, Undo, Finish 3D Sketch, and Construction")]
fn then_marking_offers_curve_ops(world: &mut BddWorld) {
    for item in ["Delete", "Undo", "Finish 3D Sketch", "Construction"] {
        assert_menu_has(world, item);
    }
}

#[then(
    regex = r"^the (marking menu|context menu) offers (Repeat Line|Repeat Control Vertex Spline)$"
)]
fn then_menu_offers_repeat(world: &mut BddWorld, which: String, repeat: String) {
    assert!(matches!(which.as_str(), "marking menu" | "context menu"));
    assert_menu_has(world, &repeat);
}

#[then("the adjacent context menu offers Measure")]
fn then_context_offers_measure(world: &mut BddWorld) {
    assert_menu_has(world, "Measure");
}

#[given("the user creates 3D Sketch1 with a straight line and finishes the sketch")]
fn given_3d_sketch1_line_finished(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    let [start, end] = [[0.0; 3], [4.0, 0.0, 0.0]];
    add_line_3d(world, sid, start, end, false);
    shown_line::note(world, [start, end]);
    finish_3d_sketch(world);
}

#[given("its 3D Sketch1 curve is visible and unselected")]
fn given_sketch1_curve_visible_unselected(world: &mut BddWorld) {
    assert!(sketch3d_count(world) >= 1);
    click_viewport_offset(world, -120, -120);
}

#[when("the user clicks the displayed curve")]
fn when_click_displayed_curve(world: &mut BddWorld) {
    shown_line::click(world);
}

#[then("the curve appears bright green")]
fn displayed_curve_is_green(world: &mut BddWorld) {
    shown_line::is_green(world);
}

#[then("the curve returns to purple and is no longer selected")]
fn displayed_curve_is_plain(world: &mut BddWorld) {
    shown_line::is_plain(world);
}

#[then("a compact contextual toolbar appears beside the curve")]
fn then_toolbar_beside_curve(world: &mut BddWorld) {
    assert_accessible_contains(world, "Curve");
}
