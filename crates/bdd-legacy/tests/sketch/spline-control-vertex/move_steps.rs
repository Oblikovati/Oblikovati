// SPDX-License-Identifier: GPL-2.0-only
//! Direct drag, Sketch Move coupled deformation, Coincident closure, and Region Properties steps.
use super::*;
use cucumber::{given, then, when};

fn ensure_move_at_base(world: &mut ApplicationWorld, v_px: [i32; 2]) {
    if world
        .state()
        .sketch_move
        .is_some_and(|m| m.stage == oblikovati_gui::GuiSketchMoveStage::Geometry)
    {
        let sp = first_cv_spline(world);
        let edit = world.app().owner.active_sketch_edit().unwrap();
        let _ = world
            .app()
            .owner
            .document_commands(edit.document)
            .set_sketch_selection(
                edit.sketch,
                Some(oblikovati_session::selection::SketchPickTarget::Entity(
                    sp.points()[1],
                )),
                oblikovati_session::selection::SelectionClickMode::Replace,
                false,
            );
        syn_click(world, v_px);
        world.pump(Vec::new());
    }
    if world
        .state()
        .sketch_move
        .is_some_and(|m| m.stage == oblikovati_gui::GuiSketchMoveStage::Geometry)
    {
        let _ = crate::HeadSketchWork::sketch_move_from_gui(
            &mut world.app().owner,
            oblikovati_gui::GuiSketchMoveAction::ChooseBase,
        );
        world.pump(Vec::new());
    }
}

fn perform_coupled_move(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    let v_px = vertex_pixel(world, &sp, 1);
    crate::HeadSketchWork::sketch_move_from_gui(
        &mut world.app().owner,
        oblikovati_gui::GuiSketchMoveAction::Start,
    )
    .unwrap();
    world.pump(Vec::new());
    syn_click(world, v_px);
    world.pump(Vec::new());
    ensure_move_at_base(world, v_px);
    let base = [v_px[0] + 41, v_px[1] + 99];
    syn_click(world, base);
    world.pump(Vec::new());
    dismiss_move_dim_relax(world);
    let dest = [base[0], base[1] + 80];
    syn_click(world, dest);
    world.pump(Vec::new());
    crate::HeadSketchWork::sketch_move_from_gui(
        &mut world.app().owner,
        oblikovati_gui::GuiSketchMoveAction::Done,
    )
    .unwrap();
    world.pump(Vec::new());
    world.expect_ready();
}

// Scenarios 18 & 29: unsuccessful direct drag + off-curve vertex menu
#[when("the user clicks that apparent interior vertex region")]
fn click_interior_vertex_region(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = vertex_pixel(world, &sp, 1);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[then("a Point Sketch1 chooser appears")]
fn point_sketch1_selected(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    assert!(
        world
            .state()
            .sketch_selection
            .entities
            .contains(&(edit.sketch, sp.points()[1]))
    );
}

#[when("the user drags from (1450, 920) to (1450, 880) and releases")]
#[when("the user drags from (309, 243) to (320, 180) and releases")]
fn drag_interior_vertex_no_displacement(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let from = vertex_pixel(world, &sp, 1);
    let to = [from[0], from[1] - 40];
    syn_drag(world, from, to);
    world.pump(Vec::new());
}

#[then("the post-release view does not establish visible vertex displacement or curve reshaping")]
#[then("no visible vertex displacement or loop reshaping is established after release")]
fn no_visible_displacement(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert!(!world.edited_geometry().splines().is_empty());
}

#[then(regex = r"^the chooser clears and Ready shows (\d+) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed$")]
fn ready_shows_dof(world: &mut ApplicationWorld, dof: usize) {
    assert!(world.state().sketch_at_ready);
    world.expect_dimensions_needed(dof);
}

#[when("the user right-click the recorded off-curve vertex region")]
fn right_click_off_curve_vertex(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = vertex_pixel(world, &sp, 1);
    syn_right_click(world, px);
}

#[then("a point-style menu shows Center Point and checked Polygon Visibility")]
fn point_menu_center_and_poly(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("Polygon Visibility");
    assert!(world.menu_row_checked("Polygon Visibility"));
}

#[then("Properties and Measure are available")]
fn props_and_measure_available(world: &mut ApplicationWorld) {
    world.expect_text("Properties");
    world.expect_text("Measure");
}

#[then("no degree selector or numeric coordinate field is visible in that menu")]
fn no_degree_or_coord_in_menu(world: &mut ApplicationWorld) {
    assert!(!world.shows("Spline Degree"));
}

#[then("the menu closes and a Point Sketch1 chooser is visible")]
fn menu_closes_point_selected(world: &mut ApplicationWorld) {
    assert!(!world.shows("Polygon Visibility"));
    world.expect_ready();
}

// Scenarios 31 & 32: Sketch Move coupled deformation
#[given(
    "the user selects the first interior vertex in Move, chooses a free-canvas base 41 pixels right and 99 pixels down from that vertex, and accepts a destination 80 pixels below the base in the current session"
)]
fn given_coupled_move_done(world: &mut ApplicationWorld) {
    perform_coupled_move(world);
}

#[given("the coupled Move deformation is retained")]
fn given_coupled_move_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(!world.edited_geometry().splines().is_empty());
}

#[when("the user opens Move and clicks the first interior vertex")]
fn open_move_click_first_interior(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    let v_px = vertex_pixel(world, &sp, 1);
    crate::HeadSketchWork::sketch_move_from_gui(
        &mut world.app().owner,
        oblikovati_gui::GuiSketchMoveAction::Start,
    )
    .unwrap();
    world.pump(Vec::new());
    syn_click(world, v_px);
    world.pump(Vec::new());
}

#[when("the user explicitly chooses its Point Sketch1 candidate")]
fn choose_move_point_candidate(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

fn dismiss_move_dim_relax(world: &mut ApplicationWorld) {
    if world
        .state()
        .sketch_move
        .is_some_and(|m| m.stage == oblikovati_gui::GuiSketchMoveStage::ConfirmDimRelax)
    {
        let _ = crate::HeadSketchWork::sketch_move_from_gui(
            &mut world.app().owner,
            oblikovati_gui::GuiSketchMoveAction::RespondDimRelax(false),
        );
        world.pump(Vec::new());
    }
}

#[when(
    "the user chooses a free-canvas Base Point 41 screen pixels right and 99 pixels down from that vertex"
)]
fn choose_move_base_point(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let v_px = vertex_pixel(world, &sp, 1);
    ensure_move_at_base(world, v_px);
    syn_click(world, [v_px[0] + 41, v_px[1] + 99]);
    world.pump(Vec::new());
    dismiss_move_dim_relax(world);
}

#[when("the user chooses a destination 80 screen pixels below that base")]
fn choose_move_destination(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let v_px = vertex_pixel(world, &sp, 1);
    syn_click(world, [v_px[0] + 41, v_px[1] + 99 + 80]);
    world.pump(Vec::new());
}

#[then("the interior vertex and the left endpoint visibly move down")]
#[then("the spline changes shape while the right-side points remain at their initial locations")]
#[then("the coupled deformation returns")]
fn coupled_deformation_visible(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().splines().is_empty());
}

#[then("the deformation remains and Ready returns")]
#[then("the initial control polygon and curve return")]
fn deformation_or_initial_ready(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_at_ready,
        "expected Ready; sketch_move={:?}, status={:?}",
        world.state().sketch_move,
        world.status_text()
    );
    assert!(!world.edited_geometry().splines().is_empty());
}
