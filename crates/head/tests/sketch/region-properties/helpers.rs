// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for 2D Sketch `region-properties` native BDD scenarios.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use crate::{HeadWindow, work_sketch::HeadSketchWork};
use oblikovati_gui::{
    GuiInspectAction, GuiRegionDualUnits, GuiSketchConstraint, GuiSketchProjectGeometryAction,
};
use oblikovati_model::sketch::Sketch2D;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) fn synthetic_click(world: &mut ApplicationWorld, at: [i32; 2]) {
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: at,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: at,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: at,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, at: [i32; 2]) {
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: at,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: at,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position: at,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
}

pub(super) fn click_popup_label(world: &mut ApplicationWorld, label: &str) {
    let at = diagnostics::pointer_pixels(world.run(label).center());
    synthetic_click(world, at);
    world.pump(Vec::new());
}

pub(super) fn click_region_window_label(world: &mut ApplicationWorld, label: &str) {
    let at = diagnostics::pointer_pixels(world.run_in_window("Region Properties", label).center());
    synthetic_click(world, at);
    world.pump(Vec::new());
}

pub(super) fn open_region_properties_from_menu(world: &mut ApplicationWorld) {
    let bounds = world.viewport_bounds();
    let empty = [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + 40) as i32,
    ];
    synthetic_right_click(world, empty);
    click_popup_label(world, "Region Properties");
    assert!(
        diagnostics::window_geometry("Region Properties").is_some(),
        "expected Region Properties panel to open"
    );
}

pub(super) fn open_writable_sketch1(world: &mut ApplicationWorld, relative: &str) {
    let src = scenario_root().join(relative);
    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("fixture.opd");
    let dst = world.scratch_folder().join(file_name);
    std::fs::copy(&src, &dst).expect("copy region-properties fixture");
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&dst, true)
        .expect("open writable fixture");
    let sketch = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(doc)
            .expect("session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .expect("Sketch1")
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch)
        .expect("begin Sketch1 edit");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world
        .app()
        .owner
        .active_sketch_edit()
        .map(|e| e.document)
        .or_else(|| world.app().owner.documents().workspace().active_document())
        .expect("active document")
}

pub(super) fn send_project_action(
    world: &mut ApplicationWorld,
    action: GuiSketchProjectGeometryAction,
) {
    world
        .app()
        .owner
        .sketch_project_geometry_from_gui(action)
        .expect("sketch project geometry action");
    world.pump(Vec::new());
}

pub(super) fn send_inspect_action(world: &mut ApplicationWorld, action: GuiInspectAction) {
    world
        .app()
        .owner
        .inspect_from_gui(action)
        .expect("inspect action");
    world.pump(Vec::new());
}

pub(super) fn choose_dual_units(world: &mut ApplicationWorld, units: GuiRegionDualUnits) {
    send_inspect_action(world, GuiInspectAction::SetRegionDualUnits(units));
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel open");
    assert_eq!(panel.dual_units, units);
}

pub(super) fn rectangle_bounds(geometry: &Sketch2D) -> ([f64; 2], [f64; 2]) {
    let mut min = [f64::INFINITY, f64::INFINITY];
    let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    for line in geometry.lines() {
        for pt in line.endpoints {
            let p = geometry.point(pt).expect("endpoint").position;
            min[0] = min[0].min(p[0]);
            min[1] = min[1].min(p[1]);
            max[0] = max[0].max(p[0]);
            max[1] = max[1].max(p[1]);
        }
    }
    (min, max)
}

pub(super) fn rectangle_interior_point(geometry: &Sketch2D) -> [f64; 2] {
    let (min, max) = rectangle_bounds(geometry);
    [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5]
}

pub(super) fn two_rectangle_interiors(geometry: &Sketch2D) -> ([f64; 2], [f64; 2]) {
    // Lower rectangle has negative Y center (~ -1.287 cm), upper has positive Y center (~ +2.161 cm).
    let mut lower = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut upper = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for line in geometry.lines() {
        let a = geometry.point(line.endpoints[0]).expect("a").position;
        let b = geometry.point(line.endpoints[1]).expect("b").position;
        let bucket = if (a[1] + b[1]) * 0.5 < 0.0 {
            &mut lower
        } else {
            &mut upper
        };
        for p in [a, b] {
            bucket.0[0] = bucket.0[0].min(p[0]);
            bucket.0[1] = bucket.0[1].min(p[1]);
            bucket.1[0] = bucket.1[0].max(p[0]);
            bucket.1[1] = bucket.1[1].max(p[1]);
        }
    }
    let mid = |b: ([f64; 2], [f64; 2])| [(b.0[0] + b.1[0]) * 0.5, (b.0[1] + b.1[1]) * 0.5];
    (mid(lower), mid(upper))
}

pub(super) fn upper_right_gap_points(geometry: &Sketch2D) -> [[f64; 2]; 2] {
    let (_, max) = rectangle_bounds(geometry);
    let mut candidates: Vec<[f64; 2]> = geometry
        .points()
        .iter()
        .map(|p| p.position)
        .filter(|p| (p[0] - max[0]).abs() < 0.05 && (p[1] - max[1]).abs() < 0.05)
        .collect();
    candidates.sort_by(|a, b| a[1].total_cmp(&b[1]));
    assert!(
        candidates.len() >= 2,
        "expected two separated upper-right gap endpoints, got {candidates:?}"
    );
    [candidates[0], *candidates.last().expect("second endpoint")]
}

pub(super) fn apply_coincident_on_upper_right_gap(world: &mut ApplicationWorld) {
    let [pt_a, pt_b] = upper_right_gap_points(&world.edited_geometry());
    for _ in 0..45 {
        let px_a = world.sketch_pixel_of(pt_a);
        let px_b = world.sketch_pixel_of(pt_b);
        let sep = ((px_a[0] - px_b[0]) as f64).hypot((px_a[1] - px_b[1]) as f64);
        if sep >= 14.0 {
            break;
        }
        let mid = [(px_a[0] + px_b[0]) / 2, (px_a[1] + px_b[1]) / 2];
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            notches: 1,
            position: mid,
        })]);
    }
    world
        .app()
        .owner
        .constrain_sketch_from_gui(GuiSketchConstraint::Coincident)
        .expect("start Coincident");
    world.pump(Vec::new());
    let px_a = world.sketch_pixel_of(pt_a);
    let px_b = world.sketch_pixel_of(pt_b);
    synthetic_click(world, px_a);
    synthetic_click(world, px_b);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    // Zoom back out so the full rectangle fits inside the viewport.
    let bounds = world.viewport_bounds();
    let center = [
        (bounds[0] + bounds[2] / 2) as i32,
        (bounds[1] + bounds[3] / 2) as i32,
    ];
    let interior = rectangle_interior_point(&world.edited_geometry());
    for _ in 0..50 {
        let px = world.sketch_pixel_of(interior);
        let inside = px[0] > bounds[0] as i32 + 20
            && px[0] < (bounds[0] + bounds[2]) as i32 - 20
            && px[1] > bounds[1] as i32 + 20
            && px[1] < (bounds[1] + bounds[3]) as i32 - 20;
        if inside {
            break;
        }
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            notches: -1,
            position: center,
        })]);
    }
}

pub(super) fn move_region_dialog_aside(world: &mut ApplicationWorld) {
    let (pos, _) = diagnostics::window_geometry("Region Properties")
        .expect("Region Properties window geometry");
    let start = diagnostics::pointer_pixels([pos[0] + 60.0, pos[1] + 10.0]);
    let end = [start[0] + 120, (start[1] - 80).max(20)];
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: start,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: start,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: end,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: end,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, model: [f64; 3]) {
    let pixel = world
        .app()
        .window
        .model_pixel(model)
        .expect("project model point to pixel");
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

pub(super) fn region_highlight_count(world: &mut ApplicationWorld) -> usize {
    world.app().owner.region_highlight_triangles().len()
}
