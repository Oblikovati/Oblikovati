// SPDX-License-Identifier: GPL-2.0-only
//! Open writable copies of `fixtures/cad/dimension-aligned/*.opd` and provide Wayland-safe picks.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct AlignedScenarioState {
    pub recorded_length: Option<f64>,
    pub recorded_end: Option<[f64; 2]>,
    pub recorded_pair_distance: Option<f64>,
}

thread_local! {
    static STATE: RefCell<AlignedScenarioState> = RefCell::new(AlignedScenarioState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut AlignedScenarioState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|state| *state = AlignedScenarioState::default());
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-aligned/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"
)]
pub(super) fn open_aligned_fixture(world: &mut ApplicationWorld, fixture: String, sketch: String) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-aligned")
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
    super::super::super::viewport_orientation::expect_control_shows(world, "Right");
    world.expect_ready();
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.9 })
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

pub(super) fn line_endpoints(world: &mut ApplicationWorld, line_idx: usize) -> [[f64; 2]; 2] {
    let geometry = world.edited_geometry();
    let line = geometry.lines()[line_idx];
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    [a, b]
}

pub(super) fn line_length(world: &mut ApplicationWorld, line_idx: usize) -> f64 {
    let [a, b] = line_endpoints(world, line_idx);
    (b[0] - a[0]).hypot(b[1] - a[1])
}

pub(super) fn line_point_sketch(world: &mut ApplicationWorld, line_idx: usize, t: f64) -> [f64; 2] {
    let [a, b] = line_endpoints(world, line_idx);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

pub(super) fn line_pixel(world: &mut ApplicationWorld, line_idx: usize, t: f64) -> [i32; 2] {
    let point = line_point_sketch(world, line_idx, t);
    world.sketch_pixel_of(point)
}

pub(super) fn line_normal_offset(
    world: &mut ApplicationWorld,
    line_idx: usize,
    scale: f64,
) -> [f64; 2] {
    let [a, b] = line_endpoints(world, line_idx);
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy).max(1e-6);
    [-dy / len * scale, dx / len * scale]
}

pub(super) fn line_offset_pixel(
    world: &mut ApplicationWorld,
    line_idx: usize,
    t: f64,
    offset: [f64; 2],
) -> [i32; 2] {
    let p = line_point_sketch(world, line_idx, t);
    world.sketch_pixel_of([p[0] + offset[0], p[1] + offset[1]])
}

pub(super) fn standalone_points(
    world: &mut ApplicationWorld,
) -> Vec<(oblikovati_model::sketch::SketchEntityId, [f64; 2])> {
    let geometry = world.edited_geometry();
    let line_pts: std::collections::BTreeSet<_> = geometry
        .lines()
        .iter()
        .flat_map(|line| line.endpoints)
        .collect();
    geometry
        .points()
        .iter()
        .filter(|pt| {
            pt.id != oblikovati_model::sketch::SketchEntityId(1) && !line_pts.contains(&pt.id)
        })
        .map(|pt| (pt.id, pt.position))
        .collect()
}

pub(super) fn type_keys_and_return(world: &mut ApplicationWorld, keys: &[&str]) {
    for key in keys {
        world.type_text(key);
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_line_and_choose_orientation(
    world: &mut ApplicationWorld,
    line_idx: usize,
    orientation_label: &str,
) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let interior = line_pixel(world, line_idx, 0.3);
    left_click(world, interior);
    right_click(world, [interior[0] + 40, interior[1]]);
    let row = diagnostics::pointer_pixels(world.run(orientation_label).center());
    left_click(world, row);
    world.pump(Vec::new());
}

pub(super) fn expect_editor_selected(world: &mut ApplicationWorld, name: &str, value: &str) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to be open"
    );
    world.expect_text(name);
    let compact: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    let editor = world.window_text("Edit Dimension");
    let matched = if editor.contains(&compact) {
        compact.clone()
    } else {
        let trimmed = trim_trailing_zeros_unit(value);
        assert!(
            editor.contains(&trimmed),
            "expected Edit Dimension to contain {compact:?} or {trimmed:?}, got {editor:?}"
        );
        trimmed
    };
    let (pos, size) = diagnostics::window_geometry("Edit Dimension")
        .expect("expected Edit Dimension window geometry");
    let candidates: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let c = run.center();
            c[0] >= pos[0]
                && c[0] <= pos[0] + size[0]
                && c[1] >= pos[1]
                && c[1] <= pos[1] + size[1]
                && run.text.replace(' ', "") == matched
        })
        .cloned()
        .collect();
    let any_selected = candidates.iter().any(|run| world.text_run_is_selected(run));
    assert!(
        any_selected,
        "expected {matched:?} to be selected in Edit Dimension"
    );
}

fn trim_trailing_zeros_unit(value: &str) -> String {
    let mut parts = value.split_whitespace();
    let num = parts.next().unwrap_or(value);
    let unit = parts.next().unwrap_or("");
    let trimmed = if num.contains('.') {
        num.trim_end_matches('0').trim_end_matches('.')
    } else {
        num
    };
    format!("{trimmed}{unit}")
}

pub(super) fn expect_aligned_preview(world: &mut ApplicationWorld) {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let has_preview = annotations.labels.iter().any(|label| {
        label.role == oblikovati_gui::GuiDimensionLabelRole::Preview
            && label.text.chars().any(|c| c.is_ascii_digit())
    });
    assert!(
        has_preview,
        "expected parallel offset numeric preview, got {:?}",
        annotations.labels
    );
    assert_eq!(
        world.state().dimension_orientation.as_deref(),
        Some("aligned"),
        "expected active orientation to be aligned"
    );
}
