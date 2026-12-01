// SPDX-License-Identifier: GPL-2.0-only
//! Curve, fit-point, pick-chooser, and F8/F9 selection steps.
use super::*;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{
    DistanceMeasure, MeasuredDimensionOperands, PlanarConstraint,
    SketchDimensionalConstraintCreation,
};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

pub(super) fn add_separate_rectangle(world: &mut ApplicationWorld, with_dimension: bool) {
    use oblikovati_model::sketch::{SketchPointInput, SketchPrimitiveCreation};
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let corners = [[6.0, 2.0], [9.0, 2.0], [9.0, 4.0], [6.0, 4.0]];
    let mut cmds = world.app().owner.document_commands(edit.document);
    for idx in 0..4 {
        let _ = cmds.create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New(corners[idx]),
                    SketchPointInput::New(corners[(idx + 1) % 4]),
                ],
                construction: false,
                centerline: false,
            },
        );
    }
    let lines = world.edited_geometry().lines().to_vec();
    if lines.len() >= 4 {
        let n = lines.len();
        let _ = world
            .app()
            .owner
            .document_commands(edit.document)
            .create_sketch_geometric_constraint(
                edit.sketch,
                &oblikovati_model::sketch::SketchGeometricConstraintCreation::Relation(
                    PlanarConstraint::Lines {
                        lines: [lines[n - 4].id, lines[n - 2].id],
                        relation: oblikovati_model::sketch::LineRelation::Parallel,
                    },
                ),
            );
    }
    if with_dimension {
        let g = world.edited_geometry();
        let line = g.lines().last().unwrap();
        let pa = g.point(line.endpoints[0]).unwrap().position;
        let pb = g.point(line.endpoints[1]).unwrap().position;
        let text = [(pa[0] + pb[0]) * 0.5, pa[1].max(pb[1]) + 0.8];
        let _ = world
            .app()
            .owner
            .document_commands(edit.document)
            .create_sketch_dimension(
                edit.sketch,
                &oblikovati_model::history::SketchDimensionCreation {
                    operands: SketchDimensionalConstraintCreation::Measured(
                        MeasuredDimensionOperands::Distance {
                            points: line.endpoints,
                            measure: DistanceMeasure::Aligned,
                        },
                    ),
                    expression: "30 mm".into(),
                    reference: false,
                    text_point: Some(text),
                },
            );
    }
    world.pump(Vec::new());
}

pub(super) fn select_named_object(world: &mut ApplicationWorld, name: &str) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let spline = first_spline(world);
    let target = match name {
        "spline curve" | "spline body" => SketchPickTarget::Entity(spline.id()),
        "spline handle" | "spline handle line" | "handle line" => SketchPickTarget::SplineHandle {
            parent: spline.id(),
            fit_index: 0,
        },
        "Parallel constraint" | "Parallel glyph" => {
            let id = world
                .edited_geometry()
                .constraints()
                .iter()
                .find(|c| {
                    matches!(
                        c.relation,
                        PlanarConstraint::Lines {
                            relation: oblikovati_model::sketch::LineRelation::Parallel,
                            ..
                        }
                    )
                })
                .expect("expected Parallel constraint")
                .id;
            SketchPickTarget::GeometricConstraint(id)
        }
        "Horizontal constraint" | "Horizontal glyph" => {
            let id = world
                .edited_geometry()
                .constraints()
                .iter()
                .find(|c| matches!(c.relation, PlanarConstraint::Horizontal { .. }))
                .expect("expected Horizontal constraint")
                .id;
            SketchPickTarget::GeometricConstraint(id)
        }
        other => panic!("unexpected selection object {other:?}"),
    };
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(target),
            SelectionClickMode::Replace,
            false,
        )
        .unwrap();
    world.pump(Vec::new());
}

pub(super) fn sole_selected_target(world: &mut ApplicationWorld) -> Option<SketchPickTarget> {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch);
    if picks.len() == 1 {
        Some(picks[0].target())
    } else {
        None
    }
}

#[given("the three-fit-point interpolation spline is visible and no sketch command is active")]
#[given("the three-fit-point spline is visible and no sketch command is active")]
#[given(
    "the three-fit-point spline is visible, geometric constraint glyphs are hidden, and no command is active"
)]
fn three_fit_spline_ready(world: &mut ApplicationWorld) {
    assert_eq!(first_spline(world).points().len(), 3);
    assert!(world.state().sketch_at_ready);
    syn_f9(world);
}

#[given("geometric constraint glyphs are hidden and the middle fit point is individually pickable")]
#[given(
    "geometric constraint glyphs are hidden and the middle fit point overlaps the curve in the viewport"
)]
#[given(
    "geometric constraint glyphs are hidden and an endpoint is separated from other sketch geometry"
)]
fn glyphs_hidden_pickable(world: &mut ApplicationWorld) {
    syn_f9(world);
}

#[given("the whole spline curve is selected")]
fn whole_spline_selected(world: &mut ApplicationWorld) {
    select_named_object(world, "spline curve");
}

#[given("the middle fit point is selected")]
fn middle_fit_selected(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = fit_point_pixel(world, &spline, 1);
    syn_click(world, px);
}

#[when(
    "the user clicks the spline curve away from its fit points and right-clicks empty viewport space"
)]
fn click_curve_and_right_click_empty(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_click(world, px);
    syn_right_click(world, EMPTY_VIEWPORT);
}

#[then("the whole spline curve is blue while its fit-point markers are not selected")]
#[then("the whole spline is selected in blue and the middle fit point is not selected")]
#[then("the whole spline is selected in blue and the middle fit point is no longer selected")]
fn whole_spline_selected_only(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let spline = first_spline(world);
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, spline.id())]
    );
}

#[then("the marking menu offers Construction and Display Curvature")]
fn marking_offers_construction_and_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Display Curvature");
}

#[then(
    "the context list offers Convert to CV Spline, Fit Method, Insert Point, Close Spline, and Spline Tension"
)]
fn context_offers_all_curve_items(world: &mut ApplicationWorld) {
    for label in [
        "Convert to CV Spline",
        "Fit Method",
        "Insert Point",
        "Close Spline",
        "Spline Tension",
    ] {
        world.expect_text(label);
    }
}

#[then("the context list offers Convert to CV Spline and Spline Tension")]
fn context_offers_cv_and_tension(world: &mut ApplicationWorld) {
    world.expect_text("Convert to CV Spline");
    world.expect_text("Spline Tension");
}

#[when("the user dismisses the menu and clicks the middle fit point without a modifier")]
fn dismiss_and_click_middle_point(world: &mut ApplicationWorld) {
    syn_escape(world);
    let spline = first_spline(world);
    let px = fit_point_pixel(world, &spline, 1);
    syn_click(world, px);
}

#[then("the middle fit point is blue and the spline curve returns to its ordinary color")]
fn middle_point_selected_only(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let spline = first_spline(world);
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, spline.points()[1])]
    );
}

#[then("the context list offers Activate Handle, Curvature, and Flat")]
fn context_offers_handle_curvature_flat(world: &mut ApplicationWorld) {
    world.expect_text("Activate Handle");
    world.expect_text("Curvature");
    world.expect_text("Flat");
}

#[then("the context list does not offer Convert to CV Spline or Spline Tension")]
fn context_omits_cv_and_tension(world: &mut ApplicationWorld) {
    assert!(!world.shows("Convert to CV Spline"));
    assert!(!world.shows("Spline Tension"));
}

#[then("the spline remains in place")]
#[then("the spline and rectangle remain in place")]
#[then("the handle and spline remain in place")]
fn spline_remains_in_place(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        let doc = world.state().document.expect("expected active document");
        let sketch = world
            .app()
            .owner
            .active_spatial_sketch_snapshot_for_test(doc)
            .expect("expected active 3D sketch");
        assert!(!sketch.splines().is_empty(), "expected 3D spline in place");
        return;
    }
    assert!(!world.edited_geometry().splines().is_empty());
}

#[when("the user clicks the middle fit point and expands the nearby pick chooser")]
fn click_middle_and_expand_chooser(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = fit_point_pixel(world, &spline, 1);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[then("the chooser lists a Point followed by a Curve in the active sketch")]
fn chooser_lists_point_then_curve(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    let labels: Vec<&str> = cue.candidates.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Point", "Curve"]);
}

#[when("the user chooses the Curve candidate and right-clicks empty viewport space")]
fn choose_curve_candidate_and_right_click(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    let curve = cue
        .candidates
        .iter()
        .find(|c| c.label == "Curve")
        .expect("expected Curve candidate");
    let _ = world.app().owner.sketch_spline_from_gui(
        oblikovati_gui::GuiSplineAction::SelectPickCandidate {
            entity: curve.entity,
            handle: curve.handle,
        },
    );
    world.pump(Vec::new());
    syn_right_click(world, EMPTY_VIEWPORT);
}

#[when("the user right-clicks the middle fit point")]
fn right_click_middle_fit_point(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = fit_point_pixel(world, &spline, 1);
    syn_right_click(world, px);
}

#[then(
    "the curve returns to its ordinary color and the point-specific marking menu offers Center Point"
)]
fn curve_deselected_point_marking_center_point(world: &mut ApplicationWorld) {
    middle_point_selected_only(world);
    world.expect_text("Center Point");
}

#[then("the context list offers Select Other and Activate Handle")]
fn context_offers_select_other_and_activate(world: &mut ApplicationWorld) {
    world.expect_text("Select Other");
    world.expect_text("Activate Handle");
}

#[when("the user dismisses the menu and right-clicks empty viewport space")]
fn dismiss_and_right_click_empty(world: &mut ApplicationWorld) {
    syn_escape(world);
    syn_right_click(world, EMPTY_VIEWPORT);
}

#[then("the middle fit point is blue and its point-specific actions remain available")]
fn middle_point_blue_actions_available(world: &mut ApplicationWorld) {
    middle_point_selected_only(world);
    world.expect_text("Activate Handle");
}

#[when("the user right-clicks the spline curve away from its fit points")]
fn right_click_spline_curve(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_right_click(world, px);
}

#[when("the user clicks the spline endpoint and expands the nearby pick chooser")]
#[when("the user dismisses the menu, clicks the same endpoint, and expands its pick chooser")]
fn click_endpoint_and_expand_chooser(world: &mut ApplicationWorld) {
    syn_escape(world);
    let spline = first_spline(world);
    // Use the right endpoint (40, 0) mm, which is isolated from the sketch origin (0, 0).
    let px = fit_point_pixel(world, &spline, spline.points().len() - 1);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[then("the chooser lists Point, Curve, and Spline in that order")]
fn chooser_lists_point_curve_spline(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    let labels: Vec<&str> = cue.candidates.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Point", "Curve", "Spline"]);
}

#[when("the user chooses the Spline candidate and right-clicks empty viewport space")]
fn choose_spline_candidate_and_right_click(world: &mut ApplicationWorld) {
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    let sp = cue
        .candidates
        .iter()
        .find(|c| c.label == "Spline")
        .expect("expected Spline candidate");
    let _ = world.app().owner.sketch_spline_from_gui(
        oblikovati_gui::GuiSplineAction::SelectPickCandidate {
            entity: sp.entity,
            handle: sp.handle,
        },
    );
    world.pump(Vec::new());
    syn_right_click(world, EMPTY_VIEWPORT);
}

#[then("a short line through the endpoint and its end markers are highlighted blue")]
fn endpoint_handle_highlighted_blue(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_selection.spline_handles.len(), 1);
}

#[then("the rest of the spline curve remains in its ordinary color")]
fn rest_of_spline_unselected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[then("the entire spline is blue and the marking menu offers Construction and Display Curvature")]
fn entire_spline_blue_marking(world: &mut ApplicationWorld) {
    whole_spline_selected_only(world);
    marking_offers_construction_and_curvature(world);
}

#[given("the user creates a separate rectangle with geometric constraints")]
fn create_separate_rectangle(world: &mut ApplicationWorld) {
    add_separate_rectangle(world, false);
}

#[given(
    regex = r"^the rectangle's constraint glyphs are (hidden|shown) and no sketch command is active$"
)]
#[given(regex = r"^the rectangle's geometric constraint glyphs are (hidden|shown)$")]
fn set_initial_glyph_visibility(world: &mut ApplicationWorld, vis: String) {
    if vis == "shown" {
        syn_f8(world);
    } else {
        syn_f9(world);
    }
}

#[given("the user selects the interpolation curve and dismisses its context menu")]
fn select_curve_dismiss_context(world: &mut ApplicationWorld) {
    select_named_object(world, "spline curve");
}

#[given("the selected curve shows its fit points and short handle graphics")]
fn selected_curve_shows_handles(world: &mut ApplicationWorld) {
    whole_spline_selected_only(world);
}

#[then("the spline curve returns to its ordinary color")]
#[then("the selection is empty")]
fn selection_is_empty(world: &mut ApplicationWorld) {
    if let Some(st) = world.state().spatial_line.as_ref() {
        assert!(
            st.selected_line.is_none()
                && st.selected_arc.is_none()
                && st.selected_spline.is_none()
                && st.selected_point.is_none()
                && st.selected_constraint.is_none()
                && st.selected_axis_constraint.is_none()
                && st.planar_selection.is_none()
                && st.spline.selected_polygon_segment.is_none()
                && st.spline.selected_handle.is_none()
                && st.spline.selected_handle_constraint.is_none(),
            "expected empty 3D sketch selection"
        );
        return;
    }
    assert!(sole_selected_target(world).is_none());
}

#[then(
    "its fit-point markers remain visible while the selection-dependent handle graphics disappear"
)]
fn fit_markers_remain_handles_gone(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
    assert!(world.state().sketch_selection.spline_handles.is_empty());
}

#[then(regex = r"^the rectangle's geometric constraint glyphs are (shown|hidden)$")]
fn rectangle_glyphs_visibility(world: &mut ApplicationWorld, vis: String) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let shown = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .snapshot()
        .sketches
        .get(edit.sketch)
        .unwrap()
        .constraints_shown();
    assert_eq!(shown, vis == "shown");
}
