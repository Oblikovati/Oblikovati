// SPDX-License-Identifier: GPL-2.0-only
//! The curves of one curvature on a surface, and their options after the file is open again (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                deviation_places::set_camera,
                drawn_panels::{click_place, look_down_at},
            },
            domain_checks::save_close_and_reopen_active_part,
            edit_panel::set_open_choice,
            geometry_probe::{Point3, surface_at},
            locator_text::{assert_browser_row, assert_label_at, assert_label_count, label_middle},
            shared::{add_named_feature, click_ui_widget, list_model_features, start_named_tool},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const TOOL: &str = "Curvature Evaluation";
const WINDOW: &str = "Curvature Control";
const CURVED: &str = "EvaluatedSrf";
const CAMERA_CM: f64 = 30.0;
/// The label of the curves at a mean curvature of 0.02 per mm.
const MEAN: &str = "Mean: 0.02/mm";
/// Where the surface starts to bend.
const AT_BEND: Point3 = [4.5, 5.0, 0.0];

fn start_evaluation(world: &mut BddWorld) {
    start_named_tool(world, TOOL);
    expect::panel_open(world, &[WINDOW], true);
}

#[given("Curvature evaluation is active with Create History on")]
fn given_evaluation_with_history(world: &mut BddWorld) {
    start_evaluation(world);
    expect::widget_checked(world, &["Create History"], true);
}

/// Look at the middle of the surface along its normal, and click it.
fn click_surface(world: &mut BddWorld, name: &str) {
    let (at, normal) = surface_at(world, name, [0.5; 2]);
    let eye = std::array::from_fn(|axis| at[axis] + CAMERA_CM * normal[axis]);
    set_camera(world, eye, at, [0.0, 1.0, 0.0]);
    click_place(world, at);
}

#[when("I evaluate the surface, save the document and reopen it")]
fn when_evaluate_and_reopen(world: &mut BddWorld) {
    let surface = list_model_features(world).remove(0).name;
    click_surface(world, &surface);
    click_ui_widget(world, "OK");
    assert_browser_row(world, "CurvatureEvaluation1");
    save_close_and_reopen_active_part(world);
}

/// The curves have their value, thus the evaluation found the surface again.
#[then("the surface has a curvature evaluation in its construction history")]
fn then_surface_has_evaluation(world: &mut BddWorld) {
    for row in [
        "CurvatureEvaluation1",
        "Curvature Type: Gaussian",
        "Gaussian: 0/mm^2",
    ] {
        assert_browser_row(world, row);
    }
    assert_label_count(world, "Gaussian: 0/mm^2", 1);
}

/// The surface is flat to X = 4 cm, and then it bends up. Its mean curvature goes from 0 to more than
/// 0.02 per mm.
#[given(
    "a curvature evaluation created with Curvature Type Mean, Curvature Value 0.02 and Subdivisions 5"
)]
fn given_mean_evaluation(world: &mut BddWorld) {
    let profile = [[0.0, 0.0], [4.0, 0.0], [5.0, 0.0], [5.0, 1.0], [5.0, 5.0]];
    let row = |y: f64| profile.map(|[x, z]| [x, y, z]);
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, CURVED);
    start_evaluation(world);
    set_open_choice(world, "Curvature Type", "Mean");
    fill_field(world, "Curvature Value", "0.02");
    fill_field(world, "Subdivisions", "5");
    look_down_at(world, [3.0, 5.0, 0.0]);
    click_place(world, [2.0, 5.0, 0.0]);
    assert_label_at(world, MEAN, AT_BEND);
    click_ui_widget(world, "OK");
}

/// A double-click on the label of a locator opens its panel.
#[when("I save the document, reopen it and edit the evaluation")]
fn when_reopen_and_edit(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    look_down_at(world, [3.0, 5.0, 0.0]);
    let at = label_middle(world, MEAN, AT_BEND);
    let pressed = world.double_click_at(at.map(|part| part.round() as i16));
    pressed.unwrap_or_else(|e| panic!("double-click {MEAN:?} at {at:?}: {e}"));
    expect::panel_open(world, &[WINDOW], true);
}

#[then("it shows Curvature Type Mean, Curvature Value 0.02 and Subdivisions 5")]
fn then_options_come_back(world: &mut BddWorld) {
    expect::field_value(world, "Curvature Type", "Mean");
    for (field, expected) in [("Curvature Value", 0.02), ("Subdivisions", 5.0)] {
        let shown = expect::number_in_field(world, field);
        assert_eq!(shown, expected, "{field}");
    }
}
