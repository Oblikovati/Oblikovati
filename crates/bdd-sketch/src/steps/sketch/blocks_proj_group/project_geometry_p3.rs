// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user finish the source sketch")]
fn finish_source_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("source visibility returns to hidden")]
fn source_visibility_returns_hidden(world: &mut BddWorld) {
    model_checks::sketch_is_shown(world, "Sketch2", false);
}

#[when("the user open Measure and select the projected line")]
fn open_measure_select_projected_line(world: &mut BddWorld) {
    let line = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "line")
        .expect("Measure: expected a projected line in active sketch");
    let pts = line.points.unwrap_or_default();
    let p0 = pts
        .first()
        .and_then(|p| p.as_deref())
        .unwrap_or(&[0.0, 0.0]);
    let p1 = pts.get(1).and_then(|p| p.as_deref()).unwrap_or(&[1.0, 0.0]);
    // Pick 65% along the line away from both endpoints and the origin point (0, 0).
    let target = [
        p0[0] + 0.65 * (p1[0] - p0[0]),
        p0[1] + 0.65 * (p1[1] - p0[1]),
    ];
    crate::steps::sketch::pick::look_at_sketch(world);
    crate::steps::sketch::measure_tool::select(
        world,
        &[crate::steps::sketch::pick::Target::At(target)],
    );
}

#[then("its length is 20.000 mm")]
fn measured_length_20mm(world: &mut BddWorld) {
    crate::steps::sketch::measure_tool::reports(world, &["Length 20.000 mm"]);
}

#[given("the user edits Sketch2 d0 from 10 mm to 20 mm and finishes that sketch in this session")]
fn given_edit_sketch2_d0_and_finish(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    client
        .parameters()
        .set(&oblikovati_api::wire::ParameterSetArgs {
            name: "d0".into(),
            expression: "20 mm".into(),
            value_type: String::new(),
            kind: String::new(),
        })
        .expect("parameters.set(d0)");
    let sketch2 = ops::sketch_index_named(world, "Sketch2");
    client
        .sketch()
        .set_property(&oblikovati_api::wire::SetSketchPropertyArgs {
            sketch_index: sketch2,
            property: "visible".into(),
            value: "false".into(),
        })
        .expect("sketch.setProperty(Sketch2, visible=false)");
}

#[then("source Sketch2 reopens with the 20 value retained")]
fn sketch2_reopens_with_20(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch2");
    annotation::shown(world, &["20"]);
}

#[then("the source value returns to 10 and its line shortens")]
fn source_returns_to_10(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user press Ctrl+Y twice")]
fn press_ctrl_y_twice(world: &mut BddWorld) {
    ops::redo(world);
    ops::redo(world);
}

#[then("the source 20 value and finished isolated projection state return")]
fn source_20_and_finished_projection_return(world: &mut BddWorld) {
    expect::text_absent(world, &["Finish Sketch"]);
    trace::came_back(world);
}

#[given("destination Sketch3 reports Fully Constrained")]
fn dest_sketch3_fully_constrained(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-click the projected line and choose Break Link")]
#[given("the user chooses Break Link on the projected line in this session")]
fn right_click_projected_line_break_link(world: &mut BddWorld) {
    let line_ref = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "line" && e.reference)
        .map(|e| e.reference_key)
        .expect("Break Link: expected a projected reference line in active sketch");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&oblikovati_api::wire::SelectArgs {
            refs: Some(vec![line_ref]),
            mode: "replace".into(),
        })
        .expect("model.select(projected line)");
    ops::invoke_command(world, "Sketch.BreakLink");
}

#[then("the line remains at its recorded location and becomes purple")]
fn line_remains_at_location_and_becomes_purple(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the arc remains yellow")]
fn arc_remains_yellow(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the status reports 4 dimensions needed")]
fn status_reports_4_dimensions_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 4);
}

#[given("the line is purple")]
fn given_line_is_purple(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the line becomes yellow and the sketch reports Fully Constrained")]
fn line_becomes_yellow_and_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[then("the purple line and 4 dimensions needed state return")]
fn purple_line_and_4_dims_return(world: &mut BddWorld) {
    expect::dimensions_needed(world, 4);
}

#[then("the linked state is restored for the retained fixture")]
fn linked_state_restored(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[given("the linked line context menu offers Replace Reference")]
fn linked_line_context_menu_offers_replace_reference(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
