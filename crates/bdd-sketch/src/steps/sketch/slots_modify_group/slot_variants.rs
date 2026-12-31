// SPDX-License-Identifier: GPL-2.0-only
//! Live UI helpers for Overall Slot, Center Point Slot, and Arc Slot variants (#4430).

use super::{
    super::{
        dimensions_group::round_tool,
        format_text_group::snap_tool,
        measure_tool,
        pick::{self, Target},
        primitives_group::{
            rect_shape::{CHANGE_TIME, ROUNDED_MM},
            rect_tool,
        },
        shared_asserts::{active_sketch_entities, entity_points_cm},
    },
    slot_tool,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;

type Place = [f64; 2];

const START: Place = [-0.5, -0.4];
const END: Place = [0.6, 0.2];
const ARC_MID_UPPER: Place = [0.05, 0.35];
const ARC_MID_LOWER: Place = [0.05, -0.55];
const ARC_SIDE: Place = [0.05, 0.55];
/// The view shows a sweep with two decimals.
const ANGLE_ROUNDED: f64 = 0.005; // tol:test
/// A click on a curve gives its row in the report in this time.
const PICK_TIME: std::time::Duration = std::time::Duration::from_millis(600);
/// The recorded center. It is not on the grid.
const RECORDED_CENTER: Place = [0.5079, 0.9113];
/// Pixels for each millimeter: the full pixel of the pointer must not change the third decimal.
const POINTER_SCALE: f64 = 4000.0;

/// Start one of the Slot flyout variants (`Overall Slot`, `Center Point Slot`,
/// `Three Point Arc Slot`, `Center Point Arc Slot`) from the ribbon and wait for `prompt`.
pub(super) fn start_variant(world: &mut BddWorld, menu_label: &str, prompt: &str) {
    slot_tool::prepare_area(world);
    rect_tool::choose_beside(world, "Slot", menu_label);
    expect::status(world, &[prompt]);
}

pub(super) fn click_first(world: &mut BddWorld, next_prompt: &str) {
    let at = slot_tool::in_area(world, START);
    pick::click(world, at);
    expect::status(world, &[next_prompt]);
}

pub(super) fn click_second(world: &mut BddWorld, next_prompt: &str) {
    let at = slot_tool::in_area(world, END);
    pick::click(world, at);
    expect::status(world, &[next_prompt]);
}

pub(super) fn draw_overall(world: &mut BddWorld) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    click_second(world, "Select point on slot");
    slot_tool::click_side(world);
    expect::status(world, &["Select start point"]);
}

pub(super) fn draw_overall_with_width(world: &mut BddWorld, width: &str) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    click_second(world, "Select point on slot");
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select start point"]);
}

pub(super) fn draw_overall_typed(world: &mut BddWorld, length: &str, angle: &str, width: &str) {
    start_variant(world, "Overall Slot", "Select start point");
    click_first(world, "Select end point");
    rect_tool::keys(world, &[length, "Tab", angle, "Return"]);
    slot_tool::asks_for_width(world);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select start point"]);
}

pub(super) fn draw_center_point(world: &mut BddWorld) {
    start_variant(world, "Center Point Slot", "Select center");
    click_first(world, "Select second point");
    click_second(world, "Select point on slot");
    slot_tool::click_side(world);
    expect::status(world, &["Select center"]);
}

pub(super) fn draw_center_point_with_width(world: &mut BddWorld, width: &str) {
    start_variant(world, "Center Point Slot", "Select center");
    click_first(world, "Select second point");
    click_second(world, "Select point on slot");
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select center"]);
}

pub(super) fn draw_center_point_typed(
    world: &mut BddWorld,
    length: &str,
    angle: &str,
    width: &str,
) {
    start_variant(world, "Center Point Slot", "Select center");
    click_first(world, "Select second point");
    rect_tool::keys(world, &[length, "Tab", angle, "Return"]);
    slot_tool::asks_for_width(world);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select center"]);
}

/// Click the last visible dimension annotation matching `text` (useful when longitudinal and width
/// share the same numeric text, since width is created after longitudinal).
pub(super) fn open_last_dimension(world: &mut BddWorld, text: &str) {
    round_tool::press_d(world);
    let nodes = world.query_widgets().expect("query widgets");
    let found = nodes
        .iter()
        .rev()
        .find(|n| n.name == text && n.bounds.is_some())
        .and_then(|n| n.bounds);
    let [x, y, w, h] = found.unwrap_or_else(|| panic!("dimension {text:?}: not found in view"));
    world
        .click_at([x + w / 2, y + h / 2])
        .expect("click the dimension");
    expect::text_shown(world, &["Edit Dimension"]);
}

/// Cap-to-cap center distance in millimeters.
pub(super) fn has_center_distance(world: &BddWorld, expected_mm: f64) {
    slot_tool::has_caps(world);
    let fits = wait_for(CHANGE_TIME, || {
        let [(a, _), (b, _)] = slot_tool::caps(world);
        ((slot_tool::gap_mm(a, b) - expected_mm).abs() < ROUNDED_MM).then_some(())
    });
    let [(a, _), (b, _)] = slot_tool::caps(world);
    let actual = slot_tool::gap_mm(a, b);
    assert!(
        fits.is_some(),
        "slot center distance: expected {expected_mm} mm, got {actual} mm"
    );
}

pub(super) fn no_warning_and_nothing_new_for(world: &BddWorld, panel: &str) {
    expect::no_dialog_except(world, &[panel]);
    slot_tool::nothing_new(world);
}

pub(super) fn arc_entities(world: &BddWorld) -> Vec<SketchEntityInfo> {
    active_sketch_entities(world)
        .into_iter()
        .filter(|e| e.kind == "arc")
        .collect()
}

pub(super) fn note_arcs(world: &mut BddWorld) {
    let count = arc_entities(world).len().to_string();
    world.sketch.kv.insert("arcs_before".into(), count);
}

/// True after an arc slot command started in this scenario.
pub(in crate::steps::sketch) fn has_arc_slot_command(world: &BddWorld) -> bool {
    world.sketch.kv.contains_key("arcs_before")
}

pub(super) fn no_new_arcs(world: &BddWorld) {
    let before: usize = world
        .sketch
        .kv
        .get("arcs_before")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let ok = wait_for(CHANGE_TIME, || {
        (arc_entities(world).len() == before).then_some(())
    });
    let now = arc_entities(world).len();
    assert!(ok.is_some(), "arcs: expected {before}, got {now}");
}

pub(in crate::steps::sketch) fn arc_slot_drawn(world: &BddWorld) {
    let ok = wait_for(CHANGE_TIME, || {
        let solid = arc_entities(world)
            .into_iter()
            .filter(|a| !a.construction)
            .count();
        (solid >= 4).then_some(())
    });
    let arcs = arc_entities(world);
    assert!(
        ok.is_some(),
        "arc slot: expected >=4 solid arcs, got {}",
        arcs.len()
    );
}

/// Point on an arc at fraction `t` along its sweep (`t > 0` CCW from start to end,
/// `t < 0` on the complementary arc).
pub(super) fn point_on_arc(arc: &SketchEntityInfo, t: f64) -> Place {
    let pts = entity_points_cm(arc);
    let [center, start, end, ..] = pts.as_slice() else {
        panic!("arc {arc:?}: expected center, start, and end points");
    };
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let angle = if t >= 0.0 {
        let sweep = (a1 - a0).rem_euclid(std::f64::consts::TAU);
        a0 + t * sweep
    } else {
        let sweep = (a0 - a1).rem_euclid(std::f64::consts::TAU);
        a0 - (-t) * sweep
    };
    [
        center[0] + arc.radius * angle.cos(),
        center[1] + arc.radius * angle.sin(),
    ]
}

fn measure_pick_arc(
    world: &mut BddWorld,
    arc: &SketchEntityInfo,
    t: f64,
    slot_num: usize,
) -> Place {
    let want = format!("Selection {slot_num}: ");
    let candidates = [
        t,
        1.0 - t,
        0.2,
        0.8,
        0.3,
        0.7,
        -t,
        -(1.0 - t),
        -0.2,
        -0.8,
        -0.3,
        -0.7,
    ];
    for frac in candidates {
        let place = point_on_arc(arc, frac);
        pick::click(world, Target::At(place));
        let hit = wait_for(std::time::Duration::from_millis(350), || {
            measure_tool::rows(world)
                .iter()
                .any(|row| row.starts_with(&want))
                .then_some(())
        });
        if hit.is_some() {
            return place;
        }
    }
    panic!("Measure: expected {want:?} after clicking arc {}", arc.id);
}

/// Return `[cap0, cap1, inner_side, outer_side]` sorted by ascending radius from the newest 4 solid arcs.
pub(super) fn arc_slot_parts(world: &BddWorld) -> [SketchEntityInfo; 4] {
    let solid: Vec<SketchEntityInfo> = arc_entities(world)
        .into_iter()
        .filter(|a| !a.construction)
        .collect();
    assert!(
        solid.len() >= 4,
        "arc slot parts: expected >=4 solid arcs, got {}",
        solid.len()
    );
    let mut newest: Vec<SketchEntityInfo> = solid[solid.len() - 4..].to_vec();
    newest.sort_by(|a, b| a.radius.total_cmp(&b.radius));
    newest.try_into().expect("4 solid arcs")
}

pub(super) fn arc_slot_is_wide(world: &BddWorld, width_mm: f64) {
    arc_slot_drawn(world);
    let fits = wait_for(CHANGE_TIME, || {
        let [c0, c1, ..] = arc_slot_parts(world);
        ((c0.radius * 20.0 - width_mm).abs() < ROUNDED_MM
            && (c1.radius * 20.0 - width_mm).abs() < ROUNDED_MM)
            .then_some(())
    });
    let [c0, c1, ..] = arc_slot_parts(world);
    assert!(
        fits.is_some(),
        "arc slot width: expected {width_mm} mm, got [{}, {}]",
        c0.radius * 20.0,
        c1.radius * 20.0
    );
}

pub(super) fn measure_arc_slot_caps(world: &mut BddWorld, count: usize) {
    slot_tool::leave(world);
    let [c0, c1, _, outer] = arc_slot_parts(world);
    if count == 1 {
        let cap_center = entity_points_cm(&c0)[0];
        pick::look_at_area(world, cap_center, (c0.radius * 6.0).max(0.4));
        measure_tool::open(world);
        measure_pick_arc(world, &c0, 0.42, 1);
        return;
    }
    let center = entity_points_cm(&outer)[0];
    pick::look_at_area(world, center, (outer.radius * 2.5).max(0.5));
    measure_tool::open(world);
    measure_pick_arc(world, &c0, 0.25, 1);
    measure_pick_arc(world, &c1, 0.25, 2);
}

pub(super) fn measure_arc_slot_sides(world: &mut BddWorld) {
    slot_tool::leave(world);
    let [_, _, inner, outer] = arc_slot_parts(world);
    let center = entity_points_cm(&outer)[0];
    pick::look_at_area(world, center, (outer.radius * 2.5).max(0.5));
    measure_tool::open(world);
    measure_on_one_ray(world, [&outer, &inner]);
}

/// Select two arcs that have one center. A click beside a curve clears the selection, and the arcs
/// can have different directions. Thus the two clicks are on one ray from the center, and a ray
/// that a mark of the view covers is not used.
fn measure_on_one_ray(world: &mut BddWorld, [first, second]: [&SketchEntityInfo; 2]) {
    let center = entity_points_cm(first)[0];
    let share = second.radius / first.radius;
    for part in [0.4, 0.6, 0.2, 0.8, 0.3, 0.7] {
        let hit = measure_pick_arc(world, first, part, 1);
        let beside = [0, 1].map(|axis| center[axis] + (hit[axis] - center[axis]) * share);
        pick::click(world, Target::At(beside));
        let is_second = || {
            let rows = measure_tool::rows(world);
            let selected = |row: &String| row.starts_with("Selection 2: Curve");
            rows.iter().any(selected).then_some(())
        };
        if wait_for(PICK_TIME, is_second).is_some() {
            return;
        }
        // The next click selects the first curve of a new measurement.
        pick::click(world, Target::Empty);
    }
    let rows = measure_tool::rows(world);
    panic!("Measure: expected the curves {first:?} and {second:?}, got {rows:?}");
}

/// Measure the construction center arc and the outer side of the newest slot.
pub(super) fn measure_center_arc_and_outer(world: &mut BddWorld) {
    let arcs = arc_entities(world);
    let center_arc = arcs.iter().rfind(|arc| arc.construction);
    let center_arc = center_arc.expect("the construction center arc").clone();
    let outer = arcs.iter().filter(|arc| !arc.construction);
    let outer = outer.max_by(|a, b| a.radius.total_cmp(&b.radius));
    let outer = outer.expect("the outer side").clone();
    let center = entity_points_cm(&outer)[0];
    pick::look_at_area(world, center, outer.radius * 2.5);
    measure_tool::open(world);
    measure_on_one_ray(world, [&center_arc, &outer]);
}

/// The two side curves of the newest slot turn by `degrees`, which is at most a half turn.
pub(super) fn sides_turn_by(world: &BddWorld, degrees: f64) {
    let turns = || {
        let [_, _, inner, outer] = arc_slot_parts(world);
        [inner, outer].map(|arc| {
            let points = entity_points_cm(&arc);
            let [from, to] = [points[1], points[2]]
                .map(|end| (end[1] - points[0][1]).atan2(end[0] - points[0][0]));
            let turn = (to - from).to_degrees().rem_euclid(360.0);
            turn.min(360.0 - turn)
        })
    };
    let fits = || {
        turns()
            .iter()
            .all(|turn| (turn - degrees).abs() < ANGLE_ROUNDED)
    };
    let found = wait_for(CHANGE_TIME, || fits().then_some(()));
    let turns = turns();
    assert!(
        found.is_some(),
        "side curves: expected {degrees} deg, got {turns:?}"
    );
}

/// The report has the same center for the two selected curves.
pub(super) fn measured_centers_match(world: &BddWorld) {
    let rows = measure_tool::rows(world);
    let centers: Vec<_> = rows
        .iter()
        .filter(|row| row.starts_with("Center Point "))
        .collect();
    assert!(
        matches!(centers[..], [first, second] if first == second),
        "Measure: expected one center for the two curves, got {rows:?}"
    );
}

pub(super) fn click_outer_arc_midpoint(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let [_, _, _, outer] = arc_slot_parts(world);
    measure_pick_arc(world, &outer, 0.5, 1);
}

pub(super) fn start_three_point_arc_slot(world: &mut BddWorld) {
    note_arcs(world);
    start_variant(world, "Three Point Arc Slot", "Select start of center arc");
}

pub(super) fn click_arc_curvature(world: &mut BddWorld, lower: bool) {
    let pt = if lower { ARC_MID_LOWER } else { ARC_MID_UPPER };
    let at = slot_tool::in_area(world, pt);
    pick::click(world, at);
    slot_tool::asks_for_width(world);
}

pub(super) fn click_arc_side(world: &mut BddWorld) {
    let at = slot_tool::in_area(world, ARC_SIDE);
    pick::click(world, at);
}

pub(super) fn draw_three_point_arc_slot(world: &mut BddWorld) {
    start_three_point_arc_slot(world);
    click_first(world, "Select end of center arc");
    click_second(world, "Select point on center arc");
    click_arc_curvature(world, false);
    click_arc_side(world);
    expect::status(world, &["Select start of center arc"]);
}

pub(super) fn start_three_point_arc_slot_to_width_r4(world: &mut BddWorld) {
    start_three_point_arc_slot(world);
    pick::click(world, Target::At([0.0, -0.3]));
    expect::status(world, &["Select end of center arc"]);
    rect_tool::keys(world, &["6", "Tab", "90", "Return"]);
    expect::status(world, &["Select point on center arc"]);
    rect_tool::keys(world, &["4", "Return"]);
    slot_tool::asks_for_width(world);
}

pub(super) fn start_center_point_arc_slot(world: &mut BddWorld) {
    note_arcs(world);
    start_variant(
        world,
        "Center Point Arc Slot",
        "Select center of center arc",
    );
}

pub(super) fn click_cpa_center(world: &mut BddWorld, center_cm: Place) {
    pick::look_at_area(world, center_cm, 3.0);
    pick::click(world, Target::At(center_cm));
    expect::status(world, &["Select start point of center arc"]);
}

pub(super) fn click_cpa_start(world: &mut BddWorld, start_cm: Place) {
    pick::click(world, Target::At(start_cm));
    expect::status(world, &["Select end point of center arc"]);
}

pub(super) fn click_cpa_end(world: &mut BddWorld, end_cm: Place) {
    pick::click(world, Target::At(end_cm));
    slot_tool::asks_for_width(world);
}

pub(super) fn draw_center_point_arc_slot_at(
    world: &mut BddWorld,
    center_cm: Place,
    start_cm: Place,
    end_cm: Place,
    width: &str,
) {
    start_center_point_arc_slot(world);
    click_cpa_center(world, center_cm);
    click_cpa_start(world, start_cm);
    click_cpa_end(world, end_cm);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select center of center arc"]);
}

/// Start a center-point arc slot at the recorded center and type its center arc: radius 4 mm,
/// start direction 0, and sweep 90 degrees. The snap to the grid would move the center.
pub(super) fn start_recorded_arc_slot(world: &mut BddWorld) {
    snap_tool::turn(world, false);
    start_center_point_arc_slot(world);
    pick::look_at_scale(world, RECORDED_CENTER, POINTER_SCALE);
    pick::click(world, Target::At(RECORDED_CENTER));
    expect::status(world, &["Select start point of center arc"]);
    pick::look_at_area(world, RECORDED_CENTER, 3.0);
    rect_tool::keys(world, &["4", "Tab", "0", "Return"]);
    expect::status(world, &["Select end point of center arc"]);
    rect_tool::keys(world, &["90", "Return"]);
    slot_tool::asks_for_width(world);
}

/// Draw the recorded center-point arc slot with a typed width in millimeters.
pub(super) fn draw_center_point_arc_slot_r4_90(world: &mut BddWorld, width: &str) {
    start_recorded_arc_slot(world);
    rect_tool::keys(world, &[width, "Return"]);
    expect::status(world, &["Select center of center arc"]);
}
