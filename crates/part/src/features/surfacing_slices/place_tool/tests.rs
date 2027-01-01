// SPDX-License-Identifier: GPL-2.0-only
//! Place Tool through its panel (#4405).
use super::{motion::steps, *};
use crate::{
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, fixture, selected},
    },
    vec3,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;
use serde_json::json;

/// A surface from (0, 0) to (6, 6), and its name.
fn patch() -> (Fixture, String) {
    let mut part = fixture();
    let name = part.add_surface(0.0, 0.0);
    (part, name)
}

fn on() -> PanelValue {
    PanelValue::Toggle(true)
}

fn boxes(part: &mut Fixture) -> Vec<[f64; 6]> {
    let all = part.eval.evaluate(&mut part.doc).unwrap();
    let slots = all.evaluation().ordered_body_slots();
    let boxes = slots.map(|(_, body)| body.bounding_box(all.scope(), all.document_guid()));
    boxes.map(Result::unwrap).collect()
}

fn assert_box(read: [f64; 6], wanted: [f64; 6]) {
    let gap = (0..6).map(|at| (read[at] - wanted[at]).abs());
    let gap = gap.fold(0.0, f64::max);
    assert!(gap < 1e-5, "{read:?}, expected {wanted:?}"); // tol:display
}

/// The sides of the surface go to the planes X = 1 and Z = 2, thus it stands.
#[test]
fn three_points_turn_and_move_the_object() {
    let (mut part, object) = patch();
    let values = [
        ("object", selected([object.as_str()])),
        ("from", selected(["0,0,0", "6,0,0", "0,6,0"])),
        ("picksTargets", on()),
        ("to", selected(["1,2,0", "1,9,0", "1,2,4"])),
    ];
    part.panel(Kind::PlaceTool, &values);
    assert_box(boxes(&mut part)[0], [1.0, 2.0, 0.0, 1.0, 8.0, 6.0]);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let pivots = evaluated.object_pivots(&part.doc, 0).unwrap();
    let is_there = |it: &[f64; 3]| crate::vec3::dist(*it, [1.0, 2.0, 0.0]) < 1e-9; // tol:test
    assert!(pivots.iter().all(is_there), "{pivots:?}");
}

#[test]
fn keep_original_moves_a_copy_and_points_can_stay() {
    let (mut part, object) = patch();
    let values = [
        ("object", selected([object.as_str()])),
        ("from", selected(["0,0,0"])),
        ("picksTargets", on()),
        ("to", selected(["0,10,3"])),
        ("keepOriginal", on()),
        ("deletePoints", PanelValue::Toggle(false)),
    ];
    part.panel(Kind::PlaceTool, &values);
    let all = boxes(&mut part);
    assert_eq!(all.len(), 2);
    assert_box(all[0], [0.0, 0.0, 0.0, 6.0, 6.0, 0.0]);
    assert_box(all[1], [0.0, 10.0, 3.0, 6.0, 16.0, 3.0]);
    let points = part
        .request("workPoints.list", &json!({}))
        .unwrap()
        .to_string();
    assert!(points.contains("10"), "{points}");
}

#[test]
fn points_without_a_direction_are_refused() {
    let (mut part, object) = patch();
    for (from, to, reason) in [
        (
            vec!["0,0,0", "6,0,0", "0,6,0"],
            vec!["0,8,0", "3,8,0", "6,8,0"],
            "collinear",
        ),
        (vec!["0,0,0", "6,0,0"], vec!["1,1,0", "1,1,0"], "coincident"),
        (
            vec!["0,0,0", "6,0,0"],
            vec!["1,1,0"],
            "2 points, as in From",
        ),
    ] {
        let list = |items: Vec<&str>| {
            PanelValue::Selection(items.into_iter().map(str::to_owned).collect())
        };
        let values = [
            ("object", selected([object.as_str()])),
            ("from", list(from)),
            ("picksTargets", on()),
            ("to", list(to)),
        ];
        let refused = part.try_panel(Kind::PlaceTool, &values).unwrap_err();
        assert!(refused.to_string().contains(reason), "{refused}");
    }
}

/// Opposite directions have no plane between them, and the turn is still a half circle.
#[test]
fn opposite_directions_make_a_half_turn() {
    let origin = [0.0; 3];
    let steps = steps(&[origin, [0.0, 2.0, 0.0]], &[origin, [0.0, -5.0, 0.0]]);
    assert_eq!(steps[0]["angle"], "180 deg");
    let axis: [f64; 3] = serde_json::from_value(steps[0]["dir"].clone()).unwrap();
    assert!(axis[1] == 0.0 && vec3::norm(axis) == 1.0, "{axis:?}");
}

#[test]
fn the_panel_goes_from_the_sources_to_the_targets_and_shows_them() {
    let slice = PartFeatureSlice::new(Kind::PlaceTool);
    let mut tool = slice.start_tool_with_parameters(
        ToolLaunchMode::Create,
        ParameterSheet::new(UnitsOfMeasure::default()),
    );
    let shown = |tool: &dyn oblikovati_command_core::InteractiveTool, field: &str| {
        tool.commit_values().get(field).cloned()
    };
    let text = |text: &str| Some(PanelValue::Text(text.into()));
    assert_eq!(tool.prompt(), panel::SELECT_OBJECT);
    assert_eq!(shown(&*tool, "toPlane"), text("0.0000, 0.0000, 10.0000"));
    tool.on_panel_edit("object", selected(["body/0"]));
    assert!(tool.prompt().contains("From"));
    tool.on_panel_edit("from", selected(["1,0,0.5"]));
    assert_eq!(shown(&*tool, "fromOrigin"), text("10.0000, 0.0000, 5.0000"));
    tool.on_panel_edit("next", on());
    assert!(tool.prompt().contains("To"));
    assert!(tool.panel_spec().disabled_fields.contains("fromOrigin"));
    tool.on_panel_edit("reset", on());
    assert_eq!(shown(&*tool, "fromOrigin"), text("0.0000, 0.0000, 10.0000"));
    assert!(tool.prompt().contains("From"));
}
