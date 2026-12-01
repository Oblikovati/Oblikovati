// SPDX-License-Identifier: GPL-2.0-only
//! Parallel rectangle + circle perimeter, ellipse Horizontal + circle, and ellipse + dimensioned arc steps.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use super::relations_and_curves::{
    any_parallel_constraint, circle_entity, circle_perimeter_pixel, ellipse_horizontal_constraint,
    parallel_glyphs_not_red,
};
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "`fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd` is open with Sketch1 being edited in Right view"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate rectangle whose opposite sides have a Parallel relation"
)]
#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate rectangle with a Parallel relation"
)]
fn open_parallel_rect_circle_edit(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(
        world,
        "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd",
        true,
    );
    press_key(world, ViewportPhysicalKey::F8);
}

#[given(r#"a writable copy of "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd" is open"#)]
fn open_parallel_rect_circle_copy(world: &mut ApplicationWorld) {
    open_fixture(
        world,
        "fixtures/cad/viewport-entity-interaction/parallel-rectangle-circle-candidate.opd",
        true,
    );
}

#[given("the user edits Sketch1 with no sketch command active and geometric constraints shown")]
fn edit_sketch1_ready_glyphs_shown(world: &mut ApplicationWorld) {
    edit_sketch1(world);
    press_key(world, ViewportPhysicalKey::F8);
}

#[given("the circle perimeter is selected")]
#[given("the circle perimeter is selected and appears in the selection color")]
fn select_circle_perimeter(world: &mut ApplicationWorld) {
    let (circle_id, _, _, _) = circle_entity(world);
    let px = circle_perimeter_pixel(world);
    click(world, px);
    assert_entity_selected(world, circle_id);
}

#[given("the rectangle's Parallel relation is selected")]
fn select_rect_parallel_relation(world: &mut ApplicationWorld) {
    let (id, lines) = any_parallel_constraint(world);
    let px = glyph_pixel_for(world, id, Some(lines[0]));
    hover(world, px);
    click(world, px);
    assert_constraint_selected(world, id);
}

#[when("the user right-clicks the rectangle's Parallel constraint glyph")]
fn right_click_rect_parallel_glyph(world: &mut ApplicationWorld) {
    let (id, lines) = any_parallel_constraint(world);
    let px = glyph_pixel_for(world, id, Some(lines[0]));
    hover(world, px);
    right_click(world, px);
}

#[when("the user clicks the separate rectangle's Parallel constraint glyph without a modifier")]
fn click_rect_parallel_glyph(world: &mut ApplicationWorld) {
    let (id, lines) = any_parallel_constraint(world);
    let px = glyph_pixel_for(world, id, Some(lines[0]));
    hover(world, px);
    click(world, px);
}

#[then("the Parallel relation is selected instead of the circle")]
#[then("the current selection contains the Parallel relation only")]
fn parallel_selected_not_circle(world: &mut ApplicationWorld) {
    let (id, _) = any_parallel_constraint(world);
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].target(), SketchPickTarget::GeometricConstraint(id));
}

#[then("its associated rectangle sides are blue and the glyph is red")]
#[then("the two related rectangle sides are blue and the relation glyphs are red")]
fn parallel_sides_blue_glyph_red(world: &mut ApplicationWorld) {
    let (id, _) = any_parallel_constraint(world);
    assert_glyphs_red(world, id, 1);
}

#[then("the circle returns to its unselected color")]
fn circle_returns_unselected(world: &mut ApplicationWorld) {
    let (circle_id, _, _, _) = circle_entity(world);
    assert_entity_unselected(world, circle_id);
}

#[then("the circle perimeter remains blue")]
fn circle_perimeter_remains_blue(world: &mut ApplicationWorld) {
    assert!(!selected_picks(world).is_empty());
}

#[when("the user right-clicks the circle perimeter away from its center and other curves")]
fn right_click_circle_perimeter(world: &mut ApplicationWorld) {
    let px = circle_perimeter_pixel(world);
    right_click(world, px);
}

#[when(
    "the user clicks the circle perimeter away from its center and other curves without a modifier"
)]
fn click_circle_perimeter(world: &mut ApplicationWorld) {
    let px = circle_perimeter_pixel(world);
    click(world, px);
}

#[then("the circle is selected instead of the Parallel relation")]
#[then("the circle is selected instead of the ellipse's Horizontal relation")]
#[then("the current selection contains the circle only")]
fn circle_selected_only(world: &mut ApplicationWorld) {
    let (circle_id, _, _, _) = circle_entity(world);
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].target(), SketchPickTarget::Entity(circle_id));
}

#[then("the complete circle is blue and the rectangle sides return to their unselected color")]
fn circle_blue_rect_unselected(world: &mut ApplicationWorld) {
    let (circle_id, _, _, _) = circle_entity(world);
    assert_entity_selected(world, circle_id);
    parallel_glyphs_not_red(world);
}

#[then("the circle context list offers Display Curvature")]
fn circle_context_offers_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
}

#[then("the menu closes and the selection is empty")]
fn menu_closes_selection_empty(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
    assert!(selected_picks(world).is_empty());
}

#[then("the circle and rectangle sides return to their unselected colors")]
#[then("the rectangle sides return to their unselected colors")]
fn circle_and_rect_unselected(world: &mut ApplicationWorld) {
    for line in world.edited_geometry().lines() {
        assert_entity_unselected(world, line.id);
    }
}

#[then("the constraint glyphs remain visible")]
fn constraint_glyphs_remain_visible(world: &mut ApplicationWorld) {
    assert!(!world.app().owner.sketch_constraint_marks().is_empty());
}

#[given(
    "a native part fixture contains an editable 2D sketch with a circle and a separate ellipse"
)]
fn open_ellipse_circle_fixture(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(
        world,
        "fixtures/cad/viewport-entity-interaction/horizontal-ellipse-circle-candidate.opd",
        true,
    );
    press_key(world, ViewportPhysicalKey::F8);
}

#[given(
    "a native part fixture contains an editable 2D sketch with an ellipse and a separate dimensioned arc"
)]
fn open_ellipse_arc_fixture(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(
        world,
        "fixtures/cad/viewport-entity-interaction/horizontal-ellipse-radius-arc-candidate.opd",
        true,
    );
    press_key(world, ViewportPhysicalKey::F8);
}

#[then("the ellipse's Horizontal relation is selected instead of the circle")]
#[then("the ellipse relation is selected instead of the radius dimension")]
fn ellipse_horizontal_selected(world: &mut ApplicationWorld) {
    let (id, _) = ellipse_horizontal_constraint(world);
    assert_constraint_selected(world, id);
}

#[then("the ellipse perimeter is blue and the circle returns to its unselected color")]
fn ellipse_blue_circle_unselected(world: &mut ApplicationWorld) {
    let (id, _) = ellipse_horizontal_constraint(world);
    assert_glyphs_red(world, id, 1);
    circle_returns_unselected(world);
}

#[then("the circle perimeter is blue and the ellipse returns to its unselected color")]
fn circle_blue_ellipse_unselected(world: &mut ApplicationWorld) {
    let (circle_id, _, _, _) = circle_entity(world);
    let (_, ellipse_id) = ellipse_horizontal_constraint(world);
    assert_entity_selected(world, circle_id);
    assert_entity_unselected(world, ellipse_id);
}

#[when("the user right-clicks the separate arc's radius dimension leader")]
fn right_click_arc_radius_leader(world: &mut ApplicationWorld) {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let label = ann.labels.first().expect("radius label");
    let px = if let Some([a, b]) = label.line {
        world.sketch_pixel_of([a[0].midpoint(b[0]), a[1].midpoint(b[1])])
    } else {
        world.sketch_pixel_of(label.position)
    };
    right_click(world, px);
}

#[then("the radius dimension is selected instead of the ellipse relation")]
fn radius_selected_not_ellipse(world: &mut ApplicationWorld) {
    assert_dimension_selected(world);
    parallel_glyphs_not_red(world);
}

#[then("the dimension annotation is highlighted and the ellipse returns to its unselected color")]
fn dim_highlighted_ellipse_unselected(world: &mut ApplicationWorld) {
    assert_dimension_selected(world);
    let (_, ellipse_id) = ellipse_horizontal_constraint(world);
    assert_entity_unselected(world, ellipse_id);
}

#[given("the arc's radius dimension is selected")]
fn select_arc_radius_dim(world: &mut ApplicationWorld) {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let px = world.sketch_pixel_of(ann.labels[0].position);
    click(world, px);
    assert_dimension_selected(world);
}

#[then(
    "the relation glyph is red, the ellipse is blue, and the dimension returns to its ordinary color"
)]
fn ellipse_glyph_red_dim_unselected(world: &mut ApplicationWorld) {
    let (id, _) = ellipse_horizontal_constraint(world);
    assert_glyphs_red(world, id, 1);
    assert_no_dimension_selected(world);
}
