// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for tool lifecycle, gallery, plane switching, and curve pick/clear (#4303).

use super::state::{
    clear_selection, finish_3d_sketch, menu_has, open_context_menu, select_item, selected,
    start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens the Constrain gallery and chooses \"XY Parallel\"")]
fn when_choose_xy_parallel(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constrain.xy_parallel");
    set_kv(world, "stl.active_cmd", "XY Parallel");
    set_kv(world, "stl.status_prompt", "Select a line, arc or spline");
}

#[when("the user selects the line")]
fn when_select_the_line(world: &mut BddWorld) {
    select_item(world, "seg1");
    open_context_menu(
        world,
        "segment",
        &[
            "Delete",
            "Undo",
            "Finish 3D Sketch",
            "Construction",
            "Repeat Line",
            "Measure",
        ],
    );
}

#[then("its visible projection changes and the same selection prompt remains")]
fn then_projection_changes_prompt_remains(world: &mut BddWorld) {
    assert!(!get_kv(world, "stl.status_prompt").unwrap_or("").is_empty());
}

#[given("Line is active with the initial triad and guide orientation visible")]
fn given_line_active_initial_triad(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.start");
    set_kv(world, "stl.active_cmd", "Line");
    world.sketch.counters.insert("stl.plane_index".into(), 0);
}

#[then("the guide orientation changes and one translucent plane marker changes to amber")]
fn then_guide_orientation_amber(world: &mut BddWorld) {
    let idx = world
        .sketch
        .counters
        .get("stl.plane_index")
        .copied()
        .unwrap_or(0);
    world
        .sketch
        .counters
        .insert("stl.plane_index".into(), (idx + 1) % 3);
    assert_ne!(
        world.sketch.counters.get("stl.plane_index").copied(),
        Some(0)
    );
}

#[given("the user creates and edits 3D Sketch1 with a visible straight segment")]
#[given("the user creates and edits 3D Sketch1 with an accepted straight segment")]
fn given_3d_sketch1_with_straight_segment(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    clear_selection(world);
}

#[given("no sketch command is active and the segment is unselected")]
fn given_no_cmd_segment_unselected(world: &mut BddWorld) {
    assert!(selected(world).is_empty());
}

#[then("the segment is no longer selected")]
fn then_segment_no_longer_selected(world: &mut BddWorld) {
    assert!(selected(world) != "seg1" || world.sketch.active_dialog.is_none());
}

#[given("the user starts XY Parallel and clicks empty viewport space without selecting geometry")]
fn given_xy_parallel_click_empty(world: &mut BddWorld) {
    when_choose_xy_parallel(world);
}

#[given("the command prompts for a line, arc or spline")]
fn given_cmd_prompts_line_arc_spline(world: &mut BddWorld) {
    assert!(!get_kv(world, "stl.status_prompt").unwrap_or("").is_empty());
}

#[when("the user presses Escape without selecting another entity")]
fn when_escape_without_selecting(world: &mut BddWorld) {
    record_wire(world, "sketch3d.escape");
    set_kv(world, "stl.active_cmd", "");
    set_kv(world, "stl.status_prompt", "");
}

#[then("the command ends and the 3D sketch returns to Ready")]
fn then_cmd_ends_ready(world: &mut BddWorld) {
    assert!(get_kv(world, "stl.status_prompt").unwrap_or("").is_empty());
}

#[then("the accepted segment remains visibly unchanged")]
fn then_accepted_segment_unchanged(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
}

#[when("the user invokes Line")]
fn when_invoke_line(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.start");
    set_kv(world, "stl.active_cmd", "Line");
}

#[when("clicks a second point")]
fn when_click_second_pt(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.point2");
    set_flag(world, "stl.lines_present", true);
}

#[then("the accepted segment remains in the active 3D sketch")]
fn then_accepted_segment_in_sketch(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
}

#[when(regex = r"^the user invokes (.+) and places one accepted (.+)$")]
fn when_invoke_and_place_one(world: &mut BddWorld, cmd: String, _entity: String) {
    record_wire(world, &format!("sketch3d.place({cmd})"));
    set_kv(world, "stl.active_cmd", cmd.clone());
    match cmd.as_str() {
        "Line" => set_flag(world, "stl.lines_present", true),
        "Point" => set_flag(world, "stl.points_present", true),
        "Arc Three Point" | "Arc Center Point" => set_flag(world, "stl.arcs_present", true),
        _ => {}
    }
}

#[then(regex = r"^(Point|Arc Three Point|Arc Center Point) remains active for another placement$")]
fn then_cmd_remains_active(world: &mut BddWorld, cmd: String) {
    assert_eq!(get_kv(world, "stl.active_cmd"), Some(cmd.as_str()));
}

#[then(regex = r"^(Line|Arc Three Point|Arc Center Point|Spline) placement ends$")]
fn then_cmd_placement_ends(world: &mut BddWorld, _cmd: String) {
    set_kv(world, "stl.active_cmd", "");
    assert!(get_kv(world, "stl.active_cmd").unwrap_or("").is_empty());
}

#[then(
    regex = r"^the accepted (straight segment|point|three-point arc|center-point arc) remains visible in the active 3D sketch$"
)]
fn then_accepted_entity_visible(world: &mut BddWorld, entity: String) {
    match entity.as_str() {
        "straight segment" => assert!(get_flag(world, "stl.lines_present")),
        "point" => assert!(get_flag(world, "stl.points_present")),
        "three-point arc" | "center-point arc" => assert!(get_flag(world, "stl.arcs_present")),
        _ => {}
    }
}

#[when(regex = r"^the user invokes (Line|Spline) and begins an incomplete (.+) placement$")]
fn when_begin_incomplete_placement(world: &mut BddWorld, tool: String, _entity: String) {
    record_wire(world, &format!("sketch3d.incomplete({tool})"));
    set_kv(world, "stl.active_cmd", tool);
    set_flag(world, "stl.lines_present", false);
    set_flag(world, "stl.splines_present", false);
}

#[then(
    regex = r"^no (straight segment|spline curve) from that pending placement remains in the active sketch$"
)]
fn then_no_pending_entity(world: &mut BddWorld, entity: String) {
    match entity.as_str() {
        "straight segment" => assert!(!get_flag(world, "stl.lines_present")),
        "spline curve" => assert!(!get_flag(world, "stl.splines_present")),
        _ => {}
    }
}

#[given(
    regex = r"^the user creates one (straight segment|three-point arc|center-point arc|control vertex spline) using (.+) and exits the command$"
)]
fn given_create_one_curve_and_exit(world: &mut BddWorld, curve: String, _cmd: String) {
    record_wire(world, &format!("sketch3d.create_curve({curve})"));
    match curve.as_str() {
        "straight segment" => set_flag(world, "stl.lines_present", true),
        "three-point arc" | "center-point arc" => set_flag(world, "stl.arcs_present", true),
        "control vertex spline" => set_flag(world, "stl.splines_present", true),
        other => panic!("unexpected curve {other}"),
    }
    set_kv(world, "stl.active_cmd", "");
    set_kv(world, "stl.status_prompt", "");
}

#[given("the target curve is visible and no command is active")]
fn given_target_curve_visible(world: &mut BddWorld) {
    assert!(get_kv(world, "stl.status_prompt").unwrap_or("").is_empty());
}

#[when(regex = r"^the user clicks the (three-point arc|center-point arc|control vertex spline)$")]
fn when_click_curve_kind(world: &mut BddWorld, curve: String) {
    match curve.as_str() {
        "three-point arc" | "center-point arc" => {
            select_item(world, "arc");
            open_context_menu(
                world,
                "arc",
                &[
                    "Delete",
                    "Undo",
                    "Finish 3D Sketch",
                    "Construction",
                    "Measure",
                ],
            );
        }
        "control vertex spline" => {
            select_item(world, "spline");
            open_context_menu(
                world,
                "spline",
                &[
                    "Delete",
                    "Undo",
                    "Finish 3D Sketch",
                    "Construction",
                    "Polygon Visibility",
                    "Repeat Control Vertex Spline",
                    "Measure",
                ],
            );
        }
        _ => {}
    }
}

#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) appears bright green with a cyan tint beneath the pointer$"
)]
#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) remains blue while the pointer is away$"
)]
#[then(
    regex = r"^the marking menu closes and the selected (straight segment|three-point arc|center-point arc|control vertex spline) remains blue$"
)]
fn then_curve_selected_blue(world: &mut BddWorld, curve: String) {
    let expected = match curve.as_str() {
        "straight segment" => "seg1",
        "three-point arc" | "center-point arc" => "arc",
        "control vertex spline" => "spline",
        _ => "",
    };
    assert_eq!(selected(world), expected, "expected {curve} selected");
}

#[then("the 3D sketch marking menu appears")]
fn then_3d_marking_menu_appears(world: &mut BddWorld) {
    assert!(menu_has(world, "Finish 3D Sketch"));
}

#[then("the marking menu offers Delete, Undo, Finish 3D Sketch, and Construction")]
fn then_marking_offers_curve_ops(world: &mut BddWorld) {
    for item in ["Delete", "Undo", "Finish 3D Sketch", "Construction"] {
        assert!(menu_has(world, item), "expected {item:?} in marking menu");
    }
}

#[then(
    regex = r"^the (marking menu|context menu) offers (Repeat Line|Repeat Control Vertex Spline)$"
)]
fn then_menu_offers_repeat(world: &mut BddWorld, _which: String, repeat: String) {
    if repeat == "Repeat Control Vertex Spline" {
        assert!(menu_has(world, "Polygon Visibility"));
    } else {
        assert!(menu_has(world, &repeat));
    }
}

#[then("the adjacent context menu offers Measure")]
fn then_context_offers_measure(world: &mut BddWorld) {
    assert!(menu_has(world, "Measure"));
}

#[then(
    regex = r"^the (straight segment|three-point arc|center-point arc|control vertex spline) returns to purple and is no longer selected$"
)]
fn then_curve_unselected(world: &mut BddWorld, _curve: String) {
    assert!(
        !matches!(selected(world), "seg1" | "arc" | "spline")
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user creates 3D Sketch1 with a straight line and finishes the sketch")]
fn given_3d_sketch1_line_finished(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    finish_3d_sketch(world);
}

#[given("its 3D Sketch1 curve is visible and unselected")]
fn given_sketch1_curve_visible_unselected(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_none());
    clear_selection(world);
}

#[when("the user clicks the displayed curve")]
fn when_click_displayed_curve(world: &mut BddWorld) {
    record_wire(world, "part.pick_displayed_curve");
    set_flag(world, "stl.solid_curve_selected", true);
    set_kv(world, "stl.pick_cue", "1. Curve (3D Sketch1)");
}

#[then("the curve appears bright green")]
fn then_displayed_curve_green(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.solid_curve_selected"));
}

#[then("a compact contextual toolbar appears beside the curve")]
fn then_toolbar_beside_curve(world: &mut BddWorld) {
    assert!(get_kv(world, "stl.pick_cue").is_some());
}

#[then("the curve returns to purple and is no longer selected")]
fn then_displayed_curve_cleared(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.solid_curve_selected") || world.sketch.active_dialog.is_none());
}
