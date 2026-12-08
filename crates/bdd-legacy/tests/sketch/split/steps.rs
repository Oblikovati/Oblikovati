// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/split`: interactive 2D sketch curve splitting, intersection markers, context menu, Measure, and Undo/Redo.
use super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, when};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[path = "verify.rs"]
mod verify;

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    });
    world.pump(vec![
        motion,
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            modifiers: Default::default(),
        }),
    ]);
    world.pump(vec![
        motion,
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: false,
            position,
            modifiers: Default::default(),
        }),
    ]);
}

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn open_fixture(world: &mut ApplicationWorld, name: &str) {
    let source = super::super::scenario_root()
        .join("fixtures/cad/split")
        .join(name);
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap_or_else(|error| panic!("open {path:?}: {error}"));
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
    let center = world.run_in_window("Model", "Sketch1").center();
    let position = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    world.record_initial_sketch();
    world.remember_sketch_baseline();
}

pub(super) fn invoke_split(world: &mut ApplicationWorld) {
    let has_exact_split = world.frame.runs.iter().any(|run| run.text == "Split");
    if !has_exact_split {
        world.click_text("Modify");
        world.pump(Vec::new());
    }
    let px = world.exact_run_center("Split");
    synthetic_click(world, px);
    world.pump(Vec::new());
    assert!(
        world.state().sketch_split_active,
        "expected Split command to be active"
    );
}

pub(super) fn zoom_in_at(world: &mut ApplicationWorld, point: [f64; 2], ticks: usize) {
    for _ in 0..ticks {
        let px = world.sketch_pixel_of(point);
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            notches: 1,
            position: px,
        })]);
    }
}

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    let pixel = world.sketch_pixel_of(point);
    synthetic_click(world, pixel);
    world.pump(Vec::new());
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_none() {
        world.key(ViewportPhysicalKey::M, false);
        world.pump(Vec::new());
    }
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window to be open"
    );
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        let center = world.run_in_window("Measure", "Done").center();
        synthetic_click(world, diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
    }
}

pub(super) fn line_midpoints_sorted(world: &mut ApplicationWorld) -> Vec<([f64; 2], f64)> {
    let geometry = world.edited_geometry();
    let mut items: Vec<(i32, [f64; 2], f64)> = geometry
        .lines()
        .iter()
        .map(|line| {
            let a = geometry.point(line.endpoints[0]).unwrap().position;
            let b = geometry.point(line.endpoints[1]).unwrap().position;
            let pick = [a[0] + (b[0] - a[0]) * 0.35, a[1] + (b[1] - a[1]) * 0.35];
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let screen_x = world.sketch_pixel_of(mid)[0];
            let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
            (screen_x, pick, len_mm)
        })
        .collect();
    items.sort_by_key(|(screen_x, _, _)| *screen_x);
    items
        .into_iter()
        .map(|(_, pick, len)| (pick, len))
        .collect()
}

pub(super) fn arc_point_at(center: [f64; 2], radius: f64, deg: f64) -> [f64; 2] {
    let angle = deg.to_radians();
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}

pub(super) fn circle_center_and_radius(world: &mut ApplicationWorld) -> ([f64; 2], f64) {
    let geometry = world.edited_geometry();
    if let Some(circle) = geometry.circles().first() {
        let center = geometry.point(circle.center).unwrap().position;
        return (center, circle.radius);
    }
    let arc = geometry
        .arcs()
        .first()
        .expect("expected circle or arc in sketch");
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    (center, radius)
}

#[given(
    regex = r"^the user opens `fixtures/cad/split/(crossing-arc|short-line-target-candidate|circle|circle-diameter-line|upper-semicircle)\.opd` and edits Sketch1$"
)]
fn open_named_split_fixture(world: &mut ApplicationWorld, name: String) {
    open_fixture(world, &format!("{name}.opd"));
}

#[given(
    "the user opens `fixtures/cad/split/long-line-right-candidate.opd` and edits Sketch1 in RIGHT view"
)]
fn open_long_line_right_fixture(world: &mut ApplicationWorld) {
    open_fixture(world, "long-line-right-candidate.opd");
}

fn independent_marker_point(world: &mut ApplicationWorld) -> [f64; 2] {
    let geometry = world.edited_geometry();
    let index = geometry.read_index();
    index
        .entity_ids()
        .iter()
        .copied()
        .find_map(|id| match index.entity(id) {
            Ok(oblikovati_model::sketch::OwnedSketchGeometry::Point(p))
                if p.position[0].hypot(p.position[1]) > 1e-6 =>
            {
                Some(p.position)
            }
            _ => None,
        })
        .expect("expected fixed interior point")
}

#[given("a fixed point marks the line interior 2.623 mm from its left endpoint")]
fn verify_fixed_point_marks_line_interior(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1, "expected 1 line");
    let line = geometry.lines()[0];
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let left_x = a[0].min(b[0]);
    let marker = independent_marker_point(world);
    let dist_mm = (marker[0] - left_x).abs() * 10.0;
    assert!(
        (dist_mm - 2.623).abs() < 1e-3,
        "expected fixed point 2.623 mm from left endpoint, got {dist_mm:.4} mm"
    );
}

#[given("the circle has radius 2.553 mm and center X 14.568 Y -4.085 Z 0.000 mm")]
fn verify_circle_radius_and_center(world: &mut ApplicationWorld) {
    let (center, radius) = circle_center_and_radius(world);
    assert!((radius * 10.0 - 2.5533).abs() < 1e-3);
    assert!((center[0] * 10.0 - 14.568).abs() < 1e-3);
    assert!((center[1] * 10.0 + 4.085).abs() < 1e-3);
}

#[given("the horizontal line passes through its center")]
fn verify_horizontal_line_through_center(world: &mut ApplicationWorld) {
    let (center, _) = circle_center_and_radius(world);
    let geometry = world.edited_geometry();
    let line = geometry.lines().first().expect("expected horizontal line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    assert!((a[1] - center[1]).abs() < 1e-4 && (b[1] - center[1]).abs() < 1e-4);
}

#[given(
    "the user invokes Split, selects the upper circular portion and exits Split in this session"
)]
fn invoke_split_upper_circle_and_exit(world: &mut ApplicationWorld) {
    invoke_split_and_select_upper_circle(world);
    world.escape();
    world.pump(Vec::new());
}

#[given("the circle is divided into two semicircular curves")]
fn verify_circle_divided_into_two_semicircles(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.circles().is_empty(), "expected circle retired");
    assert_eq!(geometry.arcs().len(), 2, "expected 2 semicircular arcs");
}

#[when("the user invokes Split and selects the line portion between the arc intersections")]
fn invoke_split_and_select_line_between_arc(world: &mut ApplicationWorld) {
    invoke_split(world);
    click_sketch_point(world, [0.0, 0.0]);
}

#[when("the user invokes Split and opens the sketch context menu")]
fn invoke_split_and_open_menu(world: &mut ApplicationWorld) {
    invoke_split(world);
    let empty = world.sketch_pixel_of([0.0, 1.5]);
    synthetic_right_click(world, empty);
    world.pump(Vec::new());
}

#[when("the user chooses Cancel [ESC] before selecting a curve")]
fn choose_cancel_esc_from_split_menu(world: &mut ApplicationWorld) {
    let center = world.run("Cancel [ESC]").center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[when("the user invokes Split and selects the line interior at the marked point")]
fn invoke_split_and_select_at_marked_point(world: &mut ApplicationWorld) {
    invoke_split(world);
    let marker = independent_marker_point(world);
    click_sketch_point(world, marker);
}

#[when("the user presses Escape and measures the two selectable portions")]
fn escape_and_measure_two_portions(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    zoom_in_at(world, [0.0, 0.0], 20);
    open_measure(world);
    let mids = line_midpoints_sorted(world);
    assert_eq!(mids.len(), 2, "expected 2 line portions");
    click_sketch_point(world, mids[0].0);
    click_sketch_point(world, mids[1].0);
}

#[when("the user closes Measure, undoes Split and measures the line again")]
fn close_measure_undo_and_measure_line(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
    open_measure(world);
    let mids = line_midpoints_sorted(world);
    assert_eq!(mids.len(), 1, "expected 1 restored line");
    click_sketch_point(world, mids[0].0);
}

#[when("the user closes Measure, redoes Split and measures both portions again")]
fn close_measure_redo_and_measure_both(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
    open_measure(world);
    let mids = line_midpoints_sorted(world);
    assert_eq!(mids.len(), 2, "expected 2 redone line portions");
    click_sketch_point(world, mids[0].0);
    click_sketch_point(world, mids[1].0);
}

#[when("the user invokes Split and selects the circle's upper edge")]
#[when("the user invokes Split and selects the upper circular portion")]
fn invoke_split_and_select_upper_circle(world: &mut ApplicationWorld) {
    invoke_split(world);
    let (center, radius) = circle_center_and_radius(world);
    click_sketch_point(world, [center[0], center[1] + radius]);
}

#[when("the user presses Escape and measures the upper and lower curved portions separately")]
fn escape_and_measure_upper_and_lower_arcs(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let (center, radius) = circle_center_and_radius(world);
    open_measure(world);
    click_sketch_point(world, arc_point_at(center, radius, 60.0));
}

#[when("the user undoes Split and measures the circle")]
fn undo_split_and_measure_circle(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let (center, radius) = circle_center_and_radius(world);
    open_measure(world);
    click_sketch_point(world, arc_point_at(center, radius, 60.0));
}

#[when("the user closes Measure, redoes Split and measures the upper semicircle")]
fn close_measure_redo_and_measure_upper_semicircle(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
    let (center, radius) = circle_center_and_radius(world);
    open_measure(world);
    click_sketch_point(world, arc_point_at(center, radius, 60.0));
}

#[when("the user invokes Split and selects near the curve's midpoint")]
fn invoke_split_and_select_semicircle_midpoint(world: &mut ApplicationWorld) {
    invoke_split(world);
    let (center, radius) = circle_center_and_radius(world);
    click_sketch_point(world, [center[0], center[1] + radius]);
}

#[when("the user presses Escape and measures the upper-left curved edge")]
fn escape_and_measure_upper_left_arc(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let (center, radius) = circle_center_and_radius(world);
    let angle = 135.0_f64.to_radians();
    open_measure(world);
    click_sketch_point(
        world,
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ],
    );
}

#[when("the user invokes Split and targets its right endpoint")]
fn invoke_split_and_target_right_endpoint(world: &mut ApplicationWorld) {
    invoke_split(world);
    let geometry = world.edited_geometry();
    let line = geometry.lines()[0];
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let pa = world.sketch_pixel_of(a);
    let pb = world.sketch_pixel_of(b);
    let (left, right) = if pa[0] <= pb[0] { (a, b) } else { (b, a) };
    let length = (right[0] - left[0]).hypot(right[1] - left[1]);
    let frac = 10.3602 / length;
    let target = [
        left[0] + (right[0] - left[0]) * frac,
        left[1] + (right[1] - left[1]) * frac,
    ];
    zoom_in_at(world, target, 45);
    click_sketch_point(world, target);
}

#[when("the user exits Split and measures the left curve portion")]
fn exit_split_and_measure_left_portion(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_measure(world);
    let mids = line_midpoints_sorted(world);
    assert_eq!(mids.len(), 2, "expected 2 split portions");
    click_sketch_point(world, mids[0].0);
}
