// SPDX-License-Identifier: GPL-2.0-only
//! A click finds the item at the cursor, and the panels accept what a click finds (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use oblikovati_command_core::SelectorKind as S;

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const RADIUS: f64 = 0.05;

/// The fixture has a square profile on XY from (1, 0) to (2, 1); the box is 2 cm high.
fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

fn pick(part: &mut Fixture, kind: S, line: [[f64; 3]; 2]) -> Option<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let all = [([0.0, f64::INFINITY], false)];
    let picked = evaluated.pick_item(&part.doc, kind, line, &all, [RADIUS, 0.0]);
    picked.expect("pick")
}

/// Look down at `(x, y)` from above the box.
fn above(x: f64, y: f64) -> [[f64; 3]; 2] {
    [[x, y, 10.0], DOWN]
}

fn sketch_number(part: &Fixture) -> u64 {
    part.doc.sketches().sketches()[0].id().0
}

#[test]
fn each_position_gives_its_own_face() {
    let mut part = box_part();
    let top = pick(&mut part, S::Face, above(1.5, 0.5)).expect("top");
    let same = pick(&mut part, S::Face, above(1.2, 0.8)).expect("top again");
    let side = [[10.0, 0.5, 0.5], [-1.0, 0.0, 0.0]];
    let side = pick(&mut part, S::Face, side).expect("side");
    assert_eq!(top, same);
    assert_ne!(top, side);
    assert_eq!(pick(&mut part, S::Face, above(5.0, 5.0)), None);
}

#[test]
fn a_picked_face_and_a_picked_edge_make_their_feature() {
    let mut part = box_part();
    let edge = pick(&mut part, S::Edge, above(1.5, 0.02)).expect("edge");
    let values = [("edges", selected([&edge])), ("radius", typed("1 mm"))];
    part.panel(Kind::Fillet, &values);
    let mut part = box_part();
    let face = pick(&mut part, S::Face, above(1.5, 0.5)).expect("face");
    let values = [
        ("remove_faces", selected([&face])),
        ("thickness", typed("1 mm")),
    ];
    part.panel(Kind::Shell, &values);
}

#[test]
fn an_edge_behind_the_model_is_not_picked() {
    let mut part = box_part();
    let top = pick(&mut part, S::Edge, above(1.5, 0.02)).expect("top edge");
    let up = [[1.5, 0.02, -10.0], [0.0, 0.0, 1.0]];
    let bottom = pick(&mut part, S::Edge, up).expect("bottom edge");
    assert_ne!(top, bottom);
    assert_eq!(pick(&mut part, S::Edge, above(1.5, 0.5)), None);
    // A click a little outside the border of the model still finds the edge.
    assert_eq!(pick(&mut part, S::Edge, above(1.5, -0.02)), Some(top));
}

#[test]
fn a_vertex_and_a_sketch_point_give_their_coordinates() {
    let mut part = box_part();
    let corner = pick(&mut part, S::Vertex, above(1.98, 0.98)).expect("corner");
    let numbers: Vec<f64> = corner
        .split(',')
        .map(|text| text.parse().unwrap())
        .collect();
    for (found, expected) in numbers.iter().zip([2.0, 1.0, 2.0]) {
        assert!((found - expected).abs() < 1.0e-9, "{corner}");
    }
    let point = pick(&mut part, S::Vertex, above(0.0, 1.01));
    assert_eq!(point.as_deref(), Some("0,1,0"));
}

#[test]
fn a_click_in_a_profile_gives_that_profile() {
    let mut part = fixture();
    let id = sketch_number(&part);
    let profile = pick(&mut part, S::Profile, above(1.5, 0.5));
    assert_eq!(profile, Some(format!("sketch:{id}/profile/0")));
    assert_eq!(pick(&mut part, S::Profile, above(0.5, 0.5)), None);
    let profile = profile.unwrap();
    part.panel(Kind::Extrude, &[("profiles", selected([&profile]))]);
    part.assert_volume(1.0);
}

#[test]
fn an_axis_is_a_line_of_a_sketch() {
    let mut part = fixture();
    let id = sketch_number(&part);
    let axis = pick(&mut part, S::Axis, above(0.02, 0.5));
    assert_eq!(axis, Some(format!("sketch:{id}/entity/9")));
    let curve = pick(&mut part, S::SketchEntity, above(1.5, 0.02));
    assert_eq!(curve, Some(format!("sketch:{id}/entity/5")));
}

#[test]
fn a_selector_for_any_item_takes_the_smallest_item() {
    let mut part = box_part();
    let any = |part: &mut Fixture, x, y| pick(part, S::AnyEntity, above(x, y)).expect("item");
    assert!(any(&mut part, 0.02, 0.5).ends_with("/entity/9"));
    assert!(any(&mut part, 1.5, 0.5).starts_with("face:"));
}

#[test]
fn a_hidden_sketch_is_not_picked() {
    let mut part = fixture();
    let id = part.doc.sketches().sketches()[0].id();
    part.doc
        .edit_sketches_and_parameters(|sketches, _, _, _| {
            sketches.set_visible(id, false).unwrap();
            Ok(())
        })
        .unwrap();
    assert_eq!(pick(&mut part, S::Profile, above(1.5, 0.5)), None);
}

#[test]
fn a_body_and_a_planar_face_are_picked_where_the_user_clicks() {
    let mut part = box_part();
    assert_eq!(
        pick(&mut part, S::Body, above(1.5, 0.5)).as_deref(),
        Some("body/0")
    );
    assert_eq!(pick(&mut part, S::Body, above(4.0, 0.5)), None);
    let plane = pick(&mut part, S::WorkPlane, above(1.5, 0.5)).expect("planar face");
    let face = pick(&mut part, S::Face, above(1.5, 0.5));
    assert_eq!(face, Some(plane));
}
