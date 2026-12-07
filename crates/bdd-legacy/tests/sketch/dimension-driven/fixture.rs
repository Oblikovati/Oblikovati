// SPDX-License-Identifier: GPL-2.0-only
//! Open writable copies of `fixtures/cad/dimension-driven/*.opd` and provide Wayland-safe helpers.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct DrivenScenarioState {
    pub recorded_line: Option<[[f64; 2]; 2]>,
    pub recorded_circle: Option<([f64; 2], f64)>,
}

thread_local! {
    static STATE: RefCell<DrivenScenarioState> = RefCell::new(DrivenScenarioState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut DrivenScenarioState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|state| *state = DrivenScenarioState::default());
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-driven/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
pub(super) fn open_driven_fixture(world: &mut ApplicationWorld, fixture: String, sketch: String) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-driven")
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    world.open_fixture(&path);
    let center = world.run_in_window("Model", &sketch).center();
    let position = diagnostics::pointer_pixels(center);
    hover(world, position);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.7 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

/// Wayland-safe left click: pair Motion + press in one pump and Motion + release in the next.
pub(super) fn left_click(world: &mut ApplicationWorld, position: [i32; 2]) {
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

/// Wayland-safe right click: pair Motion + press in one pump and Motion + release in the next.
pub(super) fn right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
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

pub(super) fn hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
}

pub(super) fn line_endpoints(world: &mut ApplicationWorld) -> [[f64; 2]; 2] {
    let g = world.edited_geometry();
    let line = g.lines()[0];
    [
        g.point(line.endpoints[0]).unwrap().position,
        g.point(line.endpoints[1]).unwrap().position,
    ]
}

pub(super) fn line_pick_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let [a, b] = line_endpoints(world);
    let mid = [a[0] + (b[0] - a[0]) * 0.38, a[1] + (b[1] - a[1]) * 0.38];
    world.sketch_pixel_of(mid)
}

pub(super) fn line_place_pixel(world: &mut ApplicationWorld, offset: [f64; 2]) -> [i32; 2] {
    let [a, b] = line_endpoints(world);
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    world.sketch_pixel_of([mid[0] + offset[0], mid[1] + offset[1]])
}

pub(super) fn circle_geometry(world: &mut ApplicationWorld) -> ([f64; 2], f64) {
    let g = world.edited_geometry();
    let circle = g.circles()[0];
    let center = g.point(circle.center).unwrap().position;
    (center, circle.radius)
}

pub(super) fn circle_pick_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (c, r) = circle_geometry(world);
    world.sketch_pixel_of([c[0] - r, c[1]])
}

pub(super) fn circle_place_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (c, r) = circle_geometry(world);
    world.sketch_pixel_of([c[0] - r * 2.0, c[1] + r * 1.4])
}

pub(super) fn annotation_by_name_pixel(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == name))
        .unwrap_or_else(|| panic!("expected dimension annotation {name:?}, got {annotations:?}"));
    world.sketch_pixel_of(label.position)
}

pub(super) fn annotation_by_text_pixel(world: &mut ApplicationWorld, text: &str) -> [i32; 2] {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|label| label.text == text)
        .unwrap_or_else(|| panic!("expected dimension text {text:?}, got {annotations:?}"));
    world.sketch_pixel_of(label.position)
}

pub(super) fn annotation_line_midpoint_pixel(world: &mut ApplicationWorld, text: &str) -> [i32; 2] {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|label| label.text == text)
        .unwrap_or_else(|| panic!("expected dimension text {text:?}, got {annotations:?}"));
    if let Some([a, b]) = label.line {
        world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
    } else {
        world.sketch_pixel_of(label.position)
    }
}

pub(super) fn expect_line_unchanged(world: &mut ApplicationWorld) {
    let before = with_state(|s| s.recorded_line).expect("expected recorded line geometry");
    let after = line_endpoints(world);
    for (p0, p1) in before.iter().zip(after.iter()) {
        assert!(
            (p0[0] - p1[0]).hypot(p0[1] - p1[1]) < 1e-6,
            "expected line not to move: before={before:?}, after={after:?}"
        );
    }
}

pub(super) fn expect_circle_unchanged(world: &mut ApplicationWorld) {
    let (c0, r0) = with_state(|s| s.recorded_circle).expect("expected recorded circle geometry");
    let (c1, r1) = circle_geometry(world);
    assert!(
        (c0[0] - c1[0]).hypot(c0[1] - c1[1]) < 1e-6 && (r0 - r1).abs() < 1e-6,
        "expected circle not to move: before=({c0:?}, {r0}), after=({c1:?}, {r1})"
    );
}

pub(super) fn press_shift_f10(world: &mut ApplicationWorld) {
    let mods = ViewportModifiers {
        shift: true,
        ..Default::default()
    };
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::F10,
        layout_key: oblikovati_gui::GuiKey::F10,
        command: None,
        pressed: true,
        modifiers: mods,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::F10,
        layout_key: oblikovati_gui::GuiKey::F10,
        command: None,
        pressed: false,
        modifiers: mods,
    })]);
    world.pump(Vec::new());
}

pub(super) fn exit_to_ready(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        if world.state().sketch_at_ready {
            break;
        }
        world.escape();
        world.pump(Vec::new());
    }
    world.expect_ready();
}
