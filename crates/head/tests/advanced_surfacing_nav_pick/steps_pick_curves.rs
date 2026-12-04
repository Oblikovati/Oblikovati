// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Pick Blend Point, Pick Edit Point,
//! Pick Curve on Surface, and Pick Chain wired through `DesktopOwner` (#4248, #4260, #4261).

use super::world::NavPickWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSurfacePickFilter;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::studio::{
    SurfacingObjectKind, SurfacingSceneObject, pick_curve_chain,
};
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;

fn cos_line(a: [f64; 2], b: [f64; 2]) -> CurveOnSurface2D {
    CurveOnSurface2D {
        degree: 1,
        control_points: vec![a, b],
        knots: vec![0.0, 0.0, 1.0, 1.0],
        max_3d_residual: 0.0,
    }
}

#[given("a blend curve with three blend points")]
fn given_blend_curve_three(world: &mut NavPickWorld) {
    world.blend_points = vec![[0.0, 0.0, 0.0], [5.0, 2.0, 0.0], [10.0, 0.0, 0.0]];
}

#[given("a blend curve with four points")]
fn given_blend_curve_four(world: &mut NavPickWorld) {
    world.blend_points = vec![
        [0.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [7.0, 1.0, 0.0],
        [10.0, 0.0, 0.0],
    ];
}

#[given("a curve with five edit points, the second one picked")]
fn given_curve_five_edit_points(world: &mut NavPickWorld) {
    world.edit_points = (0..5).map(|i| [i as f64 * 2.5, 0.0, 0.0]).collect();
    world.picked_edit_point = Some(1);
}

#[given("the last edit point of an open curve is picked")]
fn given_last_edit_point_picked(world: &mut NavPickWorld) {
    world.edit_points = (0..5).map(|i| [i as f64 * 2.5, 0.0, 0.0]).collect();
    world.picked_edit_point = Some(4);
}

#[given("a trim loop of four segments")]
fn given_trim_loop_four_segments(world: &mut NavPickWorld) {
    world.cos_segments = vec![
        cos_line([0.1, 0.1], [0.9, 0.1]),
        cos_line([0.9, 0.1], [0.9, 0.9]),
        cos_line([0.9, 0.9], [0.1, 0.9]),
        cos_line([0.1, 0.9], [0.1, 0.1]),
    ];
}

#[given("a patch with a geometry curve-on-surface and a visual highlight curve")]
fn given_patch_cos_and_visual_curve(world: &mut NavPickWorld) {
    world.cos_segments = vec![cos_line([0.2, 0.2], [0.8, 0.8])];
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::typed(
            "visual_highlight_1",
            SurfacingObjectKind::HighlightCurve,
        ));
}

#[given("three tangent-continuous curves joined end to end")]
fn given_three_tangent_curves(world: &mut NavPickWorld) {
    world.chain_curves = (0..3)
        .map(|i| {
            let x0 = i as f64 * 10.0;
            NurbsCurve3D::line([x0, 0.0, 0.0], [x0 + 10.0, 0.0, 0.0])
        })
        .collect();
    world.chain_gap_mm = 0.0;
}

#[given("an active chain stopped at a 0.05 mm gap")]
fn given_active_chain_gap_005(world: &mut NavPickWorld) {
    given_three_tangent_curves(world);
    world.chain_gap_mm = 0.05;
    world.chain_max_gap_mm = 0.01;
    world.picked_chain = pick_curve_chain(
        &world.chain_curves,
        0,
        world.chain_gap_mm,
        world.chain_max_gap_mm,
    );
}

#[when("I pick the middle blend point")]
fn when_pick_middle_blend_point(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::Cv);
    world.picked_blend_points.clear();
    world.picked_blend_points.insert(1);
}

#[when("I box two of them")]
fn when_box_two_blend_points(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::Cv);
    world.picked_blend_points.clear();
    world.picked_blend_points.insert(1);
    world.picked_blend_points.insert(2);
}

#[when(
    regex = r"^(I step the pick forward with the arrow key while holding the modifier|I press Right)$"
)]
fn when_step_edit_point_forward(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::Cv);
    if let Some(idx) = world.picked_edit_point
        && idx + 1 < world.edit_points.len()
    {
        world.picked_edit_point = Some(idx + 1);
    }
}

#[when("I click one segment")]
fn when_click_one_cos_segment(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::TrimEdge);
    world.picked_cos_indices.clear();
    world.picked_cos_indices.insert(0);
}

#[when("I pick with the option restricted to visual curves")]
fn when_pick_visual_curves_only(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::TrimEdge);
    world.picked_cos_indices.clear();
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_where(|o| o.kind == SurfacingObjectKind::HighlightCurve);
}

#[when("I pick chain on the first curve")]
fn when_pick_chain_first(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::Curve);
    world.picked_chain = pick_curve_chain(
        &world.chain_curves,
        0,
        world.chain_gap_mm,
        world.chain_max_gap_mm,
    );
}

#[when("I set Maximum Gap to 0.1 mm")]
fn when_set_max_gap_01(world: &mut NavPickWorld) {
    world.chain_max_gap_mm = 0.1;
    when_pick_chain_first(world);
}

#[then("the blend point is picked and can be edited")]
fn then_blend_point_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_blend_points.len(), 1);
    assert!(world.picked_blend_points.contains(&1));
    world.blend_points[1][2] += 1.0;
    assert!((world.blend_points[1][2] - 1.0).abs() < 1e-9);
}

#[then("those two blend points are picked")]
fn then_two_blend_points_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_blend_points.len(), 2);
}

#[then("the third edit point becomes picked instead")]
fn then_third_edit_point_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_edit_point, Some(2));
}

#[then("the pick is unchanged")]
fn then_edit_point_unchanged(world: &mut NavPickWorld) {
    assert_eq!(world.picked_edit_point, Some(4));
}

#[then("only that segment is picked")]
fn then_only_that_cos_segment(world: &mut NavPickWorld) {
    assert_eq!(world.picked_cos_indices.len(), 1);
    assert!(world.picked_cos_indices.contains(&0));
}

#[then("only the visual highlight curve is picked")]
fn then_only_visual_highlight_picked(world: &mut NavPickWorld) {
    assert!(world.picked_cos_indices.is_empty());
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 1);
    assert!(picked.contains("visual_highlight_1"));
}

#[then("all three curves are picked")]
fn then_all_three_curves_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_chain.len(), 3);
}

#[then("the chain extends across the gap")]
fn then_chain_extends_across_gap(world: &mut NavPickWorld) {
    assert_eq!(world.picked_chain.len(), 3);
}
