// SPDX-License-Identifier: GPL-2.0-only
//! Cross-entity selection transitions: circle center/perimeter, line/parallel/ellipse relations, and dimensions.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{
    LineRelation, PlanarConstraint, SketchConstraintId, SketchEntityId, SketchPointInput,
    SketchPrimitiveCreation,
};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn circle_entity(
    world: &mut ApplicationWorld,
) -> (SketchEntityId, SketchEntityId, [f64; 2], f64) {
    let g = world.edited_geometry();
    let circle = g.circles().first().expect("expected circle in sketch");
    let center = g.point(circle.center).unwrap().position;
    (circle.id, circle.center, center, circle.radius)
}

pub(super) fn circle_perimeter_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (_, _, center, r) = circle_entity(world);
    world.sketch_pixel_of([center[0] + r, center[1]])
}

fn circle_center_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (_, _, center, _) = circle_entity(world);
    world.sketch_pixel_of(center)
}

fn line_horizontal_constraint(
    world: &mut ApplicationWorld,
) -> (SketchConstraintId, SketchEntityId) {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::LineHorizontal { line } => Some((c.id, line)),
            _ => None,
        })
        .expect("expected LineHorizontal constraint")
}

pub(super) fn ellipse_horizontal_constraint(
    world: &mut ApplicationWorld,
) -> (SketchConstraintId, SketchEntityId) {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::EllipseAxisAlignment { ellipse, .. } => Some((c.id, ellipse)),
            _ => None,
        })
        .expect("expected EllipseAxisAlignment constraint")
}

pub(super) fn any_parallel_constraint(
    world: &mut ApplicationWorld,
) -> (SketchConstraintId, [SketchEntityId; 2]) {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::Lines {
                lines,
                relation: LineRelation::Parallel,
            } => Some((c.id, lines)),
            _ => None,
        })
        .expect("expected Parallel constraint")
}

// Horizontal line + circle center scenarios
#[given(
    "a copy of `fixtures/cad/viewport-entity-interaction/horizontal-line-circle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_horizontal_line_circle(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(
        world,
        "fixtures/cad/viewport-entity-interaction/horizontal-line-circle.opd",
        true,
    );
    press_key(world, ViewportPhysicalKey::F8);
}

#[given("the separate line has its Horizontal constraint glyph visible")]
fn line_horizontal_glyph_visible(world: &mut ApplicationWorld) {
    let (id, _) = line_horizontal_constraint(world);
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.constraint == id)
    );
}

#[given("the circle center is selected in blue")]
#[given("no sketch command is active and the circle center is selected")]
fn select_circle_center(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let (_, center_id, _, _) = circle_entity(world);
    VEI_MEM.with(|s| s.borrow_mut().circle_center = Some(center_id));
    let px = circle_center_pixel(world);
    click(world, px);
    assert_entity_selected(world, center_id);
}

#[when("the user clicks the separate line's visible constraint glyph")]
fn click_separate_line_glyph(world: &mut ApplicationWorld) {
    let (id, line) = line_horizontal_constraint(world);
    let px = glyph_pixel_for(world, id, Some(line));
    hover(world, px);
    click(world, px);
}

#[given("the line's geometric constraint glyph is selected")]
fn given_line_glyph_selected(world: &mut ApplicationWorld) {
    click_separate_line_glyph(world);
    let (id, _) = line_horizontal_constraint(world);
    assert_constraint_selected(world, id);
}

#[then("the center marker remains blue")]
#[then("the circle center remains blue")]
fn center_marker_remains_blue(world: &mut ApplicationWorld) {
    assert!(!selected_picks(world).is_empty());
}

#[then("the constrained line is blue and its selected glyph is red")]
fn constrained_line_blue_glyph_red(world: &mut ApplicationWorld) {
    let (id, _) = line_horizontal_constraint(world);
    assert_constraint_selected(world, id);
    assert_glyphs_red(world, id, 1);
}

#[then("the menu closes while the center, line, and glyph retain their highlights")]
fn menu_closes_highlights_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
    let (id, _) = line_horizontal_constraint(world);
    assert_constraint_selected(world, id);
}

#[then(
    "the center and line return to their unselected colors and the glyph loses its selection highlight"
)]
fn center_and_line_unselected(world: &mut ApplicationWorld) {
    assert!(selected_picks(world).is_empty());
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .all(|m| !m.selected)
    );
}

#[then("the line, circle, and visible glyph remain in place")]
#[then("the line, visible glyph, and circle remain in place")]
fn line_circle_glyph_in_place(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
    line_horizontal_glyph_visible(world);
}

#[when("the user clicks the separate circle center without a modifier")]
fn click_separate_circle_center(world: &mut ApplicationWorld) {
    let px = circle_center_pixel(world);
    click(world, px);
}

#[when("the user right-clicks the separate circle center")]
#[when("the user right-clicks the circle center marker")]
fn right_click_circle_center(world: &mut ApplicationWorld) {
    let px = circle_center_pixel(world);
    right_click(world, px);
}

#[then("the center marker is blue")]
#[then("the circle center is highlighted blue")]
fn center_marker_is_blue(world: &mut ApplicationWorld) {
    let (_, center_id, _, _) = circle_entity(world);
    assert_entity_selected(world, center_id);
}

#[then("the line returns to its unselected color and its glyph loses its selection highlight")]
fn line_unselected_glyph_not_red(world: &mut ApplicationWorld) {
    let (id, line) = line_horizontal_constraint(world);
    assert_entity_unselected(world, line);
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .filter(|m| m.constraint == id)
            .all(|m| !m.selected)
    );
}

// Rectangle parallel + separate circle scenarios
#[given(
    "the user creates a Two Point Rectangle and a separate circle, then exits the creation command"
)]
fn create_rect_and_circle(world: &mut ApplicationWorld) {
    create_rect_in_session(world, [-3.0, -1.5], [1.0, 1.5]);
    ensure_rect_parallels(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Circle {
                center: SketchPointInput::New([4.0, 0.0]),
                radius: 1.0,
                construction: false,
            },
        )
        .unwrap();
    world.pump(Vec::new());
    fit_view(world);
    world.record_initial_sketch();
}

#[given("the rectangle's parallel constraint glyphs are visible")]
fn rect_parallel_glyphs_visible(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8);
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.constraint == id)
    );
}

#[given("the user selects a parallel glyph on a vertical rectangle edge")]
#[when("the user clicks a parallel glyph on a vertical rectangle edge")]
fn click_vertical_parallel_glyph(world: &mut ApplicationWorld) {
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    let px = glyph_pixel_for(world, id, Some(left));
    hover(world, px);
    click(world, px);
}

#[when("the user right-clicks a parallel glyph on a vertical rectangle edge")]
fn right_click_vertical_parallel_glyph(world: &mut ApplicationWorld) {
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    let px = glyph_pixel_for(world, id, Some(left));
    hover(world, px);
    right_click(world, px);
}

#[then("both vertical rectangle edges are blue and their parallel glyphs are red")]
#[then("both vertical rectangle edges appear blue and their parallel glyphs appear red")]
fn vertical_edges_blue_glyphs_red(world: &mut ApplicationWorld) {
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    assert_constraint_selected(world, id);
    assert_glyphs_red(world, id, 2);
}

#[then("the vertical rectangle edges return to their unselected color")]
fn vertical_edges_unselected(world: &mut ApplicationWorld) {
    let [_, _, left, right] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, left);
    assert_entity_unselected(world, right);
}

#[then("their parallel glyphs lose their red highlight")]
#[then("their Parallel glyphs lose their selection highlight")]
pub(super) fn parallel_glyphs_not_red(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .all(|m| !m.selected)
    );
}

#[when("the user presses Escape and right-clicks empty sketch space")]
fn escape_and_right_click_empty(world: &mut ApplicationWorld) {
    press_escape(world);
    right_click(world, EMPTY_SPACE);
}

#[then("the circle center returns to its unselected color")]
#[then("the circle center returns to its ordinary color")]
fn circle_center_unselected(world: &mut ApplicationWorld) {
    let (_, center_id, _, _) = circle_entity(world);
    assert_entity_unselected(world, center_id);
}

#[then("the rectangle and circle remain in place")]
#[then("the rectangle, its visible glyphs, and the circle remain in place")]
#[then("the rectangle, visible glyphs, and circle remain in place")]
#[then("the circle and rectangle remain in place")]
fn rect_and_circle_in_place(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
}

// Dimension + circle center candidate scenarios
#[given(
    "a writable copy of `fixtures/cad/viewport-entity-interaction/dimension-circle-candidate.opd` is open for sketch editing"
)]
fn open_dim_circle_candidate(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(
        world,
        "fixtures/cad/viewport-entity-interaction/dimension-circle-candidate.opd",
        true,
    );
}

#[given(
    "its rectangle has a visible linear dimension and the separate circle has an individually pickable center"
)]
fn verify_dim_and_circle(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().circles().is_empty());
    assert!(
        !world
            .app()
            .owner
            .sketch_dimension_annotations()
            .unwrap()
            .labels
            .is_empty()
    );
}

#[given("no sketch command is active and the rectangle's linear dimension is selected")]
fn ready_rect_dim_selected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let px = world.sketch_pixel_of(ann.labels[0].position);
    click(world, px);
    assert_dimension_selected(world);
}

#[then("the marking menu does not offer Dimension Properties")]
fn menu_no_dim_properties(world: &mut ApplicationWorld) {
    assert!(!world.shows("Dimension Properties"));
}

#[then("the circle center is selected in blue and the point marking menu is shown")]
fn circle_center_selected_point_menu(world: &mut ApplicationWorld) {
    center_marker_is_blue(world);
    world.expect_text("Center Point");
}

#[when("the user right-clicks the rectangle's dimension text")]
fn right_click_rect_dim_text(world: &mut ApplicationWorld) {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let px = world.sketch_pixel_of(ann.labels[0].position);
    right_click(world, px);
}
