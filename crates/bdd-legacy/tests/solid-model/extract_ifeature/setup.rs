// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Author Extract iFeature scenarios (#3918).
use super::super::super::*;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};

pub(super) const EXTRACT_WINDOW: &str = "Extract iFeature";
pub(super) const SAVE_AS_WINDOW: &str = "Save As";
pub(super) const PUNCH_WARNING_WINDOW: &str = "Punch Placement Sketch";

pub(super) fn open_via_command_search(world: &mut ApplicationWorld) {
    let modifiers = ViewportModifiers {
        control: true,
        shift: true,
        ..Default::default()
    };
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::P,
            layout_key: ViewportPhysicalKey::P,
            pressed: true,
            modifiers,
            command: None,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::P,
        layout_key: ViewportPhysicalKey::P,
        pressed: false,
        modifiers: ViewportModifiers::default(),
        command: None,
    })]);
    world.pump(Vec::new());
    world.type_text("Extract iFeature");
    world.pump(Vec::new());
    let row = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| world.frame.is_popup_row(run) && run.text.contains("ExtractiFeature"))
        .unwrap_or_else(|| {
            panic!(
                "expected Extract iFeature in command search popup, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(EXTRACT_WINDOW).is_some(),
        "expected Extract iFeature dialog to open, saw {}",
        world.text()
    );
}

pub(super) fn select_browser_feature(world: &mut ApplicationWorld, name: &str) {
    let squeezed = super::super::super::world::squeezed(name);
    let center = world.run_in_window("Model", &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_extract_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(EXTRACT_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_extract_contains(world: &mut ApplicationWorld, needle: &str) {
    let squeezed = super::super::super::world::squeezed(needle);
    let (pos, size) = super::super::super::diagnostics::window_geometry(EXTRACT_WINDOW)
        .unwrap_or_else(|| panic!("expected {EXTRACT_WINDOW} window"));
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            x >= pos[0]
                && x <= pos[0] + size[0]
                && y >= pos[1]
                && y <= pos[1] + size[1]
                && run.text.contains(&squeezed)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected control containing {needle:?} in {EXTRACT_WINDOW}, saw {}",
                world.window_text(EXTRACT_WINDOW)
            )
        })
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expose_d0_size_parameter(world: &mut ApplicationWorld) {
    click_extract_contains(world, "d0(8mm)");
    click_extract_control(world, ">>");
}
