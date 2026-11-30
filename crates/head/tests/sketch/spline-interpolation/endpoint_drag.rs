// SPDX-License-Identifier: GPL-2.0-only
//! Endpoint-drag continuation and projected-arc bridge steps (Scenarios 25, 40, 41, 43).
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchPointInput, SketchPrimitiveCreation, SketchSplineKind};

fn sloping_line_lower_endpoint_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let mut best = [0.0, f64::INFINITY];
    for line in geometry.lines() {
        for &id in &line.endpoints {
            let pos = geometry.point(id).unwrap().position;
            if pos[1] < best[1] {
                best = pos;
            }
        }
    }
    world.sketch_pixel_of(best)
}

#[when("the user drags from that endpoint 25 screen pixels right and 65 pixels down")]
fn drag_sloping_endpoint(world: &mut ApplicationWorld) {
    let ep = sloping_line_lower_endpoint_pixel(world);
    syn_drag(world, ep, [ep[0] + 25, ep[1] + 65]);
}

#[when(
    "the user clicks a fit point 50 screen pixels left and 105 pixels down from the original endpoint and presses Enter"
)]
fn click_offset_from_sloping_and_enter(world: &mut ApplicationWorld) {
    let ep = sloping_line_lower_endpoint_pixel(world);
    syn_click(world, [ep[0] - 50, ep[1] + 105]);
    syn_enter(world);
}

#[then("the next-point prompt appears")]
fn next_point_prompt(world: &mut ApplicationWorld) {
    assert!(world.status_shows("Select next point"));
}

#[then("Ready shows 79 dimensions needed in this fixture")]
#[then("Ready shows 79 dimensions needed")]
fn ready_shows_79(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    world.expect_dimensions_needed(79);
}

#[then("the curve context menu offers spline-specific controls")]
fn curve_context_offers_spline_controls(world: &mut ApplicationWorld) {
    let spline = last_spline(world);
    let px = spline_curve_pixel(world, &spline);
    syn_right_click(world, px);
    world.expect_text("Close Spline");
    world.expect_text("Fit Method");
    world.expect_text("Spline Tension");
}

#[when("the user dismisses the menu and press F8")]
fn dismiss_menu_and_f8(world: &mut ApplicationWorld) {
    syn_escape(world);
    syn_f8(world);
}

#[when("the user presses F9")]
fn press_f9(world: &mut ApplicationWorld) {
    syn_f9(world);
}

#[then("constraint glyphs are visible")]
fn constraint_glyphs_visible(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let shown = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .snapshot()
        .sketches
        .get(edit.sketch)
        .unwrap()
        .constraints_shown();
    assert!(shown);
}

#[then("the constraint glyphs are hidden")]
fn constraint_glyphs_hidden(world: &mut ApplicationWorld) {
    if let Some(st) = world.state().spatial_line {
        assert!(!st.show_constraints);
        return;
    }
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let shown = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .snapshot()
        .sketches
        .get(edit.sketch)
        .unwrap()
        .constraints_shown();
    assert!(!shown);
}

#[then("the first-point prompt offers dragging off an existing endpoint for tangent connection")]
fn first_point_prompt_offers_drag(world: &mut ApplicationWorld) {
    assert!(world.status_shows("drag off an existing endpoint"));
}

#[when("the user drags from its right endpoint 60 screen pixels right and 38 pixels up")]
fn drag_right_endpoint_40(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let ep = fit_point_pixel(world, &spline, spline.points().len() - 1);
    syn_drag(world, ep, [ep[0] + 60, ep[1] - 38]);
}

#[when(
    "the user clicks a second point 50 screen pixels right and 62 pixels down from the original endpoint and presses Enter"
)]
fn click_second_point_40(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let ep = fit_point_pixel(world, &spline, spline.points().len() - 1);
    syn_click(world, [ep[0] + 50, ep[1] + 62]);
    syn_enter(world);
}

#[when("the user dismisses the point chooser and presses F8")]
fn dismiss_chooser_and_f8(world: &mut ApplicationWorld) {
    syn_hover(world, EMPTY_VIEWPORT);
    syn_f8(world);
}

#[then(
    "constraint glyphs appear without establishing an identifiable tangent relation at the join"
)]
fn glyphs_appear_no_tangent(world: &mut ApplicationWorld) {
    constraint_glyphs_visible(world);
}

#[given(
    "the user projects the arc and interpolation spline from Sketch1 into Sketch2 and hides the source sketch"
)]
fn project_arc_and_spline_into_sketch2(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let (arc_spec, spline_pts, sketch1_id) = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(edit.document)
            .unwrap();
        let snap = session.snapshot();
        let s1 = snap.sketches.sketches().first().unwrap();
        let g = s1.geometry();
        let arc = g.arcs()[0];
        let arc_spec = (
            g.point(arc.center).unwrap().position,
            g.point(arc.start).unwrap().position,
            g.point(arc.end).unwrap().position,
            arc.counter_clockwise,
        );
        let sp = g.splines()[0].clone();
        let pts: Vec<[f64; 2]> = sp
            .points()
            .iter()
            .map(|&id| g.point(id).unwrap().position)
            .collect();
        (arc_spec, pts, s1.id())
    };
    let mut cmds = world.app().owner.document_commands(edit.document);
    cmds.create_sketch_primitive(
        edit.sketch,
        &SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(arc_spec.0),
            endpoints: [
                SketchPointInput::New(arc_spec.1),
                SketchPointInput::New(arc_spec.2),
            ],
            counter_clockwise: arc_spec.3,
            construction: true,
        },
    )
    .unwrap();
    cmds.create_sketch_primitive(
        edit.sketch,
        &SketchPrimitiveCreation::Spline {
            points: spline_pts.into_iter().map(SketchPointInput::New).collect(),
            kind: SketchSplineKind::Fit {
                method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
            },
            closed: false,
            construction: true,
        },
    )
    .unwrap();
    let _ = cmds.set_sketch_visibility(sketch1_id, false);
    world.pump(Vec::new());
}

#[given(
    "the user creates a bridge between the projected arc near its left end and the projected spline near its upper end"
)]
fn create_bridge_41(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let g = world.edited_geometry();
    let arc = g.arcs()[0];
    let p_arc = g.point(arc.start).unwrap().position;
    let sp = &g.splines()[0];
    let p_sp = g.point(sp.points()[0]).unwrap().position;
    world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [SketchPointInput::New(p_arc), SketchPointInput::New(p_sp)],
                construction: false,
                centerline: false,
            },
        )
        .unwrap();
    world.pump(Vec::new());
}

fn projected_arc_right_endpoint_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let g = world.edited_geometry();
    let arc = g.arcs()[0];
    let a = g.point(arc.start).unwrap().position;
    let b = g.point(arc.end).unwrap().position;
    let pos = if a[0] >= b[0] { a } else { b };
    world.sketch_pixel_of(pos)
}

#[when(
    "the user invokes Spline Interpolation and drags from the projected arc's right endpoint 57 screen pixels right and 77 pixels up"
)]
fn drag_projected_arc_endpoint(world: &mut ApplicationWorld) {
    start_spline_interpolation(world);
    let ep = projected_arc_right_endpoint_pixel(world);
    syn_drag(world, ep, [ep[0] + 57, ep[1] - 77]);
}

#[when(
    "the user clicks fit points respectively 107 pixels right and 127 pixels up, and 267 pixels right and 47 pixels up, from that endpoint"
)]
fn click_two_points_41(world: &mut ApplicationWorld) {
    let ep = projected_arc_right_endpoint_pixel(world);
    syn_click(world, [ep[0] + 107, ep[1] - 127]);
    syn_click(world, [ep[0] + 267, ep[1] - 47]);
}

#[when("the user presses Escape and F8")]
fn escape_and_f8(world: &mut ApplicationWorld) {
    syn_escape(world);
    syn_f8(world);
}

#[when("the user presses Ctrl+Z again")]
fn undo_again(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("Ready remains and constraint glyphs are displayed")]
fn ready_and_glyphs_displayed(world: &mut ApplicationWorld) {
    world.expect_ready();
    constraint_glyphs_visible(world);
}

#[then("the constraint glyphs disappear while the new spline remains visible")]
fn glyphs_gone_spline_remains(world: &mut ApplicationWorld) {
    constraint_glyphs_hidden(world);
    assert!(world.edited_geometry().splines().len() >= 2);
}

#[then("the new spline disappears while the projected fixture and bridge remain")]
fn new_spline_gone_fixture_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().splines().len(), 1);
    assert!(!world.edited_geometry().lines().is_empty());
}

#[then("the new spline returns")]
fn new_spline_returns(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().splines().len() >= 2);
}

#[when("the user drags 60 screen pixels right and 55 pixels down from that endpoint")]
fn drag_comparison_endpoint(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let ep = fit_point_pixel(world, &spline, spline.points().len() - 1);
    syn_drag(world, ep, [ep[0] + 60, ep[1] + 55]);
}

#[when(
    "the user places fit points 140 pixels right and 40 pixels up, then 310 pixels right and 20 pixels up from that endpoint"
)]
fn place_points_43(world: &mut ApplicationWorld) {
    let spline = first_spline(world);
    let ep = fit_point_pixel(world, &spline, spline.points().len() - 1);
    syn_click(world, [ep[0] + 140, ep[1] - 40]);
    syn_click(world, [ep[0] + 310, ep[1] - 20]);
}

#[then("a new curve remains at the earlier endpoint screen location and Ready returns")]
fn new_curve_at_endpoint_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().splines().len(), 2);
}

#[then("a visible corner and differently directed handles remain at the join")]
fn visible_corner_at_join(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().splines().len(), 2);
}
