// SPDX-License-Identifier: GPL-2.0-only
//! The options of a curve tool on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_rectangle, selection},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn curve_tool() -> Runtime {
    let mut rt = runtime_over_rectangle();
    rt.start_command("Surface.CvCurve").unwrap();
    frame(&mut rt);
    rt
}

fn switch_on(rt: &mut Runtime, field: &str) {
    rt.apply_panel_field_change(field, PanelValue::Toggle(true));
    frame(rt);
}

fn features(rt: &Runtime) -> usize {
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    part.document().features().features().len()
}

#[test]
fn next_curve_makes_a_curve_and_waits_for_the_points_of_another_one() {
    let mut rt = curve_tool();
    for count in [1, 2] {
        for corner in [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]] {
            click_at(&mut rt, corner);
        }
        rt.apply_panel_field_change(NEXT_CURVE, PanelValue::Toggle(true));
        frame(&mut rt);
        assert_eq!(features(&rt), count, "{}", rt.status_message);
        assert!(selection(&rt, POINTS).is_empty());
    }
}

#[test]
fn guidelines_connect_the_points_only_while_the_option_is_on() {
    let mut rt = curve_tool();
    for corner in [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]] {
        click_at(&mut rt, corner);
    }
    assert!(rt.guideline_points().is_empty());
    switch_on(&mut rt, GUIDELINES);
    let points = rt.guideline_points();
    let [a, b, c] = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]];
    assert_eq!(rt.guidelines(&points), [[a, b], [b, c]]);
}

/// Two points of a curve at 0.01 cm are nearer than the radius of a click.
#[test]
fn the_chooser_puts_the_other_point_in_the_place_of_the_clicked_one() {
    let mut rt = curve_tool();
    for x in [0.5, 0.51] {
        let args = json!({ "points": [[x, 0.5, 0], [1, 2, 0]], "degree": 1 });
        call_wire(
            &mut rt,
            "features.add",
            json!({ "kind": "cvCurve", "args": args }),
        );
    }
    rt.start_command("Surface.CvCurve").unwrap();
    frame(&mut rt);
    click_at(&mut rt, [0.5, 0.5]);
    assert!(rt.point_chooser_cue().is_none(), "the option is off");
    rt.store_items(POINTS, Vec::new()).unwrap();
    switch_on(&mut rt, PICK_CHOOSER);
    click_at(&mut rt, [0.5, 0.5]);
    let cue = rt.point_chooser_cue().expect("two points");
    assert!(
        cue.list_open && cue.candidates.len() == 2,
        "{:?}",
        cue.candidates
    );
    assert!(cue.candidates[0].contains("mm"), "{:?}", cue.candidates);
    let clicked = selection(&rt, POINTS);
    let other = 1 - cue.active;
    rt.use_sketch_pick_cue(GuiPickCueChoice::Choose(other))
        .unwrap();
    let chosen = selection(&rt, POINTS);
    assert!(chosen.len() == 1 && chosen != clicked, "{chosen:?}");
    assert!(rt.point_chooser_cue().is_none());
}
