// SPDX-License-Identifier: GPL-2.0-only
//! Arc radius dimension selection, double-click editing, and leader-overlap chooser steps.
use super::super::super::ApplicationWorld;
use super::dimensions::{first_dim_label_pixel, length_dim_visible};
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{
    MeasuredDimensionOperands, SketchDimensionalConstraintCreation, SketchPointInput,
    SketchPrimitiveCreation,
};

fn radius_leader_endpoints(world: &mut ApplicationWorld) -> ([i32; 2], [i32; 2]) {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let label = ann.labels.first().expect("expected radius dimension label");
    if let Some([a, b]) = label.line {
        return (world.sketch_pixel_of(a), world.sketch_pixel_of(b));
    }
    let px = world.sketch_pixel_of(label.position);
    (px, px)
}

fn create_arc_with_radius(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let arc = world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Arc {
                center: SketchPointInput::New([0.0, 0.0]),
                endpoints: [
                    SketchPointInput::New([2.0, 0.0]),
                    SketchPointInput::New([0.0, 2.0]),
                ],
                counter_clockwise: true,
                construction: false,
            },
        )
        .unwrap()
        .entity;
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_dimension(
            edit.sketch,
            &oblikovati_model::history::SketchDimensionCreation {
                operands: SketchDimensionalConstraintCreation::Measured(
                    MeasuredDimensionOperands::Radius { curve: arc },
                ),
                expression: "20 mm".into(),
                reference: false,
                text_point: Some([2.6, 2.6]),
            },
        )
        .unwrap();
    world.pump(Vec::new());
    fit_view(world);
    world.record_initial_sketch();
}

#[given("the user creates an arc and applies a radius dimension with a visible leader")]
#[given("the user creates an arc and applies a radius dimension with a visible value")]
#[given(
    "the user creates an arc and applies a radius dimension with a visible leader ending on the arc"
)]
fn create_arc_radius_dim(world: &mut ApplicationWorld) {
    create_arc_with_radius(world);
}

#[given("no sketch command is active and the radius dimension is selected")]
fn ready_radius_dim_selected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let px = first_dim_label_pixel(world);
    click(world, px);
    assert_dimension_selected(world);
}

#[when("the user clicks the radius dimension leader away from the arc and value text")]
fn click_radius_leader(world: &mut ApplicationWorld) {
    let (a, b) = radius_leader_endpoints(world);
    let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    click(world, mid);
}

#[when("the user presses Escape and clicks the radius leader away from the arc and value text")]
fn escape_click_radius_leader(world: &mut ApplicationWorld) {
    press_escape(world);
    click_radius_leader(world);
}

#[then(
    "the radius value and leader are selected in blue while the arc remains in its unselected color"
)]
#[then(
    "the radius value and leader are selected in blue and the arc returns to its unselected color"
)]
fn radius_selected_arc_unselected(world: &mut ApplicationWorld) {
    assert_dimension_selected(world);
    let arc = world.edited_geometry().arcs()[0].id;
    assert_entity_unselected(world, arc);
}

#[when("the user clicks the arc away from its endpoints and dimension leader")]
fn click_arc_away(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    let arc = &g.arcs()[0];
    let center = g.point(arc.center).unwrap().position;
    let start = g.point(arc.start).unwrap().position;
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    let pt = [center[0] + r * 0.92, center[1] + r * 0.39];
    let px = world.sketch_pixel_of(pt);
    click(world, px);
}

#[then("the arc is selected in blue and the radius annotation returns to its unselected color")]
fn arc_selected_radius_unselected(world: &mut ApplicationWorld) {
    let arc = world.edited_geometry().arcs()[0].id;
    assert_entity_selected(world, arc);
    assert_no_dimension_selected(world);
}

#[then("the arc and radius dimension remain in place")]
fn arc_and_radius_in_place(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
    length_dim_visible(world);
}

#[when("the user presses Escape without changing the value")]
fn escape_without_changing_value(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[then("the editor closes and the arc and radius annotation remain visible in place")]
fn editor_closes_arc_radius_in_place(world: &mut ApplicationWorld) {
    assert!(super::super::super::diagnostics::window_geometry("Edit Dimension").is_none());
    arc_and_radius_in_place(world);
}

#[when("the user clicks where the radius leader meets the arc")]
fn click_radius_leader_arc_meeting(world: &mut ApplicationWorld) {
    let (junction, _) = radius_leader_endpoints(world);
    click(world, junction);
}

#[then(
    "a compact pick cue identifies a Dimension in Sketch1 and the radius annotation is selected"
)]
fn compact_cue_dim_and_selected(world: &mut ApplicationWorld) {
    world.expect_text("1. Dimension (Sketch1)");
    assert_dimension_selected(world);
}

#[when("the user opens the pick chooser")]
fn open_pick_chooser_at_last_click(world: &mut ApplicationWorld) {
    let px = VEI_MEM
        .with(|s| s.borrow().last_click)
        .expect("expected prior click location");
    open_select_other_at(world, px);
}

#[then("it lists a Dimension in Sketch1 followed by a Curve in Sketch1")]
fn chooser_lists_dim_then_curve(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    assert!(
        items.len() >= 2,
        "expected Dimension then Curve, got {items:?}"
    );
    assert_eq!(items[0].0, "Dimension");
    assert!(items[1].0 == "Arc" || items[1].0 == "Curve");
}

#[when("the user chooses the Dimension candidate")]
fn choose_dim_candidate(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    let (_, px) = items
        .into_iter()
        .find(|(label, _)| label == "Dimension")
        .expect("Dimension candidate");
    click(world, px);
}

#[then("the chooser closes and the radius annotation is selected in blue")]
fn chooser_closed_radius_blue(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    assert_dimension_selected(world);
}

#[then("the chooser closes and the arc is selected in blue")]
fn chooser_closed_arc_blue(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let arc = world.edited_geometry().arcs()[0].id;
    assert_entity_selected(world, arc);
}
