// SPDX-License-Identifier: GPL-2.0-only
//! Viewport selection, preselection, candidate list, context menu, F8/F9, and construction steps.
use super::equation_curve_helpers::*;
use super::*;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSplineAction;
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, SketchPointInput, SketchPrimitiveCreation,
};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

pub(super) fn find_parallel_constraint(
    world: &mut ApplicationWorld,
) -> oblikovati_model::sketch::SketchConstraintId {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Lines {
                    relation: LineRelation::Parallel,
                    ..
                }
            )
        })
        .expect("expected Parallel constraint")
        .id
}

pub(super) fn find_linear_dimension(
    world: &mut ApplicationWorld,
) -> oblikovati_model::sketch::SketchConstraintId {
    world
        .edited_geometry()
        .dimensional_constraints()
        .into_iter()
        .next()
        .expect("expected linear dimension")
        .0
        .id
}

pub(super) fn select_named(world: &mut ApplicationWorld, name: &str) {
    let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
    let target = match name {
        "equation curve" => SketchPickTarget::Entity(last_equation_curve(world).id),
        "Parallel relation" => {
            SketchPickTarget::GeometricConstraint(find_parallel_constraint(world))
        }
        "linear dimension" => SketchPickTarget::Dimension(find_linear_dimension(world)),
        other => panic!("unexpected selection object {other:?}"),
    };
    let _ = world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(target),
            SelectionClickMode::Replace,
            false,
        );
    world.pump(Vec::new());
}

pub(super) fn assert_sole_named(world: &mut ApplicationWorld, name: &str) {
    let target = sole_selected_target(world).expect("expected sole selected target");
    match name {
        "equation curve" => assert_eq!(
            target,
            SketchPickTarget::Entity(last_equation_curve(world).id)
        ),
        "Parallel relation" => {
            assert_eq!(
                target,
                SketchPickTarget::GeometricConstraint(find_parallel_constraint(world))
            )
        }
        "linear dimension" => {
            assert_eq!(
                target,
                SketchPickTarget::Dimension(find_linear_dimension(world))
            )
        }
        other => panic!("unexpected selection object {other:?}"),
    }
}

pub(super) fn right_click_named(world: &mut ApplicationWorld, name: &str) {
    match name {
        "equation curve" => {
            let c = last_equation_curve(world);
            let px = curve_interior_pixel(world, &c);
            syn_right_click(world, px);
        }
        "Parallel relation" => {
            select_named(world, "Parallel relation");
            syn_right_click(world, EMPTY_VIEWPORT);
        }
        "linear dimension" => {
            let g = world.edited_geometry();
            let dim = find_linear_dimension(world);
            let pt = g
                .dimension_text_point(dim)
                .ok()
                .flatten()
                .expect("dimension text point");
            let px = sketch_pixel(world, pt);
            syn_right_click(world, px);
        }
        other => panic!("unexpected right-click target {other:?}"),
    }
}

#[given(
    "the user creates a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
#[given(
    "the user creates a separate Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
fn create_20t_20t_curve(world: &mut ApplicationWorld) {
    create_parametric_cartesian(world, "20*t", "20*t");
}

#[given("no sketch creation tool is active")]
#[given("no sketch command is active and the Parallel glyph is visible")]
#[given("no sketch command is active and the equation curve and dimension are separately pickable")]
#[given(
    "no sketch command is active and the curve body and dimension annotation are separately pickable"
)]
#[given("no sketch command is active and the ordinary equation curve body is separately pickable")]
#[given("its t=1 endpoint is unobstructed and no sketch command is active")]
fn verify_no_sketch_tool_active(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    assert!(world.state().sketch_at_ready);
}

#[when("the user points at an unobstructed interior portion of the equation curve")]
fn hover_equation_curve_interior(world: &mut ApplicationWorld) {
    let c = last_equation_curve(world);
    let px = curve_interior_pixel(world, &c);
    syn_hover(world, px);
}

#[then("the entire equation curve is highlighted in the preselection color")]
fn verify_curve_preselected(world: &mut ApplicationWorld) {
    let cue = world.state().sketch_pick_cue.clone();
    assert!(cue.is_some(), "expected hover pick cue on equation curve");
}

#[when("the user right-clicks the highlighted curve to open its context menu")]
fn right_click_equation_curve_interior(world: &mut ApplicationWorld) {
    let c = last_equation_curve(world);
    let px = curve_interior_pixel(world, &c);
    syn_right_click(world, px);
}

#[then("the entire equation curve is shown in the selection color")]
#[then("the equation curve is shown in the selection color")]
fn verify_equation_curve_selected(world: &mut ApplicationWorld) {
    assert_sole_named(world, "equation curve");
}

#[then("the context commands include Edit Equation Curve, Construction, and Display Curvature")]
fn verify_context_eq_construction_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Edit Equation Curve");
    world.expect_text("Construction");
    world.expect_text("Display Curvature");
}

#[then("the context commands include Delete and Copy")]
fn verify_context_delete_copy(world: &mut ApplicationWorld) {
    world.expect_text("Delete");
    world.expect_text("Copy");
}

#[when("the user clicks the unobstructed t=1 endpoint of the equation curve")]
#[when("the user clicks that endpoint")]
fn click_t1_endpoint(world: &mut ApplicationWorld) {
    let c = last_equation_curve(world);
    let px = curve_end_pixel(world, &c);
    syn_click(world, px);
}

#[when("opens the selection candidate list")]
fn open_selection_candidate_list_short(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("the candidate list contains Point and Curve for the active sketch")]
#[then("the list offers Point followed by Curve in the active sketch")]
fn verify_candidates_point_then_curve(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    let labels: Vec<&str> = cue.candidates.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Point", "Curve"]);
}

#[given("a separate sketch line crosses an interior portion of that equation curve")]
fn add_crossing_sketch_line(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
    let _ = world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New([0.5, 1.5]),
                    SketchPointInput::New([1.5, 0.5]),
                ],
                construction: false,
                centerline: false,
            },
        );
    world.pump(Vec::new());
}

#[when("the user clicks the crossing and opens the selection candidate list")]
fn click_crossing_open_candidates(world: &mut ApplicationWorld) {
    let px = sketch_pixel(world, [1.0, 1.0]);
    syn_click(world, px);
}

#[then("the candidate list contains two Curve entries for the active sketch")]
fn verify_two_curve_candidates(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue at crossing");
    let curve_count = cue.candidates.iter().filter(|c| c.label == "Curve").count();
    assert_eq!(curve_count, 2, "candidates: {:?}", cue.candidates);
}

#[when("the user chooses the candidate corresponding to the equation curve")]
fn choose_equation_curve_candidate(world: &mut ApplicationWorld) {
    let eq_id = last_equation_curve(world).id;
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    let cand = cue
        .candidates
        .iter()
        .find(|c| c.entity == Some(eq_id))
        .expect("expected equation curve candidate");
    let _ = world
        .app()
        .owner
        .sketch_spline_from_gui(GuiSplineAction::SelectPickCandidate {
            entity: cand.entity,
            handle: cand.handle,
        });
    world.pump(Vec::new());
}

#[then("the crossing sketch line is not selected")]
fn verify_crossing_line_not_selected(world: &mut ApplicationWorld) {
    let eq_id = last_equation_curve(world).id;
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(eq_id))
    );
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with geometric constraints"
)]
#[given(
    "the user creates and edits a planar sketch containing a rectangle with a Parallel relation between opposite sides"
)]
fn create_sketch_with_constrained_rect(world: &mut ApplicationWorld) {
    world.start_sketch();
    add_constrained_rectangle(world, false);
    syn_f8(world);
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with a visible linear dimension"
)]
fn create_sketch_with_dimensioned_rect(world: &mut ApplicationWorld) {
    world.start_sketch();
    add_constrained_rectangle(world, true);
}

#[given(
    "the user creates and edits a planar sketch containing a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
fn create_sketch_with_20t_curve(world: &mut ApplicationWorld) {
    world.start_sketch();
    create_parametric_cartesian(world, "20*t", "20*t");
}

#[given("no sketch command is active and geometric constraint glyphs are visible")]
fn set_glyphs_initial_visible(world: &mut ApplicationWorld) {
    syn_f8(world);
}

#[given(
    "the user selects the equation curve using the Curve candidate at its unobstructed endpoint"
)]
fn select_curve_via_endpoint_candidate(world: &mut ApplicationWorld) {
    click_t1_endpoint(world);
    choose_equation_curve_candidate(world);
}
