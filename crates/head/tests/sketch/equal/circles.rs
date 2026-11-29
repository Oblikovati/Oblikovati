// SPDX-License-Identifier: GPL-2.0-only
//! Circle Equal scenarios (equal-03, equal-04, equal-05, equal-06, circumference drag, equal-07).
use super::equal_fixtures::{
    compact, equal_glyphs, expect_equal_first_prompt, expect_equal_second_prompt, invoke_equal,
};
use super::horizontal_fixtures::{open_fixture_with_sketch, sketch_pixel, synthetic_click};
use super::tangent_fixtures::{circle_boundary_pixel, open_measure};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

fn circles_by_radius(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let circles = geometry.circles();
    assert_eq!(circles.len(), 2, "expected two sketch circles");
    if circles[0].radius <= circles[1].radius {
        (circles[0].id, circles[1].id)
    } else {
        (circles[1].id, circles[0].id)
    }
}

fn first_and_second_circles(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let circles = geometry.circles();
    assert_eq!(circles.len(), 2, "expected two sketch circles");
    (circles[0].id, circles[1].id)
}

fn measure_both_circles(world: &mut ApplicationWorld) {
    world.pump(vec![ViewportEvent::Focus(true)]);
    open_measure(world);
    let (a, b) = first_and_second_circles(&world.edited_geometry());
    let px_a = circle_boundary_pixel(world, a, 0.0);
    let px_b = circle_boundary_pixel(world, b, 0.0);
    synthetic_click(world, px_a);
    synthetic_click(world, px_b);
}

fn place_diameter_on_circle(world: &mut ApplicationWorld, circle_id: SketchEntityId) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let geometry = world.edited_geometry();
    let circle = geometry.circle(circle_id).unwrap();
    let center = geometry.point(circle.center).unwrap().position;
    let pick = circle_boundary_pixel(world, circle_id, 0.0);
    let place = sketch_pixel(
        world,
        [
            center[0] + circle.radius * 2.1,
            center[1] + circle.radius * 0.4,
        ],
    );
    synthetic_click(world, pick);
    synthetic_click(world, place);
}

// Shared circle fixture openers
#[given(
    "a copy of `fixtures/cad/equal/circles-unequal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_unequal(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/equal/circles-unequal-right-candidate.opd",
    );
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/equal/circles-equal-right-candidate.opd",
    );
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-12-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal_12(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/equal/circles-equal-12-right-candidate.opd",
    );
}

// equal-03
#[given("the user starts Equal and selects the smaller circle")]
fn start_equal_and_select_smaller(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let (smaller, _) = circles_by_radius(&world.edited_geometry());
    let px = circle_boundary_pixel(world, smaller, 0.0);
    synthetic_click(world, px);
}

#[given("two separate circles have visibly unequal radii")]
fn verify_unequal_circles(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (smaller, larger) = circles_by_radius(&geometry);
    let r_small = geometry.circle(smaller).unwrap().radius;
    let r_large = geometry.circle(larger).unwrap().radius;
    assert!(r_large - r_small > 0.1, "expected visibly unequal radii");
}

#[given("the user have invoked Equal and selected only the smaller circle")]
fn verify_equal_first_pick_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Equal)
    );
    expect_equal_second_prompt(world);
    assert_eq!(world.state().sketch_selection.entities.len(), 1);
}

#[when("the user press Escape at the second-selection prompt")]
fn press_escape_at_second_prompt(world: &mut ApplicationWorld) {
    expect_equal_second_prompt(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("both circles retain their unequal sizes")]
fn both_circles_retain_unequal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (smaller, larger) = circles_by_radius(&geometry);
    assert!((geometry.circle(smaller).unwrap().radius - 0.3).abs() < 1e-4);
    assert!((geometry.circle(larger).unwrap().radius - 0.4891).abs() < 1e-4);
}

#[then("the command and its first selection are cancelled")]
fn command_and_first_selection_cancelled(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.state().active_sketch_constraint, None);
    assert!(world.state().sketch_selection.entities.is_empty());
}

// equal-04
#[given("the user applies Equal to the smaller circle and then the larger circle in this session")]
fn apply_equal_smaller_then_larger(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let (smaller, larger) = circles_by_radius(&world.edited_geometry());
    let px_small = circle_boundary_pixel(world, smaller, 0.0);
    let px_large = circle_boundary_pixel(world, larger, 0.0);
    synthetic_click(world, px_small);
    synthetic_click(world, px_large);
    world.escape();
    world.pump(Vec::new());
}

#[given("the recorded smaller circle and larger 9.782 mm diameter circle have been made Equal")]
fn verify_circles_made_equal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for circle in geometry.circles() {
        assert!((circle.radius * 20.0 - 9.782).abs() < 0.01);
    }
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
    );
}

#[when("the user press Control Z")]
fn press_control_z(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("the first circle returns to its visibly smaller size")]
fn first_circle_returns_smaller(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (first, second) = first_and_second_circles(&geometry);
    let r1 = geometry.circle(first).unwrap().radius;
    let r2 = geometry.circle(second).unwrap().radius;
    assert!((r1 - 0.3).abs() < 1e-4, "expected r1=0.3 cm, got {r1}");
    assert!(
        (r2 - 0.4891).abs() < 1e-4,
        "expected r2=0.4891 cm, got {r2}"
    );
}

#[when("the user press Control Y")]
fn press_control_y(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("it returns to the larger visible size")]
fn returns_to_larger_size(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for circle in geometry.circles() {
        assert!((circle.radius - 0.4891).abs() < 1e-4);
    }
}

#[when("the user open Measure and select both circles")]
fn open_measure_and_select_both_circles(world: &mut ApplicationWorld) {
    measure_both_circles(world);
}

#[then("each displays diameter 9.782 millimeters")]
fn each_displays_diameter_9782(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let count = compact(&text).matches("Diameter9.782mm").count();
    assert_eq!(
        count, 2,
        "expected two Diameter 9.782 mm rows, got {text:?}"
    );
}

// equal-05
#[given("the recorded pair of Equal-linked circles has center distance 19.821 mm")]
fn verify_equal_pair_center_distance(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (a, b) = first_and_second_circles(&geometry);
    let ca = geometry
        .point(geometry.circle(a).unwrap().center)
        .unwrap()
        .position;
    let cb = geometry
        .point(geometry.circle(b).unwrap().center)
        .unwrap()
        .position;
    let dist_mm = (ca[0] - cb[0]).hypot(ca[1] - cb[1]) * 10.0;
    assert!((dist_mm - 19.821).abs() < 0.01, "center dist {dist_mm} mm");
}

#[when("the user create a driving diameter dimension on the first circle")]
fn create_diameter_on_first_circle(world: &mut ApplicationWorld) {
    let (first, _) = first_and_second_circles(&world.edited_geometry());
    place_diameter_on_circle(world, first);
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension dialog to open"
    );
}

#[when("the user enter 1 and 2 and accept 12 millimeters")]
fn enter_12_and_accept(world: &mut ApplicationWorld) {
    world.type_text("1");
    world.type_text("2");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[then("both circles visibly enlarge")]
fn both_circles_visibly_enlarge(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for circle in geometry.circles() {
        assert!(
            (circle.radius - 0.6).abs() < 1e-4,
            "expected enlarged radius 0.6 cm, got {}",
            circle.radius
        );
    }
}

#[when("the user measure both curves")]
fn user_measure_both_curves(world: &mut ApplicationWorld) {
    measure_both_circles(world);
}

#[then("each displays diameter 12.000 and radius 6.000 millimeters")]
fn each_displays_12_and_6(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let c = compact(&text);
    assert_eq!(c.matches("Diameter12.000mm").count(), 2, "got {text:?}");
    assert_eq!(c.matches("Radius6.000mm").count(), 2, "got {text:?}");
}

#[then("each displays length 37.699 millimeters")]
fn each_displays_length_37699(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert_eq!(
        compact(&text).matches("Length37.699mm").count(),
        2,
        "got {text:?}"
    );
}

#[then("center distance remains 19.821 millimeters")]
fn center_distance_remains_19821(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(
        compact(&text).contains("Centerdistance19.821mm"),
        "expected Center distance 19.821 mm, got {text:?}"
    );
}

// equal-06
#[given(
    "the recorded two-circle fixture has visibly different radii and a larger circle of diameter 9.782 mm"
)]
fn verify_two_circle_unequal_fixture(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (smaller, larger) = circles_by_radius(&geometry);
    let r_small = geometry.circle(smaller).unwrap().radius;
    let r_large = geometry.circle(larger).unwrap().radius;
    assert!(r_large - r_small > 0.1);
    assert!((r_large * 20.0 - 9.782).abs() < 0.01);
}

#[when("Equal selects the smaller circle then larger circle")]
fn equal_selects_smaller_then_larger(world: &mut ApplicationWorld) {
    invoke_equal(world);
    let (smaller, larger) = circles_by_radius(&world.edited_geometry());
    let px_small = circle_boundary_pixel(world, smaller, 0.0);
    let px_large = circle_boundary_pixel(world, larger, 0.0);
    synthetic_click(world, px_small);
    synthetic_click(world, px_large);
}

#[then("the first circle enlarges and paired Equal glyphs appear")]
fn first_circle_enlarges_with_paired_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for circle in geometry.circles() {
        assert!((circle.radius - 0.4891).abs() < 1e-4);
    }
    assert_eq!(equal_glyphs(world).len(), 2, "expected paired Equal glyphs");
}

#[when("the user press Escape, open Measure and select both circles")]
fn escape_open_measure_select_both(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    measure_both_circles(world);
}

#[then("both curves display radius 4.891 mm and diameter 9.782 mm")]
fn both_display_4891_and_9782(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let c = compact(&text);
    assert_eq!(c.matches("Radius4.891mm").count(), 2, "got {text:?}");
    assert_eq!(c.matches("Diameter9.782mm").count(), 2, "got {text:?}");
}

#[then("each displays length 30.732 mm and angle 360.00 degrees")]
fn each_displays_30732_and_360(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    let c = compact(&text);
    let len_count = c.matches("Length30.732mm").count() + c.matches("Length30.731mm").count();
    assert_eq!(len_count, 2, "got {text:?}");
    assert_eq!(c.matches("Angle360.00deg").count(), 2, "got {text:?}");
}

#[then("their center distance is 19.821 mm")]
fn their_center_distance_is_19821(world: &mut ApplicationWorld) {
    center_distance_remains_19821(world);
}

// Circumference drag scenario
#[given("the Equal-linked circles appear side by side and have diameters of 9.782 mm")]
fn verify_side_by_side_9782(world: &mut ApplicationWorld) {
    verify_circles_made_equal(world);
}

#[when(
    "the user drags the rightmost point of the first circle horizontally outward by approximately 2 mm and releases"
)]
fn drag_rightmost_point_outward(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (first, _) = first_and_second_circles(&geometry);
    let circle = geometry.circle(first).unwrap();
    let center = geometry.point(circle.center).unwrap().position;
    let start = sketch_pixel(world, [center[0] + circle.radius, center[1]]);
    let end = sketch_pixel(world, [center[0] + circle.radius + 0.2, center[1]]);
    let mid = [(start[0] + end[0]) / 2, (start[1] + end[1]) / 2];
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: start,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: start,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: mid,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: end,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: end,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(Vec::new());
}

#[then("neither circle visibly changes size in the observed and settled states")]
fn neither_circle_changes_size(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for circle in geometry.circles() {
        assert!(
            (circle.radius * 20.0 - 9.782).abs() < 0.01,
            "expected diameter 9.782 mm, got {}",
            circle.radius * 20.0
        );
    }
}

// equal-07
#[given("two circles are linked by Equal")]
fn verify_two_circles_linked_by_equal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
    );
}

#[given("the first circle has a driving diameter of 12 mm")]
fn verify_first_circle_driving_12(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.dimensional_constraints().count(), 1);
    for circle in geometry.circles() {
        assert!((circle.radius * 20.0 - 12.0).abs() < 0.01);
    }
}

#[when("the user attempt to place a diameter dimension on the second circle")]
fn attempt_diameter_on_second_circle(world: &mut ApplicationWorld) {
    let (_, second) = first_and_second_circles(&world.edited_geometry());
    place_diameter_on_circle(world, second);
}

#[then("the MCAD Software reports that the dimension will over-constrain the sketch")]
fn reports_dimension_over_constrain(world: &mut ApplicationWorld) {
    let text = world.text();
    assert!(
        compact(&text).contains("Addingthisdimensionwillover-constrainthesketch"),
        "expected over-constrain notice, got {text:?}"
    );
}

#[then("offers Accept to create a Driven Dimension and Cancel")]
fn offers_accept_and_cancel(world: &mut ApplicationWorld) {
    let text = world.text();
    assert!(
        compact(&text).contains("CreateaDrivenDimension?"),
        "expected Driven Dimension offer, got {text:?}"
    );
    world.expect_text("Accept");
    world.expect_text("Cancel");
}

#[when("the user click Cancel and exit Dimension with Escape")]
fn click_cancel_and_escape_dimension(world: &mut ApplicationWorld) {
    let cancel = diagnostics::pointer_pixels(world.run("Cancel").center());
    synthetic_click(world, cancel);
    world.escape();
    world.pump(Vec::new());
}

#[then("no second diameter annotation is retained")]
fn no_second_diameter_retained(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().dimensional_constraints().count(), 1);
}

#[then("the original driving diameter and Equal relationship remain unchanged")]
fn original_diameter_and_equal_unchanged(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.dimensional_constraints().count(), 1);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
    );
    for circle in geometry.circles() {
        assert!((circle.radius * 20.0 - 12.0).abs() < 0.01);
    }
    let _ = expect_equal_first_prompt;
}
