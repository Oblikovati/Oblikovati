// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/point`: standalone planar point selection, marking menu, and F8/F9 clearing.
use super::super::super::ApplicationWorld;
use super::super::fixtures::PointMark;
use super::{
    EMPTY, FIRST, choose_center_point, open_context_menu, open_xy_sketch_fixture,
    set_center_point_format,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchSelectionContext;
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_viewport::ViewportPhysicalKey;

const RECT_A: [i32; 2] = [760, 420];
const RECT_B: [i32; 2] = [940, 540];

fn standalone_point_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    let curve_points: Vec<SketchEntityId> = geometry
        .lines()
        .iter()
        .flat_map(|line| line.endpoints)
        .collect();
    geometry
        .points()
        .iter()
        .find(|point| point.position != [0., 0.] && !curve_points.contains(&point.id))
        .expect("expected a standalone planar sketch point")
        .id
}

fn entity_selected(world: &mut ApplicationWorld, id: SketchEntityId) -> bool {
    world
        .state()
        .sketch_selection
        .entities
        .iter()
        .any(|(_, entity)| *entity == id)
}

fn standalone_point_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let id = standalone_point_id(world);
    let pos = world.edited_geometry().point(id).unwrap().position;
    world.sketch_pixel_of(pos)
}

fn place_standalone_center_point(world: &mut ApplicationWorld) {
    set_center_point_format(world, true);
    world.select_point_tool();
    world.sketch_click(FIRST);
    world.escape();
    world.pump(Vec::new());
    world.hover(EMPTY);
}

fn create_constrained_rectangle(world: &mut ApplicationWorld) {
    world.click_text("Rectangle");
    world.pump(Vec::new());
    world.sketch_click(RECT_A);
    world.sketch_click(RECT_B);
    world.escape();
    world.pump(Vec::new());
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4, "expected 4 rectangle lines");
    assert!(
        !geometry.constraints().is_empty(),
        "expected rectangle geometric constraints"
    );
}

fn expect_point_marking_menu(world: &mut ApplicationWorld, checked: bool, check_finish: bool) {
    let context = world
        .state()
        .sketch_context
        .expect("expected active sketch context menu");
    assert_eq!(
        context.selection_kind,
        Some(GuiSketchSelectionContext::Point),
        "expected point-specific marking menu"
    );
    assert_eq!(
        context.center_point, checked,
        "expected Center Point checked={checked}"
    );
    world.expect_text("Center Point");
    if check_finish {
        world.expect_text("Finish 2D Sketch");
    }
}

#[given("a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open for sketch editing")]
fn open_writable_empty_xy(world: &mut ApplicationWorld) {
    open_xy_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("the user places a standalone point with Center Point enabled and ends Point placement")]
fn place_standalone_center_point_step(world: &mut ApplicationWorld) {
    place_standalone_center_point(world);
}

#[given(
    "the user places a standalone center point, ends Point placement, and converts it to a regular point"
)]
fn place_and_convert_to_regular(world: &mut ApplicationWorld) {
    place_standalone_center_point(world);
    let pixel = standalone_point_pixel(world);
    open_context_menu(world, pixel);
    choose_center_point(world);
    let id = standalone_point_id(world);
    assert!(
        !world.edited_geometry().is_center_point(id),
        "expected standalone point converted to regular dot"
    );
}

#[given(
    "the user creates a rectangle with geometric constraints and a separate standalone center point"
)]
fn create_rectangle_and_center_point(world: &mut ApplicationWorld) {
    create_constrained_rectangle(world);
    place_standalone_center_point(world);
}

#[given(
    "the user creates a rectangle with visible geometric constraint glyphs and a separate regular point"
)]
fn create_rectangle_visible_glyphs_and_regular_point(world: &mut ApplicationWorld) {
    create_constrained_rectangle(world);
    set_center_point_format(world, false);
    world.select_point_tool();
    world.sketch_click(FIRST);
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[given("no sketch command is active and the regular point is selected")]
fn no_command_regular_point_selected(world: &mut ApplicationWorld) {
    if !world.state().sketch_at_ready {
        world.escape();
        world.pump(Vec::new());
    }
    let id = standalone_point_id(world);
    assert!(
        !world.edited_geometry().is_center_point(id),
        "expected regular point"
    );
    let pixel = standalone_point_pixel(world);
    world.sketch_click(pixel);
    world.pump(Vec::new());
    assert!(
        entity_selected(world, id),
        "expected regular point selected"
    );
}

#[when("the user right-clicks the regular point marker")]
fn right_click_regular_point_marker(world: &mut ApplicationWorld) {
    let pixel = standalone_point_pixel(world);
    open_context_menu(world, pixel);
}

#[when(regex = r"^the user presses (F8|F9) and right-clicks empty viewport space$")]
fn press_visibility_key_and_right_click_empty(world: &mut ApplicationWorld, key: String) {
    let physical = if key == "F8" {
        ViewportPhysicalKey::F8
    } else {
        ViewportPhysicalKey::F9
    };
    world.key(physical, false);
    world.pump(Vec::new());
    open_context_menu(world, EMPTY);
}

#[then("the marking menu shows Center Point checked and offers Finish 2D Sketch")]
fn marking_menu_center_point_checked_and_finish(world: &mut ApplicationWorld) {
    expect_point_marking_menu(world, true, true);
}

#[then("the marking menu again shows Center Point checked")]
fn marking_menu_again_center_point_checked(world: &mut ApplicationWorld) {
    expect_point_marking_menu(world, true, false);
}

#[then("the marking menu offers Center Point without a check mark and offers Finish 2D Sketch")]
fn marking_menu_center_point_unchecked_and_finish(world: &mut ApplicationWorld) {
    expect_point_marking_menu(world, false, true);
}

#[then("the marking menu again offers Center Point without a check mark")]
fn marking_menu_again_center_point_unchecked(world: &mut ApplicationWorld) {
    expect_point_marking_menu(world, false, false);
}

#[then("the center-point cross remains selected in blue")]
fn center_point_cross_selected_blue(world: &mut ApplicationWorld) {
    let id = standalone_point_id(world);
    assert!(
        world.edited_geometry().is_center_point(id),
        "expected center point"
    );
    assert!(
        entity_selected(world, id),
        "expected center point to remain selected"
    );
    let pixel = standalone_point_pixel(world);
    world.expect_point_mark(pixel, PointMark::Cross);
}

#[then("the point remains selected as a blue dot")]
fn regular_point_dot_selected_blue(world: &mut ApplicationWorld) {
    let id = standalone_point_id(world);
    assert!(
        !world.edited_geometry().is_center_point(id),
        "expected regular point"
    );
    assert!(
        entity_selected(world, id),
        "expected regular point to remain selected"
    );
    let pixel = standalone_point_pixel(world);
    world.expect_point_mark(pixel, PointMark::Dot);
}

#[then("the point is no longer selected in blue")]
#[then("the regular point is no longer selected in blue")]
fn point_no_longer_selected(world: &mut ApplicationWorld) {
    let id = standalone_point_id(world);
    assert!(
        !entity_selected(world, id),
        "expected point selection to be cleared"
    );
}

#[then("the general sketch marking menu offers Create Line and Finish 2D Sketch")]
fn general_sketch_marking_menu(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected active sketch context menu");
    assert!(
        context.selection_kind.is_none(),
        "expected general sketch marking menu, got {:?}",
        context.selection_kind
    );
    assert!(
        world.shows("Create Line") || world.shows("Line"),
        "expected Line/Create Line in general sketch marking menu: {:?}",
        world.text()
    );
    assert!(
        world.shows("Finish 2D Sketch") || world.shows("Finish Sketch"),
        "expected Finish Sketch in general sketch marking menu: {:?}",
        world.text()
    );
}

#[then("the point-specific checked Center Point action is absent")]
#[then("the point-specific Center Point action is absent")]
fn point_specific_center_point_absent(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected active sketch context menu");
    assert!(
        context.point.is_none() && context.selection_kind.is_none(),
        "expected no point-specific selection context, got {context:?}"
    );
}

#[then("the point and rectangle remain in place")]
fn point_and_rectangle_remain(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4, "expected 4 rectangle lines");
    let _ = standalone_point_id(world);
}
