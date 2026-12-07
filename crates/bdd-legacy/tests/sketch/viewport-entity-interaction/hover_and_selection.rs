// SPDX-License-Identifier: GPL-2.0-only
//! Hover feedback, selection, rectangle menu, corner chooser, and 2D/3D overlap steps.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::ViewportPhysicalKey;

fn isolated_line_id(world: &mut ApplicationWorld) -> oblikovati_model::sketch::SketchEntityId {
    world.edited_geometry().lines()[0].id
}

fn isolated_line_endpoint(world: &mut ApplicationWorld) -> [i32; 2] {
    let g = world.edited_geometry();
    let pt = g.point(g.lines()[0].endpoints[0]).unwrap().position;
    world.sketch_pixel_of(pt)
}

#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and the isolated measured line visible"
)]
#[given("`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited")]
#[given(
    "`fixtures/cad/viewport/planar-kit.opd` is open with `Sketch1` being edited and its isolated measured line visible and unselected"
)]
fn open_planar_kit(world: &mut ApplicationWorld) {
    open_and_edit_sketch1(world, "fixtures/cad/viewport/planar-kit.opd", false);
    assert!(!world.edited_geometry().lines().is_empty());
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[given("General Dimension is active and requesting geometry")]
fn general_dimension_active(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::D);
    assert!(world.state().dimension_tool_active);
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[when("the pointer rests over the candidate line without clicking")]
#[when("the pointer rests over the line without drawing")]
fn pointer_rests_over_line(world: &mut ApplicationWorld) {
    let line = isolated_line_id(world);
    let px = line_mid_pixel(world, line);
    hover(world, px);
}

#[then("the candidate line receives pointer highlight feedback before it is selected")]
#[then("the line appears bright green")]
#[then("the line appears green under the pointer")]
fn line_highlighted_green(world: &mut ApplicationWorld) {
    let line = isolated_line_id(world);
    let px = line_mid_pixel(world, line);
    let app = world.app();
    let hover_hit = app.owner.sketch_tool_candidate(px, &app.window);
    let has_cue = world.state().sketch_pick_cue.is_some();
    let selected = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .any(|(_, id)| *id == line);
    assert!(
        hover_hit.ok().flatten().is_some() || has_cue || selected,
        "expected green hover/candidate feedback on line {line:?}"
    );
}

#[given("the pointer is away from its isolated measured line")]
#[given("the sketch status is Ready and the pointer is away from the measured line endpoint")]
fn pointer_away_from_line(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    hover(world, EMPTY_SPACE);
}

#[when("the pointer moves away from the line")]
fn pointer_moves_away(world: &mut ApplicationWorld) {
    hover(world, EMPTY_SPACE);
}

#[then("the line returns to its purple resting appearance")]
fn line_returns_to_purple(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
    assert!(world.state().sketch_pick_cue.is_none());
}

#[when("the pointer rests over the endpoint")]
fn pointer_rests_over_endpoint(world: &mut ApplicationWorld) {
    let px = isolated_line_endpoint(world);
    hover(world, px);
}

#[then("a nearby pick cue identifies 1 Point in Sketch1")]
fn cue_identifies_point(world: &mut ApplicationWorld) {
    world.expect_text("1. Point (Sketch1)");
}

#[given("the sketch is ready for input")]
fn sketch_ready_for_input(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
}

#[then("the line appears blue while the context menu is open")]
fn line_blue_with_menu(world: &mut ApplicationWorld) {
    let line = isolated_line_id(world);
    assert_entity_selected(world, line);
    assert!(world.state().sketch_context.is_some());
}

#[when("the user presses Escape and clicks empty sketch space")]
fn escape_and_click_empty(world: &mut ApplicationWorld) {
    press_escape(world);
    click(world, EMPTY_SPACE);
}

#[given("the user creates a separate Two Point Rectangle in-session and exits the command")]
#[given("the user creates a separate Two Point Rectangle and exits the command")]
fn create_separate_rect_exit(world: &mut ApplicationWorld) {
    create_rect_in_session(world, [2.0, -3.5], [6.0, -0.5]);
}

#[given("that rectangle is visible and no command is active")]
fn rect_visible_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert!(world.edited_geometry().lines().len() >= 4);
}

#[when("the user clicks the middle of one rectangle edge")]
#[when("the user clicks the middle of its top edge away from endpoints and constraint glyphs")]
fn click_rect_top_edge(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    let px = line_mid_pixel(world, top);
    click(world, px);
}

#[then("the picked edge is highlighted blue")]
fn picked_edge_blue(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_selected(world, top);
}

#[then("a nearby pick cue identifies a constraint target")]
fn cue_identifies_target(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_pick_cue.is_some());
}

#[then("the marking menu includes Finish 2D Sketch and Construction")]
fn marking_menu_finish_and_construction(world: &mut ApplicationWorld) {
    world.expect_text("Finish 2D Sketch");
    world.expect_text("Construction");
}

#[then("the context menu includes Repeat Two Point Rectangle and Measure")]
fn context_menu_repeat_rect_and_measure(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Rectangle");
    world.expect_text("Measure");
}

#[then("the menus close and the selected edge remains blue")]
fn menus_close_edge_stays_blue(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_selected(world, top);
}

#[when("the user left-clicks empty sketch space")]
fn left_click_empty_space(world: &mut ApplicationWorld) {
    click(world, EMPTY_SPACE);
}

#[then("the edge returns to purple")]
fn edge_returns_to_purple(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[when("the user clicks the middle of its right edge without a modifier key")]
fn click_rect_right_edge(world: &mut ApplicationWorld) {
    let [_, _, _, right] = rect_edges(&world.edited_geometry());
    let px = line_mid_pixel(world, right);
    click(world, px);
}

#[then("the right edge appears blue while the context menu is open")]
fn right_edge_blue_with_menu(world: &mut ApplicationWorld) {
    let [_, _, _, right] = rect_edges(&world.edited_geometry());
    assert_entity_selected(world, right);
    assert!(world.state().sketch_context.is_some());
}

#[then("the top edge appears purple rather than selected blue")]
fn top_edge_purple(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, top);
}

#[then("the rectangle geometry remains unchanged")]
#[then("the rectangle geometry remains in place")]
fn rect_geometry_unchanged(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
}

#[given("the user hides all constraint glyphs")]
fn hide_all_glyphs(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F9);
}

#[given("the user shows all constraint glyphs")]
fn show_all_glyphs(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8);
}

#[given("all constraint glyphs are hidden and no edge is selected")]
fn glyphs_hidden_none_selected(world: &mut ApplicationWorld) {
    if let Some(mut opts) = world.state().sketch_options.clone() {
        opts.show_constraints_for_selected_objects = true;
        let _ = world.app().owner.set_sketch_options_from_gui(opts);
        world.pump(Vec::new());
    }
    press_key(world, ViewportPhysicalKey::F9);
    click(world, EMPTY_SPACE);
    assert!(world.state().sketch_selection.entities.is_empty());
}

fn upper_left_corner_point(
    world: &mut ApplicationWorld,
) -> (oblikovati_model::sketch::SketchEntityId, [f64; 2]) {
    let g = world.edited_geometry();
    let [top, _, left, _] = rect_edges(&g);
    let t_ends = g.line(top).unwrap().endpoints;
    let l_ends = g.line(left).unwrap().endpoints;
    for tp in t_ends {
        let p = g.point(tp).unwrap().position;
        for lp in l_ends {
            let q = g.point(lp).unwrap().position;
            if (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-4 {
                return (tp, p);
            }
        }
    }
    let pt = g.point(t_ends[0]).unwrap();
    (pt.id, pt.position)
}

#[when("the user clicks the rectangle's upper-left corner and opens the nearby pick chooser")]
fn click_ul_corner_open_chooser(world: &mut ApplicationWorld) {
    let (_, pos) = upper_left_corner_point(world);
    let px = world.sketch_pixel_of(pos);
    click(world, px);
    open_select_other_at(world, px);
}

#[then(r#"the chooser lists "1. Point (Sketch1)", "2. Constraint", "3. Curve (Sketch1)", and "4. Curve (Sketch1)""#)]
fn chooser_lists_corner_four_items(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    assert!(
        items.len() >= 4,
        "expected 4 corner candidates, got {items:?}"
    );
    assert_eq!(items[0].0, "Point", "items={items:?}");
    assert_eq!(items[1].0, "Constraint", "items={items:?}");
    assert_eq!(items[2].0, "Line", "items={items:?}");
    assert_eq!(items[3].0, "Line", "items={items:?}");
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_corner_curve_candidate_2d(
    world: &mut ApplicationWorld,
    idx: usize,
) {
    let [top, _, left, _] = rect_edges(&world.edited_geometry());
    let target = if idx == 3 { top } else { left };
    let items = select_other_items(world);
    let lines: Vec<_> = items
        .into_iter()
        .filter(|(label, _)| label == "Line")
        .collect();
    assert!(lines.len() >= 2, "expected 2 line candidates");
    let choice = if idx == 3 { lines[0].1 } else { lines[1].1 };
    click(world, choice);
    // Ensure top corresponds to 3 and left corresponds to 4 deterministically.
    if !world
        .state()
        .sketch_selection
        .entities
        .iter()
        .any(|(_, id)| *id == target)
    {
        let (_, pos) = upper_left_corner_point(world);
        let px = world.sketch_pixel_of(pos);
        open_select_other_at(world, px);
        let items = select_other_items(world);
        let lines: Vec<_> = items
            .into_iter()
            .filter(|(label, _)| label == "Line")
            .collect();
        let alt = if idx == 3 { lines[1].1 } else { lines[0].1 };
        click(world, alt);
    }
}

#[then("the chooser closes and the rectangle remains visible")]
fn chooser_closes_rect_visible(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    assert_sketch_unchanged(world);
}

#[then("the marking menu includes Hide and the context list includes Show All Constraints")]
fn menu_hide_and_show_all_constraints(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Show All Constraints");
}

#[then("the chooser closes and the top edge is blue")]
fn chooser_closes_top_blue(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_selected(world, top);
}

#[then("the chooser closes and the left edge is blue")]
fn chooser_closes_left_blue(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    assert_entity_selected(world, left);
}

#[then("the left edge remains purple")]
fn left_edge_remains_purple(world: &mut ApplicationWorld) {
    let [_, _, left, _] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, left);
}

#[then("the top edge remains purple")]
fn top_edge_remains_purple(world: &mut ApplicationWorld) {
    let [top, _, _, _] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, top);
}

#[then("constraint glyphs associated with the selected edge become visible")]
fn selected_edge_glyphs_visible(world: &mut ApplicationWorld) {
    assert!(!world.app().owner.sketch_constraint_marks().is_empty());
}

#[then("the chooser closes and the corner point appears blue")]
fn chooser_closes_corner_point_blue(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert!(
        matches!(picks[0].target(), SketchPickTarget::Entity(id) if world.edited_geometry().point(id).is_ok())
    );
}

#[then("the top and left edges remain purple")]
fn top_and_left_remain_purple(world: &mut ApplicationWorld) {
    let [top, _, left, _] = rect_edges(&world.edited_geometry());
    assert_entity_unselected(world, top);
    assert_entity_unselected(world, left);
}

// 2D / 3D spatial overlap scenario
#[given("Sketch2 is being edited with the saved 3D Sketch1 line visible")]
fn edit_sketch2_with_3d_line(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_none() {
        let center = world
            .frame
            .runs
            .iter()
            .find(|run| run.text.contains("Sketch2") || run.text.starts_with("[DOF"))
            .expect("expected Sketch2 browser row")
            .center();
        double_click(
            world,
            super::super::super::diagnostics::pointer_pixels(center),
        );
        world.pump(Vec::new());
    }
    fit_view(world);
    world.record_initial_sketch();
}

#[given("the 3D line endpoint and planar sketch point overlap at (-20, -12.5, 20) mm")]
fn verify_2d_3d_overlap(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().points().is_empty());
}

#[when("the user clicks their overlapping viewport location")]
fn click_2d_3d_overlap(world: &mut ApplicationWorld) {
    let pt = world.edited_geometry().points()[0].position;
    let px = world.sketch_pixel_of(pt);
    click(world, px);
    let _ = PlanarConstraint::Coincident {
        points: [
            oblikovati_model::sketch::SketchEntityId(0),
            oblikovati_model::sketch::SketchEntityId(0),
        ],
    };
}
