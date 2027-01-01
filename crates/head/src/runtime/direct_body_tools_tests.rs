// SPDX-License-Identifier: GPL-2.0-only
//! Zero Transforms on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const COMMAND: &str = "Surface.ZeroTransforms";

/// A box from (0, 0) to (2, 1) that moved 1 mm along X.
fn moved_box() -> Runtime {
    let mut rt = runtime_over_box();
    let shift = json!({ "type": "freeDrag", "x": "1 mm" });
    let moved = json!({
        "kind": "moveBody", "args": { "bodyIndex": 0, "operations": [shift] }
    });
    call_wire(&mut rt, "features.add", moved);
    frame(&mut rt);
    rt
}

fn transform(rt: &mut Runtime) -> Value {
    call_wire(rt, "objectTransforms.get", json!({}))["transforms"][0].clone()
}

fn assert_x(rt: &mut Runtime, expected: f64) {
    let found = transform(rt);
    let x = found["translation"][0].as_f64().expect("a number");
    assert!((x - expected).abs() < 1.0e-9, "{found}, not {expected}");
}

fn click(rt: &mut Runtime, at: [f64; 3]) -> bool {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    let taken = rt.try_route_evaluation_click(pixel, false);
    frame(rt);
    taken
}

#[test]
fn a_click_changes_a_body_and_the_tool_stays_until_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = moved_box();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    assert!(rt.shell.property_panel().active_spec().is_none());
    assert!(rt.status_message().starts_with("Zero Transforms: Select"));
    assert!(click(&mut rt, [1.0, 0.5, 0.5]));
    assert_x(&mut rt, 0.0);
    assert_eq!(rt.status_message(), "Zero Transforms: 1 body");
    assert!(click(&mut rt, [2.5, 0.5, 0.5]), "a click beside the body");
    assert!(rt.status_message().starts_with("Zero Transforms: Select"));
    rt.escape_active_interaction();
    assert!(!click(&mut rt, [1.0, 0.5, 0.5]));
}

#[test]
fn a_selected_body_changes_at_the_start() {
    let _lease = crate::test_context::acquire();
    let mut rt = moved_box();
    assert_x(&mut rt, 0.1);
    call_wire(
        &mut rt,
        "model.select",
        json!({ "refs": ["body/0"], "mode": "replace" }),
    );
    rt.start_command(COMMAND).unwrap();
    assert_x(&mut rt, 0.0);
    assert!(!click(&mut rt, [1.0, 0.5, 0.5]), "the tool does not wait");
}

#[test]
fn a_new_command_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = moved_box();
    rt.start_command(COMMAND).unwrap();
    rt.start_command("Inspect.DynamicSection").unwrap();
    assert!(rt.frame.direct_body_pick.0.is_none());
}

/// A box of 2 by 1 cm, which is a surface and not a solid.
fn surface_box() -> Runtime {
    let mut rt = runtime_over_box();
    let size = json!({ "shape": "cube", "width": "10 mm", "depth": "10 mm", "height": "10 mm" });
    let made = json!({ "kind": "surfacePrimitive", "args": size });
    call_wire(&mut rt, "features.add", made);
    frame(&mut rt);
    rt
}

fn sizes(rt: &mut Runtime) -> Vec<f64> {
    let bodies = call_wire(rt, "body.list", json!({}));
    let key = bodies["bodies"][1]["key"].clone();
    let range = call_wire(rt, "body.rangeBox", json!({ "bodyKey": key }));
    let at = |corner: &str, axis: usize| range[corner][axis].as_f64().expect("a number");
    (0..3)
        .map(|axis| at("max", axis) - at("min", axis))
        .collect()
}

#[test]
fn typed_factors_change_the_selected_surface_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = surface_box();
    rt.start_command("Surface.ScaleNonProportional").unwrap();
    frame(&mut rt);
    assert!(rt.shell.property_panel().active_spec().is_none());
    assert!(
        rt.status_message()
            .ends_with("Enter SCALES (x, y, z) (ABS)")
    );
    assert!(rt.submit_repl_line("2 1 0.5").error.contains("select"));
    let picked = json!({ "refs": ["body/1"], "mode": "replace" });
    call_wire(&mut rt, "model.select", picked);
    assert!(rt.submit_repl_line("2 0 1").error.contains("not 0"));
    assert_eq!(rt.submit_repl_line("2 1 0.5").error, "");
    let gaps = |found: Vec<f64>, size: [f64; 3]| {
        let gaps = found.iter().zip(size).map(|(a, b)| (a - b).abs());
        gaps.fold(0.0, f64::max)
    };
    assert!(gaps(sizes(&mut rt), [2.0, 1.0, 0.5]) < 1.0e-5);
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert!(gaps(sizes(&mut rt), [1.0; 3]) < 1.0e-5);
    rt.escape_active_interaction();
    assert!(!rt.frame.direct_body_pick.is_running());
}

/// The name "Scale" is also a sketch tool, which cannot start without a sketch.
#[test]
fn one_typed_factor_changes_all_three_sizes() {
    let _lease = crate::test_context::acquire();
    let mut rt = surface_box();
    assert_eq!(rt.submit_repl_line("Scale").error, "");
    assert!(rt.status_message().ends_with("Enter SCALE (ABS)"));
    let picked = json!({ "refs": ["body/1"], "mode": "replace" });
    call_wire(&mut rt, "model.select", picked);
    for refused in ["0", "2 1"] {
        let error = rt.submit_repl_line(refused).error;
        assert!(error.contains("1 number that is not 0"), "{error}");
    }
    assert!(
        sizes(&mut rt)
            .iter()
            .all(|size| (size - 1.0).abs() < 1.0e-5)
    );
    assert_eq!(rt.submit_repl_line("r 2").error, "");
    let found = sizes(&mut rt);
    assert!(
        found.iter().all(|size| (size - 2.0).abs() < 1.0e-5),
        "{found:?}"
    );
}

/// The plane is turned 90 degrees about Z, thus its X axis is the Y axis of the part.
#[test]
fn a_scale_with_an_active_plane_goes_along_its_axes() {
    let _lease = crate::test_context::acquire();
    let mut rt = surface_box();
    let plane = json!({
        "kind": "fixed-frame", "origin": [0.0, 0.0, 0.0],
        "xaxis": [0.0, 1.0, 0.0], "yaxis": [-1.0, 0.0, 0.0],
    });
    call_wire(&mut rt, "workPlanes.create", plane);
    frame(&mut rt);
    rt.start_command("Surface.ToggleConstructionPlane").unwrap();
    frame(&mut rt);
    let before = sizes(&mut rt);
    let first = json!({ "refs": ["body/1"], "mode": "replace" });
    call_wire(&mut rt, "model.select", first);
    rt.start_command("Surface.ScaleNonProportional").unwrap();
    assert_eq!(rt.submit_repl_line("3 1 1").error, "");
    let after = sizes(&mut rt);
    assert!((after[1] - 3.0 * before[1]).abs() < 1e-5, "{after:?}"); // tol:test
    assert!((after[0] - before[0]).abs() < 1e-5, "{after:?}"); // tol:test
}
