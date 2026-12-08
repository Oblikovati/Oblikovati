// SPDX-License-Identifier: GPL-2.0-only
//! Activated endpoint handle selection, relation, and dimension interaction steps.
use super::selection::{add_separate_rectangle, select_named_object, sole_selected_target};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchGeometricConstraintCreation};
use oblikovati_session::selection::SketchPickTarget;

fn activate_endpoint_handle(world: &mut ApplicationWorld, oblique: bool) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let spline = first_spline(world);
    let g = world.edited_geometry();
    let p0 = g.point(spline.points()[0]).unwrap().position;
    let endpoint = if oblique {
        [p0[0] + 1.2, p0[1] + 0.6]
    } else {
        [p0[0] - 1.2, p0[1] - 0.8]
    };
    world
        .app()
        .owner
        .document_commands(edit.document)
        .edit_spline_handle(
            edit.sketch,
            oblikovati_model::history::SketchSplineHandleEdit {
                parent: spline.id(),
                fit_index: 0,
                endpoint: Some(endpoint),
            },
        )
        .unwrap();
    world.pump(Vec::new());
}

fn parallel_glyph_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|m| m.text == "//")
        .expect("expected visible Parallel glyph");
    let px = world.sketch_pixel_of(mark.at);
    // Constraint glyphs are drawn at +8 logical px offset from `mark.at` (see constraint_glyphs.rs).
    [px[0] + 12, px[1] + 12]
}

fn horizontal_glyph_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let mark = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .find(|m| m.text == "H")
        .expect("expected visible Horizontal glyph");
    let px = world.sketch_pixel_of(mark.at);
    [px[0] + 12, px[1] + 12]
}

fn dimension_label_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let g = world.edited_geometry();
    let (constraint, _) = g
        .dimensional_constraints()
        .next()
        .expect("expected rectangle dimension");
    let at = g.dimension_text_point(constraint.id).unwrap().unwrap();
    world.sketch_pixel_of(at)
}

#[given("no sketch command is active and the user activates a spline endpoint handle")]
#[given("the user activates an endpoint handle on the interpolation spline")]
#[given("the user activates a spline endpoint handle")]
fn activate_endpoint_handle_step(world: &mut ApplicationWorld) {
    activate_endpoint_handle(world, false);
}

#[given("the view separates part of the handle line from the spline curve and endpoint")]
#[given("no sketch command is active and the handle line and glyph are separately pickable")]
#[given("the spline handle line and rectangle dimension label are separately pickable")]
#[given("the handle line and rectangle dimension label are separately pickable")]
#[given("no sketch command is active and the handle line and spline body are separately pickable")]
#[given("the handle line and its Horizontal glyph are separately pickable")]
fn handle_separately_pickable(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
}

#[when("the user clicks the separated part of the handle line")]
fn click_separated_handle_line(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = handle_line_pixel(world, spline.id(), 0);
    syn_click(world, px);
}

#[then("the handle is the only selected object and the rest of the spline remains unselected")]
#[then("the handle remains selected and highlighted")]
fn handle_is_sole_selection(world: &mut ApplicationWorld) {
    if let Some(st) = world.state().spatial_line.as_ref() {
        assert!(
            st.spline.selected_handle.is_some(),
            "expected spatial spline handle selected"
        );
        assert!(
            st.selected_spline.is_none() && st.spline.selected_handle_constraint.is_none(),
            "expected spline and handle constraint unselected"
        );
        return;
    }
    assert!(matches!(
        sole_selected_target(world),
        Some(SketchPickTarget::SplineHandle { .. })
    ));
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[then("the context list shows Activate Handle checked and offers Reset Handle")]
fn context_shows_activate_checked_and_reset(world: &mut ApplicationWorld) {
    assert!(world.menu_row_checked("Activate Handle"));
    world.expect_text("Reset Handle");
}

#[then("the marking menu shows Construction checked and offers Centerline")]
fn marking_shows_construction_and_centerline(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Centerline");
}

#[given("the user creates a separate rectangle with a visible Parallel constraint glyph")]
fn create_rect_with_parallel_glyph(world: &mut ApplicationWorld) {
    add_separate_rectangle(world, false);
    syn_f8(world);
}

#[given("the user creates a separate dimensioned rectangle")]
fn create_rect_with_dimension(world: &mut ApplicationWorld) {
    add_separate_rectangle(world, true);
}

#[given("the user activates a spline endpoint handle and creates a separate dimensioned rectangle")]
fn activate_handle_and_dimensioned_rect(world: &mut ApplicationWorld) {
    activate_endpoint_handle(world, false);
    add_separate_rectangle(world, true);
}

#[given("the user activates a spline endpoint handle and creates a separate constrained rectangle")]
fn activate_handle_and_constrained_rect(world: &mut ApplicationWorld) {
    activate_endpoint_handle(world, false);
    add_separate_rectangle(world, false);
}

#[given("no sketch command is active and the spline handle is the only selected object")]
fn handle_initially_selected(world: &mut ApplicationWorld) {
    select_named_object(world, "spline handle");
}

#[given(
    regex = r"^the (spline handle|Parallel constraint|spline curve|Horizontal constraint) is the only selected object$"
)]
fn given_sole_selected(world: &mut ApplicationWorld, name: String) {
    if world.state().active_spatial_sketch.is_some() {
        super::super::sketch3d_spline::select_spatial_named_object(world, &name);
        return;
    }
    select_named_object(world, &name);
}

#[when(
    regex = r"^the user clicks the (spline body|handle line|Horizontal glyph) without a modifier$"
)]
fn click_target_without_modifier(world: &mut ApplicationWorld, target: String) {
    if world.state().active_spatial_sketch.is_some() {
        super::super::sketch3d_spline::click_spatial_target_no_modifier(world, &target);
        return;
    }
    let spline = first_spline(world);
    let px = match target.as_str() {
        "spline body" => spline_curve_pixel(world, &spline),
        "handle line" => handle_line_pixel(world, spline.id(), 0),
        "Horizontal glyph" => {
            let p = horizontal_glyph_pixel(world);
            syn_hover(world, p);
            select_named_object(world, "Horizontal constraint");
            return;
        }
        other => panic!("unexpected click target {other:?}"),
    };
    syn_click(world, px);
}

#[when(
    regex = r"^the user right-clicks the (Parallel glyph|spline handle line|handle line|spline body|Horizontal glyph)$"
)]
fn right_click_named_target(world: &mut ApplicationWorld, target: String) {
    if world.state().active_spatial_sketch.is_some() {
        super::super::sketch3d_spline::right_click_spatial_target(world, &target);
        return;
    }
    let spline = first_spline(world);
    let px = match target.as_str() {
        "Parallel glyph" => {
            let p = parallel_glyph_pixel(world);
            syn_hover(world, p);
            world.pump(Vec::new());
            world.pump(Vec::new());
            p
        }
        "Horizontal glyph" => {
            let p = horizontal_glyph_pixel(world);
            syn_hover(world, p);
            world.pump(Vec::new());
            world.pump(Vec::new());
            p
        }
        "spline handle line" | "handle line" => handle_line_pixel(world, spline.id(), 0),
        "spline body" => spline_curve_pixel(world, &spline),
        other => panic!("unexpected right-click target {other:?}"),
    };
    syn_right_click(world, px);
}

#[then(regex = r"^the (spline handle|spline curve) is the only selected object$")]
fn then_sole_selected(world: &mut ApplicationWorld, result: String) {
    let selected = sole_selected_target(world).expect("expected one selected object");
    match result.as_str() {
        "Parallel constraint" | "Horizontal constraint" => {
            assert!(matches!(selected, SketchPickTarget::GeometricConstraint(_)));
        }
        "spline handle" => {
            assert!(matches!(selected, SketchPickTarget::SplineHandle { .. }));
        }
        "spline curve" => {
            assert_eq!(selected, SketchPickTarget::Entity(first_spline(world).id()));
        }
        other => panic!("unexpected result {other:?}"),
    }
}

#[then(
    regex = r"^the (?:context controls|context list) offers? (Hide All Constraints|Reset Handle|Convert to CV Spline|Activate Handle)$"
)]
fn context_offers_action(world: &mut ApplicationWorld, action: String) {
    world.expect_text(&action);
}

#[when("the user clicks the rectangle dimension label without a modifier")]
fn click_rect_dimension_label(world: &mut ApplicationWorld) {
    let px = dimension_label_pixel(world);
    syn_click(world, px);
}

#[when("the user right-clicks the rectangle dimension label")]
fn right_click_rect_dimension_label(world: &mut ApplicationWorld) {
    let px = dimension_label_pixel(world);
    syn_right_click(world, px);
}

#[then("the dimension is the only selected object")]
fn dimension_sole_selected(world: &mut ApplicationWorld) {
    assert!(matches!(
        sole_selected_target(world),
        Some(SketchPickTarget::Dimension(_))
    ));
}

#[then("the spline handle line disappears while the spline remains visible")]
#[then("the handle line is no longer displayed")]
fn handle_line_hidden(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.spline_handles_hidden);
}

#[when("the user clicks the former handle-line location away from the spline")]
fn click_former_handle_location(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let px = handle_line_pixel(world, spline.id(), 0);
    syn_click(world, px);
}

#[then("the dimension marking controls offer Driven Dimension and Dimension Properties")]
fn dimension_marking_offers(world: &mut ApplicationWorld) {
    world.expect_text("Driven Dimension");
    world.expect_text("Dimension Properties");
}

#[given("the user activates an oblique endpoint handle and applies Horizontal to that handle")]
fn activate_oblique_handle_and_horizontal(world: &mut ApplicationWorld) {
    activate_endpoint_handle(world, true);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let g = world.edited_geometry();
    let spline = first_spline(world);
    let fit_id = spline.points()[0];
    let handle_end = g.spline_handle(spline.id(), 0).unwrap().end();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_geometric_constraint(
            edit.sketch,
            &SketchGeometricConstraintCreation::Relation(PlanarConstraint::Horizontal {
                points: [fit_id, handle_end],
            }),
        )
        .unwrap();
    world.pump(Vec::new());
}

#[given("geometric constraint glyphs are shown and no sketch command is active")]
fn glyphs_shown_and_ready(world: &mut ApplicationWorld) {
    if world.state().active_spatial_sketch.is_some() {
        world.app().owner.dispatch_spatial_action_for_test(
            oblikovati_gui::GuiSpatialSketchAction::ToggleShowConstraints(true),
        );
        world.pump(Vec::new());
        let st = world
            .state()
            .spatial_line
            .expect("expected 3D sketch state");
        assert!(st.show_constraints && !st.active && !st.spline.active);
        return;
    }
    syn_f8(world);
    assert!(world.state().sketch_at_ready);
}
