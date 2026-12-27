// SPDX-License-Identifier: GPL-2.0-only
//! The Three Point Arc command in the live window (#4430). Each step uses the ribbon, the mouse,
//! and the keys, and then compares the arcs of the sketch and the texts of the view.

use super::super::{
    dimensions_group::annotation,
    pick::{self, Target},
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use super::{
    rect_shape::{CHANGE_TIME, ROUNDED_MM, gap_mm},
    rect_tool::{EMPTY_VIEW, choose_beside, leave, no_warning},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::wire::SketchEntityInfo;

type Place = [f64; 2];

const TOOL: &str = "Three Point Arc";
const ASKS_START: &str = "Select start of arc";
const ASKS_END: &str = "Select end of arc";
const ASKS_POINT: &str = "Select point on arc";
/// The place in the scenario state for the number of arcs before the command.
const ARCS_BEFORE: &str = "arcs_before";
/// The place in the scenario state for the points of the sketch before an edit of the arc.
const ARC_BEFORE: &str = "arc_before";
const ORIGIN: Place = [0.0, 0.0];
/// The ends of the arcs on one row of the screen, in millimeters to the right of the origin and
/// above it. The axes of a sketch can have each direction on the screen.
const ACROSS: [Place; 2] = [[-5.0, 3.0], [5.0, 3.0]];
/// The distance from the middle of the ends to the third pick, in millimeters.
const BOW: f64 = 4.0;
/// A click is at a whole pixel, and the sketch can put the pick on a grid line near it.
const CLICKED_MM: f64 = 0.5; // tol:test

/// A direction on the screen.
#[derive(Clone, Copy, Debug)]
pub(super) enum Side {
    Above,
    Below,
    Left,
}

impl Side {
    /// The direction to the right and up.
    fn on_screen(self) -> Place {
        match self {
            Self::Above => [0.0, 1.0],
            Self::Below => [0.0, -1.0],
            Self::Left => [-1.0, 0.0],
        }
    }

    /// How far `from` the pixel `to` is in this direction.
    fn reach(self, from: [i16; 2], to: [i16; 2]) -> i16 {
        match self {
            Self::Above => from[1] - to[1],
            Self::Below => to[1] - from[1],
            Self::Left => from[0] - to[0],
        }
    }
}

fn arcs(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let rows = active_sketch_entities(world).into_iter();
    rows.filter(|row| row.kind == "arc").collect()
}

/// Start Three Point Arc from the list beside Center Arc, and remember the number of arcs.
pub(super) fn start(world: &mut BddWorld) {
    pick::look_at_area(world, ORIGIN, EMPTY_VIEW);
    let count = arcs(world).len().to_string();
    world.sketch.kv.insert(ARCS_BEFORE.into(), count);
    choose_beside(world, "Center Arc", TOOL);
    expect::status(world, &[ASKS_START]);
}

pub(super) fn start_at_origin(world: &mut BddWorld) {
    start(world);
    pick::click(world, Target::At(ORIGIN));
    asks_for_end(world);
}

/// Click the origin again: an arc of no length is not possible.
pub(super) fn click_origin(world: &mut BddWorld) {
    pick::click(world, Target::At(ORIGIN));
}

/// Click a place on the vertical axis of the screen, above the origin of the sketch.
pub(super) fn click_on_axis(world: &mut BddWorld) {
    let place = pick::from_view(world, [0.0, 12.0]);
    pick::click(world, Target::At(place));
}

/// The two ends on the sketch plane.
fn ends_across(world: &BddWorld) -> [Place; 2] {
    ACROSS.map(|end| pick::from_view(world, end))
}

/// Start the command and click two ends on one row of the screen.
pub(super) fn pick_ends(world: &mut BddWorld) {
    start(world);
    for (end, prompt) in ends_across(world).into_iter().zip([ASKS_END, ASKS_POINT]) {
        pick::click(world, Target::At(end));
        expect::status(world, &[prompt]);
    }
}

/// Start the command and click two ends on the vertical line through the origin of the sketch.
pub(super) fn pick_column(world: &mut BddWorld) {
    start_at_origin(world);
    click_on_axis(world);
    expect::status(world, &[ASKS_POINT]);
}

/// The place at `side` of the middle of the ends on the screen.
fn beside(world: &BddWorld, side: Side) -> Place {
    let [right, up] = side.on_screen();
    let middle = middle_across();
    pick::from_view(world, [middle[0] + BOW * right, middle[1] + BOW * up])
}

/// The place between the ends, in millimeters on the screen.
fn middle_across() -> Place {
    [0, 1].map(|axis| (ACROSS[0][axis] + ACROSS[1][axis]) / 2.0)
}

/// Click the third point at `side` of the ends.
pub(super) fn click_beside(world: &mut BddWorld, side: Side) {
    let place = beside(world, side);
    pick::click(world, Target::At(place));
}

/// Click the middle of the ends, which gives no arc.
pub(super) fn click_between(world: &mut BddWorld) {
    let middle = pick::from_view(world, middle_across());
    pick::click(world, Target::At(middle));
}

/// Draw one arc above its ends. The command stays active.
pub(super) fn draw(world: &mut BddWorld) {
    pick_ends(world);
    click_beside(world, Side::Above);
    added(world, 1);
}

/// Draw one arc and end the command.
pub(super) fn draw_and_leave(world: &mut BddWorld) {
    draw(world);
    leave(world);
    annotation::note_shape(world);
}

/// The sketch has `count` more arcs than before the command.
pub(super) fn added(world: &BddWorld, count: usize) {
    let before = world.sketch.kv.get(ARCS_BEFORE);
    let before: usize = before.and_then(|count| count.parse().ok()).unwrap_or(0);
    let wanted = before + count;
    let settled = wait_for(CHANGE_TIME, || (arcs(world).len() == wanted).then_some(()));
    let found = arcs(world).len();
    assert!(
        settled.is_some(),
        "arcs of the sketch: expected {wanted}, got {found}; status bar: {:?}",
        world.client().expect("wire client").status().text()
    );
}

/// The newest arc has its ends at the picks, and it goes through the third pick at `side`.
pub(super) fn goes_through_picks(world: &BddWorld, side: Side) {
    added(world, 1);
    let arc = arcs(world).pop().expect("a new arc");
    let points = entity_points_cm(&arc);
    let [center, ends @ ..] = points.as_slice() else {
        panic!("arc {arc:?}: expected a center and two ends");
    };
    for wanted in ends_across(world) {
        let gaps = ends.iter().map(|end| gap_mm(*end, wanted));
        let gap = gaps.fold(f64::INFINITY, f64::min);
        assert!(gap < CLICKED_MM, "ends {ends:?}: expected {wanted:?}");
    }
    let third = beside(world, side);
    let miss = (gap_mm(*center, third) - arc.radius * 10.0).abs();
    assert!(
        miss < CLICKED_MM,
        "arc {arc:?}: expected it to go through {third:?}"
    );
}

/// The middle of the newest arc is at `side` of its ends on the screen.
pub(super) fn bows_to(world: &BddWorld, side: Side) {
    added(world, 1);
    let points = entity_points_cm(&arcs(world).pop().expect("a new arc"));
    let ends = [1, 2].map(|end| pick::pixel_at(world, points[end]));
    let center = pick::pixel_at(world, points[0]);
    let middle = [0, 1].map(|axis| i16::midpoint(ends[0][axis], ends[1][axis]));
    // The center of an arc below half a turn is at the other side of its ends.
    let reach = side.reach(middle, center);
    assert!(reach < 0, "arc {points:?}: expected its bow {side:?}");
}

/// The points of each curve that is not an arc.
fn surroundings(world: &BddWorld) -> Vec<Place> {
    let rows = active_sketch_entities(world).into_iter();
    let others = rows.filter(|row| row.kind != "arc");
    others.flat_map(|row| entity_points_cm(&row)).collect()
}

/// Remember the shape before an edit of the first arc.
pub(super) fn note_arc(world: &mut BddWorld) {
    let arc = entity_points_cm(&arcs(world)[0]);
    let noted = serde_json::to_string(&(arc, surroundings(world))).expect("shape as JSON");
    world.sketch.kv.insert(ARC_BEFORE.into(), noted);
}

/// The edit moved both ends of the arc, and it moved neither its center nor another curve.
pub(super) fn only_arc_ends_moved(world: &BddWorld) {
    let noted = world
        .sketch
        .kv
        .get(ARC_BEFORE)
        .expect("arc before the edit");
    let (before, others): (Vec<Place>, Vec<Place>) =
        serde_json::from_str(noted).expect("shape as JSON");
    let now = entity_points_cm(&arcs(world)[0]);
    let moves: Vec<f64> = before
        .iter()
        .zip(&now)
        .map(|(a, b)| gap_mm(*a, *b))
        .collect();
    let as_wanted = matches!(moves[..], [center, start, end]
        if center < ROUNDED_MM && start > CLICKED_MM && end > CLICKED_MM);
    assert!(
        as_wanted,
        "center and ends: expected only the ends to move, got {moves:?} mm"
    );
    let found = surroundings(world);
    let still = |(a, b): (&Place, &Place)| gap_mm(*a, *b) < ROUNDED_MM;
    let same = others.len() == found.len() && others.iter().zip(&found).all(still);
    assert!(same, "other curves: expected {others:?}, got {found:?}");
}

pub(super) fn asks_for_start(world: &BddWorld) {
    expect::status(world, &[ASKS_START]);
}

pub(super) fn asks_for_end(world: &BddWorld) {
    expect::status(world, &[ASKS_END]);
    no_warning(world);
}

/// The command waits for the third point; the sketch has no new arc, and no warning is open.
pub(super) fn asks_for_point(world: &BddWorld) {
    expect::status(world, &[ASKS_POINT]);
    no_warning(world);
    added(world, 0);
}

/// The command ended without a new arc.
pub(super) fn ended_empty(world: &BddWorld) {
    expect::status(world, &["Ready"]);
    expect::panel_open(world, &[TOOL], false);
    added(world, 0);
}
