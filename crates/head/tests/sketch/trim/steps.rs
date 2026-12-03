// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/trim`: interactive 2D sketch curve trimming, context menu, Measure, and Undo/Redo.
use super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[path = "verify.rs"]
mod verify;

pub(super) fn synthetic_button(
    world: &mut ApplicationWorld,
    position: [i32; 2],
    button: ViewportButton,
) {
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

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn copy_fixture(world: &mut ApplicationWorld, name: &str) -> std::path::PathBuf {
    let source = super::super::scenario_root()
        .join("fixtures/cad/trim")
        .join(name);
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    path
}

fn open_trim_fixture(world: &mut ApplicationWorld, name: &str) {
    let path = copy_fixture(world, name);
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

pub(super) fn invoke_trim(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Trim") {
        let point = super::super::ribbon_display::compact_panel_point(world, "Modify");
        world.click(point);
    }
    world.click_text("Trim");
    assert!(
        world.state().sketch_trim_active,
        "expected Trim command to be active"
    );
}

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, point: [f64; 2]) {
    let pixel = world.sketch_pixel_of(point);
    synthetic_click(world, pixel);
    world.pump(Vec::new());
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window to be open"
    );
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Measure", "Done").center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

fn trim_upper_crossed_circle(world: &mut ApplicationWorld) {
    invoke_trim(world);
    click_sketch_point(world, [0.0, 0.41875]);
}

fn trim_controlled_line_gap(world: &mut ApplicationWorld) {
    invoke_trim(world);
    click_sketch_point(world, [1.5, 0.0]);
}

#[given(
    regex = r"^The MCAD Software has `fixtures/cad/trim/(crossed-circle|controlled-line|measured-circle|isolated-line)\.opd` open(?: in an editable sketch)?$"
)]
fn open_named_trim_fixture(world: &mut ApplicationWorld, name: String) {
    open_trim_fixture(world, &format!("{name}.opd"));
}

#[given("the YZ sketch is viewed normal to its plane")]
fn yz_sketch_normal(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch");
    assert!(
        edit.plane.normal()[0].abs() > 0.99,
        "expected YZ sketch plane, got {:?}",
        edit.plane.normal()
    );
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        oblikovati_viewport::ViewportNavigation::Fit { margin: 0.15 },
    )
    .unwrap();
    world.pump(Vec::new());
}

#[given("the upper circular portion has been trimmed during scenario setup in the current session")]
fn setup_trimmed_circle(world: &mut ApplicationWorld) {
    trim_upper_crossed_circle(world);
    world.escape();
    world.pump(Vec::new());
    verify::expect_lower_arc_and_crossing_line(world);
}

#[given(
    "the portion between the vertical boundaries has been trimmed during scenario setup in the current session"
)]
fn setup_trimmed_controlled_line(world: &mut ApplicationWorld) {
    trim_controlled_line_gap(world);
    world.escape();
    world.pump(Vec::new());
}

#[given("the user opens Measure and selects the retained line")]
fn setup_measure_retained_line(world: &mut ApplicationWorld) {
    open_measure(world);
    click_sketch_point(world, [0.4, 0.0]);
    world.expect_measure("Length 12.767 mm");
}

#[when("the user invokes Trim and click the upper circular portion")]
fn trim_upper_circle_step(world: &mut ApplicationWorld) {
    trim_upper_crossed_circle(world);
}

#[when("the user undoes then redo")]
fn undo_then_redo_circle(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    verify::expect_full_crossed_circle(world);
    world.redo();
    world.pump(Vec::new());
}

#[when("the user measures the source before trimming")]
fn measure_controlled_source(world: &mut ApplicationWorld) {
    open_measure(world);
    click_sketch_point(world, [0.5, 0.0]);
}

#[when("the user invokes Trim and click the portion between those boundaries")]
fn trim_controlled_line_step(world: &mut ApplicationWorld) {
    trim_controlled_line_gap(world);
}

#[when("the user presses Escape and measure the retained Curve")]
fn escape_and_measure_retained_line(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    open_measure(world);
    click_sketch_point(world, [0.4, 0.0]);
}

#[when("the user closes Measure and undo then measure the source")]
fn close_measure_undo_and_measure(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
    open_measure(world);
    click_sketch_point(world, [0.5, 0.0]);
}

#[when("the user closes Measure and redo then measure the source")]
fn close_measure_redo_and_measure(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
    open_measure(world);
    click_sketch_point(world, [0.4, 0.0]);
}

#[when("the user invokes Trim and open its context menu")]
fn invoke_trim_and_open_menu(world: &mut ApplicationWorld) {
    invoke_trim(world);
    let empty = world.sketch_pixel_of([0.9, 0.9]);
    synthetic_right_click(world, empty);
    world.pump(Vec::new());
}

#[when("the user chooses Cancel before selecting a curve")]
fn choose_cancel_from_trim_menu(world: &mut ApplicationWorld) {
    let center = world.run("Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[when("the user invokes Trim and click its upper-right portion")]
fn trim_measured_circle_upper_right(world: &mut ApplicationWorld) {
    invoke_trim(world);
    let angle = 45.0_f64.to_radians();
    let pick = [
        2.7574 + 0.41875 * angle.cos(),
        -8.5283 + 0.41875 * angle.sin(),
    ];
    click_sketch_point(world, pick);
}

#[when("the user presses Escape and measure the remaining Curve")]
fn escape_and_measure_remaining_arc(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    let pick = {
        let g = world.edited_geometry();
        let arc = g.arcs().first().expect("expected remaining arc after Trim");
        let center = g.point(arc.center).unwrap().position;
        let start = g.point(arc.start).unwrap().position;
        let end = g.point(arc.end).unwrap().position;
        let r = (start[0] - center[0]).hypot(start[1] - center[1]);
        let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
        let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
        let a = if arc.counter_clockwise {
            let mut sweep = (a1 - a0).rem_euclid(std::f64::consts::TAU);
            if sweep == 0.0 {
                sweep = std::f64::consts::TAU;
            }
            a0 + sweep * 0.25
        } else {
            let mut sweep = (a0 - a1).rem_euclid(std::f64::consts::TAU);
            if sweep == 0.0 {
                sweep = std::f64::consts::TAU;
            }
            a0 - sweep * 0.25
        };
        [center[0] + r * a.cos(), center[1] + r * a.sin()]
    };
    open_measure(world);
    let pixel = world.sketch_pixel_of(pick);
    if let Some((pos, size)) = diagnostics::window_geometry("Measure") {
        let [px, py] = [pixel[0] as f32, pixel[1] as f32];
        if px >= pos[0] && px <= pos[0] + size[0] && py >= pos[1] && py <= pos[1] + size[1] {
            let from = diagnostics::pointer_pixels([pos[0] + 60.0, pos[1] + 12.0]);
            let to = [320, 220];
            let modifiers = Default::default();
            world.pump(vec![
                ViewportEvent::Input(ViewportInput::Motion {
                    position: from,
                    modifiers,
                }),
                ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Left,
                    pressed: true,
                    position: from,
                    modifiers,
                }),
            ]);
            world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
                position: to,
                modifiers,
            })]);
            world.pump(vec![
                ViewportEvent::Input(ViewportInput::Motion {
                    position: to,
                    modifiers,
                }),
                ViewportEvent::Input(ViewportInput::Button {
                    button: ViewportButton::Left,
                    pressed: false,
                    position: to,
                    modifiers,
                }),
            ]);
            world.pump(Vec::new());
        }
    }
    click_sketch_point(world, pick);
}

#[when("the user closes Measure and undo")]
fn close_measure_and_undo(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[when("the user undoes again")]
fn undo_again(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[when("the user selects its isolated curve in Measure")]
fn measure_isolated_line(world: &mut ApplicationWorld) {
    open_measure(world);
    click_sketch_point(world, [2.0, 0.0]);
}

#[when("the user closes Measure and start Trim")]
fn close_measure_and_start_trim(world: &mut ApplicationWorld) {
    close_measure(world);
    invoke_trim(world);
}

#[when("the user presses Escape before selecting the line")]
fn escape_before_selecting_line(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the upper portion disappears immediately")]
fn upper_portion_disappears(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry.circles().is_empty(),
        "expected full circle removed"
    );
    assert_eq!(geometry.arcs().len(), 1, "expected lower arc retained");
}
