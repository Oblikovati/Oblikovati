// SPDX-License-Identifier: GPL-2.0-only
//! Sections of complete bodies at planes in several directions (#4405).

use crate::features::test_args_fixture::{Fixture, fixture};
use serde_json::json;

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];

/// A pipe along X from X = 0 to 10 cm with a radius of 2 cm, and the key of its body.
fn part_with_pipe() -> (Fixture, Vec<String>) {
    let mut part = fixture();
    let pipe = json!({ "shape": "cylinder", "radius": "2 cm", "height": "10 cm",
        "position": [0, 0, 0], "axis": [1, 0, 0] });
    part.add("surfacePrimitive", pipe);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let first = evaluated
        .first_dynamic_section(&part.doc, &[], Default::default())
        .unwrap();
    let bodies = first.surfaces.unwrap().into_iter();
    (part, bodies.map(|body| body.body_key).collect())
}

#[test]
fn each_plane_has_its_own_direction() {
    let (mut part, bodies) = part_with_pipe();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let planes = [[[3.0, 0.0, 0.0], X], [[0.0, 1.0, 0.0], Y]];
    let sections = evaluated
        .plane_sections(&part.doc, &bodies, &planes, None)
        .unwrap();
    for (axis, [origin, _]) in planes.iter().enumerate() {
        let own = sections.iter().filter(|it| it.plane == axis);
        let mut places = own.flat_map(|it| &it.path).peekable();
        assert!(places.peek().is_some(), "no section at the plane {axis}");
        assert!(places.all(|at| (at[axis] - origin[axis]).abs() < 1e-6));
    }
    assert!(sections.iter().all(|it| it.quills.is_empty()));
    let with_comb = evaluated.plane_sections(&part.doc, &bodies, &planes[..1], Some((1.0, 20)));
    assert!(with_comb.unwrap().iter().all(|it| it.quills.len() == 20));
}

#[test]
fn the_box_goes_around_the_named_bodies_only() {
    let (mut part, bodies) = part_with_pipe();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let [low, high] = evaluated.limits_of(&bodies).unwrap().unwrap();
    for (read, wanted) in [(low, [0.0, -2.0, -2.0]), (high, [10.0, 2.0, 2.0])] {
        let is_near = |axis: usize| (read[axis] - wanted[axis]).abs() < 1e-3;
        assert!((0..3).all(is_near), "{read:?}, not {wanted:?}");
    }
    assert_eq!(evaluated.limits_of(&["4f4b".into()]).unwrap(), None);
}

#[test]
fn a_section_becomes_a_free_cubic_curve_near_it() {
    let (mut part, bodies) = part_with_pipe();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let planes = [[[3.0, 0.0, 0.0], X]];
    let made = evaluated.section_curve_args(&part.doc, &bodies, &planes, 1e-3);
    let made = made.unwrap();
    assert!(!made.is_empty());
    for (args, gap) in made {
        assert!(gap <= 1e-3, "{gap}");
        assert_eq!(args["args"]["degree"], 3);
        for at in args["args"]["points"].as_array().unwrap() {
            assert!((at[0].as_f64().unwrap() - 3.0).abs() < 1e-6, "{at}");
        }
        part.add(args["kind"].as_str().unwrap(), args["args"].clone());
    }
}
