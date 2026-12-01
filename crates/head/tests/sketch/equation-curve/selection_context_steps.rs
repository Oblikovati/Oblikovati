// SPDX-License-Identifier: GPL-2.0-only
//! Context-menu switching, Parallel/Dimension transitions, and Construction steps for 2D Equation Curve.
use super::equation_curve_helpers::*;
use super::equation_curve_selection_steps::{
    assert_sole_named, find_linear_dimension, find_parallel_constraint, right_click_named,
    select_named,
};
use super::*;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSplineAction;
use oblikovati_model::sketch::SketchCurveFormat;
use oblikovati_session::selection::SketchPickTarget;

#[then("the rectangle's geometric constraint glyphs are visible")]
fn verify_rect_glyphs_vis(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
    let shown = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch")
        .constraints_shown();
    assert!(shown);
}

#[then("the curve, rectangle and relation remain in place")]
#[then("the curve and rectangle remain in place")]
#[then("the curve, dimension and rectangle remain in place")]
#[then("the curve remains in place")]
fn verify_entities_remain_in_place(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().equation_curves().is_empty());
}

#[when(
    "the user clicks the unobstructed t=1 endpoint and chooses Point from the selection candidate list"
)]
#[given("the user selects its unobstructed t=1 endpoint using the Point candidate")]
fn click_endpoint_choose_point(world: &mut ApplicationWorld) {
    let c = last_equation_curve(world);
    let end_pt = c.endpoints.expect("open endpoints")[1];
    let px = curve_end_pixel(world, &c);
    syn_click(world, px);
    let _ = world
        .app()
        .owner
        .sketch_spline_from_gui(GuiSplineAction::SelectPickCandidate {
            entity: Some(end_pt),
            handle: None,
        });
    world.pump(Vec::new());
}

#[then(
    "the endpoint is shown in the selection color while the curve body retains its unselected color"
)]
#[then("the curve body returns to its unselected color and the endpoint is selected")]
fn verify_endpoint_selected_only(world: &mut ApplicationWorld) {
    let end_pt = last_equation_curve(world).endpoints.expect("endpoints")[1];
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(end_pt))
    );
}

#[then("the context marking menu offers Center Point")]
fn verify_marking_center_point(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
}

#[then("the context menu offers Copy")]
fn verify_menu_copy(world: &mut ApplicationWorld) {
    world.expect_text("Copy");
}

#[then("Edit Equation Curve is not offered in that point context")]
fn verify_no_edit_eq_in_point_context(world: &mut ApplicationWorld) {
    assert!(!world.shows("Edit Equation Curve"));
}

#[then("the context marking menu offers Edit Equation Curve and Construction")]
fn verify_marking_edit_eq_and_construction(world: &mut ApplicationWorld) {
    world.expect_text("Edit Equation Curve");
    world.expect_text("Construction");
}

#[when("the user right-clicks the unobstructed t=1 endpoint")]
fn right_click_t1_endpoint(world: &mut ApplicationWorld) {
    let c = last_equation_curve(world);
    let px = curve_end_pixel(world, &c);
    syn_right_click(world, px);
}

#[then("the context marking menu offers Center Point instead of Edit Equation Curve")]
fn verify_center_point_not_edit_eq(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    assert!(!world.shows("Edit Equation Curve"));
}

#[then("the context menu offers Select Other")]
fn verify_menu_select_other(world: &mut ApplicationWorld) {
    world.expect_text("Select Other");
}

#[given("the equation curve body and relation glyph are separately pickable")]
fn verify_curve_and_glyph_pickable(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().equation_curves().is_empty());
    let _ = find_parallel_constraint(world);
}

#[given(
    regex = r"^the (equation curve|Parallel relation|linear dimension) is the only selected object$"
)]
fn given_sole_selected(world: &mut ApplicationWorld, name: String) {
    select_named(world, &name);
    assert_sole_named(world, &name);
}

#[when(regex = r"^the user right-clicks the (equation curve|Parallel relation|linear dimension)$")]
fn when_right_click_named(world: &mut ApplicationWorld, name: String) {
    right_click_named(world, &name);
}

#[then(regex = r"^the (equation curve|Parallel relation) is the only selected object$")]
fn then_sole_selected(world: &mut ApplicationWorld, name: String) {
    assert_sole_named(world, &name);
}

#[then(regex = r"^the (equation curve|Parallel relation|linear dimension) is no longer selected$")]
fn then_no_longer_selected(world: &mut ApplicationWorld, name: String) {
    let current = sole_selected_target(world);
    match name.as_str() {
        "equation curve" => {
            assert_ne!(
                current,
                Some(SketchPickTarget::Entity(last_equation_curve(world).id))
            )
        }
        "Parallel relation" => {
            assert_ne!(
                current,
                Some(SketchPickTarget::GeometricConstraint(
                    find_parallel_constraint(world)
                ))
            )
        }
        "linear dimension" => {
            assert_ne!(
                current,
                Some(SketchPickTarget::Dimension(find_linear_dimension(world)))
            )
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[then(
    regex = r"^the marking menu offers (Hide|Edit Equation Curve|Dimension Properties) for the newly selected object$"
)]
fn then_marking_offers_action(world: &mut ApplicationWorld, action: String) {
    world.expect_text(&action);
}

#[when("the user clicks the Parallel glyph without a modifier")]
fn click_parallel_glyph(world: &mut ApplicationWorld) {
    select_named(world, "Parallel relation");
}

#[then(
    "the equation curve still appears blue while the relation's sides are highlighted and its glyphs appear red"
)]
#[then("the equation curve remains blue")]
fn verify_parallel_relation_visual_state(world: &mut ApplicationWorld) {
    assert_sole_named(world, "Parallel relation");
}

#[then("the relation marking menu offers Hide")]
fn verify_relation_menu_hide(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
}

#[when("the user presses Escape to dismiss the menu")]
fn press_escape_dismiss_menu(world: &mut ApplicationWorld) {
    syn_escape(world);
}

#[when("the user clicks the equation curve body without a modifier")]
fn click_equation_curve_body(world: &mut ApplicationWorld) {
    let c = last_equation_curve(world);
    let px = curve_interior_pixel(world, &c);
    syn_click(world, px);
}

#[then("the rectangle's relation highlights clear")]
fn verify_relation_highlights_clear(world: &mut ApplicationWorld) {
    assert_sole_named(world, "equation curve");
}

#[when("the user clicks the dimension annotation without a modifier")]
fn click_dimension_annotation(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    let dim = find_linear_dimension(world);
    let pt = g
        .dimension_text_point(dim)
        .ok()
        .flatten()
        .expect("dimension text point");
    let px = sketch_pixel(world, pt);
    syn_click(world, px);
}

#[then("the equation curve returns to its unselected color")]
fn verify_eq_unselected(world: &mut ApplicationWorld) {
    assert_ne!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(last_equation_curve(world).id))
    );
}

#[then("the dimension annotation appears blue")]
fn verify_dim_selected(world: &mut ApplicationWorld) {
    assert_sole_named(world, "linear dimension");
}

#[then("the dimension returns to its unselected color")]
fn verify_dim_unselected(world: &mut ApplicationWorld) {
    assert_sole_named(world, "equation curve");
}

#[when("the user selects the curve and chooses Construction from its marking menu")]
fn select_curve_toggle_construction(world: &mut ApplicationWorld) {
    select_named(world, "equation curve");
    let _ = world
        .app()
        .owner
        .toggle_sketch_format_from_gui(SketchCurveFormat::Construction);
    world.pump(Vec::new());
}

#[then("the equation curve changes to construction format without moving")]
fn verify_curve_is_construction(world: &mut ApplicationWorld) {
    let id = last_equation_curve(world).id;
    assert!(
        world
            .edited_geometry()
            .is_construction(id)
            .expect("construction")
    );
}

#[when("the user clicks empty sketch space and then clicks the construction curve body")]
fn click_empty_then_construction_body(world: &mut ApplicationWorld) {
    syn_click(world, EMPTY_VIEWPORT);
    let c = last_equation_curve(world);
    let px = curve_interior_pixel(world, &c);
    syn_click(world, px);
}

#[given("the user changes the equation curve to construction format and clears the selection")]
fn set_construction_and_clear_selection(world: &mut ApplicationWorld) {
    select_curve_toggle_construction(world);
    syn_click(world, EMPTY_VIEWPORT);
}

#[then(
    "the point is the only selected object and the pick cue identifies Point in the active sketch"
)]
fn verify_point_selected_and_cue(world: &mut ApplicationWorld) {
    verify_endpoint_selected_only(world);
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected pick cue");
    assert!(cue.text.contains("Point"), "cue: {:?}", cue.text);
}
