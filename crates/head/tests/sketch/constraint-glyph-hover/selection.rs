// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD steps for `features/sketch/constraint-glyph-hover`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey, ViewportSketchFeedback};

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 being edited and Ready")]
fn open_empty_right_ready(world: &mut ApplicationWorld) {
    open_empty_right(world);
}

#[given("parallel constraint glyphs are visible beside the top and bottom edges")]
#[then("the top and bottom parallel glyphs are visible again")]
fn parallel_glyphs_visible_tb(world: &mut ApplicationWorld) {
    ensure_rectangle_parallel_constraints(world);
    let top = edge_by(world, true, 1);
    let id = parallel_id_for(world, top);
    let count = world
        .app()
        .owner
        .sketch_constraint_marks()
        .iter()
        .filter(|m| m.constraint == id)
        .count();
    assert_eq!(count, 2, "expected top and bottom parallel glyphs visible");
}

#[when("the user clicks the parallel constraint glyph beside the top edge")]
#[when("the user clicks the parallel glyph beside the top edge")]
fn click_top_parallel_glyph(world: &mut ApplicationWorld) {
    ensure_rectangle_parallel_constraints(world);
    let top = edge_by(world, true, 1);
    let id = parallel_id_for(world, top);
    let pt = glyph_click_pixel(world, id, top);
    click(world, pt);
}

#[given("the user selects the parallel glyph beside the left edge")]
#[when("the user clicks the parallel glyph beside the left edge without a modifier key")]
fn click_left_parallel_glyph(world: &mut ApplicationWorld) {
    ensure_rectangle_parallel_constraints(world);
    let left = edge_by(world, false, 0);
    let id = parallel_id_for(world, left);
    let pt = glyph_click_pixel(world, id, left);
    click(world, pt);
}

#[given("the user right-clicks empty sketch space")]
fn given_right_click_empty(world: &mut ApplicationWorld) {
    right_click(world, EMPTY_SPACE);
}

#[when("the user right-clicks empty sketch space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut ApplicationWorld) {
    right_click(world, EMPTY_SPACE);
    world.click_text("Hide");
    world.pump(Vec::new());
}

#[then("the top and bottom edges appear green under the pointer interaction")]
fn tb_edges_green(world: &mut ApplicationWorld) {
    let [top, bottom, _, _] = rect_edges(world);
    let Some(ViewportSketchFeedback::Entities(hover)) =
        world.app().window.native.glyph_hover.as_ref()
    else {
        panic!("expected green hover feedback under pointer interaction");
    };
    assert!(hover.entities.contains(&top) && hover.entities.contains(&bottom));
}

#[then("the corresponding parallel glyphs are highlighted red")]
#[then("the corresponding parallel glyphs remain highlighted red")]
fn tb_parallel_glyphs_red(world: &mut ApplicationWorld) {
    let top = edge_by(world, true, 1);
    let id = parallel_id_for(world, top);
    assert_glyphs_red(world, id, 2);
}

#[then("the top and bottom edges appear blue")]
fn tb_edges_blue(world: &mut ApplicationWorld) {
    let [top, bottom, _, _] = rect_edges(world);
    assert_edges_blue(world, &[top, bottom]);
}

#[then("the constraint marking menu offers Delete, Hide, and Hide All Constraints")]
fn menu_offers_delete_hide_all(world: &mut ApplicationWorld) {
    world.expect_text("Delete");
    world.expect_text("Hide");
    world.expect_text("Hide All Constraints");
}

#[then("the rectangle and its constraints remain present")]
fn rectangle_and_constraints_present(world: &mut ApplicationWorld) {
    assert_rectangle_unmoved(world);
    let before = world.text_creation_baseline.clone().unwrap();
    assert_eq!(world.edited_geometry().constraints(), before.constraints());
}

#[then("both the top and bottom parallel glyphs are hidden")]
fn tb_parallel_glyphs_hidden(world: &mut ApplicationWorld) {
    let top = edge_by(world, true, 1);
    let id = parallel_id_for(world, top);
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.constraint == id)
    );
}

#[then("unrelated constraint glyphs remain visible")]
#[then("other constraint glyphs remain visible")]
fn other_glyphs_visible(world: &mut ApplicationWorld) {
    assert!(!world.app().owner.sketch_constraint_marks().is_empty());
}

#[then("the rectangle edges remain visible in their original positions")]
#[then("the rectangle remains in its original position")]
fn rectangle_edges_original(world: &mut ApplicationWorld) {
    assert_rectangle_unmoved(world);
}

#[then("the left and right edges appear blue and their parallel glyphs appear red")]
#[then("the left and right edges remain blue and their parallel glyphs remain red")]
fn lr_blue_and_red(world: &mut ApplicationWorld) {
    let [_, _, left, right] = rect_edges(world);
    let id = parallel_id_for(world, left);
    assert_edges_blue(world, &[left, right]);
    assert_glyphs_red(world, id, 2);
}

#[then("the top and bottom edges appear purple and their parallel glyphs are no longer red")]
fn tb_purple_not_red(world: &mut ApplicationWorld) {
    let [top, bottom, _, _] = rect_edges(world);
    let id = parallel_id_for(world, top);
    assert_edges_unselected(world, &[top, bottom]);
    let marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == id)
        .collect();
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|m| !m.selected));
}

#[then("the marking menu closes")]
fn marking_menu_closes(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
    assert!(!world.text().contains("Hide All Constraints"));
}

#[then("the left and right edges return to purple")]
fn lr_return_to_purple(world: &mut ApplicationWorld) {
    let [_, _, left, right] = rect_edges(world);
    assert_edges_unselected(world, &[left, right]);
}

#[then("their parallel glyphs remain visible without red selection feedback")]
fn lr_glyphs_visible_not_red(world: &mut ApplicationWorld) {
    let left = edge_by(world, false, 0);
    let id = parallel_id_for(world, left);
    let marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == id)
        .collect();
    assert_eq!(marks.len(), 2);
    assert!(marks.iter().all(|m| !m.selected));
}

#[given(
    "the user creates a dimensioned rectangle and applies a single-edge geometric constraint to its top edge"
)]
#[given(
    "the user creates a dimensioned rectangle with several geometric constraints and exits the active command"
)]
fn given_dimensioned_rectangle(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        let btn = diagnostics::pointer_pixels(world.run("Rectangle").center());
        click(world, btn);
        if world.state().sketch_tool_keyboard {
            break;
        }
    }
    let a = world.sketch_pixel_of([-2.5, -1.5]);
    let b = world.sketch_pixel_of([2.5, 1.5]);
    click(world, a);
    click(world, b);
    world.escape();
    world.pump(Vec::new());
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.35 })
        .unwrap();
    world.pump(Vec::new());
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let top = edge_by(world, true, 1);
    let (endpoints, mid) = {
        let g = world.edited_geometry();
        let line = g.line(top).unwrap();
        let p0 = g.point(line.endpoints[0]).unwrap().position;
        let p1 = g.point(line.endpoints[1]).unwrap().position;
        (
            line.endpoints,
            [p0[0].midpoint(p1[0]), p0[1].midpoint(p1[1])],
        )
    };
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_dimension(
            edit.sketch,
            &oblikovati_model::history::SketchDimensionCreation {
                operands: oblikovati_model::sketch::SketchDimensionalConstraintCreation::Measured(
                    oblikovati_model::sketch::MeasuredDimensionOperands::Distance {
                        points: endpoints,
                        measure: oblikovati_model::sketch::DistanceMeasure::Aligned,
                    },
                ),
                expression: "50 mm".into(),
                reference: false,
                text_point: Some([mid[0], mid[1] + 0.8]),
            },
        )
        .unwrap();
    world.pump(Vec::new());
    world.text_creation_baseline = Some(world.edited_geometry());
}

#[given("the rectangle has at least one other geometric constraint")]
fn rectangle_has_other_constraint(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().constraints().len() >= 2);
}

#[given("the user exits the active command and shows all constraint glyphs")]
#[given("all constraint glyphs are shown")]
fn show_all_constraint_glyphs(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the single-edge constraint glyph is visible above the top edge")]
fn single_edge_glyph_visible(world: &mut ApplicationWorld) {
    let id = top_single_edge_constraint(world);
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.constraint == id)
    );
}

#[given("the user selects a visible single-edge constraint glyph above the rectangle's top edge")]
#[when("the user clicks that single-edge constraint glyph")]
fn click_single_edge_glyph(world: &mut ApplicationWorld) {
    let top = edge_by(world, true, 1);
    let id = top_single_edge_constraint(world);
    let pt = glyph_click_pixel(world, id, top);
    click(world, pt);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].target(), SketchPickTarget::GeometricConstraint(id));
}

#[then("the selected glyph appears red and the associated top edge appears blue")]
fn single_glyph_red_top_blue(world: &mut ApplicationWorld) {
    let top = edge_by(world, true, 1);
    let id = top_single_edge_constraint(world);
    assert_glyphs_red(world, id, 1);
    assert_edges_blue(world, &[top]);
}

#[then("the chosen glyph disappears and the top edge returns to its unselected color")]
fn chosen_glyph_hidden_top_unselected(world: &mut ApplicationWorld) {
    let top = edge_by(world, true, 1);
    let id = top_single_edge_constraint(world);
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.constraint == id)
    );
    assert_edges_unselected(world, &[top]);
}

#[then("the rectangle and its length dimension remain visible")]
fn rectangle_and_dimension_visible(world: &mut ApplicationWorld) {
    assert_rectangle_unmoved(world);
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

#[then("the previously hidden glyph is visible again without selection highlighting")]
fn hidden_glyph_visible_unselected(world: &mut ApplicationWorld) {
    let id = top_single_edge_constraint(world);
    let marks = world.app().owner.sketch_constraint_marks();
    let mark = marks
        .iter()
        .find(|m| m.constraint == id)
        .expect("expected previously hidden glyph visible");
    assert!(!mark.selected);
}

#[then("the selected glyph and the other geometric constraint glyphs are hidden")]
fn all_glyphs_hidden(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_constraint_marks().is_empty());
}

#[then("the associated edge returns to its unselected color")]
fn associated_edge_unselected(world: &mut ApplicationWorld) {
    let top = edge_by(world, true, 1);
    assert_edges_unselected(world, &[top]);
}

#[then("the geometric constraint glyphs reappear without the prior selection highlight")]
fn glyphs_reappear_unselected(world: &mut ApplicationWorld) {
    let marks = world.app().owner.sketch_constraint_marks();
    assert!(!marks.is_empty());
    assert!(marks.iter().all(|m| !m.selected));
}
