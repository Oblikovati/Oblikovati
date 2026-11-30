// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Pattern Circular Pattern scenarios (01..09, #3918).
use super::super::super::*;
use oblikovati_gui::{
    GuiCircularPatternOriginAxis, GuiCircularPatternPreview, GuiCircularPatternSpacing,
};
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

pub(super) const CP_WINDOW: &str = "Circular Pattern";
pub(super) const FAILURE_WINDOW: &str = "Edit circular pattern failed";

pub(super) fn open_circular_ribbon(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Circular") {
        let center = world.run("Circular").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        let pattern = world.run("Pattern").center();
        world.click(super::super::super::diagnostics::pointer_pixels(pattern));
        world.pump(Vec::new());
        let center = world.run("Circular").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(CP_WINDOW).is_some(),
        "expected Circular Pattern panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_cp_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(CP_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_browser_item(world: &mut ApplicationWorld, name: &str) {
    let squeezed = super::super::super::world::squeezed(name);
    let center = world.run_in_window("Model", &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn expand_origin_branch(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if text.contains("YAxis") && text.contains("CenterPoint") {
        return;
    }
    let center = world.run_in_window("Model", "Origin").center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains("YAxis") {
        let center = world.run_in_window("Model", "Origin").center();
        world.double_click(super::super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

pub(super) fn select_origin_row(world: &mut ApplicationWorld, row_label: &str) {
    expand_origin_branch(world);
    click_browser_item(world, row_label);
}

pub(super) fn reopen_circular_pattern1(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "CircularPattern1").center();
    world.double_click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    if super::super::super::diagnostics::window_geometry(CP_WINDOW).is_none() {
        let row = world.run_in_window("Model", "CircularPattern1").center();
        world.right_click(super::super::super::diagnostics::pointer_pixels(row));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let edit = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| world.frame.is_popup_row(run) && run.text == "EditFeature")
            .unwrap_or_else(|| {
                panic!(
                    "expected EditFeature for CircularPattern1, saw {}",
                    world.text()
                )
            })
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(edit));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        super::super::super::diagnostics::window_geometry(CP_WINDOW).is_some(),
        "expected Circular Pattern panel to reopen, saw {}",
        world.text()
    );
}

pub(super) fn accept_cp_and_wait(world: &mut ApplicationWorld) {
    click_cp_control(world, "OK");
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(CP_WINDOW).is_none(),
        "expected Circular Pattern panel to close after OK, preview={:?}",
        world.state().circular_pattern_preview
    );
}

pub(super) fn replace_field_below_label(
    world: &mut ApplicationWorld,
    label: &str,
    value: &str,
    press_enter: bool,
) {
    let squeezed = super::super::super::world::squeezed(label);
    let lbl = world.run_in_window(CP_WINDOW, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(CP_WINDOW).unwrap();
    let field = super::super::super::diagnostics::pointer_pixels([
        origin[0] + size[0] * 0.68,
        lbl.center()[1],
    ]);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    if press_enter {
        world.key(ViewportPhysicalKey::Enter, false);
    } else {
        world.key(ViewportPhysicalKey::Tab, false);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_irregular_angle(world: &mut ApplicationWorld, value: &str) {
    let angle_run = world.run_in_window(CP_WINDOW, "90deg").clone();
    let field = super::super::super::diagnostics::pointer_pixels(angle_run.center());
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([340, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|e| panic!("model_pixel({point:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_cp_ready(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .circular_pattern_preview
        .expect("expected circular pattern preview state");
    assert_eq!(
        preview.result,
        GuiCircularPatternPreview::Ready,
        "expected Ready circular pattern preview, got {preview:?}"
    );
}

pub(super) fn create_four_occurrence_pattern(world: &mut ApplicationWorld) {
    open_circular_ribbon(world);
    click_browser_item(world, "Emboss1");
    select_origin_row(world, "Y Axis");
    replace_field_below_label(world, "Count", "4", false);
    assert_cp_ready(world);
    let preview = world.state().circular_pattern_preview.unwrap();
    assert_eq!(preview.request.count, 4);
    assert_eq!(preview.request.spacing, GuiCircularPatternSpacing::Sweep);
    assert_eq!(
        preview.request.axis_ref,
        Some(oblikovati_gui::GuiCircularPatternAxisRef::Origin(
            GuiCircularPatternOriginAxis::Y
        ))
    );
    accept_cp_and_wait(world);
}
