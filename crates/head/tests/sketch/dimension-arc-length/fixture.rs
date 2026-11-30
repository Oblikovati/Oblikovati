// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe UI, geometry, and annotation helpers for `features/sketch/dimension-arc-length`.
use super::super::super::{ApplicationWorld, diagnostics};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default)]
pub(super) struct ArcLengthState {
    pub recorded_sweep: Option<f64>,
    pub recorded_length: Option<f64>,
    pub recorded_radius: Option<f64>,
    pub recorded_center: Option<[f64; 2]>,
    pub undo_mid_had_initial: bool,
    pub undo_end_count: usize,
    pub redo_mid_had_initial: bool,
    pub redo_end_had_60: bool,
    pub redo_end_length: Option<f64>,
}

thread_local! {
    static STATE: RefCell<ArcLengthState> = RefCell::new(ArcLengthState::default());
}

pub(super) fn with_state<R>(f: impl FnOnce(&mut ArcLengthState) -> R) -> R {
    STATE.with(|cell| f(&mut cell.borrow_mut()))
}

pub(super) fn reset_state() {
    with_state(|s| *s = ArcLengthState::default());
}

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

pub(super) fn ctrl_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    world.key(key, true);
    world.pump(Vec::new());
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

pub(super) fn arc_length_cm(world: &mut ApplicationWorld) -> f64 {
    let (_, r, _, sweep) = arc_geometry(world);
    r * sweep.abs()
}

pub(super) fn arc_point_pixel(world: &mut ApplicationWorld, t: f64) -> [i32; 2] {
    let (c, r, a0, sweep) = arc_geometry(world);
    let points: Vec<[i32; 2]> = world
        .edited_geometry()
        .points()
        .iter()
        .map(|pt| world.sketch_pixel_of(pt.position))
        .collect();
    let mid_px = {
        let mid_a = a0 + sweep * 0.5;
        world.sketch_pixel_of([c[0] + r * mid_a.cos(), c[1] + r * mid_a.sin()])
    };
    let mut best = None;
    for &try_t in &[t, 0.25, 0.75, 0.2, 0.8] {
        let angle = a0 + sweep * try_t;
        let px = world.sketch_pixel_of([c[0] + r * angle.cos(), c[1] + r * angle.sin()]);
        let min_pt = points
            .iter()
            .map(|p| f64::from(p[0] - px[0]).hypot(f64::from(p[1] - px[1])))
            .fold(f64::INFINITY, f64::min);
        let mid_d = f64::from(mid_px[0] - px[0]).hypot(f64::from(mid_px[1] - px[1]));
        let clearance = min_pt.min(mid_d);
        if clearance > 10.0 {
            return px;
        }
        if best.is_none_or(|(d, _)| clearance > d) {
            best = Some((clearance, px));
        }
    }
    best.unwrap().1
}

pub(super) fn arc_midpoint_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let (c, r, a0, sweep) = arc_geometry(world);
    let angle = a0 + sweep * 0.5;
    world.sketch_pixel_of([c[0] + r * angle.cos(), c[1] + r * angle.sin()])
}

pub(in super::super) fn arc_place_pixel(
    world: &mut ApplicationWorld,
    t: f64,
    factor: f64,
) -> [i32; 2] {
    let (c, r, a0, sweep) = arc_geometry(world);
    let points: Vec<[i32; 2]> = world
        .edited_geometry()
        .points()
        .iter()
        .map(|pt| world.sketch_pixel_of(pt.position))
        .collect();
    for &try_factor in &[factor, factor + 0.6, factor + 1.2, factor + 2.0] {
        for &try_t in &[t, 0.35, 0.65, 0.2, 0.8] {
            let angle = a0 + sweep * try_t;
            let dist = (r * try_factor).max(r + 0.3);
            let px = world.sketch_pixel_of([c[0] + dist * angle.cos(), c[1] + dist * angle.sin()]);
            let clear = points
                .iter()
                .all(|p| f64::from(p[0] - px[0]).hypot(f64::from(p[1] - px[1])) > 16.0);
            if clear {
                return px;
            }
        }
    }
    let angle = a0 + sweep * t;
    let dist = (r * factor).max(r + 0.3);
    world.sketch_pixel_of([c[0] + dist * angle.cos(), c[1] + dist * angle.sin()])
}

pub(super) fn circle_point_pixel(world: &mut ApplicationWorld, angle: f64) -> [i32; 2] {
    let g = world.edited_geometry();
    let circle = g.circles()[0];
    let c = g.point(circle.center).unwrap().position;
    world.sketch_pixel_of([
        c[0] + circle.radius * angle.cos(),
        c[1] + circle.radius * angle.sin(),
    ])
}

pub(super) fn circle_place_pixel(
    world: &mut ApplicationWorld,
    angle: f64,
    factor: f64,
) -> [i32; 2] {
    let g = world.edited_geometry();
    let circle = g.circles()[0];
    let c = g.point(circle.center).unwrap().position;
    let dist = (circle.radius * factor).max(circle.radius + 0.3);
    world.sketch_pixel_of([c[0] + dist * angle.cos(), c[1] + dist * angle.sin()])
}

pub(super) fn open_dimension_type_submenu(world: &mut ApplicationWorld, at: [i32; 2]) {
    right_click(world, at);
    world.pump(Vec::new());
    let menu = diagnostics::pointer_pixels(world.run("Dimension Type").center());
    hover(world, menu);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_arc_and_choose_arc_length(world: &mut ApplicationWorld) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let curve = arc_point_pixel(world, 0.25);
    left_click(world, curve);
    let place = arc_place_pixel(world, 0.35, 1.5);
    open_dimension_type_submenu(world, place);
    let item = diagnostics::pointer_pixels(world.run("Arc Length").center());
    left_click(world, item);
    hover(world, place);
    world.pump(Vec::new());
}

pub(super) fn annotation_pixel_by_name(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let annotations =
        crate::HeadSketchWork::sketch_dimension_annotations(&world.app().owner).unwrap();
    let pos = annotations
        .labels
        .iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == name))
        .unwrap_or_else(|| panic!("expected annotation {name:?}, got {annotations:?}"))
        .position;
    world.sketch_pixel_of(pos)
}

pub(super) fn type_keys_and_return(world: &mut ApplicationWorld, keys: &[&str]) {
    for key in keys {
        world.type_text(key);
        world.pump(Vec::new());
    }
    world.key(ViewportPhysicalKey::Enter, false);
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

pub(super) fn exit_to_ready(world: &mut ApplicationWorld) {
    for _ in 0..8 {
        if !world.state().dimension_tool_active
            && diagnostics::window_geometry("Edit Dimension").is_none()
        {
            break;
        }
        world.escape();
        world.pump(Vec::new());
    }
    world.expect_ready();
}
