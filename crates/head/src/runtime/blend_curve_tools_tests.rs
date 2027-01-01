// SPDX-License-Identifier: GPL-2.0-only
//! The tools of a blend curve with clicks and keys on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::model_selection::ClickMode;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn add(rt: &mut Runtime, kind: &str, args: Value) -> u64 {
    let made = call_wire(rt, "features.add", json!({ "kind": kind, "args": args }));
    frame(rt);
    made["id"].as_u64().unwrap()
}

fn start(rt: &mut Runtime, tool: &str) {
    rt.start_command(tool).unwrap();
    frame(rt);
}

fn click(rt: &mut Runtime, at: [f64; 2]) {
    click_at(rt, at);
    frame(rt);
    frame(rt);
}

fn ends(rt: &mut Runtime, feature: u64) -> [[f64; 3]; 2] {
    let points = front_part!(rt).unwrap().blend_points(feature).unwrap();
    let points = points.unwrap();
    let points = points.points();
    [points[0], points[points.len() - 1]]
}

fn undo(rt: &mut Runtime) {
    call_wire(rt, "transaction.undo", json!({}));
    frame(rt);
}

#[test]
fn a_click_picks_a_point_and_delete_removes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    let points = json!([[0.2, 0.5, 0.0], [1.0, 0.8, 0.0], [1.8, 0.5, 0.0]]);
    let curve = add(
        &mut rt,
        "editPointCurve",
        json!({ "points": points, "degree": 3 }),
    );
    start(&mut rt, "Surface.PickBlendPoint");
    click(&mut rt, [1.0, 0.8]);
    assert_eq!(rt.selected_model_items(), [format!("blendPoint:{curve}:1")]);
    rt.delete_picked_blend_points().unwrap();
    let left = front_part!(rt).unwrap().blend_points(curve).unwrap();
    assert_eq!(left.unwrap().points().len(), 2);
    assert!(rt.selected_model_items().is_empty());
    undo(&mut rt);
    let back = front_part!(rt).unwrap().blend_points(curve).unwrap();
    assert_eq!(back.unwrap().points().len(), 3);
}

fn assert_near(found: [f64; 3], wanted: [f64; 3]) {
    let gap = (0..3)
        .map(|axis| (found[axis] - wanted[axis]).abs())
        .sum::<f64>();
    assert!(gap < 1e-9, "expected {wanted:?}, got {found:?}");
}

#[test]
fn the_new_master_moves_the_other_curve_and_one_undo_goes_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    let own = json!([[1.0, 0.5, 0.0], [1.8, 0.8, 0.0]]);
    let b = add(
        &mut rt,
        "editPointCurve",
        json!({ "points": own, "degree": 3 }),
    );
    let snap = json!({ "target": { "featureId": b }, "at": "start", "continuity": "g0" });
    let follows = json!([[0.2, 0.5, 0.0], [0.9, 0.5, 0.0]]);
    let follows = json!({ "points": follows, "degree": 3, "endSnap": snap });
    let a = add(&mut rt, "editPointCurve", follows);
    start(&mut rt, "Surface.BlendPointMakeMaster");
    click(&mut rt, [1.0, 0.5]);
    let status = rt.status_message().to_owned();
    assert!(status.contains("follows now"), "{status}");
    let moved = json!([[0.2, 0.5, 0.0], [1.1, 0.9, 0.0]]);
    let edit = json!({ "id": a, "args": { "points": moved } });
    call_wire(&mut rt, "features.edit", edit);
    assert_near(ends(&mut rt, b)[0], [1.1, 0.9, 0.0]);
    undo(&mut rt);
    undo(&mut rt);
    let links = front_part!(rt)
        .unwrap()
        .master_change(&[a, b].into(), (b, 0));
    assert_eq!(links.unwrap().freed.0, a);
}

/// The start of a curve through points holds the end of a bent curve.
fn attached_curve(rt: &mut Runtime) -> [u64; 2] {
    let bent = json!([
        [0.2, 0.2, 0.0],
        [0.4, 0.4, 0.0],
        [0.7, 0.4, 0.0],
        [0.9, 0.5, 0.0]
    ]);
    let parent = add(rt, "cvCurve", json!({ "points": bent, "degree": 3 }));
    let snap = json!({ "target": { "featureId": parent }, "at": "end", "continuity": "g1" });
    let points = json!([[1.0, 0.5, 0.0], [1.4, 0.8, 0.0], [1.8, 0.5, 0.0]]);
    let args = json!({ "points": points, "degree": 3, "startSnap": snap });
    [parent, add(rt, "editPointCurve", args)]
}

fn attachments(rt: &Runtime, curve: u64) -> usize {
    let part = front_part!(rt).unwrap();
    part.blend_attachments(&[curve].into()).unwrap().len()
}

#[test]
fn a_click_frees_an_attached_point_and_one_undo_attaches_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    let [_, curve] = attached_curve(&mut rt);
    start(&mut rt, "Surface.BlendConstraintDetach");
    click(&mut rt, [1.8, 0.5]);
    let status = rt.status_message().to_owned();
    assert!(status.contains("nothing to change"), "{status}");
    click(&mut rt, [0.9, 0.5]);
    assert_eq!(attachments(&rt, curve), 0);
    assert_near(ends(&mut rt, curve)[0], [0.9, 0.5, 0.0]);
    undo(&mut rt);
    assert_eq!(attachments(&rt, curve), 1);
}

#[test]
fn a_click_gives_the_chosen_continuity_to_an_attached_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    let [_, curve] = attached_curve(&mut rt);
    start(&mut rt, "Surface.BlendConstraintContinuity");
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "continuity".into(),
        value: PanelValue::Choice("G2".into()),
    });
    click(&mut rt, [0.9, 0.5]);
    let status = rt.status_message().to_owned();
    assert!(status.contains("continuity G2"), "{status}");
    assert_eq!(attachments(&rt, curve), 1);
}

#[test]
fn a_lock_goes_on_with_a_plane_and_off_without_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    let bent = json!([[0.2, 0.5, 0.0], [1.0, 0.8, 1.0], [1.8, 0.5, 2.0]]);
    let curve = add(
        &mut rt,
        "editPointCurve",
        json!({ "points": bent, "degree": 3 }),
    );
    start(&mut rt, "Surface.BlendCurvePlanarize");
    rt.click_model_item(format!("feature:{curve}"), ClickMode::Replace);
    let refused = rt.commit_curve_lock().unwrap_err();
    assert!(refused.contains("also a plane"), "{refused}");
    rt.click_model_item("origin/plane/xy".into(), ClickMode::Toggle);
    rt.commit_curve_lock().unwrap();
    let last = |rt: &Runtime| {
        front_part!(rt)
            .unwrap()
            .features()
            .features()
            .last()
            .unwrap()
            .id()
            .0
    };
    let flat = last(&rt);
    assert_ne!(flat, curve);
    rt.click_model_item(format!("feature:{flat}"), ClickMode::Replace);
    rt.commit_curve_lock().unwrap();
    assert_eq!(last(&rt), curve);
    let [start, end] = ends(&mut rt, curve);
    assert_near(start, [0.2, 0.5, 0.0]);
    assert_near(end, [1.8, 0.5, 0.0]);
    undo(&mut rt);
    assert_eq!(last(&rt), flat);
}
