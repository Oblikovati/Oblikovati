// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, geometry, and native UI helpers for `features/sketch/fillet`.
use super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::work_sketch::HeadSketchWork;
use cucumber::given;
use oblikovati_gui::GuiSketchFilletStatus;
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchArc2D};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportPhysicalKey,
};

pub(super) const FILLET_WIN: &str = "2D Fillet";

#[derive(Clone, Copy, Debug)]
pub(super) enum EdgeSide {
    Top,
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
    regex = r"^a (?:writable )?copy of `fixtures/cad/sketch-fillet/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
pub(super) fn open_fillet_fixture(world: &mut ApplicationWorld, fixture: String) {
    let name = format!("{fixture}.opd");
    let source = scenario_root()
        .join("fixtures/cad/sketch-fillet")
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|e| panic!("fixture {source:?}: expected readable Part: {e}"));
    world.open_fixture(&path);
    enter_sketch_1(world);
}

pub(super) fn enter_sketch_1(world: &mut ApplicationWorld) {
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

pub(super) fn open_fillet(world: &mut ApplicationWorld) {
    let center = world.run("Fillet").center();
    left_click(world, diagnostics::pointer_pixels(center));
    for _ in 0..8 {
        world.pump(Vec::new());
        if diagnostics::window_geometry(FILLET_WIN).is_some() {
            return;
        }
    }
    panic!("expected 2D Fillet dialog to open");
}

pub(super) fn fillet_status(world: &mut ApplicationWorld) -> GuiSketchFilletStatus {
    world
        .state()
        .sketch_fillet
        .expect("expected 2D Fillet dialog to be open")
}

pub(super) fn click_fillet_button(world: &mut ApplicationWorld, label: &str) {
    let key = label.replace(' ', "");
    let center = world.run_in_window(FILLET_WIN, &key).center();
    left_click(world, diagnostics::pointer_pixels(center));
}

pub(super) fn replace_fillet_radius(world: &mut ApplicationWorld, value: &str) {
    let run = world.run_in_window(FILLET_WIN, "Radius").clone();
    let click_at = diagnostics::pointer_pixels([run.maximum[0] + 28.0, run.center()[1]]);
    left_click(world, click_at);
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    type_fillet_keys(world, value);
}

pub(super) fn type_fillet_keys(world: &mut ApplicationWorld, value: &str) {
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

pub(super) fn active_sketch(world: &mut ApplicationWorld) -> Sketch2D {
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

pub(super) fn arcs(world: &mut ApplicationWorld) -> Vec<SketchArc2D> {
    active_sketch(world).arcs().to_vec()
}

pub(super) fn arc_radius_mm(sketch: &Sketch2D, arc: &SketchArc2D) -> f64 {
    let c = sketch.point(arc.center).expect("center").position;
    let s = sketch.point(arc.start).expect("start").position;
    (s[0] - c[0]).hypot(s[1] - c[1]) * 10.0
}

pub(super) fn equal_radius_count(world: &mut ApplicationWorld) -> usize {
    active_sketch(world)
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::EqualRadius { .. }))
        .count()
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

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let pixel = world.sketch_pixel_of(pt);
    hover(world, pixel);
    left_click(world, pixel);
}

pub(super) fn click_edge(world: &mut ApplicationWorld, side: EdgeSide) {
    let sketch = active_sketch(world);
    let mut best: Option<(f64, [f64; 2])> = None;
    for line in sketch.lines() {
        let a = sketch.point(line.endpoints[0]).expect("p0").position;
        let b = sketch.point(line.endpoints[1]).expect("p1").position;
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        let (matches, score) = match side {
            EdgeSide::Top => (dy < 1e-4 && dx > 1e-4, mid[1]),
            EdgeSide::Left => (dx < 1e-4 && dy > 1e-4, -mid[0]),
            EdgeSide::Right => (dx < 1e-4 && dy > 1e-4, mid[0]),
        };
        if matches && best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, mid));
        }
    }
    let (_, pos) = best.unwrap_or_else(|| panic!("expected {side:?} edge in active sketch"));
    click_sketch_point(world, pos);
}

pub(super) fn corner_position(world: &mut ApplicationWorld, corner: CornerPos) -> [f64; 2] {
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
    best.unwrap_or_else(|| panic!("expected {corner:?} corner in active sketch"))
        .1
}

pub(super) fn click_corner(world: &mut ApplicationWorld, corner: CornerPos) {
    let pos = corner_position(world, corner);
    click_sketch_point(world, pos);
}

pub(super) fn arc_point_at(sketch: &Sketch2D, arc: &SketchArc2D, fraction: f64) -> [f64; 2] {
    let c = sketch.point(arc.center).expect("center").position;
    let s = sketch.point(arc.start).expect("start").position;
    let e = sketch.point(arc.end).expect("end").position;
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let span = if arc.counter_clockwise {
        (a1 - a0).rem_euclid(std::f64::consts::TAU)
    } else {
        (a0 - a1).rem_euclid(std::f64::consts::TAU)
    };
    let ang = if arc.counter_clockwise {
        a0 + fraction * span
    } else {
        a0 - fraction * span
    };
    [c[0] + r * ang.cos(), c[1] + r * ang.sin()]
}

pub(super) fn zoom_to_newest_arc(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let arc = sketch.arcs().last().expect("expected fillet arc");
    let c = sketch.point(arc.center).expect("center").position;
    let s = sketch.point(arc.start).expect("start").position;
    let c_px = world.sketch_pixel_of(c);
    let s_px = world.sketch_pixel_of(s);
    let radius_px = f64::from(s_px[0] - c_px[0]).hypot(f64::from(s_px[1] - c_px[1]));
    if radius_px > 0.1 && radius_px < 60.0 {
        let factor = (radius_px / 100.0).max(0.05);
        let _ = world.app().window.native.view.navigate(
            oblikovati_viewport::ViewportNavigation::Zoom {
                factor,
                anchor: Some(c_px),
            },
        );
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

pub(super) fn measure_newest_arc(world: &mut ApplicationWorld) {
    zoom_to_newest_arc(world);
    let sketch = active_sketch(world);
    let arc = sketch.arcs().last().expect("expected fillet arc");
    let pt = arc_point_at(&sketch, arc, 0.25);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    click_sketch_point(world, pt);
    world.pump(Vec::new());
}

pub(super) fn open_radius_leader_by_index(world: &mut ApplicationWorld, index: usize) {
    let labels = annotations(world);
    let ann = labels
        .get(index)
        .unwrap_or_else(|| panic!("expected radius annotation at index {index}, got {labels:?}"));
    let pixel = world.sketch_pixel_of(ann.position);
    hover(world, pixel);
    world.double_click(pixel);
    for _ in 0..8 {
        world.pump(Vec::new());
        if diagnostics::window_geometry("Edit Dimension").is_some() {
            world.opened_value = Some(ann.text.clone());
            return;
        }
    }
    panic!("expected Edit Dimension to open for annotation {index}");
}
