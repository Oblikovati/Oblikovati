// SPDX-License-Identifier: GPL-2.0-only
//! The sketch curves that the steps "the user creates ..." of the viewport suite name (#4401).

use super::super::{
    dimensions_group::annotation,
    primitives_group::rect_tool,
    shared::{ensure_active_sketch, seed_line},
    splines_ellipse_group::ellipse_draw,
    trace::note_start,
};
use super::{
    Side, Target, click, look_at_area, look_at_sketch, rounded, screen_sketch, shapes::part_of,
};
use crate::{mm_point, steps::expect, world::BddWorld};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, SketchRectangleArgs,
};

/// A rectangle of 40 mm by 30 mm from the origin, with its two size dimensions.
///
/// # Example
/// `pick::seed_rectangle(world)`
pub(in crate::steps::sketch) fn seed_rectangle(world: &mut BddWorld) {
    let sketch_index = ensure_active_sketch(world);
    let size = SketchRectangleArgs {
        sketch_index,
        width: "40 mm".into(),
        height: "30 mm".into(),
    };
    let client = world.client().expect("wire client");
    client.sketch().rectangle(&size).expect("sketch.rectangle");
}

/// Two corners in centimeters. No edge is on an axis, and the first side is the top one in the Front
/// view.
const DRAWN: [[f64; 2]; 2] = [[0.5, 3.5], [4.5, 0.5]];

/// The top side of the drawn rectangle in the Front view, in centimeters.
pub(in crate::steps::sketch) const DRAWN_TOP: [[f64; 2]; 2] =
    [DRAWN[0], [DRAWN[1][0], DRAWN[0][1]]];

/// Between the top side and the text of its dimension, in pixels.
const ABOVE_TOP: i16 = 44;

/// Draw a rectangle with the Two Point Rectangle command and leave the command. The two sides of each
/// pair are Parallel, and the first side is Horizontal.
///
/// # Example
/// `pick::draw_rectangle(world)`
pub(in crate::steps::sketch) fn draw_rectangle(world: &mut BddWorld) {
    ensure_active_sketch(world);
    rect_tool::start(world, rect_tool::TWO_POINT);
    look_at_area(world, [2.5, 2.0], 6.0);
    let [first, opposite] = DRAWN;
    click(world, Target::At(first));
    rect_tool::asks_for_second(world, rect_tool::TWO_POINT);
    click(world, Target::At(opposite));
    rect_tool::asks_for_first(world);
    rect_tool::leave(world);
    note_start(world);
}

/// Measure the top side with General Dimension, accept the value, and leave the command.
///
/// # Example
/// `pick::dimension_top_side(world)`
pub(in crate::steps::sketch) fn dimension_top_side(world: &mut BddWorld) {
    annotation::start_tool(world);
    click(world, Target::Edge(Side::Top));
    expect::status(world, &["Click the place of the text"]);
    let top = screen_sketch(world).0.edge_line(Side::Top);
    let [x, y] = rounded(part_of(top.expect("top side"), 0.5));
    let placed = world.click_at([x, y - ABOVE_TOP]);
    placed.expect("click the place of the text");
    annotation::type_value(world, "");
    rect_tool::leave(world);
}

/// The drawn rectangle, and a horizontal line that crosses its two vertical sides.
///
/// # Example
/// `pick::seed_crossed_rectangle(world)`
pub(in crate::steps::sketch) fn seed_crossed_rectangle(world: &mut BddWorld) {
    draw_rectangle(world);
    // A click on a part of the line and a check of its color must be away from the crossings.
    seed_line(world, [-12.0, 14.0], [68.0, 14.0]);
    look_at_sketch(world);
    note_start(world);
}

/// An ellipse of 40 mm by 20 mm around the origin, with a Horizontal relation on its long axis.
///
/// # Example
/// `pick::seed_level_ellipse(world)`
pub(in crate::steps::sketch) fn seed_level_ellipse(world: &mut BddWorld) {
    let ellipse = AddSketchEntityArgs {
        kind: "ellipse".into(),
        points: Some(vec![mm_point([0.0, 0.0])]),
        axis: Some(vec![1.0, 0.0]),
        major_radius: "20 mm".into(),
        minor_radius: "10 mm".into(),
        ..Default::default()
    };
    let ellipse = add(world, ellipse);
    relate(world, "horizontal", vec![ellipse]);
    // The contract gives only the center of an ellipse, thus the later steps find its size here.
    let kv = &mut world.sketch.kv;
    kv.insert(ellipse_draw::FIXTURE.into(), ellipse_draw::DRAWN.into());
}

fn relate(world: &mut BddWorld, kind: &str, entities: Vec<u64>) {
    let relation = AddConstraintArgs {
        sketch_index: ensure_active_sketch(world),
        kind: kind.into(),
        entities: Some(entities),
        ..Default::default()
    };
    let added = world
        .client()
        .expect("wire client")
        .constrain()
        .add(&relation);
    added.unwrap_or_else(|cause| panic!("constrain.add({kind}): {cause}"));
}

/// A circle on the right of the other shapes.
///
/// # Example
/// `pick::seed_circle(world)`
pub(in crate::steps::sketch) fn seed_circle(world: &mut BddWorld) {
    let circle = AddSketchEntityArgs {
        kind: "circle".into(),
        points: Some(vec![mm_point([70.0, 15.0])]),
        radius: "10 mm".into(),
        ..Default::default()
    };
    add(world, circle);
    look_at_sketch(world);
    note_start(world);
}

/// A separate line.
///
/// # Example
/// `pick::seed_separate_line(world)`
pub(in crate::steps::sketch) fn seed_separate_line(world: &mut BddWorld) {
    seed_line(world, [-20.0, 5.0], [20.0, 5.0]);
}

/// An arc with a radius of 20 mm, and its radius dimension.
///
/// # Example
/// `pick::seed_dimensioned_arc(world)`
pub(in crate::steps::sketch) fn seed_dimensioned_arc(world: &mut BddWorld) {
    seed_dimensioned_arc_at(world, [0.0, 0.0]);
}

/// The end of an arc of 70 degrees. The leader touches the arc at 45 degrees, thus the middle of the
/// arc is a place of the arc only.
/// The text of the radius, from the center. The leader is steep: at the usual 45 degrees the rounded
/// pixels decide at which side of the text it starts.
const TEXT_MM: [f64; 2] = [19.5, 27.8];
const ARC_END_MM: [f64; 2] = [6.840_403, 18.793_852];

/// The dimensioned arc with its center at `center`, in millimetres.
///
/// # Example
/// `pick::seed_dimensioned_arc_at(world, [70.0, 0.0])`
pub(in crate::steps::sketch) fn seed_dimensioned_arc_at(world: &mut BddWorld, center: [f64; 2]) {
    let [x, y] = center;
    let places = [
        [x, y],
        [x + 20.0, y],
        [x + ARC_END_MM[0], y + ARC_END_MM[1]],
    ];
    let arc = AddSketchEntityArgs {
        kind: "arc".into(),
        points: Some(places.map(mm_point).to_vec()),
        ccw: true,
        ..Default::default()
    };
    let arc = add(world, arc);
    let radius = AddDimensionArgs {
        sketch_index: ensure_active_sketch(world),
        kind: "radius".into(),
        entities: Some(vec![arc]),
        expression: "20 mm".into(),
        text_point: Some(
            [x + TEXT_MM[0], y + TEXT_MM[1]]
                .map(|part| part / 10.0)
                .into(),
        ),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    client
        .dimension()
        .add(&radius)
        .expect("dimension.add(radius)");
    note_start(world);
}

fn add(world: &mut BddWorld, shape: AddSketchEntityArgs) -> u64 {
    let sketch_index = ensure_active_sketch(world);
    let args = AddSketchEntityArgs {
        sketch_index,
        ..shape
    };
    let client = world.client().expect("wire client");
    let added = client.sketch().add_entity(&args);
    added.expect("sketch.addEntity").entity_id
}
