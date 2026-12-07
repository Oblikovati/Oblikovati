// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for live Wayland BDD scenarios in `profile-selection.feature`.
use super::super::super::*;
use crate::HeadWindow;
use crate::owner::owner_extrusion::owner_extrusion_profile_hover::PROFILE_HOVER_PREHIGHLIGHT;
use oblikovati_viewport::{
    ViewportButton, ViewportCamera, ViewportEvent, ViewportInput, ViewportModifiers,
};
use std::cell::Cell;

thread_local! {
    static LAST_PERIMETER_MM: Cell<[f64; 2]> = const { Cell::new([0., 0.]) };
    static FIRST_HOVER_REGION: Cell<Option<i32>> = const { Cell::new(None) };
    static EXPECTED_LOOP_REGIONS: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn set_last_perimeter(coords: [f64; 2]) {
    LAST_PERIMETER_MM.with(|cell| cell.set(coords));
}

pub(super) fn last_perimeter() -> [f64; 2] {
    LAST_PERIMETER_MM.with(Cell::get)
}

pub(super) fn set_first_hover_region(region: Option<i32>) {
    FIRST_HOVER_REGION.with(|cell| cell.set(region));
}

pub(super) fn first_hover_region() -> Option<i32> {
    FIRST_HOVER_REGION.with(Cell::get)
}

pub(super) fn set_expected_loop_regions(count: usize) {
    EXPECTED_LOOP_REGIONS.with(|cell| cell.set(count));
}

pub(super) fn expected_loop_regions() -> usize {
    EXPECTED_LOOP_REGIONS.with(Cell::get)
}

pub(super) fn frame_intersecting_sketch(world: &mut ApplicationWorld) {
    // Center the sketch in the open viewport between the Extrude panel (left) and ViewCube (right).
    let camera = ViewportCamera {
        eye: [0.6, 0.5, 18.],
        target: [0.6, 0.5, 0.],
        scale: 5.5,
        ..Default::default()
    };
    world.app().window.set_view_camera(camera).unwrap();
    world.pump(Vec::new());
}

pub(super) fn mm_to_pixel(world: &mut ApplicationWorld, x_mm: f64, y_mm: f64) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel([x_mm / 10., y_mm / 10., 0.])
        .unwrap()
}

pub(super) fn hover_mm(world: &mut ApplicationWorld, x_mm: f64, y_mm: f64) {
    let position = mm_to_pixel(world, x_mm, y_mm);
    // First motion releases any previous panel hover; second motion updates viewport hover state.
    for _ in 0..2 {
        world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: ViewportModifiers::default(),
        })]);
    }
}

pub(super) fn click_mm(world: &mut ApplicationWorld, x_mm: f64, y_mm: f64) {
    let position = mm_to_pixel(world, x_mm, y_mm);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn click_mm_with_modifier(
    world: &mut ApplicationWorld,
    x_mm: f64,
    y_mm: f64,
    modifier: &str,
) {
    let position = mm_to_pixel(world, x_mm, y_mm);
    let modifiers = match modifier {
        "Ctrl" => ViewportModifiers {
            control: true,
            ..Default::default()
        },
        "Shift" => ViewportModifiers {
            shift: true,
            ..Default::default()
        },
        other => panic!("unexpected modifier {other:?}"),
    };
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn click_extrude_clear(world: &mut ApplicationWorld) {
    let position = diagnostics::pointer_pixels(world.run_in_window("Extrude", "Clear").center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn open_extrude_awaiting_profiles(world: &mut ApplicationWorld) {
    frame_intersecting_sketch(world);
    let extrude_pos = diagnostics::pointer_pixels(world.run("Extrude").center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: extrude_pos,
        modifiers: ViewportModifiers::default(),
    })]);
    world.click(extrude_pos);
    world.pump(Vec::new());
    if world.state().extrude_draft_preview.is_some() {
        click_extrude_clear(world);
    }
    world.run_in_window("Extrude", "SelectProfile");
    assert!(!world.run_is_enabled("OK"));
    assert!(world.state().extrude_draft_preview.is_none());
}

pub(super) fn hover_triangles(
    world: &mut ApplicationWorld,
) -> Vec<oblikovati_viewport::ViewportTriangle> {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| tri.color == PROFILE_HOVER_PREHIGHLIGHT)
        .copied()
        .collect()
}

pub(super) fn solid_preview_triangles(
    world: &mut ApplicationWorld,
) -> Vec<oblikovati_viewport::ViewportTriangle> {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| tri.color == crate::part_scene::NEW_SOLID_PREVIEW)
        .copied()
        .collect()
}

pub(super) fn assert_sketch_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("part browser");
    assert_eq!(browser.sketches.len(), 1);
    assert!(browser.sketches[0].visible);
}

pub(super) fn parse_target_mm(raw: &str) -> [f64; 2] {
    let inner = raw.trim().trim_start_matches('(').trim_end_matches(')');
    let mut parts = inner.split(',');
    let x: f64 = parts
        .next()
        .expect("target x")
        .trim()
        .parse()
        .expect("float x");
    let y: f64 = parts
        .next()
        .expect("target y")
        .trim()
        .parse()
        .expect("float y");
    [x, y]
}
