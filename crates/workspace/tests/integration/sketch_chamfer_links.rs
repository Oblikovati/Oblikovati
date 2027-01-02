// SPDX-License-Identifier: GPL-2.0-only
//! The dimensions of a chamfer follow other ones: the second equal distance the first one, and the
//! sizes of a new corner those of the first corner (#4430).

use crate::sketch_bench::SketchBench;
use oblikovati_api::wire::METHOD_PARAMETERS_LIST;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use serde_json::json;

fn square(bench: &mut SketchBench) -> Vec<u64> {
    bench.add("rectangle", json!({"points": [[0, 0], [4, 4]]}));
    let lines = bench.of_kind("line").into_iter();
    lines.map(|line| line["id"].as_u64().expect("id")).collect()
}

fn chamfer(bench: &mut SketchBench, sides: [u64; 2], equal: bool) {
    let ws = &mut bench.workspace;
    ws.start_command_in_repl("Sketch.Chamfer", ToolLaunchMode::Create)
        .expect("the chamfer tool");
    let picks = PanelValue::Selection(sides.map(|id| id.to_string()).to_vec());
    let distance = PanelValue::Expression("1 mm".into());
    let fields = [
        ("equal", PanelValue::Toggle(equal)),
        ("primary", distance),
        ("entities", picks),
    ];
    for (field, value) in fields {
        ws.edit_active_tool_field(field, value);
    }
    ws.commit_active_tool(false).expect("a chamfer");
}

/// The name and the expression of each parameter, in their order.
fn sizes(bench: &mut SketchBench) -> Vec<(String, String)> {
    let listed = bench.ok(METHOD_PARAMETERS_LIST, json!({}));
    let all = listed["parameters"].as_array().expect("parameters").iter();
    let text = |it: &serde_json::Value, key: &str| it[key].as_str().expect(key).to_owned();
    all.map(|it| (text(it, "name"), text(it, "expression")))
        .collect()
}

fn corners(equal: bool) -> Vec<(String, String)> {
    let mut bench = SketchBench::open();
    let sides = square(&mut bench);
    chamfer(&mut bench, [sides[0], sides[1]], equal);
    chamfer(&mut bench, [sides[2], sides[3]], equal);
    sizes(&mut bench)
}

#[test]
fn the_second_equal_distance_follows_the_first_one() {
    let made = corners(false);
    assert_eq!(made.len(), 4, "{made:?}");
    for corner in made.chunks(2) {
        assert_eq!((corner[0].1.as_str(), &corner[1].1), ("1 mm", &corner[0].0));
    }
}

#[test]
fn equal_corners_follow_the_first_corner() {
    let made = corners(true);
    let [first, second, third, fourth] = made.as_slice() else {
        panic!("expected four sizes, got {made:?}");
    };
    assert_eq!(
        (&second.1, &third.1, &fourth.1),
        (&first.0, &first.0, &third.0)
    );
}
