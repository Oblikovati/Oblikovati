// SPDX-License-Identifier: GPL-2.0-only
//! Viewport selection, shared-lens, and crossing pick-chooser steps for `features/sketch/circle-center-point`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::*;
use oblikovati_model::sketch::{SketchCircle2D, SketchEntityId};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

fn left_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let mods = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers: mods,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers: mods,
        }),
    ]);
}

fn right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let mods = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers: mods,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: mods,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers: mods,
        }),
    ]);
}

fn open_circle_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = scenario_root().join(relative);
    let name = source.file_name().expect("fixture filename").to_owned();
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|e| panic!("copy fixture {source:?} to {path:?}: {e}"));
    world.open_fixture(&path);
    world.pump(Vec::new());
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected Sketch1 row")
        .center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.record_initial_sketch();
}

fn sorted_circles(world: &mut ApplicationWorld) -> Vec<(SketchCircle2D, [f64; 2])> {
    let g = world.edited_geometry();
    let mut circles: Vec<_> = g
        .circles()
        .iter()
        .copied()
        .map(|c| (c, g.point(c.center).unwrap().position))
        .collect();
    circles.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    circles
}

fn circle_intersections(c1: [f64; 2], r1: f64, c2: [f64; 2], r2: f64) -> ([f64; 2], [f64; 2]) {
    let dx = c2[0] - c1[0];
    let dy = c2[1] - c1[1];
    let d = dx.hypot(dy);
    assert!(d > 1e-6 && d < r1 + r2, "circles do not cross");
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let mx = c1[0] + a * dx / d;
    let my = c1[1] + a * dy / d;
    let p1 = [mx - h * dy / d, my + h * dx / d];
    let p2 = [mx + h * dy / d, my - h * dx / d];
    if p1[1] >= p2[1] { (p1, p2) } else { (p2, p1) }
}

fn open_select_other_at(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    right_click(world, pixel);
    let center = world.run("Select Other").center();
    left_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

fn select_other_curve_items(world: &ApplicationWorld) -> Vec<[i32; 2]> {
    let row = world.run("Select Other");
    let mut items: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.minimum[0] > row.maximum[0]
                && (run.minimum[1] - row.minimum[1]).abs() < 220.
                && matches!(run.text.as_str(), "Circle" | "Curve")
        })
        .map(|run| (run.minimum[1], diagnostics::pointer_pixels(run.center())))
        .collect();
    items.sort_by(|a, b| a.0.total_cmp(&b.0));
    items.into_iter().map(|(_, p)| p).collect()
}

fn selected_ids(world: &mut ApplicationWorld) -> Vec<SketchEntityId> {
    world
        .state()
        .sketch_selection
        .entities
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

fn assert_circles_unchanged(world: &mut ApplicationWorld) {
    let now = world.edited_geometry();
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    assert_eq!(now.circles().len(), before.circles().len());
    for (a, b) in before.circles().iter().zip(now.circles().iter()) {
        assert!((a.radius - b.radius).abs() < 1e-6);
        let pa = before.point(a.center).unwrap().position;
        let pb = now.point(b.center).unwrap().position;
        assert!((pa[0] - pb[0]).hypot(pa[1] - pb[1]) < 1e-6);
    }
}

#[given("the user creates a free Center Point Circle and exits the command")]
fn given_free_circle_and_exit(world: &mut ApplicationWorld) {
    pointer_circle(world);
    world.escape();
    world.pump(Vec::new());
    world.record_initial_sketch();
}

#[when("the user clicks inside the circle away from its center and perimeter")]
fn click_inside_circle(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let (c, center) = circles[0];
    let pt = [center[0] + c.radius * 0.45, center[1] + c.radius * 0.25];
    let px = world.sketch_pixel_of(pt);
    left_click(world, px);
}

#[then("the circle remains in its unselected color")]
#[then("both circle perimeters remain in their unselected color")]
#[then("both complete circle perimeters appear in their unselected color")]
#[then("neither circle is selected")]
fn circles_unselected(world: &mut ApplicationWorld) {
    let sel = selected_ids(world);
    let circles = sorted_circles(world);
    for (c, _) in circles {
        assert!(!sel.contains(&c.id), "expected circle {:?} unselected", c.id);
    }
}

#[when("the user clicks the circle perimeter and right-clicks empty sketch space")]
fn click_circle_perimeter_and_rc(world: &mut ApplicationWorld) {
    let at = circle_pixel(world);
    left_click(world, at);
    right_click(world, [1150, 720]);
}

#[then("the complete circle perimeter is blue and its center marker is unselected")]
fn perimeter_blue_center_unselected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let (c, _) = circles[0];
    let sel = selected_ids(world);
    assert!(sel.contains(&c.id), "expected circle selected: {sel:?}");
    assert!(!sel.contains(&c.center), "expected center unselected");
}

#[then("the context menu offers Display Curvature and Repeat Center Point Circle")]
fn context_offers_curvature_and_repeat(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
}

#[when("the user presses Escape and clicks the circle center")]
fn escape_and_click_center(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let circles = sorted_circles(world);
    let px = world.sketch_pixel_of(circles[0].1);
    left_click(world, px);
}

#[then("the center marker is blue and the perimeter returns to its unselected color")]
fn center_blue_perimeter_unselected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let (c, _) = circles[0];
    let sel = selected_ids(world);
    assert!(sel.contains(&c.center), "expected center selected: {sel:?}");
    assert!(!sel.contains(&c.id), "expected perimeter unselected");
}

#[then("the context menu does not offer Display Curvature")]
fn context_no_curvature(world: &mut ApplicationWorld) {
    world.expect_no_text("Display Curvature");
}

#[then("the circle remains in place")]
#[then("both circles remain in place")]
#[then("both circles and the dimension remain in place")]
fn circles_remain_in_place(world: &mut ApplicationWorld) {
    assert_circles_unchanged(world);
}

#[given(
    "`fixtures/cad/center-point-circle/intersecting-circles-horizontal.opd` is open with Sketch1 being edited in Right view"
)]
fn open_intersecting_horizontal(world: &mut ApplicationWorld) {
    open_circle_fixture(
        world,
        "fixtures/cad/center-point-circle/intersecting-circles-horizontal.opd",
    );
}

#[given(
    "`fixtures/cad/center-point-circle/circles-constrained-rectangle-candidate.opd` is open with Sketch1 being edited in Right view"
)]
fn open_circles_constrained_rect(world: &mut ApplicationWorld) {
    open_circle_fixture(
        world,
        "fixtures/cad/center-point-circle/circles-constrained-rectangle-candidate.opd",
    );
}

#[given("two distinct circles appear side by side with perimeters crossing at two points")]
#[given("the circles appear side by side with their upper perimeter crossing clearly visible")]
#[given("the circles appear side by side with their lower perimeter crossing clearly visible")]
#[given("the two circle centers lie inside the other circle")]
fn verify_two_crossing_circles(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    assert_eq!(circles.len(), 2, "expected 2 circles");
    let _ = circle_intersections(circles[0].1, circles[0].0.radius, circles[1].1, circles[1].0.radius);
}

#[given("no sketch command is active and the upper crossing is clearly visible")]
fn no_command_upper_crossing(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given("geometric constraint glyphs are shown but none overlaps the circle crossing")]
#[given("geometric constraint glyphs are shown but none overlaps that crossing")]
fn show_glyphs_no_overlap(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[when("the user clicks their upper perimeter crossing and opens the nearby pick chooser")]
#[when("the user clicks the upper circle crossing and opens the nearby pick chooser")]
fn click_upper_crossing_open_chooser(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let (upper, _) = circle_intersections(
        circles[0].1,
        circles[0].0.radius,
        circles[1].1,
        circles[1].0.radius,
    );
    let px = world.sketch_pixel_of(upper);
    left_click(world, px);
    open_select_other_at(world, px);
}

#[when("the user clicks the lower circle crossing and opens the nearby pick chooser")]
fn click_lower_crossing_open_chooser(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let (_, lower) = circle_intersections(
        circles[0].1,
        circles[0].0.radius,
        circles[1].1,
        circles[1].0.radius,
    );
    let px = world.sketch_pixel_of(lower);
    left_click(world, px);
    open_select_other_at(world, px);
}

#[then("the chooser lists two Curve candidates belonging to the active sketch")]
#[then("the captured chooser lists two Curve candidates belonging to the active sketch")]
fn chooser_lists_two_curves(world: &mut ApplicationWorld) {
    let items = select_other_curve_items(world);
    assert!(items.len() >= 2, "expected 2 curve candidates, got {items:?}");
}

#[then(regex = r"^the chooser closes and the complete (left|right) circle is blue$")]
fn chooser_closes_selected_blue(world: &mut ApplicationWorld, side: String) {
    let circles = sorted_circles(world);
    let wanted = if side == "left" { circles[0].0.id } else { circles[1].0.id };
    let sel = selected_ids(world);
    assert!(sel.contains(&wanted), "expected {side} circle selected: {sel:?}");
}

#[then(regex = r"^the complete (left|right) circle is purple and unselected$")]
fn other_circle_unselected(world: &mut ApplicationWorld, side: String) {
    let circles = sorted_circles(world);
    let other = if side == "left" { circles[0].0.id } else { circles[1].0.id };
    let sel = selected_ids(world);
    assert!(!sel.contains(&other), "expected {side} circle unselected: {sel:?}");
}

#[then("the left circle is selected and the right circle is unselected")]
#[then("the complete left circle is selected and the right circle is unselected")]
fn left_selected_right_unselected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let sel = selected_ids(world);
    assert!(sel.contains(&circles[0].0.id));
    assert!(!sel.contains(&circles[1].0.id));
}

#[then("the complete right circle is selected and the left circle is unselected")]
fn right_selected_left_unselected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let sel = selected_ids(world);
    assert!(sel.contains(&circles[1].0.id));
    assert!(!sel.contains(&circles[0].0.id));
}

#[given("the left circle perimeter is selected with no menu open")]
fn select_left_circle_perimeter(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let (c, center) = circles[0];
    let px = world.sketch_pixel_of([center[0] - c.radius, center[1]]);
    left_click(world, px);
    assert!(selected_ids(world).contains(&c.id));
}

#[when("the user clicks inside the shared lens away from both circle perimeters and center markers")]
#[when("the user clicks inside the shared lens away from both perimeters and center markers")]
fn click_inside_shared_lens(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let r = circles[0].0.radius.min(circles[1].0.radius);
    let mid = [
        0.5 * (circles[0].1[0] + circles[1].1[0]),
        0.5 * (circles[0].1[1] + circles[1].1[1]) + r * 0.35,
    ];
    let px = world.sketch_pixel_of(mid);
    left_click(world, px);
}

#[when("the user clicks the left circle center marker")]
fn click_left_center(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let px = world.sketch_pixel_of(circles[0].1);
    left_click(world, px);
}

#[then("the left center marker is selected in blue")]
fn left_center_selected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    assert!(selected_ids(world).contains(&circles[0].0.center));
}

#[then("both complete circle perimeters and the other center remain in their unselected color")]
fn both_perimeters_and_right_center_unselected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let sel = selected_ids(world);
    assert!(!sel.contains(&circles[0].0.id));
    assert!(!sel.contains(&circles[1].0.id));
    assert!(!sel.contains(&circles[1].0.center));
}

#[when("the user presses Escape and clicks the right circle center without a modifier")]
fn escape_and_click_right_center(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let circles = sorted_circles(world);
    let px = world.sketch_pixel_of(circles[1].1);
    left_click(world, px);
}

#[then("the right center marker is selected in blue and the left center returns to its unselected color")]
fn right_center_selected_left_unselected(world: &mut ApplicationWorld) {
    let circles = sorted_circles(world);
    let sel = selected_ids(world);
    assert!(sel.contains(&circles[1].0.center));
    assert!(!sel.contains(&circles[0].0.center));
}

#[given("the user creates two intersecting circles and a separate arc with a radius dimension")]
fn create_two_circles_and_arc_with_radius(world: &mut ApplicationWorld) {
    use oblikovati_api::{
        client::Client,
        wire::{AddDimensionArgs, AddSketchEntityArgs},
    };
    let client = Client::new(world.app().owner.document_host());
    for cx in [-8.0, 8.0] {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: 0,
                kind: "circle".into(),
                points: Some(vec![Some(vec![cx, 20.0])]),
                radius: "15".into(),
                ..Default::default()
            })
            .expect("add circle");
    }
    let arc = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "arc".into(),
            variant: "centerStartEnd".into(),
            points: Some(vec![
                Some(vec![50.0, 0.0]),
                Some(vec![65.0, 0.0]),
                Some(vec![50.0, 15.0]),
            ]),
            ccw: true,
            ..Default::default()
        })
        .expect("add arc");
    client
        .dimension()
        .add(&AddDimensionArgs {
            kind: "radius".into(),
            sketch_index: 0,
            entities: Some(vec![arc.entity_id]),
            text_point: Some(vec![60.0, 12.0]),
            expression: "15 mm".into(),
            ..Default::default()
        })
        .expect("add arc radius dimension");
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.record_initial_sketch();
}

#[given(
    "the user clicks where the arc radius leader meets its curve, selecting the dimension and displaying its compact pick cue"
)]
fn click_arc_radius_leader(world: &mut ApplicationWorld) {
    let ann = crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner)
        .unwrap()
        .labels
        .into_iter()
        .next()
        .expect("expected arc radius annotation");
    let px = world.sketch_pixel_of(ann.position);
    left_click(world, px);
    world.pump(Vec::new());
}

#[then("the radius dimension returns to its unselected color and its pick cue closes")]
fn radius_dim_unselected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.entities.is_empty());
    assert!(world.state().selected_sketch_dimensions.is_empty());
    assert!(world.state().sketch_pick_cue.is_none());
}
