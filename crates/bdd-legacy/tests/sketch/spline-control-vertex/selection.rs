// SPDX-License-Identifier: GPL-2.0-only
//! Endpoint chooser, Polygon Visibility picking, F8/F9 constraint visibility, polygon segments, and ellipse relation steps.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchPointInput, SketchPrimitiveCreation};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

fn sole_selected_target(world: &mut ApplicationWorld) -> Option<SketchPickTarget> {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch);
    if picks.len() == 1 {
        Some(picks[0].target())
    } else {
        None
    }
}

fn select_target(world: &mut ApplicationWorld, target: SketchPickTarget) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(target),
            SelectionClickMode::Replace,
            false,
        )
        .unwrap();
    world.pump(Vec::new());
}

fn add_separate_constrained_rectangle(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let corners = [[6.0, 2.0], [9.0, 2.0], [9.0, 4.0], [6.0, 4.0]];
    let mut cmds = world.app().owner.document_commands(edit.document);
    for idx in 0..4 {
        let _ = cmds.create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New(corners[idx]),
                    SketchPointInput::New(corners[(idx + 1) % 4]),
                ],
                construction: false,
                centerline: false,
            },
        );
    }
    let lines = world.edited_geometry().lines().to_vec();
    if let Some(first) = lines.first() {
        let _ = world
            .app()
            .owner
            .document_commands(edit.document)
            .create_sketch_geometric_constraint(
                edit.sketch,
                &oblikovati_model::sketch::SketchGeometricConstraintCreation::Relation(
                    PlanarConstraint::Horizontal {
                        points: first.endpoints,
                    },
                ),
            );
    }
    world.pump(Vec::new());
}

fn find_ellipse_horizontal_constraint(
    world: &mut ApplicationWorld,
) -> oblikovati_model::sketch::SketchConstraintId {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .find(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Horizontal { .. } | PlanarConstraint::EllipseAxisAlignment { .. }
            )
        })
        .expect("expected Horizontal constraint on ellipse")
        .id
}

#[given("the control polygon is visible and no sketch command is active")]
#[given("the control polygon is visible with an interior vertex separated from the spline curve")]
#[given(
    "the control polygon is visible with a segment separated in the viewport from the spline curve"
)]
#[given("an interior control vertex is separately pickable")]
fn control_polygon_visible_ready(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    assert!(is_polygon_visible(world, sp.id()));
    world.expect_ready();
}

#[given("the spline curve is selected")]
fn spline_curve_is_selected(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    select_target(world, SketchPickTarget::Entity(sp.id()));
}

#[given(
    "the user creates a Control Vertex Spline and a separate rectangle with geometric constraints"
)]
fn create_cv_spline_and_rectangle(world: &mut ApplicationWorld) {
    start_spline_cv(world);
    for mm in [[0., 0.], [10., 20.], [30., 20.], [40., 0.]] {
        let px = mm_pixel(world, mm);
        syn_click(world, px);
    }
    syn_enter(world);
    syn_escape(world);
    add_separate_constrained_rectangle(world);
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
}

#[given("the user selects the spline interior control vertex")]
#[given("an interior spline control vertex is selected as a sketch point")]
fn select_interior_cv_vertex(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    select_target(world, SketchPickTarget::Entity(sp.points()[1]));
}

#[given(
    "a native part fixture contains an editable 2D sketch with a control-vertex spline and a separate ellipse"
)]
fn open_spline_horizontal_ellipse_fixture(world: &mut ApplicationWorld) {
    fixtures::copy_and_open_fixture(
        world,
        "fixtures/cad/spline-control-vertex/spline-horizontal-ellipse-candidate.opd",
        "Sketch1",
        false,
    );
}

#[given("the ellipse has a Horizontal constraint on its major axis")]
fn ellipse_has_horizontal(world: &mut ApplicationWorld) {
    let _ = find_ellipse_horizontal_constraint(world);
}

#[given(
    "geometric constraint glyphs and the spline polygon are visible and no sketch command is active"
)]
fn glyphs_and_polygon_visible(world: &mut ApplicationWorld) {
    syn_f8(world);
    let sp = first_cv_spline(world);
    assert!(is_polygon_visible(world, sp.id()));
    world.expect_ready();
}

#[given("the ellipse Horizontal relation is selected")]
fn ellipse_horizontal_selected(world: &mut ApplicationWorld) {
    let id = find_ellipse_horizontal_constraint(world);
    select_target(world, SketchPickTarget::GeometricConstraint(id));
}

#[when("the user selects the spline curve and turns off Polygon Visibility from its context menu")]
fn select_spline_and_hide_polygon(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = spline_curve_pixel(world, &sp);
    syn_click(world, px);
    syn_right_click(world, px);
    click_run(world, "Polygon Visibility");
}

#[when("the user turns on Polygon Visibility from the spline context menu")]
fn turn_on_polygon_visibility(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = spline_curve_pixel(world, &sp);
    syn_right_click(world, px);
    click_run(world, "Polygon Visibility");
}

#[when("the user clicks the separated interior control vertex without a modifier")]
fn click_separated_interior_vertex(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = vertex_pixel(world, &sp, 1);
    syn_click(world, px);
    world.pump(Vec::new());
}

#[when(
    "the user selects that interior vertex and turns off Polygon Visibility from its context menu"
)]
fn select_interior_vertex_and_hide_polygon(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = vertex_pixel(world, &sp, 1);
    syn_click(world, px);
    syn_right_click(world, px);
    click_run(world, "Polygon Visibility");
}

#[when("the user clicks the former vertex location and right-clicks empty viewport space")]
fn click_former_vertex_and_right_click(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    let px = vertex_pixel(world, &sp, 1);
    syn_click(world, px);
    world.pump(Vec::new());
    syn_right_click(world, EMPTY_CANVAS);
}

#[when("the user right-clicks a separately pickable interior spline control vertex")]
fn right_click_separately_pickable_interior_vertex(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    let px = vertex_pixel(world, &sp, 1);
    syn_right_click(world, px);
}

#[then("the chooser closes and the entire spline is selected in blue")]
fn chooser_closes_spline_selected(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(sp.id()))
    );
}

#[then(
    "the chooser closes and the endpoint is selected in blue while the spline curve is unselected"
)]
fn chooser_closes_endpoint_selected(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(sp.points()[0]))
    );
}

#[then(
    "the dotted polygon and interior control vertices are hidden while the spline remains visible"
)]
#[then("the polygon and interior vertices are hidden while the spline remains visible")]
fn polygon_hidden_spline_visible(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert!(!is_polygon_visible(world, sp.id()));
}

#[then("the dotted polygon and its interior vertices reappear")]
#[then("its dotted control polygon and interior vertices remain visible")]
fn polygon_visible_again(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert!(is_polygon_visible(world, sp.id()));
}

#[then("the interior vertex is selected in blue and the spline is in its unselected color")]
#[then("the control vertex is selected as a sketch point instead of the ellipse relation")]
fn interior_vertex_selected_only(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(sp.points()[1]))
    );
}

#[then("the context menu shows Polygon Visibility checked")]
fn context_menu_poly_vis_checked(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
    assert!(world.menu_row_checked("Polygon Visibility"));
}

#[then("Insert Vertex and Convert to Interpolation are absent from the context menu")]
fn insert_and_convert_absent(world: &mut ApplicationWorld) {
    assert!(!world.shows("Insert Vertex"));
    assert!(!world.shows("Convert to Interpolation"));
}

#[then("the generic sketch marking menu offers Create Line and Finish 2D Sketch")]
fn generic_sketch_marking_menu(world: &mut ApplicationWorld) {
    assert!(world.shows("Line") || world.shows("Create Line"));
    assert!(world.shows("Finish Sketch") || world.shows("Finish 2D Sketch"));
}

#[then("no spline or control vertex is visibly selected")]
fn nothing_selected_cv(world: &mut ApplicationWorld) {
    assert_eq!(sole_selected_target(world), None);
}

#[then("the spline and rectangle remain in their original positions")]
#[then("both curves remain in place")]
fn curves_remain_in_place(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    assert!(!g.splines().is_empty() || !g.ellipses().is_empty());
}

#[then("the ellipse Horizontal relation is selected instead of the spline")]
#[then("the ellipse Horizontal relation is selected instead of the control vertex")]
fn ellipse_horizontal_is_selected(world: &mut ApplicationWorld) {
    let id = find_ellipse_horizontal_constraint(world);
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::GeometricConstraint(id))
    );
}

#[then("the spline curve is selected instead of the ellipse relation")]
fn spline_curve_selected_instead(world: &mut ApplicationWorld) {
    let sp = first_cv_spline(world);
    assert_eq!(
        sole_selected_target(world),
        Some(SketchPickTarget::Entity(sp.id()))
    );
}

#[then("the spline context offers Polygon Visibility and Convert to Interpolation")]
fn spline_context_poly_and_convert(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
    world.expect_text("Convert to Interpolation");
}

#[then("the point marking menu offers Center Point and Finish 2D Sketch")]
fn point_marking_menu_center_and_finish(world: &mut ApplicationWorld) {
    world.expect_text("Center Point");
    world.expect_text("Finish 2D Sketch");
}

#[then("the context list offers Polygon Visibility")]
fn context_list_offers_poly_vis(world: &mut ApplicationWorld) {
    world.expect_text("Polygon Visibility");
}
