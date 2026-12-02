// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for Scenarios 01, 02, 04, 05, and 08 of `edit-coordinate-system`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::{
    COORD_MEM, active_coord_view, assert_vec3_near, click_canvas_menu_item,
    click_solid_circular_edge, click_triad_origin, invoke_edit_coordinate_system_from_browser,
    open_sketch3_browser_context_menu, open_starting_solid, set_right_view,
    sketch3_rectangle_corner_world, solid_circular_face_center,
};
use cucumber::{given, then, when};

const CONSTRAIN: &str = "##ribbon-additional-Constrain";

#[given(
    "`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 being edited"
)]
fn open_editing_sketch3(world: &mut ApplicationWorld) {
    open_starting_solid(world, true);
}

#[given("`fixtures/cad/edit-coordinate-system/starting-solid.opd` is open with Sketch3 finished")]
fn open_finished_sketch3(world: &mut ApplicationWorld) {
    open_starting_solid(world, false);
}

#[when("the user invoke Constrain > Edit Coordinate System")]
fn invoke_constrain_edit_coord(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .resize([2400, 900])
        .expect("resize for full Sketch ribbon");
    world.pump(Vec::new());
    super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Constrain");
    world.pump(Vec::new());
    let command = world.run_in_window(CONSTRAIN, "EditCoordinateSystem");
    world.click(diagnostics::pointer_pixels(command.center()));
    world.pump(Vec::new());
}

#[then("an information message requires exiting the sketch and using its context menu")]
fn info_message_requires_exit(world: &mut ApplicationWorld) {
    world.expect_text("Finish the sketch");
    world.expect_text("context menu");
}

#[when("the user dismiss the message and finish Sketch3")]
fn dismiss_and_finish_sketch3(world: &mut ApplicationWorld) {
    world.click_text("OK");
    world.pump(Vec::new());
    world.expect_no_text("Finish the sketch");
    world.finish_sketch();
    world.pump(Vec::new());
}

#[when("the user finish Sketch3 and open its browser context menu")]
fn finish_and_open_menu(world: &mut ApplicationWorld) {
    world.finish_sketch();
    world.pump(Vec::new());
    open_sketch3_browser_context_menu(world);
}

#[then("Edit Coordinate System is available")]
fn edit_coord_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Edit Coordinate System"));
}

#[when("the user invoke it")]
fn invoke_menu_item(world: &mut ApplicationWorld) {
    world.click_text("Edit Coordinate System");
    world.pump(Vec::new());
}

#[when("the user choose Edit Coordinate System from Sketch3's browser context menu")]
fn choose_edit_coord_from_browser(world: &mut ApplicationWorld) {
    invoke_edit_coordinate_system_from_browser(world);
}

#[when("the user reopen Edit Coordinate System from Sketch3's context menu")]
fn reopen_edit_coord_from_browser(world: &mut ApplicationWorld) {
    invoke_edit_coordinate_system_from_browser(world);
}

#[when(
    "the user set the view to RIGHT and choose Edit Coordinate System from Sketch3's browser context menu"
)]
#[when("the user set the view to RIGHT and open Edit Coordinate System")]
fn right_view_and_open_edit_coord(world: &mut ApplicationWorld) {
    set_right_view(world);
    invoke_edit_coordinate_system_from_browser(world);
}

#[then("the origin and axis manipulators appear with the alignment selection prompt")]
#[then("the alignment triad and Origin X-axis Y-axis prompt appear")]
fn triad_and_prompt_appear(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("expected active Edit Coordinate System triad");
    assert!(
        crate::HeadWindow::model_pixel(&world.app().window.native, view.origin_world).is_ok(),
        "expected projected origin handle"
    );
    assert!(
        crate::HeadWindow::model_pixel(&world.app().window.native, view.x_tip_world).is_ok(),
        "expected projected X-axis arrow"
    );
    assert!(
        crate::HeadWindow::model_pixel(&world.app().window.native, view.y_tip_world).is_ok(),
        "expected projected Y-axis arrow"
    );
    world.expect_text("X");
    world.expect_text("Y");
    assert!(
        view.prompt.contains("Origin")
            && view.prompt.contains("X-axis")
            && view.prompt.contains("Y-axis"),
        "unexpected alignment prompt: {:?}",
        view.prompt
    );
}

#[when("the user select the origin manipulator and then the solid circular edge")]
#[when("the user relocate the origin to the solid circular edge center")]
fn select_origin_and_circular_edge(world: &mut ApplicationWorld) {
    click_triad_origin(world);
    click_solid_circular_edge(world);
}

#[then("the preview origin moves to the solid circular face center")]
#[then("the origin triad moves to the circular edge center")]
fn preview_origin_at_circular_center(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("active Edit Coordinate System view");
    let expected = solid_circular_face_center(world);
    assert_vec3_near(view.origin_world, expected, 1.0e-3, "preview origin");
}

#[when("the user right-click and choose the explicit OK control")]
#[when("the user commit with the explicit OK control")]
#[when("the user right-click and choose OK")]
#[when("the user open the marking menu and click explicit OK")]
fn commit_with_ok(world: &mut ApplicationWorld) {
    click_canvas_menu_item(world, "OK");
}

#[when("the user right-click and choose Cancel")]
fn cancel_via_menu(world: &mut ApplicationWorld) {
    click_canvas_menu_item(world, "Cancel");
}

#[then("the editor closes and Sketch3 is translated while the solid face stays stationary")]
fn editor_closes_and_sketch_translates(world: &mut ApplicationWorld) {
    assert!(
        active_coord_view(world).is_none(),
        "expected Edit Coordinate System editor to close"
    );
    let expected_solid =
        COORD_MEM.with(|m| m.borrow().initial_solid_center.expect("initial solid"));
    assert_vec3_near(
        solid_circular_face_center(world),
        expected_solid,
        1.0e-4,
        "solid circular face center must stay stationary",
    );
}

#[then("the rectangle corner formerly at the origin coincides with the solid circular face center")]
#[then("the rectangle corner moves to the circular face center")]
fn rectangle_corner_at_circular_center(world: &mut ApplicationWorld) {
    let expected = solid_circular_face_center(world);
    let corner = sketch3_rectangle_corner_world(world);
    assert_vec3_near(corner, expected, 1.0e-3, "relocated rectangle corner");
    COORD_MEM.with(|m| m.borrow_mut().relocated_corner_world = Some(corner));
}

#[then("the origin triad returns to its original position and axis directions")]
fn triad_returns_to_original(world: &mut ApplicationWorld) {
    let view = active_coord_view(world).expect("reopened Edit Coordinate System view");
    let initial = COORD_MEM.with(|m| m.borrow().initial_plane.expect("initial plane"));
    let recipe = initial.recipe();
    assert_vec3_near(
        view.origin_world,
        recipe.origin,
        1.0e-4,
        "restored triad origin",
    );
    let x_dir = [
        (view.x_tip_world[0] - view.origin_world[0]) / 2.0,
        (view.x_tip_world[1] - view.origin_world[1]) / 2.0,
        (view.x_tip_world[2] - view.origin_world[2]) / 2.0,
    ];
    let y_dir = [
        (view.y_tip_world[0] - view.origin_world[0]) / 2.0,
        (view.y_tip_world[1] - view.origin_world[1]) / 2.0,
        (view.y_tip_world[2] - view.origin_world[2]) / 2.0,
    ];
    assert_vec3_near(x_dir, recipe.x_axis, 1.0e-4, "restored X axis");
    assert_vec3_near(y_dir, recipe.y_axis, 1.0e-4, "restored Y axis");
}

#[when("the user undo and redo the origin relocation")]
fn undo_and_redo_origin(world: &mut ApplicationWorld) {
    let initial_corner =
        COORD_MEM.with(|m| m.borrow().initial_corner_world.expect("initial corner"));
    world.undo();
    world.pump(Vec::new());
    let after_undo = sketch3_rectangle_corner_world(world);
    assert_vec3_near(after_undo, initial_corner, 1.0e-3, "corner after undo");
    world.redo();
    world.pump(Vec::new());
}

#[then("undo restores the original corner position and redo restores the relocated position")]
fn verify_redo_corner(world: &mut ApplicationWorld) {
    let relocated =
        COORD_MEM.with(|m| m.borrow().relocated_corner_world.expect("relocated corner"));
    let after_redo = sketch3_rectangle_corner_world(world);
    assert_vec3_near(after_redo, relocated, 1.0e-3, "corner after redo");
}

#[when("the user press Escape before selecting a reference")]
fn press_escape_unchanged(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the triad disappears without a visible placement change")]
fn triad_disappears_unchanged(world: &mut ApplicationWorld) {
    assert!(
        active_coord_view(world).is_none(),
        "expected triad to disappear on Escape"
    );
    let initial = COORD_MEM.with(|m| m.borrow().initial_corner_world.expect("initial corner"));
    assert_vec3_near(
        sketch3_rectangle_corner_world(world),
        initial,
        1.0e-4,
        "placement unchanged after Escape",
    );
}
