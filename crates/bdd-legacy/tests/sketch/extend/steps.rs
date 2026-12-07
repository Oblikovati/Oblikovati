// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/extend`: interactive 2D sketch curve extension, continuation preview, context menu, Measure, and Undo/Redo.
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

fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn open_fixture(world: &mut ApplicationWorld, folder: &str, name: &str) {
    let source = super::super::scenario_root()
        .join("fixtures/cad")
        .join(folder)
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

pub(super) fn horizontal_line_endpoints(world: &mut ApplicationWorld) -> ([f64; 2], [f64; 2]) {
    let geometry = world.edited_geometry();
    let line = geometry
        .lines()
        .iter()
        .find(|line| {
            let a = geometry.point(line.endpoints[0]).unwrap().position;
            let b = geometry.point(line.endpoints[1]).unwrap().position;
            (a[1] - b[1]).abs() < 1e-5
        })
        .expect("expected horizontal line in sketch");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    if a[0] <= b[0] { (a, b) } else { (b, a) }
}

fn invoke_extend(world: &mut ApplicationWorld) {
    let has_exact_extend = world.frame.runs.iter().any(|run| run.text == "Extend");
    if !has_exact_extend {
        world.click_text("Modify");
        world.pump(Vec::new());
    }
    let px = world.exact_run_center("Extend");
    synthetic_click(world, px);
    world.pump(Vec::new());
    assert!(
        world.state().sketch_extend_active,
        "expected Extend command to be active"
    );
}

fn click_sketch_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    let pixel = world.sketch_pixel_of(point);
    synthetic_click(world, pixel);
    world.pump(Vec::new());
}

fn click_horizontal_line_fraction(world: &mut ApplicationWorld, fraction: f64) {
    let (a, b) = horizontal_line_endpoints(world);
    let pick = [
        a[0] + (b[0] - a[0]) * fraction,
        a[1] + (b[1] - a[1]) * fraction,
    ];
    click_sketch_point(world, pick);
}

fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window to be open"
    );
}

fn close_measure(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Measure", "Done").center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/(extend|auto-dimension)/(single-boundary|two-boundaries|diagonal-boundary|arc-circle|free-line)\.opd` open for sketch editing$"
)]
fn open_named_extend_fixture(world: &mut ApplicationWorld, folder: String, name: String) {
    open_fixture(world, &folder, &format!("{name}.opd"));
}

#[given("the horizontal line measures 8.511 mm before extension")]
fn horizontal_line_measures_8_511(world: &mut ApplicationWorld) {
    let (a, b) = horizontal_line_endpoints(world);
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!(
        (len_mm - 8.511).abs() < 1e-3,
        "expected 8.511 mm line, got {len_mm:.4} mm"
    );
}

#[given(
    "the fixture contains an isolated 206.514 mm line and a diagonal crossing its continuation"
)]
fn fixture_has_diagonal_and_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2, "expected 2 lines");
    let (a, b) = horizontal_line_endpoints(world);
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!(
        (len_mm - 206.514).abs() < 1e-3,
        "expected 206.514 mm line, got {len_mm:.4} mm"
    );
}

#[when("Extend is invoked and the horizontal segment is selected near its right endpoint")]
#[when("Extend is invoked and the line is selected near its right endpoint")]
#[when("Extend is invoked and the line is extended to the nearer boundary")]
fn invoke_extend_and_select_right_end(world: &mut ApplicationWorld) {
    invoke_extend(world);
    click_horizontal_line_fraction(world, 0.85);
}

#[when("Extend is invoked and the isolated line is selected near each endpoint in turn")]
fn invoke_extend_and_select_both_ends_of_isolated(world: &mut ApplicationWorld) {
    invoke_extend(world);
    click_horizontal_line_fraction(world, 0.9);
    click_horizontal_line_fraction(world, 0.1);
}

#[when("Extend is invoked and its context menu is opened")]
fn invoke_extend_and_open_menu(world: &mut ApplicationWorld) {
    invoke_extend(world);
    let empty = world.sketch_pixel_of([0.0, 4.0]);
    synthetic_right_click(world, empty);
    world.pump(Vec::new());
}

#[when("Cancel is chosen before selecting a curve")]
fn choose_cancel_from_extend_menu(world: &mut ApplicationWorld) {
    let center = world.run("Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[when("Measure is opened and the line is selected")]
#[when("the line is measured")]
fn open_measure_and_select_line(world: &mut ApplicationWorld) {
    open_measure(world);
    click_horizontal_line_fraction(world, 0.35);
}

#[when(
    "Measure is closed, Extend is invoked again, and the line is selected near its new endpoint"
)]
fn close_measure_invoke_extend_again(world: &mut ApplicationWorld) {
    close_measure(world);
    invoke_extend(world);
    click_horizontal_line_fraction(world, 0.85);
}

#[when("Escape is pressed and the line is measured")]
fn escape_and_measure_line(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_measure_and_select_line(world);
}

#[when("Escape is pressed to commit the first extension")]
fn escape_to_commit_first_extension(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("Extend is invoked again and the line is extended to the farther boundary")]
fn invoke_extend_again_to_farther(world: &mut ApplicationWorld) {
    invoke_extend(world);
    click_horizontal_line_fraction(world, 0.85);
    world.escape();
    world.pump(Vec::new());
}

#[when("Measure is closed and Undo is performed once")]
fn close_measure_and_undo_once(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[when("Undo is performed again")]
#[when("the extension is undone once more")]
fn undo_once_more(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[when("Redo is performed once")]
fn redo_once(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[when("Redo is performed again and the line is measured")]
fn redo_again_and_measure(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    open_measure_and_select_line(world);
}

#[when("Extend is invoked and the closed circle is selected")]
fn invoke_extend_and_select_circle(world: &mut ApplicationWorld) {
    invoke_extend(world);
    let geometry = world.edited_geometry();
    let circle = geometry.circles()[0];
    let center = geometry.point(circle.center).unwrap().position;
    let pick = [center[0], center[1] - circle.radius];
    click_sketch_point(world, pick);
}

#[when("the open arc is selected near its forward endpoint")]
fn select_open_arc_forward_end(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0];
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    let pick_angle = (-180.0_f64).to_radians();
    let pick = [
        center[0] + r * pick_angle.cos(),
        center[1] + r * pick_angle.sin(),
    ];
    click_sketch_point(world, pick);
}

#[when("Measure is opened and the arc is selected")]
fn open_measure_and_select_arc(world: &mut ApplicationWorld) {
    open_measure(world);
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0];
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    let pick_angle = (-45.0_f64).to_radians();
    let pick = [
        center[0] + r * pick_angle.cos(),
        center[1] + r * pick_angle.sin(),
    ];
    click_sketch_point(world, pick);
}

#[when("Measure is closed, the extension is undone, and the arc is measured again")]
fn close_measure_undo_measure_arc(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
    open_measure_and_select_arc(world);
}

#[when("Measure is closed and the extension is redone")]
fn close_measure_and_redo(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
}
