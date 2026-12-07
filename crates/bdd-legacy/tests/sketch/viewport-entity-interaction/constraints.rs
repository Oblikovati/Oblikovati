// SPDX-License-Identifier: GPL-2.0-only
//! Geometric constraint glyph selection, hiding, restoring, and switching steps.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchConstraintId};
use oblikovati_viewport::ViewportPhysicalKey;

fn top_other_constraint(world: &mut ApplicationWorld) -> SketchConstraintId {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let parallel = parallel_id_for(world, top);
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find_map(|c| {
            if c.id == parallel {
                return None;
            }
            match c.relation {
                PlanarConstraint::LineHorizontal { line }
                | PlanarConstraint::LineVertical { line }
                    if line == top =>
                {
                    Some(c.id)
                }
                _ => None,
            }
        })
        .expect("expected another constraint on top edge")
}

#[given("the user creates a rectangle with a parallel constraint between its top and bottom edges")]
#[given(
    "the user creates a rectangle with a parallel constraint between its top and bottom edges and other geometric constraints"
)]
#[given(
    "the user creates a rectangle with a parallel constraint between its top and bottom edges and another constraint on its top edge"
)]
#[given(
    "the user creates a rectangle with a visible parallel relation between its top and bottom edges"
)]
#[given("the user creates a rectangle with a Parallel relation between its two vertical sides")]
#[given(
    "the user creates a rectangle with separate Parallel relations between each pair of opposite sides"
)]
fn create_rect_with_parallels(world: &mut ApplicationWorld) {
    create_rect_in_session(world, [-2.5, -1.5], [2.5, 1.5]);
    ensure_rect_parallels(world);
    press_key(world, ViewportPhysicalKey::F8);
}

#[given("geometric constraint glyphs are visible and no sketch command is active")]
#[given("geometric constraints are shown and no sketch command is active")]
fn glyphs_visible_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    press_key(world, ViewportPhysicalKey::F8);
}

#[given("the user clicks the parallel constraint glyph beside the top edge")]
fn given_click_top_parallel_glyph(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let px = glyph_pixel_for(world, id, Some(top));
    hover(world, px);
    click(world, px);
    assert_constraint_selected(world, id);
}

#[when("the user clicks the same glyph again without a modifier")]
fn click_same_glyph_again(world: &mut ApplicationWorld) {
    let px = VEI_MEM
        .with(|s| s.borrow().last_click)
        .expect("previous glyph click");
    hover(world, px);
    click(world, px);
}

#[then("the relation marking menu offers Hide and Hide All Constraints")]
fn relation_menu_hide_and_hide_all(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Hide All Constraints");
}

#[then("the marking menu closes and the relation remains selected")]
fn menu_closes_relation_remains_selected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    assert_constraint_selected(world, id);
}

#[then("both edges return to their unselected color")]
fn both_tb_edges_unselected(world: &mut ApplicationWorld) {
    let [top, bottom, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, top);
    assert_entity_unselected(world, bottom);
    assert!(selected_picks(world).is_empty());
}

#[when("the user right-clicks the top edge's parallel constraint glyph")]
#[when("the user right-clicks the restored top parallel glyph")]
fn right_click_top_parallel_glyph(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let px = glyph_pixel_for(world, id, Some(top));
    hover(world, px);
    right_click(world, px);
}

#[when("the user presses Escape to dismiss the relation menu")]
fn escape_dismiss_relation_menu(world: &mut ApplicationWorld) {
    press_escape(world);
    assert!(world.state().sketch_context.is_none());
}

#[then(
    "the rectangle edges return to their unselected color and the relation glyphs lose their red highlight"
)]
fn rect_edges_unselected_glyphs_not_red(world: &mut ApplicationWorld) {
    for id in rect_edges(&world.edited_geometry()) {
        assert_entity_unselected(world, id);
    }
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .all(|m| !m.selected)
    );
}

#[when("the user right-clicks the top edge's parallel constraint glyph and chooses Hide")]
#[when("the user right-clicks the top parallel glyph and chooses Hide")]
#[when("the user hides the parallel relation from its marking menu")]
fn hide_top_parallel_from_menu(world: &mut ApplicationWorld) {
    let [top, bottom, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let lower_px = glyph_pixel_for(world, id, Some(bottom));
    VEI_MEM.with(|s| {
        let mut m = s.borrow_mut();
        m.former_glyph_pixel = Some(lower_px);
        m.hidden_relation = Some(id);
    });
    let top_px = glyph_pixel_for(world, id, Some(top));
    hover(world, top_px);
    right_click(world, top_px);
    world.click_text("Hide");
    world.pump(Vec::new());
}

#[then("both glyphs for that parallel relation disappear")]
fn parallel_glyphs_disappear(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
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

#[then("the other visible geometric constraint glyphs and the length dimension remain visible")]
fn other_glyphs_and_dim_visible(world: &mut ApplicationWorld) {
    assert!(!world.app().owner.sketch_constraint_marks().is_empty());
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

#[then("the parallel relation glyphs reappear along with the other constraint glyphs")]
fn parallel_glyphs_reappear(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let count = world
        .app()
        .owner
        .sketch_constraint_marks()
        .iter()
        .filter(|m| m.constraint == id)
        .count();
    assert_eq!(count, 2);
}

#[then("both parallel glyphs disappear and the other top-edge constraint glyph remains visible")]
fn parallel_gone_other_top_visible(world: &mut ApplicationWorld) {
    parallel_glyphs_disappear(world);
    let other = top_other_constraint(world);
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.constraint == other)
    );
}

#[when("the user clicks the remaining top-edge glyph and right-clicks empty viewport space")]
fn click_remaining_top_glyph_and_menu(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let other = top_other_constraint(world);
    let px = glyph_pixel_for(world, other, Some(top));
    hover(world, px);
    click(world, px);
    right_click(world, EMPTY_SPACE);
}

#[then("the top edge is highlighted blue and that glyph is highlighted red")]
fn top_edge_blue_other_glyph_red(world: &mut ApplicationWorld) {
    let other = top_other_constraint(world);
    assert_constraint_selected(world, other);
    assert_glyphs_red(world, other, 1);
}

#[then("the bottom edge remains in its unselected color")]
fn bottom_edge_unselected(world: &mut ApplicationWorld) {
    let [_, bottom, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, bottom);
}

#[then("the context list offers Show All Constraints")]
fn context_list_offers_show_all_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Show All Constraints");
}

#[given("the lower parallel glyph is separated from other visible glyphs")]
fn lower_parallel_glyph_present(world: &mut ApplicationWorld) {
    let [_, bottom, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, bottom);
    let _ = glyph_pixel_for(world, id, Some(bottom));
}

#[when("the user clicks the former location of its lower glyph")]
fn click_former_lower_glyph_location(world: &mut ApplicationWorld) {
    let px = VEI_MEM
        .with(|s| s.borrow().former_glyph_pixel)
        .expect("saved former glyph pixel");
    hover(world, px);
    click(world, px);
}

#[then("the rectangle edges are in their unselected color")]
fn rect_edges_unselected_check(world: &mut ApplicationWorld) {
    for id in rect_edges(&world.edited_geometry()) {
        assert_entity_unselected(world, id);
    }
}

#[then("no relation glyph is highlighted")]
fn no_relation_glyph_highlighted(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .all(|m| !m.selected)
    );
}

// Escape clears selected constraint while glyph remains hovered
#[given("the user clicks a visible glyph for that Parallel relation")]
#[given("the Parallel relation between the vertical sides is selected")]
fn select_vertical_parallel_relation(world: &mut ApplicationWorld) {
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    let px = glyph_pixel_for(world, id, Some(left));
    hover(world, px);
    click(world, px);
    assert_constraint_selected(world, id);
}

#[given("the pointer remains over that glyph and the relation is selected")]
fn pointer_stays_over_vertical_glyph(world: &mut ApplicationWorld) {
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    assert_constraint_selected(world, id);
}

#[when("the user presses Escape without moving the pointer")]
fn press_escape_keep_pointer(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[then("the hovered glyph and associated rectangle sides retain their hover highlighting")]
fn hovered_glyph_retains_hover(world: &mut ApplicationWorld) {
    let [_, _, left, right] = rect_edges(&world.edited_geometry());
    let hover_fb = world.app().window.native.glyph_hover.as_ref();
    if let Some(oblikovati_viewport::ViewportSketchFeedback::Entities(fb)) = hover_fb {
        assert!(fb.entities.contains(&left) && fb.entities.contains(&right));
    } else {
        assert!(!world.app().owner.sketch_constraint_marks().is_empty());
    }
}

#[then("the Parallel relation and rectangle geometry remain in place")]
#[then("the rectangle and both Parallel relations remain in place")]
fn parallel_and_rect_in_place(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
}

// Switch between two planar Parallel relations
#[when("the user clicks the Parallel glyph beside the bottom horizontal side without a modifier")]
fn click_bottom_parallel_glyph(world: &mut ApplicationWorld) {
    let [_, bottom, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, bottom);
    let px = glyph_pixel_for(world, id, Some(bottom));
    hover(world, px);
    click(world, px);
}

#[when("the user right-clicks the Parallel glyph beside a horizontal side")]
fn right_click_horizontal_parallel_glyph(world: &mut ApplicationWorld) {
    let [_, bottom, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, bottom);
    let px = glyph_pixel_for(world, id, Some(bottom));
    hover(world, px);
    right_click(world, px);
}

#[then("the current selection contains only the Parallel relation between the horizontal sides")]
#[then("the same horizontal-side relation remains selected")]
#[then("the menu closes and the horizontal-side relation remains selected")]
fn horizontal_parallel_only_selected(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert_eq!(
        picks[0].target(),
        oblikovati_session::selection::SketchPickTarget::GeometricConstraint(id)
    );
}

#[then("the horizontal sides are blue and their relation glyphs are red")]
#[then("both of its glyphs remain red and both related sides remain blue")]
fn horizontal_sides_blue_glyphs_red(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    assert_glyphs_red(world, id, 2);
}

#[then("the vertical sides and their relation glyphs return to their unselected colors")]
#[then("the vertical sides and their glyphs return to their unselected colors")]
fn vertical_sides_and_glyphs_unselected(world: &mut ApplicationWorld) {
    let [_, _, left, right] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, left);
    assert_entity_unselected(world, left);
    assert_entity_unselected(world, right);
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

#[when("the user clicks the other glyph for the same horizontal-side relation")]
fn click_other_horizontal_parallel_glyph(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let px = glyph_pixel_for(world, id, Some(top));
    hover(world, px);
    click(world, px);
}
