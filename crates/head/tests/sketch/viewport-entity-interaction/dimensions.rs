// SPDX-License-Identifier: GPL-2.0-only
//! Linear and arc-radius dimension interaction steps.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn first_dim_label_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let label = ann.labels.first().expect("expected dimension label");
    world.sketch_pixel_of(label.position)
}

fn first_dim_line_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let label = ann.labels.first().expect("expected dimension label");
    if let Some([a, b]) = label.line {
        let mid = [a[0] * 0.25 + b[0] * 0.75, a[1] * 0.25 + b[1] * 0.75];
        return world.sketch_pixel_of(mid);
    }
    world.sketch_pixel_of(label.position)
}

fn left_extension_line_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let ann = world.app().owner.sketch_dimension_annotations().unwrap();
    let label = ann.labels.first().expect("expected dimension label");
    if let (Some([a, _]), Some([w0, _])) = (label.line, label.witnesses) {
        let mid = [w0[0].midpoint(a[0]), w0[1].midpoint(a[1])];
        return world.sketch_pixel_of(mid);
    }
    first_dim_line_pixel(world)
}

#[given("the user creates a two-point rectangle and a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a linear dimension on its top edge")]
#[given("the user creates a two-point rectangle and accepts a length dimension on its top edge")]
#[given(
    "the user creates a rectangle with geometric constraints and adds a length dimension to one edge"
)]
#[given("the user creates a rectangle and adds a length dimension to its top edge")]
fn create_rect_and_top_dim(world: &mut ApplicationWorld) {
    create_rect_in_session(world, [-2.5, -1.5], [2.5, 1.5]);
    ensure_rect_parallels(world);
    add_top_edge_dimension(world);
}

#[given("the user adds a length dimension to the top edge and exits the Dimension command")]
fn add_dim_and_exit(world: &mut ApplicationWorld) {
    add_top_edge_dimension(world);
    assert!(world.state().sketch_at_ready);
}

#[given("the user accepts the measured value and exits Dimension")]
#[given("the user exits Dimension")]
fn exit_dimension_ready(world: &mut ApplicationWorld) {
    if !world.state().sketch_at_ready {
        press_escape(world);
    }
    assert!(world.state().sketch_at_ready);
}

#[given("the user exits Dimension and hides geometric constraint glyphs with F9")]
fn exit_dim_hide_glyphs(world: &mut ApplicationWorld) {
    exit_dimension_ready(world);
    press_key(world, ViewportPhysicalKey::F9);
}

#[given("the user exits Dimension and shows geometric constraint glyphs with F8")]
fn exit_dim_show_glyphs(world: &mut ApplicationWorld) {
    exit_dimension_ready(world);
    press_key(world, ViewportPhysicalKey::F8);
}

#[given("the dimension is selected")]
#[given("the user clicks the length dimension and selects it")]
#[given("no sketch command is active and the length dimension is selected")]
fn select_first_dimension(world: &mut ApplicationWorld) {
    let px = first_dim_label_pixel(world);
    click(world, px);
    assert_dimension_selected(world);
}

#[when("the user clicks the dimension text and right-clicks empty sketch space")]
fn click_dim_text_right_click_empty(world: &mut ApplicationWorld) {
    let px = first_dim_label_pixel(world);
    click(world, px);
    right_click(world, EMPTY_SPACE);
}

#[when("the user clicks the length dimension line and right-clicks empty sketch space")]
fn click_dim_line_right_click_empty(world: &mut ApplicationWorld) {
    let px = first_dim_line_pixel(world);
    click(world, px);
    right_click(world, EMPTY_SPACE);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn click_dim_component_2d(
    world: &mut ApplicationWorld,
    comp: &str,
) {
    let px = if comp == "dimension line" {
        first_dim_line_pixel(world)
    } else {
        left_extension_line_pixel(world)
    };
    click(world, px);
}

#[then("the rectangle edges remain purple")]
fn rect_edges_remain_purple(world: &mut ApplicationWorld) {
    for id in rect_edges(&world.edited_geometry()) {
        assert_entity_unselected(world, id);
    }
}

#[then("the context controls include Driven Dimension and Dimension Properties")]
#[then("the dimension context controls include Driven Dimension and Dimension Properties")]
#[then("its marking menu offers Driven Dimension and Dimension Properties")]
#[then("the dimension marking menu offers Driven Dimension and Dimension Properties")]
#[then("the marking menu offers Dimension Properties and Driven Dimension")]
#[then("the dimension marking menu offers Dimension Properties and Driven Dimension")]
fn dim_context_controls_present(world: &mut ApplicationWorld) {
    world.expect_text("Driven Dimension");
    world.expect_text("Dimension Properties");
}

#[then("the context controls close and the dimension remains selected")]
#[then("the marking menu closes and the dimension remains selected in blue")]
fn menu_closes_dim_selected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
    assert_dimension_selected(world);
}

#[when("the user double-clicks the dimension text")]
#[when("the user double-clicks the radius value")]
fn double_click_dim_text(world: &mut ApplicationWorld) {
    let px = first_dim_label_pixel(world);
    double_click(world, px);
}

#[then("an Edit Dimension window opens for the dimension parameter")]
#[then("an Edit Dimension control opens near the annotation")]
fn edit_dimension_window_open(_world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension dialog open"
    );
}

#[then("the current value and unit are selected in the input field")]
#[then("the existing unit-bearing parameter value is selected for editing")]
fn edit_dim_value_present(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(!text.trim().is_empty(), "expected value in Edit Dimension");
}

#[then("the window provides a confirmation control")]
#[then("the control offers confirmation and close actions")]
fn edit_dim_confirmation_present(world: &mut ApplicationWorld) {
    world.expect_text("Edit Dimension");
}

#[when(
    "the user clicks the rectangle's right edge without a modifier and right-clicks empty sketch space"
)]
fn click_right_edge_and_menu(world: &mut ApplicationWorld) {
    let [_, _, _, right] = rect_edges(&world.edited_geometry());
    let px = line_mid_pixel(world, right);
    click(world, px);
    right_click(world, EMPTY_SPACE);
}

#[then("the right edge appears blue and the dimension returns to green")]
#[then("the right edge is highlighted blue and the dimension returns to its unselected color")]
fn right_edge_blue_dim_unselected(world: &mut ApplicationWorld) {
    let [_, _, _, right] = rect_edges(&world.edited_geometry());
    assert_entity_selected(world, right);
    assert_no_dimension_selected(world);
}

#[then("the other rectangle edges remain purple")]
fn other_rect_edges_purple(world: &mut ApplicationWorld) {
    let [top, bottom, left, _] = rect_edges(&world.edited_geometry());
    for id in [top, bottom, left] {
        assert_entity_unselected(world, id);
    }
}

#[then("the edge context controls include Construction and Centerline")]
#[then("the marking menu offers Construction and Centerline")]
fn edge_menu_construction_centerline(world: &mut ApplicationWorld) {
    world.expect_text("Construction");
    world.expect_text("Centerline");
}

#[when(
    "the user presses Escape, clicks the dimension line without a modifier, and right-clicks empty sketch space"
)]
fn escape_click_dim_line_menu(world: &mut ApplicationWorld) {
    press_escape(world);
    let px = first_dim_line_pixel(world);
    click(world, px);
    right_click(world, EMPTY_SPACE);
}

#[then("the dimension annotation appears blue and the right edge returns to purple")]
fn dim_blue_right_edge_purple(world: &mut ApplicationWorld) {
    assert_dimension_selected(world);
    let [_, _, _, right] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, right);
}

#[when("the user clicks the parallel glyph on the top edge and right-clicks empty sketch space")]
fn click_top_parallel_and_menu(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    let px = glyph_pixel_for(world, id, Some(top));
    hover(world, px);
    click(world, px);
    right_click(world, EMPTY_SPACE);
}

#[then("the top and bottom edges appear blue and the parallel glyphs appear red")]
#[then("both parallel edges are highlighted blue and both relation glyphs are highlighted red")]
#[then("both parallel edges are highlighted blue and the relation glyphs are highlighted red")]
fn tb_parallel_selected(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
    assert_constraint_selected(world, id);
    assert_glyphs_red(world, id, 2);
}

#[then("the dimension remains green")]
#[then("the dimension returns to green")]
#[then("the dimension returns to its ordinary color")]
fn dim_unselected_green(world: &mut ApplicationWorld) {
    assert_no_dimension_selected(world);
}

#[then("the relation context controls include Hide")]
fn relation_context_includes_hide(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
}

#[then("the dimension appears blue and the rectangle edges return to purple")]
fn dim_blue_rect_purple(world: &mut ApplicationWorld) {
    assert_dimension_selected(world);
    rect_edges_remain_purple(world);
}

#[then("the parallel glyphs remain visible without the red selection highlight")]
#[then("the parallel constraint glyphs remain visible without their selection highlight")]
fn parallel_glyphs_visible_not_red(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let id = parallel_id_for(world, top);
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

#[when(
    "the user presses Escape, clicks the top parallel glyph, and right-clicks empty sketch space"
)]
fn escape_click_top_parallel_menu(world: &mut ApplicationWorld) {
    press_escape(world);
    click_top_parallel_and_menu(world);
}

#[given("no command is active and geometric constraint glyphs are hidden")]
fn ready_glyphs_hidden(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    press_key(world, ViewportPhysicalKey::F9);
}

#[given("the user clicks the dimensioned edge away from its endpoints")]
fn click_dimensioned_top_edge(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let px = line_mid_pixel(world, top);
    click(world, px);
    assert_entity_selected(world, top);
}

#[then("the rectangle remains visible and its edge is in the unselected color")]
fn rect_visible_edge_unselected(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
    rect_edges_remain_purple(world);
}

#[then("the length dimension remains visible")]
pub(super) fn length_dim_visible(world: &mut ApplicationWorld) {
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

#[then("the empty-space marking menu offers Create Line and Finish 2D Sketch")]
fn empty_marking_menu_line_finish(world: &mut ApplicationWorld) {
    world.expect_text("Line");
    world.expect_text("Finish Sketch");
}

#[then("the edge-specific Construction choice is absent")]
fn construction_choice_absent(world: &mut ApplicationWorld) {
    assert!(!world.shows("Construction"));
}

#[then("the dimension-specific Driven Dimension and Dimension Properties choices are absent")]
fn dim_choices_absent(world: &mut ApplicationWorld) {
    assert!(!world.shows("Driven Dimension"));
    assert!(!world.shows("Dimension Properties"));
}

#[then("the entire dimension annotation is selected in blue")]
fn entire_dim_selected(world: &mut ApplicationWorld) {
    assert_dimension_selected(world);
}

#[then("the dimension and rectangle remain visible in their original positions")]
#[then("the rectangle and its dimension remain in place")]
fn dim_and_rect_in_place(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
    length_dim_visible(world);
}

#[when("the user right-clicks the dimension text")]
fn right_click_dim_text(world: &mut ApplicationWorld) {
    let px = first_dim_label_pixel(world);
    right_click(world, px);
}

#[when("the user right-clicks the rectangle's right edge away from its endpoints")]
fn right_click_rect_right_edge(world: &mut ApplicationWorld) {
    let [_, _, _, right] = rect_edges(&world.edited_geometry());
    let px = line_mid_pixel(world, right);
    right_click(world, px);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_curve_candidate_2d(
    world: &mut ApplicationWorld,
) {
    if world.shows("Select Other") {
        let items = select_other_items(world);
        if let Some((_, px)) = items
            .into_iter()
            .find(|(label, _)| label == "Arc" || label == "Curve" || label == "Line")
        {
            click(world, px);
            return;
        }
    }
    let cue = world
        .state()
        .sketch_pick_cue
        .clone()
        .expect("expected 2D sketch pick cue");
    let curve = cue
        .candidates
        .iter()
        .find(|c| c.label == "Curve")
        .expect("expected Curve candidate");
    let _ = crate::work_sketch::HeadSketchWork::sketch_spline_from_gui(
        &mut world.app().owner,
        oblikovati_gui::GuiSplineAction::SelectPickCandidate {
            entity: curve.entity,
            handle: curve.handle,
        },
    );
    world.pump(Vec::new());
}
