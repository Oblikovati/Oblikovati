// SPDX-License-Identifier: GPL-2.0-only

//! The marks where Split divides a curve (#4430).

use super::sketch_tool_input_tests::{Runtime, click, entities, frame, hover, open_sketch, pixel};

/// A level line that a second line crosses at the origin, with the active Split command.
fn crossed_lines() -> Runtime {
    let mut rt = open_sketch();
    for ends in [[[-3.0, 0.0], [3.0, 0.0]], [[0.0, -2.0], [0.0, 2.0]]] {
        rt.start_command("Sketch.Line").expect("line tool");
        ends.iter().for_each(|end| click(&mut rt, *end));
        rt.start_command("Tool.Cancel").expect("end of the chain");
    }
    rt.start_command("Sketch.Split").expect("split tool");
    frame(&mut rt);
    rt
}

/// The middle of each named cross.
fn marks(rt: &Runtime) -> Vec<[i32; 2]> {
    let lines = rt.build_frame_commands().gizmo_lines.into_iter();
    let named = lines.filter(|(_, _, label)| label == "Intersection");
    named
        .map(|(ends, ..)| [0, 1].map(|axis| (ends[0][axis] + ends[1][axis]) / 2))
        .collect()
}

#[test]
fn the_marks_show_the_crossing_before_and_after_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = crossed_lines();
    let crossing = pixel(&rt, [0.0, 0.0]);
    let is_marked = |rt: &Runtime| {
        let found = marks(rt);
        let is_near = |at: &[i32; 2]| (0..2).all(|axis| (at[axis] - crossing[axis]).abs() <= 1);
        found.len() == 1 && found.iter().all(is_near)
    };
    hover(&mut rt, [2.0, 0.0]);
    assert!(is_marked(&rt), "{:?}", marks(&rt));
    hover(&mut rt, [2.0, -1.5]);
    assert!(marks(&rt).is_empty(), "free place");

    hover(&mut rt, [2.0, 0.0]);
    click(&mut rt, [2.0, 0.0]);
    frame(&mut rt);
    assert_eq!(entities(&mut rt, "line").len(), 3);
    assert!(is_marked(&rt), "{:?}", marks(&rt));
    hover(&mut rt, [2.0, -1.5]);
    assert!(is_marked(&rt), "the result stays, got {:?}", marks(&rt));
    hover(&mut rt, [-2.0, 0.0]);
    let next = pixel(&rt, [-2.0, 0.0]);
    assert!((marks(&rt)[0][0] - next[0]).abs() <= 1, "next curve");
    rt.start_command("Tool.Cancel").expect("end of Split");
    frame(&mut rt);
    assert!(marks(&rt).is_empty(), "no command");
}
