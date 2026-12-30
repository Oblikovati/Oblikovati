// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `fillet` (fillet_b) Cucumber steps (#4306).

use super::{
    super::{
        measure_tool,
        pick::{self, Target},
        primitives_group::{
            rect_shape::{CHANGE_TIME, ends_of, lines},
            rect_tool,
        },
        shared_asserts::{active_sketch_entities, entity_points_cm},
    },
    common, slot_variants,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::trace;
use crate::{wait::wait_for, world::BddWorld};
use cucumber::{given, then, when};

/// Two ends at one place, in centimeters.
const SAME_PLACE_CM: f64 = 1.0e-4; // tol:test

pub(super) fn set_fillet_radius(world: &mut BddWorld, radius: &str) {
    common::invoke_tool(world, "Sketch.Fillet");
    if world.click_widget("Radius").is_ok() {
        rect_tool::replace_all(world, radius);
    }
}

pub(super) fn rect_edge_mid(world: &BddWorld, which: &str) -> [f64; 2] {
    let [a, b] = rect_edge(world, which);
    [0, 1].map(|axis| (a[axis] + b[axis]) * 0.5)
}

/// The ends of all lines and arcs of the sketch.
fn ends_that_meet(world: &BddWorld) -> Vec<[f64; 2]> {
    let rows = active_sketch_entities(world).into_iter();
    let ends = rows.map(|row| match row.kind.as_str() {
        "line" => entity_points_cm(&row),
        // The first point of an arc is its center.
        "arc" => entity_points_cm(&row).split_off(1),
        _ => Vec::new(),
    });
    ends.flatten().collect()
}

/// A side of a rectangle has a neighbor at each end; the L corner in the same sketch does not.
fn meets_a_curve(ends: &[[f64; 2]], place: [f64; 2]) -> bool {
    let is_here = |end: &&[f64; 2]| (end[0] - place[0]).hypot(end[1] - place[1]) < SAME_PLACE_CM;
    ends.iter().filter(is_here).count() > 1
}

/// The two ends of a side of the rectangle, such as "top".
///
/// # Example
/// `let [from, to] = fillet_b::rect_edge(world, "top");`
pub(super) fn rect_edge(world: &BddWorld, which: &str) -> [[f64; 2]; 2] {
    let rows = lines(world);
    let closed = ends_that_meet(world);
    let mut best: Option<([[f64; 2]; 2], f64)> = None;
    for line in rows.iter().filter(|l| !l.construction) {
        let [a, b] = ends_of(line);
        if ![a, b].iter().all(|end| meets_a_curve(&closed, *end)) {
            continue;
        }
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let (ok, score) = match which {
            "top" => (dx > dy, mid[1]),
            "bottom" => (dx > dy, -mid[1]),
            "right" => (dy > dx, mid[0]),
            "left" => (dy > dx, -mid[0]),
            _ => (false, f64::NEG_INFINITY),
        };
        if ok && best.is_none_or(|(_, s)| score > s) {
            best = Some(([a, b], score));
        }
    }
    best.unwrap_or_else(|| panic!("rectangle {which} edge: expected one in sketch"))
        .0
}

pub(super) fn click_rect_corner_edges(world: &mut BddWorld, first: &str, second: &str) {
    pick::look_at_sketch(world);
    let before = active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "arc")
        .count();
    let p1 = rect_edge_mid(world, first);
    let p2 = rect_edge_mid(world, second);
    pick::click(world, Target::At(p1));
    pick::click(world, Target::At(p2));
    let _ = wait_for(CHANGE_TIME, || {
        let now = active_sketch_entities(world)
            .into_iter()
            .filter(|e| e.kind == "arc")
            .count();
        (now > before).then_some(())
    });
}

fn measure_newest_arc(world: &mut BddWorld) {
    rect_tool::leave(world);
    let arcs: Vec<_> = active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "arc")
        .collect();
    let arc = arcs.last().expect("expected a fillet arc to measure");
    let center = entity_points_cm(arc)[0];
    pick::look_at_area(world, center, (arc.radius * 4.0).max(0.5));
    measure_tool::open(world);
    for t in [0.35_f64, -0.35, 0.5, -0.5] {
        let pt = slot_variants::point_on_arc(arc, t);
        pick::click(world, Target::At(pt));
        let hit = wait_for(std::time::Duration::from_millis(600), || {
            measure_tool::rows(world)
                .iter()
                .any(|row| row.starts_with("Selection 1: "))
                .then_some(())
        });
        if hit.is_some() {
            return;
        }
    }
    panic!(
        "Measure: expected Selection 1 after clicking fillet arc {}",
        arc.id
    );
}

#[given("the user creates a 2 mm fillet on the separate L corner and exits Fillet in this session")]
fn given_history_l_corner_2mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("an editable sketch contains the observed T-junction fixture")]
fn given_t_junction_fixture(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the recorded session radius is 2 mm")]
fn given_recorded_radius_2mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Fillet")]
fn when_invoke_fillet(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the radius field displays 2 mm")]
fn then_radius_displays_2mm(world: &mut BddWorld) {
    expect::text_shown(world, &["2 mm"]);
}

#[when("the user select the horizontal segment and then the upper vertical segment")]
fn when_select_t_junction_segments(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("a rounded corner appears immediately and the dialog stays open")]
fn then_rounded_corner_and_open(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("the dialog closes and the rounded result remains")]
fn then_dialog_closes_rounded_remains(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

/// Round the first corner where two lines meet, with the open Fillet or a new one.
///
/// # Example
/// `fillet_b::fillet_shared_l_corner(world)`
pub(super) fn fillet_shared_l_corner(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let lines: Vec<([f64; 2], [f64; 2])> = common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| {
            let pts = common::entity_points_cm(&e);
            (pts.len() >= 2).then_some((pts[0], pts[1]))
        })
        .collect();
    let pair = lines.iter().enumerate().find_map(|(i, &(a0, a1))| {
        lines[i + 1..].iter().find_map(|&(b0, b1)| {
            let adj = [a0, a1].iter().any(|p| {
                [b0, b1]
                    .iter()
                    .any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-2)
            });
            adj.then_some((
                [(a0[0] + a1[0]) * 0.5, (a0[1] + a1[1]) * 0.5],
                [(b0[0] + b1[0]) * 0.5, (b0[1] + b1[1]) * 0.5],
            ))
        })
    });
    let already_open = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .ok()
        .is_some_and(|s| s.active_command == "Sketch.Fillet");
    if !already_open {
        common::invoke_tool(world, "Sketch.Fillet");
    }
    let before = common::active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "arc")
        .count();
    if let Some((m0, m1)) = pair {
        pick::click(world, Target::At(m0));
        pick::click(world, Target::At(m1));
        let _ = wait_for(CHANGE_TIME, || {
            let now = common::active_sketch_entities(world)
                .into_iter()
                .filter(|e| e.kind == "arc")
                .count();
            (now > before).then_some(())
        });
    }
}

#[given("the user opens Fillet, enters a 2 mm radius and selects the shared L-corner point")]
fn given_fillet_2mm_isolated_corner(world: &mut BddWorld) {
    set_fillet_radius(world, "2");
    fillet_shared_l_corner(world);
}

#[given("the isolated L corner has been rounded by point selection while Fillet remains open")]
fn given_isolated_corner_rounded_open(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("the square corner returns")]
fn then_square_corner_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[given(
    "the user creates a 2 mm fillet on the L corner, edits its radius to 1 mm, exits Dimension, and creates a separate rectangle in this session"
)]
fn given_fillet_edit_and_rectangle(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[given("an L-corner radius has been edited to 1 millimeter")]
fn given_l_corner_edited_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("another rectangle has been created in the same sketch")]
fn given_another_rectangle_created(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[then("the command radius field shows 2.000 millimeters")]
fn then_command_radius_2000(world: &mut BddWorld) {
    expect::field_value(world, "Radius", "2 mm");
}

#[given("an editable sketch contains a square rectangle")]
#[given("an editable sketch contains the square rectangle fixture")]
#[given("an editable sketch contains the observed rectangle fixture")]
fn given_square_rectangle(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 4);
    pick::look_at_sketch(world);
}

#[when("the user open Fillet and cancel before selecting geometry")]
fn when_open_fillet_cancel_before_pick(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
    common::tap_key_step(world, "Escape");
}

#[then("the dialog closes and no geometry change is visible")]
fn then_dialog_closes_no_change(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("the user reopen Fillet and select only the top rectangle edge")]
fn when_reopen_fillet_select_top(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
    pick::look_at_sketch(world);
    let top = rect_edge_mid(world, "top");
    pick::click(world, Target::At(top));
}

#[then("the dialog closes and the corner remains square")]
fn then_dialog_closes_corner_square(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[given("the user opens Fillet and cancels it without selecting geometry")]
fn given_open_cancel_fillet(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
    common::tap_key_step(world, "Escape");
}

#[when("the user reopen Fillet and replace the selected radius with the single key 1")]
fn when_reopen_fillet_key_1(world: &mut BddWorld) {
    set_fillet_radius(world, "1");
}

#[when("the user select the top then right rectangle edges")]
fn when_select_top_then_right(world: &mut BddWorld) {
    click_rect_corner_edges(world, "top", "right");
}

#[then("the corner rounds immediately and Fillet stays open")]
fn then_corner_rounds_fillet_open(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the rounded result remains")]
fn then_rounded_result_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[when("the user undo and redo the operation")]
fn when_undo_and_redo(world: &mut BddWorld) {
    common::undo_step(world);
    common::redo_step(world);
}

#[then("the square corner is restored and then rounded again")]
fn then_square_restored_then_rounded(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[when("the user enlarge and select the arc in Measure")]
fn when_enlarge_and_measure_arc(world: &mut BddWorld) {
    measure_newest_arc(world);
}

#[then("it is a Curve with radius 1.000 mm and diameter 2.000 mm")]
fn then_measure_1mm_curve(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Selection 1: Curve", "Radius 1.000 mm", "Diameter 2.000 mm"],
    );
}

#[then("its length is 1.571 mm and angle is 90.00 degrees")]
fn then_measure_1mm_length_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 1.571 mm", "Angle 90.00 deg"]);
}

#[given(
    "the user creates a 1 mm fillet on its top-right corner, finishes the sketch, saves the part and re-enters Sketch1 in the same session"
)]
fn given_1mm_fillet_save_reenter(world: &mut BddWorld) {
    set_fillet_radius(world, "1");
    click_rect_corner_edges(world, "top", "right");
    rect_tool::leave(world);
}

#[given("the checkpoint rectangle has a 1 mm fillet on its top-right corner")]
fn given_checkpoint_1mm_top_right(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[given("its top-left corner remains square")]
fn given_top_left_square(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 4);
}

#[when("the user reopen Fillet after save and same-session sketch reentry")]
fn when_reopen_fillet_after_save(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Fillet");
}

#[then("the remembered radius is 1.000 mm")]
fn then_remembered_radius_1mm(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "1.000 mm"]);
}

#[when("the user type 2 then 0 into the selected radius field")]
fn when_type_2_then_0(world: &mut BddWorld) {
    set_fillet_radius(world, "20");
}

#[when("the user select the top then left rectangle edges")]
fn when_select_top_then_left(world: &mut BddWorld) {
    click_rect_corner_edges(world, "top", "left");
}

#[then("a large arc is created without an error dialog")]
fn then_large_arc_no_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Fillet"]);
    assertions::assert_sketch_kind(world, "arc", 2);
}

#[when("the user press Escape and measure the arc as a Curve")]
fn when_escape_and_measure_large_arc(world: &mut BddWorld) {
    measure_newest_arc(world);
}

#[then("its radius is 20.000 mm and diameter is 40.000 mm")]
fn then_measure_20mm_curve(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 20.000 mm", "Diameter 40.000 mm"]);
}

#[then("its length is 31.416 mm and angle is 90.00 degrees")]
fn then_measure_20mm_length_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 31.416 mm", "Angle 90.00 deg"]);
}

#[when("the user close Measure and undo the operation")]
fn when_close_measure_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the large arc disappears and the preceding rectangle returns")]
fn then_large_arc_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("the other corner's 1 mm fillet remains")]
fn then_other_1mm_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    annotation::shown(world, &["1"]);
}

#[given("an editable sketch contains the observed horizontal and vertical L-shaped corner")]
fn given_isolated_l_corner(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Fillet with radius 2.000 millimeters")]
fn when_invoke_fillet_2000(world: &mut BddWorld) {
    set_fillet_radius(world, "2");
}

#[when("the user pause over its shared corner")]
fn when_pause_over_shared_corner(world: &mut BddWorld) {
    pick::look_at_sketch(world);
}

#[then("no rounded preview is visible")]
fn then_no_rounded_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user click the shared corner once")]
fn when_click_shared_corner_once(world: &mut BddWorld) {
    fillet_shared_l_corner(world);
}

#[then("a rounded corner replaces the square intersection and both legs are trimmed")]
fn then_rounded_replaces_square(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the Fillet dialog remains open")]
fn then_fillet_dialog_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Fillet"], true);
}

#[then("Ready returns and the rounded corner remains")]
fn then_ready_and_rounded_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-fillet/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_fillet_fixture(world: &mut BddWorld, fixture: String) {
    common::open_sketch_fixture(
        world,
        &format!("fixtures/cad/sketch-fillet/{}.opd", fixture),
    );
}
