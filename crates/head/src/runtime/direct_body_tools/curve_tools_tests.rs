// SPDX-License-Identifier: GPL-2.0-only
//! The curve tools without options on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A part with one curve for each list of CVs. The curves are beside the box of the fixture.
fn with_curves(kind: &str, curves: &[Value]) -> Runtime {
    let mut rt = runtime_over_box();
    for points in curves {
        let degree = points.as_array().expect("points").len().min(4) - 1;
        let args = json!({ "degree": degree, "points": points });
        call_wire(
            &mut rt,
            "features.add",
            json!({ "kind": kind, "args": args }),
        );
    }
    frame(&mut rt);
    rt
}

fn curves(rt: &mut Runtime) -> Vec<Value> {
    let listed = call_wire(rt, "body.list", json!({}));
    let bodies = listed["bodies"].as_array().expect("bodies").iter();
    bodies.filter(|body| body["faces"] == 0).cloned().collect()
}

fn names(rt: &mut Runtime) -> Vec<String> {
    let curves = curves(rt).into_iter();
    let mut names: Vec<_> = curves
        .map(|body| body["name"].as_str().expect("a name").to_owned())
        .collect();
    names.sort_unstable();
    names
}

fn select_curves(rt: &mut Runtime) {
    let refs: Vec<_> = curves(rt)
        .iter()
        .map(|body| format!("body/{}", body["index"]))
        .collect();
    call_wire(
        rt,
        "model.select",
        json!({ "refs": refs, "mode": "replace" }),
    );
}

fn click(rt: &mut Runtime, at: [f64; 3]) {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    assert!(rt.try_route_evaluation_click(pixel, false), "{at:?}");
    frame(rt);
}

fn undo(rt: &mut Runtime) {
    call_wire(rt, "transaction.undo", json!({}));
}

#[test]
fn selected_curves_break_at_their_inflections_as_one_step() {
    let _lease = crate::test_context::acquire();
    let bow = json!([[0, 2, 0], [1, 3, 0], [2, 1, 0], [3, 2, 0]]);
    let mut rt = with_curves("cvCurve", &[bow]);
    select_curves(&mut rt);
    rt.start_command("Surface.BreakAtInflections").unwrap();
    assert_eq!(curves(&mut rt).len(), 2, "{}", rt.status_message());
    assert_eq!(names(&mut rt), ["Srf1_1", "Srf1_2"]);
    undo(&mut rt);
    assert_eq!(names(&mut rt), ["Srf1"]);
}

#[test]
fn clicked_curves_divide_where_they_cross_after_enter() {
    let _lease = crate::test_context::acquire();
    let across = json!([[0, 2, 0], [3, 2, 0]]);
    let up = json!([[1, 1.5, 0], [1, 3, 0]]);
    let mut rt = with_curves("cvCurve", &[across, up]);
    rt.start_command("Surface.IntersectAndDetach").unwrap();
    assert!(rt.shell.property_panel().active_spec().is_none());
    click(&mut rt, [2.0, 2.0, 0.0]);
    click(&mut rt, [1.0, 2.6, 0.0]);
    assert_eq!(rt.picked_curves().unwrap().len(), 2);
    assert!(rt.confirm_curve_tool());
    assert_eq!(curves(&mut rt).len(), 4, "{}", rt.status_message());
    assert!(!rt.confirm_curve_tool(), "the tool has its curves");
}

#[test]
fn a_curve_without_an_inflection_stays_and_the_status_tells_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_curves("cvCurve", &[json!([[0, 2, 0], [1, 3, 0], [2, 2, 0]])]);
    select_curves(&mut rt);
    rt.start_command("Surface.BreakAtInflections").unwrap();
    assert!(rt.status_message().contains("no inflections found"));
    assert_eq!(curves(&mut rt).len(), 1);
}

#[test]
fn sections_go_on_the_layers_of_their_axes() {
    let _lease = crate::test_context::acquire();
    let in_x = |x: f64| json!([[x, 0, 0], [x, 1, 1], [x, 2, 0]]);
    let in_z = json!([[0, 0, 5], [1, 1, 5], [2, 0, 5]]);
    let twisted = json!([[0, 0, 0], [1, 2, 0], [2, 0, 1], [3, 1, 0]]);
    let mut rt = with_curves("cvCurve", &[in_x(0.0), in_x(1.0), in_z, twisted]);
    select_curves(&mut rt);
    rt.start_command("Surface.SortSections").unwrap();
    assert!(rt.status_message().ends_with("3 curves sorted, 1 skipped"));
    select_curves(&mut rt);
    rt.start_command("Surface.SortSections").unwrap();
    let listed = call_wire(&mut rt, "collections.list", json!({}));
    let layers = listed["collections"].as_array().expect("layers").iter();
    let found: Vec<_> = layers
        .map(|it| (it["name"].clone(), it["bodyKeys"].as_array().map(Vec::len)))
        .collect();
    assert_eq!(
        found,
        [
            (json!("sections_X"), Some(2)),
            (json!("sections_Z"), Some(1))
        ]
    );
}

fn first_feature_points(rt: &Runtime, id: u64) -> [[f64; 3]; 2] {
    let part = rt.workspace.active_document().and_then(|it| it.as_part());
    part.expect("a part")
        .document()
        .extendable_ends(id)
        .unwrap()
}

#[test]
fn each_click_adds_a_point_to_the_last_curve_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_curves("editPointCurve", &[json!([[0, 2, 0], [1, 2, 0]])]);
    let id = curves(&mut rt)[0]["featureId"].as_u64().unwrap();
    rt.start_command("Surface.CurveAddPoints").unwrap();
    click(&mut rt, [1.0, 2.0, 0.0]);
    click(&mut rt, [2.0, 2.5, 0.0]);
    click(&mut rt, [3.0, 2.0, 0.0]);
    let [start, end] = first_feature_points(&rt, id);
    assert!(
        start[0].abs() < 1e-9 && (end[0] - 3.0).abs() < 0.05,
        "{end:?}"
    );
    undo(&mut rt);
    let [_, end] = first_feature_points(&rt, id);
    assert!((end[0] - 2.0).abs() < 0.05, "{end:?}");
    rt.escape_active_interaction();
    assert!(rt.frame.curve_tools.running.is_none());
}

#[test]
fn add_points_tells_why_it_has_no_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_curves("cvCurve", &[]);
    rt.start_command("Surface.CurveAddPoints").unwrap();
    assert!(
        rt.status_message()
            .ends_with("No active curve to add points to.")
    );
    let circle = json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "2 cm" });
    call_wire(
        &mut rt,
        "features.add",
        json!({ "kind": "keypointCurve", "args": circle }),
    );
    rt.start_command("Surface.CurveAddPoints").unwrap();
    assert!(
        rt.status_message()
            .ends_with("closed curves cannot be extended")
    );
}

#[test]
fn a_click_on_the_arrow_reverses_the_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_curves("cvCurve", &[json!([[0, 2, 0], [2, 2, 0]])]);
    rt.start_command("Surface.ReverseCurve").unwrap();
    assert!(rt.status_message().contains("Select an object to examine"));
    click(&mut rt, [0.5, 2.0, 0.0]);
    let way = |rt: &Runtime| rt.frame.curve_tools.shown.as_ref().unwrap().place[1][0];
    assert!((way(&rt) - 1.0).abs() < 1e-9);
    let mut state = Default::default();
    rt.show_curve_direction(&mut state);
    assert_eq!(state.gizmo_lines.len(), 2, "the arrow and its head");
    click(&mut rt, [1.0, 2.0, 0.0]);
    assert!((way(&rt) + 1.0).abs() < 1e-9, "{}", rt.status_message());
    undo(&mut rt);
    select_curves(&mut rt);
    rt.start_command("Surface.ReverseCurve").unwrap();
    assert!(rt.status_message().ends_with("1 curve reversed"));
}

#[test]
fn enter_goes_to_the_tool_that_waits_for_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_curves("cvCurve", &[json!([[0, 2, 0], [2, 2, 0]])]);
    rt.start_command("Surface.SortSections").unwrap();
    assert!(rt.confirm_curve_tool());
    assert!(rt.status_message().contains("press Enter"));
    rt.start_command("Surface.CurveAddPoints").unwrap();
    assert!(!rt.confirm_curve_tool(), "this tool has no last step");
}
