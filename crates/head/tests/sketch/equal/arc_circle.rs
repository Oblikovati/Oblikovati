// SPDX-License-Identifier: GPL-2.0-only
//! Arc-circle Equal scenarios (equal-09, equal-10, equal-11, equal-12).
use super::equal_fixtures::{
    arc_radius, compact, equal_glyphs, expect_equal_first_prompt, invoke_equal, invoke_fix,
};
use super::horizontal_fixtures::{
    last_geometry, open_fixture_with_sketch, pre_escape_status, sketch_pixel, synthetic_click,
    synthetic_hover, synthetic_right_click,
};
use super::tangent_fixtures::{
    arc_midpoint_pixel, circle_boundary_pixel, close_measure, open_measure,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::{
    application_prompts::{ApplicationPrompt, PromptFrequency},
    sketch::{PlanarConstraint, SketchEntityId},
};

fn arc_and_circle(world: &mut ApplicationWorld) -> (SketchEntityId, SketchEntityId) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1, "expected one arc");
    assert_eq!(geometry.circles().len(), 1, "expected one circle");
    (geometry.arcs()[0].id, geometry.circles()[0].id)
}

#[given(
    "a writable copy of `fixtures/cad/equal/arc-circle-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_arc_circle(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/equal/arc-circle-right-candidate.opd");
}

#[given("the user applies Fix to the circle")]
fn apply_fix_to_circle(world: &mut ApplicationWorld) {
    invoke_fix(world);
    let (_, circle) = arc_and_circle(world);
    let px = circle_boundary_pixel(world, circle, 0.0);
    synthetic_click(world, px);
    world.escape();
    world.pump(Vec::new());
}

#[given("an independent three-point arc and the fixed circle are present")]
fn verify_arc_and_fixed_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (arc, circle) = arc_and_circle(world);
    assert!((arc_radius(&geometry, arc) - 0.2).abs() < 1e-4);
    assert!((geometry.circle(circle).unwrap().radius - 0.36).abs() < 1e-4);
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::FixCircle { circle: id, .. } if id == circle
    )));
}

#[given("the user applies Equal to the arc followed by the fixed circle in this session")]
fn apply_equal_arc_then_circle_session(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let (arc, circle) = arc_and_circle(world);
    let arc_px = arc_midpoint_pixel(world, arc);
    let circle_px = circle_boundary_pixel(world, circle, 0.0);
    synthetic_click(world, arc_px);
    synthetic_click(world, circle_px);
    world.escape();
    world.pump(Vec::new());
}

// equal-09
#[when("the user invoke Equal and select the arc then fixed circle")]
#[when("Equal selects the arc then fixed circle")]
fn equal_selects_arc_then_fixed_circle(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let (arc, circle) = arc_and_circle(world);
    let arc_px = arc_midpoint_pixel(world, arc);
    let circle_px = circle_boundary_pixel(world, circle, 0.0);
    synthetic_click(world, arc_px);
    synthetic_click(world, circle_px);
}

#[then("the arc enlarges and paired Equal glyphs appear")]
fn arc_enlarges_with_paired_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (arc, _) = arc_and_circle(world);
    assert!((arc_radius(&geometry, arc) - 0.36).abs() < 1e-4);
    assert_eq!(equal_glyphs(world).len(), 2, "expected paired Equal glyphs");
}

#[then("the circle stays in place and the first-selection prompt returns")]
fn circle_stays_and_first_prompt_returns(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (_, circle_id) = arc_and_circle(world);
    let circle = geometry.circle(circle_id).unwrap();
    let center = geometry.point(circle.center).unwrap().position;
    assert!((center[0] - (-0.5)).hypot(center[1] - 1.0) < 1e-5);
    assert!((circle.radius - 0.36).abs() < 1e-5);
    expect_equal_first_prompt(world);
}

#[then("Ready returns with the relation retained")]
fn ready_with_relation_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(
        world
            .edited_geometry()
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
    );
}

// equal-10
#[given("the arc has been made Equal to a fixed circle of radius 3.600 mm")]
fn verify_arc_equal_to_3600_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (arc, circle) = arc_and_circle(world);
    assert!((arc_radius(&geometry, arc) - 0.36).abs() < 1e-4);
    assert!((geometry.circle(circle).unwrap().radius - 0.36).abs() < 1e-4);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
    );
}

fn arc_fraction_pixel(world: &mut ApplicationWorld, arc_id: SketchEntityId, t: f64) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry.arc(arc_id).expect("expected sketch arc");
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let from = (start[1] - center[1]).atan2(start[0] - center[0]);
    let to = (end[1] - center[1]).atan2(end[0] - center[0]);
    let turn = if arc.counter_clockwise {
        (to - from).rem_euclid(std::f64::consts::TAU)
    } else {
        -(from - to).rem_euclid(std::f64::consts::TAU)
    };
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let angle = from + turn * t;
    sketch_pixel(
        world,
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ],
    )
}

#[when("Measure selects the arc and circle")]
fn measure_selects_arc_and_circle(world: &mut ApplicationWorld) {
    open_measure(world);
    let (arc, circle) = arc_and_circle(world);
    let arc_px = arc_fraction_pixel(world, arc, 0.25);
    let circle_px = circle_boundary_pixel(world, circle, 0.0);
    synthetic_click(world, arc_px);
    synthetic_click(world, circle_px);
}

#[then("both display radius 3.600 mm and diameter 7.200 mm")]
fn both_display_3600_and_7200(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let c = compact(&text);
    assert_eq!(c.matches("Radius3.600mm").count(), 2, "got {text:?}");
    assert_eq!(c.matches("Diameter7.200mm").count(), 2, "got {text:?}");
}

#[then("their displayed lengths are respectively 9.240 mm and 22.619 mm")]
fn lengths_9240_and_22619(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let c = compact(&text);
    assert!(c.contains("Length9.240mm"), "got {text:?}");
    assert!(c.contains("Length22.619mm"), "got {text:?}");
}

#[then("their displayed angles are respectively 147.06 and 360.00 degrees")]
fn angles_14706_and_36000(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let c = compact(&text);
    assert!(c.contains("147.06deg"), "got {text:?}");
    assert!(c.contains("360.00deg"), "got {text:?}");
}

#[then("their center distance is 9.889 mm")]
fn center_distance_9889(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        compact(&text).contains("Centerdistance9.889mm"),
        "got {text:?}"
    );
}

#[when("the user close Measure and undo the relation")]
fn close_measure_and_undo(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[then("the arc returns to its smaller size")]
fn arc_returns_smaller(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (arc, _) = arc_and_circle(world);
    assert!((arc_radius(&geometry, arc) - 0.2).abs() < 1e-4);
}

#[then("the arc returns to its enlarged size with Equal glyphs")]
fn arc_returns_enlarged_with_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (arc, _) = arc_and_circle(world);
    assert!((arc_radius(&geometry, arc) - 0.36).abs() < 1e-4);
    assert_eq!(equal_glyphs(world).len(), 2, "expected paired Equal glyphs");
}

// equal-11
#[given("the enlarged arc and fixed circle retain their Equal relation")]
#[given("the arc-circle Equal relation is present")]
fn verify_arc_circle_equal_present(world: &mut ApplicationWorld) {
    verify_arc_equal_to_3600_circle(world);
    assert_eq!(equal_glyphs(world).len(), 2, "expected paired Equal glyphs");
}

#[when("the isolated Equal glyph is right-clicked")]
fn right_click_isolated_equal_glyph(world: &mut ApplicationWorld) {
    let (arc, _) = arc_and_circle(world);
    let arc_px = arc_midpoint_pixel(world, arc);
    let glyphs = equal_glyphs(world);
    assert_eq!(glyphs.len(), 2, "expected paired Equal glyphs");
    let pixels: Vec<[i32; 2]> = glyphs.iter().map(|g| sketch_pixel(world, g.at)).collect();
    let isolated = pixels
        .into_iter()
        .min_by_key(|px| (px[0] - arc_px[0]).abs() + (px[1] - arc_px[1]).abs())
        .expect("expected isolated Equal glyph near arc");
    let click = [isolated[0] + 10, isolated[1] + 10];
    synthetic_hover(world, click);
    synthetic_right_click(world, click);
}

#[then("both related curves highlight blue and both Equal glyphs highlight red")]
fn both_curves_blue_and_both_glyphs_red(world: &mut ApplicationWorld) {
    let (arc, circle) = arc_and_circle(world);
    let equal_id = world
        .state()
        .sketch_context
        .as_ref()
        .and_then(|context| context.glyph)
        .expect("expected constraint glyph context menu");
    let glyphs = equal_glyphs(world);
    assert_eq!(glyphs.len(), 2);
    assert!(
        glyphs.iter().all(|g| g.constraint == equal_id),
        "expected both Equal glyphs to share the highlighted constraint id"
    );
    let feedback = {
        let app = world.app();
        crate::HeadSketchWork::sketch_tool_feedback(&mut app.owner, [0, 0], &app.window).unwrap()
    };
    let Some(oblikovati_viewport::ViewportSketchFeedback::Entities(hover)) = feedback else {
        panic!("expected both related curves highlighted blue, got {feedback:?}");
    };
    assert!(hover.entities.contains(&arc) && hover.entities.contains(&circle));
}

#[then("both Equal glyphs disappear and the curves remain visibly in place")]
fn both_equal_glyphs_disappear(world: &mut ApplicationWorld) {
    assert!(equal_glyphs(world).is_empty());
    let geometry = world.edited_geometry();
    let (arc, circle) = arc_and_circle(world);
    assert!((arc_radius(&geometry, arc) - 0.36).abs() < 1e-4);
    assert!((geometry.circle(circle).unwrap().radius - 0.36).abs() < 1e-4);
}

#[then("the paired glyphs return and then disappear again")]
fn paired_glyphs_return_then_disappear(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert!(
        undone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. })),
        "expected Equal relation restored on Undo"
    );
    assert!(equal_glyphs(world).is_empty());
    assert!(
        !world
            .edited_geometry()
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. })),
        "expected Equal relation removed again on Redo"
    );
}

// equal-12
#[then("all four warning-frequency choices are visible with Always show this message selected")]
fn all_four_prompt_choices_visible(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Constraint");
    let c = compact(&text);
    assert!(c.contains("Alwaysshowthismessage"), "got {text:?}");
    assert!(c.contains("Showonceperoperation"), "got {text:?}");
    assert!(c.contains("Suppressforthissession"), "got {text:?}");
    assert!(c.contains("Suppresspermanently"), "got {text:?}");
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::DuplicateSketchConstraint),
        PromptFrequency::AlwaysShow
    );
}

#[then("the first-selection prompt precedes Ready")]
fn first_selection_prompt_precedes_ready(world: &mut ApplicationWorld) {
    let before = pre_escape_status().expect("expected status captured before Escape");
    assert!(
        compact(&before).contains("Equal:Selectfirstline,circleorarc"),
        "expected Equal first-selection prompt before Escape, got {before:?}"
    );
    world.expect_ready();
}

#[then("the existing Equal glyphs and geometry remain")]
fn existing_equal_glyphs_and_geometry_remain(world: &mut ApplicationWorld) {
    verify_arc_equal_to_3600_circle(world);
    assert_eq!(equal_glyphs(world).len(), 2);
}

#[then("no warning-frequency choice is changed")]
fn no_warning_frequency_changed(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::DuplicateSketchConstraint),
        PromptFrequency::AlwaysShow
    );
}
