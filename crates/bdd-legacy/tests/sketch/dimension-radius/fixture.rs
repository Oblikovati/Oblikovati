// SPDX-License-Identifier: GPL-2.0-only
//! Open writable copies of `fixtures/cad/dimension-radius/*.opd` and provide Wayland-safe helpers.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::given;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct RadiusScenarioState {
    pub recorded_radius: Option<f64>,
    pub recorded_arc_points: Option<[[f64; 2]; 3]>,
}

thread_local! {
    static STATE: RefCell<RadiusScenarioState> = RefCell::new(RadiusScenarioState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut RadiusScenarioState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|state| *state = RadiusScenarioState::default());
}

pub(super) fn open_radius_fixture_file(world: &mut ApplicationWorld, fixture: &str, sketch: &str) {
    reset_state();
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/dimension-radius")
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    world.open_fixture(&path);
    let center = world.run_in_window("Model", sketch).center();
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
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.75 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    if !world.edited_geometry().arcs().is_empty() {
        let [c, s, _] = arc_points(world);
        let c_px = world.sketch_pixel_of(c);
        let s_px = world.sketch_pixel_of(s);
        let radius_px = f64::from(s_px[0] - c_px[0]).hypot(f64::from(s_px[1] - c_px[1]));
        if radius_px > 0.5 && radius_px < 40.0 {
            let zoom = |world: &mut ApplicationWorld, factor: f64, anchor: [i32; 2]| {
                world
                    .app()
                    .window
                    .native
                    .view
                    .navigate(oblikovati_viewport::ViewportNavigation::Zoom {
                        factor,
                        anchor: Some(anchor),
                    })
                    .unwrap();
                world.pump(Vec::new());
            };
            let target = (80.0 / radius_px.max(2.0)).min(12.0);
            zoom(world, target, c_px);
            let after_px = {
                let c2 = world.sketch_pixel_of(c);
                let s2 = world.sketch_pixel_of(s);
                f64::from(s2[0] - c2[0]).hypot(f64::from(s2[1] - c2[1]))
            };
            if after_px < radius_px {
                zoom(world, 1.0 / (target * target), c_px);
            }
            world.pump(Vec::new());
        }
    }
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-radius/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited in RIGHT view$"
)]
pub(super) fn open_radius_fixture(world: &mut ApplicationWorld, fixture: String, sketch: String) {
    open_radius_fixture_file(world, &fixture, &sketch);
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

pub(super) fn arc_geometry(world: &mut ApplicationWorld) -> ([f64; 2], f64, f64, f64) {
    let g = world.edited_geometry();
    let arc = g.arcs()[0];
    let c = g.point(arc.center).unwrap().position;
    let s = g.point(arc.start).unwrap().position;
    let e = g.point(arc.end).unwrap().position;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let sweep = if arc.counter_clockwise {
        let mut d = a1 - a0;
        if d <= 0. {
            d += std::f64::consts::TAU;
        }
        d
    } else {
        let mut d = a1 - a0;
        if d >= 0. {
            d -= std::f64::consts::TAU;
        }
        d
    };
    (c, r, a0, sweep)
}

pub(super) fn arc_points(world: &mut ApplicationWorld) -> [[f64; 2]; 3] {
    let g = world.edited_geometry();
    let arc = g.arcs()[0];
    [
        g.point(arc.center).unwrap().position,
        g.point(arc.start).unwrap().position,
        g.point(arc.end).unwrap().position,
    ]
}

pub(super) fn arc_point_pixel(world: &mut ApplicationWorld, t: f64) -> [i32; 2] {
    let (c, r, a0, sweep) = arc_geometry(world);
    let points: Vec<[i32; 2]> = world
        .edited_geometry()
        .points()
        .iter()
        .map(|pt| world.sketch_pixel_of(pt.position))
        .collect();
    let mut best = None;
    for &try_t in &[t, 0.35, 0.65, 0.75, 0.2] {
        let angle = a0 + sweep * try_t;
        let px = world.sketch_pixel_of([c[0] + r * angle.cos(), c[1] + r * angle.sin()]);
        let min_d = points
            .iter()
            .map(|p| (f64::from(p[0] - px[0])).hypot(f64::from(p[1] - px[1])))
            .fold(f64::INFINITY, f64::min);
        if min_d > 10.0 {
            return px;
        }
        if best.is_none_or(|(d, _)| min_d > d) {
            best = Some((min_d, px));
        }
    }
    best.unwrap().1
}

pub(super) fn arc_place_pixel(world: &mut ApplicationWorld, t: f64, factor: f64) -> [i32; 2] {
    let (c, r, a0, sweep) = arc_geometry(world);
    let points: Vec<[i32; 2]> = world
        .edited_geometry()
        .points()
        .iter()
        .map(|pt| world.sketch_pixel_of(pt.position))
        .collect();
    for &try_factor in &[factor, factor + 0.6, factor + 1.2, factor + 2.0] {
        for &try_t in &[t, 0.5, 0.2, 0.8, 0.1, 0.9] {
            let angle = a0 + sweep * try_t;
            let dist = (r * try_factor).max(r + 0.3);
            let px = world.sketch_pixel_of([c[0] + dist * angle.cos(), c[1] + dist * angle.sin()]);
            let clear = points
                .iter()
                .all(|p| (f64::from(p[0] - px[0])).hypot(f64::from(p[1] - px[1])) > 16.0);
            if clear {
                return px;
            }
        }
    }
    let angle = a0 + sweep * t;
    let dist = (r * factor).max(r + 0.3);
    world.sketch_pixel_of([c[0] + dist * angle.cos(), c[1] + dist * angle.sin()])
}

pub(super) fn circle_geometry(world: &mut ApplicationWorld) -> ([f64; 2], f64) {
    let g = world.edited_geometry();
    let circle = g.circles()[0];
    let c = g.point(circle.center).unwrap().position;
    (c, circle.radius)
}

pub(super) fn circle_point_pixel(world: &mut ApplicationWorld, angle: f64) -> [i32; 2] {
    let (c, r) = circle_geometry(world);
    world.sketch_pixel_of([c[0] + r * angle.cos(), c[1] + r * angle.sin()])
}

pub(super) fn circle_place_pixel(
    world: &mut ApplicationWorld,
    angle: f64,
    factor: f64,
) -> [i32; 2] {
    let (c, r) = circle_geometry(world);
    let dist = (r * factor).max(r + 0.3);
    world.sketch_pixel_of([c[0] + dist * angle.cos(), c[1] + dist * angle.sin()])
}

pub(super) fn annotation_pixel(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let pos = annotations
        .labels
        .iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == name))
        .unwrap_or_else(|| panic!("expected dimension annotation {name:?}, got {annotations:?}"))
        .position;
    world.sketch_pixel_of(pos)
}

pub(super) fn open_dimension_type_submenu(world: &mut ApplicationWorld, at: [i32; 2]) {
    right_click(world, at);
    world.pump(Vec::new());
    let menu = diagnostics::pointer_pixels(world.run("Dimension Type").center());
    hover(world, menu);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expect_editor_selected(
    world: &mut ApplicationWorld,
    name: Option<&str>,
    value: &str,
) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to be open"
    );
    if let Some(name) = name {
        world.expect_text(name);
    }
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

pub(super) fn type_keys_and_return(world: &mut ApplicationWorld, keys: &[&str]) {
    for key in keys {
        world.type_text(key);
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}
