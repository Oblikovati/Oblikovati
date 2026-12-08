// SPDX-License-Identifier: GPL-2.0-only
//! 2D control-vertex spline implementations for steps shared with `sketch3d/spline/polygon_selection.rs`.
use super::*;
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

pub(in crate::native::gui_loop_tests::application_bdd) fn create_cv_spline_four_2d(
    world: &mut ApplicationWorld,
) {
    start_spline_cv(world);
    for mm in [[0., 0.], [10., 30.], [30., 30.], [40., 0.]] {
        let px = mm_pixel(world, mm);
        syn_click(world, px);
    }
    syn_enter(world);
    syn_escape(world);
    world.expect_ready();
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn polygon_visible_idle_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    assert!(is_polygon_visible(world, sp.id()));
    world.expect_ready();
}

pub(in crate::native::gui_loop_tests::application_bdd) fn spline_unselected_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    assert!(
        !world
            .state()
            .sketch_selection
            .entities
            .contains(&(edit.sketch, sp.id()))
    );
}

pub(in crate::native::gui_loop_tests::application_bdd) fn polygon_remains_visible_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    assert!(is_polygon_visible(world, sp.id()));
}

pub(in crate::native::gui_loop_tests::application_bdd) fn dismiss_and_select_curve_2d(
    world: &mut ApplicationWorld,
) {
    syn_escape(world);
    let sp = first_cv_spline(world);
    let px = spline_curve_pixel(world, &sp);
    syn_click(world, px);
    world.pump(Vec::new());
}

pub(in crate::native::gui_loop_tests::application_bdd) fn polygon_visibility_unchecked_2d(
    world: &mut ApplicationWorld,
) {
    world.expect_text("Polygon Visibility");
    assert!(!world.menu_row_checked("Polygon Visibility"));
}

pub(in crate::native::gui_loop_tests::application_bdd) fn click_endpoint_open_chooser_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let px = vertex_pixel(world, &sp, 0);
    syn_click(world, px);
    syn_right_click(world, px);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn chooser_lists_point_two_curves_2d(
    world: &mut ApplicationWorld,
) {
    let ctx = world
        .state()
        .sketch_context
        .clone()
        .expect("expected sketch context at endpoint");
    assert!(ctx.candidates.iter().any(|c| c.label == "Point"));
    assert!(ctx.candidates.iter().any(|c| c.label != "Point"));
    assert!(ctx.spline.cv_polygon_candidate.is_some());
}

pub(in crate::native::gui_loop_tests::application_bdd) fn chooser_lists_point_one_curve_2d(
    world: &mut ApplicationWorld,
) {
    let ctx = world
        .state()
        .sketch_context
        .clone()
        .expect("expected sketch context at endpoint");
    assert!(ctx.candidates.iter().any(|c| c.label == "Point"));
    assert!(ctx.candidates.iter().any(|c| c.label != "Point"));
    assert!(ctx.spline.cv_polygon_candidate.is_none());
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_first_curve_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(SketchPickTarget::Entity(sp.id())),
            SelectionClickMode::Replace,
            false,
        )
        .unwrap();
    syn_escape(world);
    world.pump(Vec::new());
}

pub(in crate::native::gui_loop_tests::application_bdd) fn complete_spline_selected_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    assert!(
        world
            .state()
            .sketch_selection
            .entities
            .contains(&(edit.sketch, sp.id()))
    );
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_second_curve_2d(
    world: &mut ApplicationWorld,
) {
    if world.edited_geometry().splines().is_empty() {
        let row = world.run("Select Other");
        let mut items: Vec<_> = world
            .frame
            .runs
            .iter()
            .filter(|run| {
                run.minimum[0] > row.maximum[0]
                    && (run.minimum[1] - row.minimum[1]).abs() < 220.
                    && matches!(run.text.as_str(), "Circle" | "Curve" | "Arc" | "Line")
            })
            .map(|run| (run.minimum[1], diagnostics::pointer_pixels(run.center())))
            .collect();
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (_, px) = items.get(1).unwrap_or_else(|| {
            panic!("expected second Curve candidate in Select Other: {items:?}")
        });
        syn_click(world, *px);
        world.pump(Vec::new());
        return;
    }
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(SketchPickTarget::SplineControlPolygon {
                parent: sp.id(),
                segment_index: 0,
            }),
            SelectionClickMode::Replace,
            false,
        )
        .unwrap();
    syn_escape(world);
    world.pump(Vec::new());
}

pub(in crate::native::gui_loop_tests::application_bdd) fn context_offers_insert_and_poly_2d(
    world: &mut ApplicationWorld,
) {
    world.expect_text("Insert Vertex");
    world.expect_text("Polygon Visibility");
    assert!(world.menu_row_checked("Polygon Visibility"));
}

pub(in crate::native::gui_loop_tests::application_bdd) fn click_polygon_segment_and_right_click_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let g = world.edited_geometry();
    let a = g.point(sp.points()[1]).unwrap().position;
    let b = g.point(sp.points()[2]).unwrap().position;
    let px = world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    syn_click(world, px);
    world.pump(Vec::new());
    syn_right_click(world, EMPTY_CANVAS);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn right_click_spline_curve_away_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    fixtures::frame_spline(world, &sp);
    let px = spline_curve_pixel(world, &sp);
    syn_right_click(world, px);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn select_spline_curve_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(SketchPickTarget::Entity(sp.id())),
            SelectionClickMode::Replace,
            false,
        )
        .unwrap();
    world.pump(Vec::new());
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_point_candidate_2d(
    world: &mut ApplicationWorld,
) {
    let sp = first_cv_spline(world);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world
        .app()
        .owner
        .document_commands(edit.document)
        .set_sketch_selection(
            edit.sketch,
            Some(SketchPickTarget::Entity(sp.points()[0])),
            SelectionClickMode::Replace,
            false,
        )
        .unwrap();
    syn_escape(world);
    world.pump(Vec::new());
}
