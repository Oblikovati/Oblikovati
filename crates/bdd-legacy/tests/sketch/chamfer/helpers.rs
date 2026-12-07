// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, geometry, and native Wayland UI helpers for `features/sketch/chamfer`.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_gui::GuiSketchChamferStatus;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportPhysicalKey,
};

pub(super) const CHAMFER_WIN: &str = "2D Chamfer";
pub(super) const WARNING_WIN: &str = "Chamfer Warning";

#[derive(Clone, Copy, Debug)]
pub(super) enum EdgeSide {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum CornerPos {
    UpperLeft,
    UpperRight,
    LowerLeft,
    LowerRight,
}

#[given(
    regex = r"^a copy of `fixtures/cad/(centerline|sketch-chamfer)/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
pub(super) fn open_chamfer_fixture(world: &mut ApplicationWorld, folder: String, fixture: String) {
    let name = format!("{fixture}.opd");
    let source = scenario_root()
        .join("fixtures/cad")
        .join(&folder)
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|e| panic!("fixture {source:?}: expected readable Part: {e}"));
    world.open_fixture(&path);
    enter_sketch_1(world);
}

fn enter_sketch_1(world: &mut ApplicationWorld) {
    for _ in 0..20 {
        if world.window_text("Model").contains("Sketch1") {
            break;
        }
        world.pump(Vec::new());
    }
    let center = world.run_in_window("Model", "Sketch1").center();
    let pos = diagnostics::pointer_pixels(center);
    hover(world, pos);
    world.double_click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    fit_view(world, 0.7);
}

pub(super) fn fit_view(world: &mut ApplicationWorld, margin: f64) {
    let _ = world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin });
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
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
    world.pump(Vec::new());
}

pub(super) fn open_chamfer(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Fillet", "Chamfer");
    for _ in 0..8 {
        world.pump(Vec::new());
        if diagnostics::window_geometry(CHAMFER_WIN).is_some() {
            return;
        }
    }
    panic!("expected 2D Chamfer dialog to open");
}

pub(super) fn chamfer_status(world: &mut ApplicationWorld) -> GuiSketchChamferStatus {
    world
        .state()
        .sketch_chamfer
        .expect("expected 2D Chamfer dialog to be open")
}

pub(super) fn click_chamfer_button(world: &mut ApplicationWorld, label: &str) {
    let key = label.replace(' ', "");
    let center = world.run_in_window(CHAMFER_WIN, &key).center();
    left_click(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_field_right_of(world: &mut ApplicationWorld, window: &str, label: &str) {
    let key = label.replace(' ', "");
    let run = world.run_in_window(window, &key).clone();
    let geom = diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected window {window:?}"));
    let x = (geom.0[0] + 130.0).max(run.maximum[0] + 24.0);
    let click_at = diagnostics::pointer_pixels([x, run.center()[1]]);
    left_click(world, click_at);
}

pub(super) fn replace_chamfer_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    click_field_right_of(world, CHAMFER_WIN, label);
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    for ch in value.chars() {
        world.type_text(&ch.to_string());
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

pub(super) fn undo(world: &mut ApplicationWorld) {
    world.command_key(ViewportPhysicalKey::Z, ViewportKey::Undo);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn redo(world: &mut ApplicationWorld) {
    world.command_key(ViewportPhysicalKey::Y, ViewportKey::Redo);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn active_sketch(world: &mut ApplicationWorld) -> oblikovati_model::sketch::Sketch2D {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch")
        .geometry()
        .clone()
}

pub(super) fn click_edge(world: &mut ApplicationWorld, side: EdgeSide) {
    click_edge_at(world, side, 0.5);
}

pub(super) fn click_edge_at(world: &mut ApplicationWorld, side: EdgeSide, fraction: f64) {
    let sketch = active_sketch(world);
    let mut best: Option<(f64, [f64; 2])> = None;
    for line in sketch.lines() {
        let a = sketch.point(line.endpoints[0]).expect("p0").position;
        let b = sketch.point(line.endpoints[1]).expect("p1").position;
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let pt = [
            a[0] + (b[0] - a[0]) * fraction,
            a[1] + (b[1] - a[1]) * fraction,
        ];
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        let (matches, score) = match side {
            EdgeSide::Top => (dy < 1e-4 && dx > 1e-4, mid[1]),
            EdgeSide::Bottom => (dy < 1e-4 && dx > 1e-4, -mid[1]),
            EdgeSide::Left => (dx < 1e-4 && dy > 1e-4, -mid[0]),
            EdgeSide::Right => (dx < 1e-4 && dy > 1e-4, mid[0]),
        };
        if matches && best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, pt));
        }
    }
    let (_, pos) = best.unwrap_or_else(|| panic!("expected {side:?} edge in active sketch"));
    let pixel = world.sketch_pixel_of(pos);
    hover(world, pixel);
    left_click(world, pixel);
}

pub(super) fn click_corner(world: &mut ApplicationWorld, corner: CornerPos) {
    let sketch = active_sketch(world);
    let mut best: Option<(f64, [f64; 2])> = None;
    for point in sketch.points() {
        let incident = sketch
            .lines()
            .iter()
            .filter(|l| {
                l.endpoints
                    .iter()
                    .any(|&ep| sketch.points_coincident(ep, point.id).unwrap_or(false))
            })
            .count();
        if incident < 2 {
            continue;
        }
        let [x, y] = point.position;
        let score = match corner {
            CornerPos::UpperLeft => -x + y,
            CornerPos::UpperRight => x + y,
            CornerPos::LowerLeft => -x - y,
            CornerPos::LowerRight => x - y,
        };
        if best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, point.position));
        }
    }
    let (_, pos) = best.unwrap_or_else(|| panic!("expected {corner:?} corner in active sketch"));
    let pixel = world.sketch_pixel_of(pos);
    hover(world, pixel);
    left_click(world, pixel);
}

pub(super) fn diagonals(world: &mut ApplicationWorld) -> Vec<([f64; 2], [f64; 2], f64)> {
    let sketch = active_sketch(world);
    let mut result = Vec::new();
    for line in sketch.lines() {
        let a = sketch.point(line.endpoints[0]).expect("p0").position;
        let b = sketch.point(line.endpoints[1]).expect("p1").position;
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        if dx > 1e-4 && dy > 1e-4 {
            result.push((a, b, dx.hypot(dy)));
        }
    }
    result
}

pub(super) fn annotations(world: &mut ApplicationWorld) -> Vec<crate::HeadDimensionAnnotation> {
    world.pump(Vec::new());
    world
        .app()
        .owner
        .sketch_dimension_annotations()
        .expect("dimension annotations")
        .labels
}

pub(super) fn param_expression(world: &mut ApplicationWorld, name: &str) -> String {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let snap = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .snapshot();
    let id = snap
        .parameters
        .find(name)
        .unwrap_or_else(|| panic!("expected parameter {name:?}"));
    snap.parameters.get(id).expect("parameter").source.clone()
}

pub(super) fn open_param_editor(world: &mut ApplicationWorld, param_name: &str) {
    let ann = annotations(world)
        .into_iter()
        .find(|label| label.edit.as_ref().is_some_and(|e| e.name == param_name))
        .unwrap_or_else(|| panic!("expected annotation for {param_name:?}"));
    let pixel = world.sketch_pixel_of(ann.position);
    hover(world, pixel);
    world.double_click(pixel);
    for _ in 0..8 {
        world.pump(Vec::new());
        if diagnostics::window_geometry("Edit Dimension").is_some() {
            world.opened_value = Some(ann.text);
            return;
        }
    }
    panic!("expected Edit Dimension to open for {param_name:?}");
}
