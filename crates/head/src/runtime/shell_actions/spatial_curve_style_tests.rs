// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::{
    model_selection::ClickMode,
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_box},
    },
};
use oblikovati_api::wire::{
    METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_ENTITIES, METHOD_TRANSACTION_UNDO,
};
use oblikovati_gui::{GuiSketchLineStyle, GuiStyleVaries};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// An open 3D sketch with two lines beside the box, and their numbers.
fn runtime_with_lines() -> (Runtime, Vec<u64>) {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    for x in [4.0, 6.0] {
        let line =
            json!({"sketchIndex": 0, "kind": "line", "points": [[x, -1.0, 0.0], [x, 2.0, 0.0]]});
        call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
    }
    frame(&mut rt);
    let reply = call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    let rows = reply["entities"].as_array().expect("entities").iter();
    let lines = rows.filter(|row| row["kind"] == "line");
    let lines = lines.filter_map(|row| row["id"].as_u64()).collect();
    (rt, lines)
}

fn formats(rt: &Runtime, curves: &[u64]) -> Vec<(bool, String, f64)> {
    let formats = rt.workspace().spatial_curve_formats(curves).into_iter();
    let parts = |it: SketchEntityFormat| {
        let is_red = it.override_color == override_color([255, 0, 0]);
        (is_red, it.line_type.0.into_owned(), it.line_weight)
    };
    formats.map(parts).collect()
}

fn change(
    curves: &[u64],
    style: GuiSketchLineStyle,
    varies: GuiStyleVaries,
) -> GuiSpatialCurveStyle {
    GuiSpatialCurveStyle {
        curves: curves.iter().copied().map(SketchLocalEntityId).collect(),
        style,
        varies,
    }
}

#[test]
fn a_style_goes_to_the_curves_in_one_step_and_a_varying_part_stays() {
    let _lease = crate::test_context::acquire();
    let (mut rt, lines) = runtime_with_lines();
    let document = rt.workspace().active_document_id().expect("part").raw();
    let set = |rt: &mut Runtime, change| {
        let done = rt.run_action(&GuiShellAction::SetSpatialCurveStyle { document, change });
        done.expect("style");
    };
    let red = GuiSketchLineStyle {
        color: Some([255, 0, 0]),
        ..Default::default()
    };
    set(&mut rt, change(&lines[..1], red, Default::default()));
    let dashed = GuiSketchLineStyle {
        line_type: Some("Dashed".into()),
        weight: Some(0.61),
        ..Default::default()
    };
    let color = GuiStyleVaries {
        color: true,
        ..Default::default()
    };
    set(&mut rt, change(&lines, dashed, color));
    let both = [
        (true, "Dashed".into(), 0.61),
        (false, "Dashed".into(), 0.61),
    ];
    assert_eq!(formats(&rt, &lines), both);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, Value::Null);
    let first = [(true, String::new(), 0.0), (false, String::new(), 0.0)];
    assert_eq!(formats(&rt, &lines), first);
}

#[test]
fn a_scale_is_refused_and_changes_nothing() {
    let _lease = crate::test_context::acquire();
    let (mut rt, lines) = runtime_with_lines();
    let document = rt.workspace().active_document_id().expect("part").raw();
    let scaled = GuiSketchLineStyle {
        weight: Some(1.0),
        scale: Some(2.0),
        ..Default::default()
    };
    let change = change(&lines, scaled, Default::default());
    let refused = rt.run_action(&GuiShellAction::SetSpatialCurveStyle { document, change });
    assert!(refused.expect_err("scale").contains("scale 2"));
    assert_eq!(formats(&rt, &lines)[0].2, 0.0);
}

#[test]
fn the_properties_row_of_a_curve_opens_the_window() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = runtime_with_lines();
    let refused = rt.start_command(CURVE_PROPERTIES).expect_err("no curve");
    assert!(refused.contains("expected a selected curve"), "{refused}");
    let at = rt.view_pixel([4.0, 1.2, 0.0]).expect("pixel");
    assert_eq!(rt.select_in_spatial_sketch(at, ClickMode::Keep), Ok(true));
    let rows = rt.spatial_mark_rows();
    let properties = rows.iter().find(|row| row.label == "Properties...");
    let properties = properties.expect("a Properties row").action.clone();
    rt.run_action(&properties).expect("the window");
}
