// SPDX-License-Identifier: GPL-2.0-only
//! Open writable copies of `fixtures/cad/dimension-angular/*.opd` and provide Wayland-safe picks.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct AngularScenarioState {
    pub recorded_angle_deg: Option<f64>,
    pub recorded_sloping_dir: Option<[f64; 2]>,
    pub saw_acute_preview: bool,
    pub saw_supplementary_preview: bool,
}

thread_local! {
    static STATE: RefCell<AngularScenarioState> = RefCell::new(AngularScenarioState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut AngularScenarioState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|state| *state = AngularScenarioState::default());
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-angular/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited(?: in RIGHT view)?$"
)]
pub(super) fn open_angular_fixture(world: &mut ApplicationWorld, fixture: String, sketch: String) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-angular")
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
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.7 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    record_sloping_orientation(world);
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

pub(super) fn line_dir(world: &mut ApplicationWorld, line_idx: usize) -> [f64; 2] {
    let [a, b] = line_endpoints(world, line_idx);
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy).max(1e-9);
    [dx / len, dy / len]
}

pub(super) fn sloping_line_index(world: &mut ApplicationWorld) -> usize {
    let geometry = world.edited_geometry();
    for (idx, line) in geometry.lines().iter().enumerate() {
        let a = geometry.point(line.endpoints[0]).unwrap().position;
        let b = geometry.point(line.endpoints[1]).unwrap().position;
        if (b[1] - a[1]).abs() > 1e-4 {
            return idx;
        }
    }
    1.min(geometry.lines().len().saturating_sub(1))
}

pub(super) fn record_sloping_orientation(world: &mut ApplicationWorld) {
    let idx = sloping_line_index(world);
    let dir = line_dir(world, idx);
    let angle = current_angle_deg(world);
    with_state(|state| {
        state.recorded_sloping_dir = Some(dir);
        state.recorded_angle_deg = angle;
    });
}

pub(super) fn current_angle_deg(world: &mut ApplicationWorld) -> Option<f64> {
    let geometry = world.edited_geometry();
    let constraint = geometry.constraints().iter().find(|c| {
        matches!(
            c.relation,
            oblikovati_model::sketch::PlanarConstraint::Angle { .. }
        )
    })?;
    geometry
        .measure_dimension(constraint.id)
        .ok()
        .map(|q| q.value.to_degrees())
}

pub(super) fn line_pixel(world: &mut ApplicationWorld, line_idx: usize, t: f64) -> [i32; 2] {
    let [a, b] = line_endpoints(world, line_idx);
    world.sketch_pixel_of([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
}

pub(super) fn select_both_lines_in_dimension(world: &mut ApplicationWorld) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let p0 = line_pixel(world, 0, 0.35);
    left_click(world, p0);
    let p1 = line_pixel(world, 1, 0.35);
    left_click(world, p1);
    world.pump(Vec::new());
}

/// Compute a sketch point strictly inside either the acute or supplementary sector of lines 0 & 1.
pub(super) fn sector_point(world: &mut ApplicationWorld, want_acute: bool) -> [f64; 2] {
    let [p1a, p1b] = line_endpoints(world, 0);
    let [p2a, p2b] = line_endpoints(world, 1);
    let d1 = [p1b[0] - p1a[0], p1b[1] - p1a[1]];
    let d2 = [p2b[0] - p2a[0], p2b[1] - p2a[1]];
    let l1 = d1[0].hypot(d1[1]).max(1e-9);
    let l2 = d2[0].hypot(d2[1]).max(1e-9);
    let u1 = [d1[0] / l1, d1[1] / l1];
    let u2 = [d2[0] / l2, d2[1] / l2];
    let det = u1[0] * u2[1] - u1[1] * u2[0];
    let rhs = [p2a[0] - p1a[0], p2a[1] - p1a[1]];
    let t = (rhs[0] * u2[1] - rhs[1] * u2[0]) / det;
    let inter = [p1a[0] + t * u1[0], p1a[1] + t * u1[1]];
    let dot = u1[0] * u2[0] + u1[1] * u2[1];
    let oriented_is_acute = dot >= 0.0;
    let same_sign = want_acute == oriented_is_acute;
    let r2 = if same_sign { u2 } else { [-u2[0], -u2[1]] };
    let mut bisector = [u1[0] + r2[0], u1[1] + r2[1]];
    let bl = bisector[0].hypot(bisector[1]).max(1e-9);
    bisector = [bisector[0] / bl, bisector[1] / bl];
    if bisector[1] < 0.0 {
        bisector = [-bisector[0], -bisector[1]];
    }
    let radius = l1.min(l2).max(1.0) * 0.6;
    [
        inter[0] + bisector[0] * radius,
        inter[1] + bisector[1] * radius,
    ]
}

pub(super) fn place_sector_annotation(world: &mut ApplicationWorld, want_acute: bool) {
    let pt = sector_point(world, want_acute);
    let px = world.sketch_pixel_of(pt);
    hover(world, px);
    left_click(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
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

pub(super) fn expect_editor_selected(world: &mut ApplicationWorld, name: &str, value: &str) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to be open"
    );
    world.expect_text(name);
    let compact: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    let editor = world.window_text("Edit Dimension");
    assert!(
        editor.contains(&compact),
        "expected Edit Dimension to contain {compact:?}, got {editor:?}"
    );
    let run = world.run_in_window("Edit Dimension", &compact).clone();
    assert!(
        world.text_run_is_selected(&run),
        "expected {compact:?} to be selected in Edit Dimension"
    );
}

pub(super) fn open_measure_and_select_both(world: &mut ApplicationWorld) {
    if world.state().dimension_tool_active {
        world.escape();
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window to open"
    );
    let p0 = line_pixel(world, 0, 0.35);
    left_click(world, p0);
    let p1 = line_pixel(world, 1, 0.35);
    left_click(world, p1);
    world.pump(Vec::new());
}

pub(super) fn reopen_sole_angle_editor(world: &mut ApplicationWorld) {
    let pos = sole_angle_annotation_pixel(world);
    hover(world, pos);
    world.double_click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension to reopen on double-click"
    );
}

pub(super) fn sole_angle_annotation_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let label = annotations
        .labels
        .iter()
        .find(|label| label.role == oblikovati_gui::GuiDimensionLabelRole::Driving)
        .expect("expected a driving angular annotation");
    world.sketch_pixel_of(label.position)
}
