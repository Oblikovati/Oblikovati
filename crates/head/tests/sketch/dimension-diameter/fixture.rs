// SPDX-License-Identifier: GPL-2.0-only
//! Open writable copies of `fixtures/cad/dimension-diameter/*.opd` and provide Wayland-safe picks.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct DiameterScenarioState {
    pub recorded_radius: Option<f64>,
    pub recorded_line: Option<[[f64; 2]; 2]>,
    pub recorded_circle_center: Option<[f64; 2]>,
    pub recorded_arc_center: Option<[f64; 2]>,
}

thread_local! {
    static STATE: RefCell<DiameterScenarioState> = RefCell::new(DiameterScenarioState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut DiameterScenarioState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|state| *state = DiameterScenarioState::default());
}

#[given(
    regex = r"^a (?:disposable )?copy of `fixtures/cad/dimension-diameter/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited( in RIGHT view)?$"
)]
pub(super) fn open_diameter_fixture(
    world: &mut ApplicationWorld,
    fixture: String,
    sketch: String,
    right_view: String,
) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-diameter")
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
    if !right_view.is_empty() {
        super::super::super::viewport_orientation::expect_control_shows(world, "Right");
    }
    world.expect_ready();
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.25 })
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

pub(super) fn arc_geometry(world: &mut ApplicationWorld) -> ([f64; 2], f64, [f64; 2]) {
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0];
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let mut sweep = a1 - a0;
    if arc.counter_clockwise {
        if sweep <= 0.0 {
            sweep += std::f64::consts::TAU;
        }
    } else if sweep >= 0.0 {
        sweep -= std::f64::consts::TAU;
    }
    let quarter = a0 + sweep * 0.25;
    let curve_pt = [
        center[0] + radius * quarter.cos(),
        center[1] + radius * quarter.sin(),
    ];
    (center, radius, curve_pt)
}

pub(super) fn arc_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (_, _, mid) = arc_geometry(world);
    world.sketch_pixel_of(mid)
}

pub(super) fn arc_placement_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (center, radius, mid) = arc_geometry(world);
    let dx = mid[0] - center[0];
    let dy = mid[1] - center[1];
    let len = dx.hypot(dy).max(1e-6);
    world.sketch_pixel_of([
        center[0] + dx / len * (radius * 1.45),
        center[1] + dy / len * (radius * 1.45),
    ])
}

pub(super) fn circle_geometry(world: &mut ApplicationWorld) -> ([f64; 2], f64) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().last().copied().expect("expected circle");
    let center = geometry.point(circle.center).unwrap().position;
    (center, circle.radius)
}

pub(super) fn circle_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (center, radius) = circle_geometry(world);
    world.sketch_pixel_of([center[0] - radius, center[1]])
}

pub(super) fn circle_placement_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (center, radius) = circle_geometry(world);
    world.sketch_pixel_of([center[0] - radius * 2.2, center[1] + radius * 1.6])
}

pub(super) fn open_arc_dimension_type_menu(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let hit = arc_pixel(world);
    left_click(world, hit);
    let preview = arc_placement_pixel(world);
    hover(world, preview);
    world.pump(Vec::new());
    right_click(world, preview);
    world.pump(Vec::new());
    let menu = diagnostics::pointer_pixels(world.run("Dimension Type").center());
    hover(world, menu);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_arc_diameter_from_menu(world: &mut ApplicationWorld) {
    let row = diagnostics::pointer_pixels(world.run("Diameter").center());
    left_click(world, row);
    world.pump(Vec::new());
    let preview = arc_placement_pixel(world);
    hover(world, preview);
    world.pump(Vec::new());
}

fn canonical_compact_value(value: &str) -> String {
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

pub(super) fn expect_editor_selected(world: &mut ApplicationWorld, name: &str, value: &str) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to be open"
    );
    world.expect_text(name);
    let compact = canonical_compact_value(value);
    let editor = world.window_text("Edit Dimension");
    assert!(
        editor.contains(&compact),
        "expected Edit Dimension to contain {compact:?}, got {editor:?}"
    );
    let (win_pos, win_size) = diagnostics::window_geometry("Edit Dimension")
        .expect("expected Edit Dimension window geometry");
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            run.text.contains(&compact)
                && run.minimum[0] >= win_pos[0]
                && run.minimum[1] >= win_pos[1]
                && run.maximum[0] <= win_pos[0] + win_size[0]
                && run.maximum[1] <= win_pos[1] + win_size[1]
        })
        .cloned()
        .unwrap_or_else(|| world.run_in_window("Edit Dimension", &compact).clone());
    assert!(
        world.text_run_is_selected(&run),
        "expected {compact:?} to be selected in Edit Dimension (run={run:?}, win={win_pos:?} {win_size:?})"
    );
}

pub(super) fn reopen_annotation_with_d(world: &mut ApplicationWorld, label: &str) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let at = world.exact_run_center(label);
    left_click(world, at);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn type_separate_keys_and_return(world: &mut ApplicationWorld, keys: &[&str]) {
    for key in keys {
        world.type_text(key);
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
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
