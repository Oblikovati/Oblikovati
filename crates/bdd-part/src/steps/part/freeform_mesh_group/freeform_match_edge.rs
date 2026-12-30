// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Match Edge (#4405).

use super::{newest_form, select_on_form_with};
use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, edge_keys},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled, click_part_widget,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{BodyEdgeGeometryArgs, BodyInfo, FreeformGetCageArgs};
use std::{path::PathBuf, time::Duration};

const ACHIEVED: &str = "Achieved Tolerance: ";
const RESULT_TIME: Duration = Duration::from_secs(10);

#[when("Match Edge is opened")]
#[given("Match Edge is open")]
#[given("Match Edge is open with no selected edges")]
fn open(world: &mut BddWorld) {
    click_part_widget(world, "Match Edge");
    expect::panel_open(world, &["Match Edge"], true);
}

#[then(
    "edge and target selectors, tolerance fields, continuity controls and Target Chain are displayed"
)]
fn controls_are_shown(world: &mut BddWorld) {
    for text in [
        "Freeform Edge",
        "Target",
        "Target Chain",
        "Tolerance",
        "Tangent",
        "Position",
    ] {
        assert_text_visible(world, text);
    }
    assert_text_visible(world, "Achieved Tolerance: N/A");
}

#[given("a freeform edge and model edge reproduce the captured match relationship")]
fn form_and_model_exist(world: &mut BddWorld) {
    newest_form(world);
    assert_body_count_at_least(world, 2);
}

#[when("the freeform edge and model edge are selected")]
fn select_edges(world: &mut BddWorld) {
    let target = format!("edge:{}", nearest_model_edge(world));
    select_on_form_with(world, &["edge/0"], &[&target]);
}

/// The edge of another body that is nearest to the first edge of the form.
fn nearest_model_edge(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let form = newest_form(world);
    let bodies = client.body().list(&Default::default()).expect("body.list");
    let bodies = bodies.bodies.unwrap_or_default();
    let is_model = |body: &&BodyInfo| body.feature_id != form;
    let body = bodies.iter().find(is_model).expect("a body of the model");
    let place = first_form_edge(world, form);
    let far = |key: &String| -> f64 {
        let middle = edge_middle(world, body.index, key);
        (0..3)
            .map(|axis| (middle[axis] - place[axis]).powi(2))
            .sum()
    };
    let edges = edge_keys(world, usize::try_from(body.index).expect("body index"));
    let edges = edges.into_iter().map(|key| (far(&key), key));
    let nearest = edges.min_by(|(a, _), (b, _)| a.total_cmp(b));
    nearest.expect("an edge of the model").1
}

/// The middle between the ends of the first edge in the cage.
fn first_form_edge(world: &BddWorld, id: u64) -> [f64; 3] {
    let client = world.client().expect("wire client");
    let cage = client.freeform().get_cage(&FreeformGetCageArgs { id });
    let cage = cage.expect("freeform.getCage");
    let places = cage.vertices.unwrap_or_default();
    let face = cage.faces.unwrap_or_default().swap_remove(0);
    let ends = face.vertices.unwrap_or_default();
    let ends = [0, 1].map(|at| places[usize::try_from(ends[at]).expect("vertex number")]);
    std::array::from_fn(|axis| (ends[0][axis] + ends[1][axis]) / 2.0)
}

fn edge_middle(world: &BddWorld, body_index: i64, key: &str) -> [f64; 3] {
    let args = BodyEdgeGeometryArgs {
        body_index,
        edge_key: key.to_owned(),
        as_nurbs: true,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let read = client.body().edge_geometry(&args);
    let read = read.unwrap_or_else(|cause| panic!("body.edgeGeometry({args:?}): {cause}"));
    let spline = read.curve.b_spline.expect("the edge as a spline");
    let poles = spline.poles.unwrap_or_default();
    let ends = [poles.first(), poles.last()].map(|pole| pole.expect("a control point"));
    [
        (ends[0].x + ends[1].x) / 2.0,
        (ends[0].y + ends[1].y) / 2.0,
        (ends[0].z + ends[1].z) / 2.0,
    ]
}

#[then("a preview is displayed and OK becomes available")]
fn preview_and_ok(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("an achieved tolerance and continuity options are displayed.")]
fn tolerance_and_continuity(world: &mut BddWorld) {
    achieved_mm(world, |_| true);
    for text in ["Tangent", "Position", "Curvature"] {
        assert_text_visible(world, text);
    }
}

/// Wait until the panel shows a measured tolerance that `accept` takes.
fn achieved_mm(world: &BddWorld, accept: impl Fn(&str) -> bool) -> String {
    let mut last = Vec::new();
    let found = wait_for(RESULT_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let shown = nodes.into_iter().map(|node| node.name);
        last = shown.filter(|name| name.starts_with(ACHIEVED)).collect();
        let is_value = |name: &&String| name.ends_with(" mm") && accept(name);
        last.iter().find(is_value).cloned()
    });
    found.unwrap_or_else(|| panic!("panel: expected a new achieved tolerance in mm, got {last:?}"))
}

#[given("Match Edge is open with those source and target edges selected")]
fn open_with_edges(world: &mut BddWorld) {
    open(world);
    select_edges(world);
    expect::widget_enabled(world, &["OK"], true);
}

fn kept_tolerance(world: &mut BddWorld) -> PathBuf {
    let scratch = world.ensure_scratch_dir().expect("scenario directory");
    scratch.join("achieved-tolerance.txt")
}

#[when("Position is selected instead of Tangent")]
fn choose_position(world: &mut BddWorld) {
    let smooth = achieved_mm(world, |_| true);
    preview_view::shown_on_a_side(world);
    preview_view::keep_picture(world);
    let file = kept_tolerance(world);
    std::fs::write(file, smooth).expect("keep the tolerance");
    click_part_widget(world, "Position");
}

#[then("the preview changes and the displayed achieved tolerance changes.")]
fn preview_and_tolerance_change(world: &mut BddWorld) {
    let smooth = std::fs::read_to_string(kept_tolerance(world)).expect("the kept tolerance");
    achieved_mm(world, |now| now != smooth);
    preview_view::picture_changes(world, true);
}

#[given("Match Edge is open with those source and target edges selected and Position previewed")]
#[given("the user selects those edges in Match Edge and chooses Position")]
fn open_with_position(world: &mut BddWorld) {
    open_with_edges(world);
    choose_position(world);
    preview_and_tolerance_change(world);
}

#[then("the MCAD Software reports “Match failed”")]
fn reports_failure(world: &mut BddWorld) {
    assert_text_visible(world, "Match failed");
}

#[then("the Match Edge dialog is shown again.")]
fn dialog_is_back(world: &mut BddWorld) {
    expect::panel_open(world, &["Match Edge"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[given("accepting the operation produces the captured Match failure")]
fn accept_and_fail(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    reports_failure(world);
}

#[given("the user chooses Edit to return to the Match Edge dialog")]
fn edit_again(world: &mut BddWorld) {
    click_part_widget(world, "Edit");
    dialog_is_back(world);
}

#[then("the dialog closes and the preview is removed.")]
fn closed_without_preview(world: &mut BddWorld) {
    assert_panel_closed(world, "Match Edge");
    preview_view::absent(world);
}

#[when("Target Chain is checked")]
fn check_target_chain(world: &mut BddWorld) {
    click_part_widget(world, "Target Chain");
}

#[then("the checkbox is checked and OK remains disabled.")]
fn chain_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Target Chain"], true);
    assert_widget_disabled(world, "OK");
}
