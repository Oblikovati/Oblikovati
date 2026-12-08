// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland desktop BDD helpers for Part Rectangular Pattern scenarios (01..08, #3918).
use super::super::super::*;
use oblikovati_gui::GuiRectangularPatternPreview;
use oblikovati_viewport::{ViewportCamera, ViewportNavigation, ViewportPhysicalKey};

pub(super) const PATTERN_WINDOW: &str = "Rectangular Pattern##part";
pub(super) const FAILED_MODAL: &str = "Edit rectangular pattern failed";

pub(super) fn open_fixture_copy(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world
        .scratch_folder()
        .join(source.file_name().expect("expected fixture filename"));
    std::fs::copy(&source, &copy).unwrap_or_else(|e| {
        panic!(
            "copy fixture {} -> {}: {e}",
            source.display(),
            copy.display()
        )
    });
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn frame_top_clear_of_panel(world: &mut ApplicationWorld) {
    let camera = ViewportCamera {
        eye: [-2.0, -1.25, 300.0],
        target: [-2.0, -1.25, 2.0],
        up: [0.0, 1.0, 0.0],
        scale: 12.0,
        near: 1.0,
        far: 600.0,
        perspective: false,
    };
    world.app().window.set_view_camera(camera).unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([220, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn open_rectangular_pattern_ribbon(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "Rectangular") {
        let center = world.run("Rectangular").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    } else {
        let pattern = world.run("Pattern").center();
        world.click(super::super::super::diagnostics::pointer_pixels(pattern));
        world.pump(Vec::new());
        let center = world.run("Rectangular").center();
        world.click(super::super::super::diagnostics::pointer_pixels(center));
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_some(),
        "expected Rectangular Pattern panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_pattern_control(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(PATTERN_WINDOW, &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_browser_row(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window("Model", &squeezed).center();
    world.click(super::super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn ensure_origin_expanded(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text("Model"));
    if text.contains("YAxis") && text.contains("CenterPoint") {
        return;
    }
    let origin = world.run_in_window("Model", "Origin").clone();
    world.click(super::super::super::diagnostics::pointer_pixels([
        origin.minimum[0] - 10.0,
        origin.center()[1],
    ]));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let after = super::super::super::world::squeezed(&world.window_text("Model"));
    if !after.contains("YAxis") {
        world.click(super::super::super::diagnostics::pointer_pixels(
            origin.center(),
        ));
        world.pump(Vec::new());
        world.key(ViewportPhysicalKey::RightArrow, false);
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

pub(super) fn select_origin_row(world: &mut ApplicationWorld, row_label: &str) {
    ensure_origin_expanded(world);
    click_browser_row(world, row_label);
}

pub(super) fn enter_labeled_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let row = world.run_in_window(PATTERN_WINDOW, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(PATTERN_WINDOW)
        .expect("expected Rectangular Pattern window geometry");
    let field = super::super::super::diagnostics::pointer_pixels([
        (row.maximum[0] + origin[0] + size[0] - 24.0) * 0.5,
        row.center()[1],
    ]);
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

pub(super) fn enter_irregular_distance(world: &mut ApplicationWorld, value: &str) {
    let member = world.run_in_window(PATTERN_WINDOW, "1Member").clone();
    let remove = world.run_in_window(PATTERN_WINDOW, "Remove").clone();
    let field = super::super::super::diagnostics::pointer_pixels([
        (member.maximum[0] + remove.minimum[0]) * 0.5,
        member.center()[1],
    ]);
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

pub(super) fn choose_combo_option(
    world: &mut ApplicationWorld,
    field_label: &str,
    option_label: &str,
) {
    let squeezed = super::super::super::world::squeezed(field_label);
    let row = world.run_in_window(PATTERN_WINDOW, &squeezed).clone();
    let (origin, size) = super::super::super::diagnostics::window_geometry(PATTERN_WINDOW)
        .expect("expected Rectangular Pattern window geometry");
    let combo = super::super::super::diagnostics::pointer_pixels([
        (row.maximum[0] + origin[0] + size[0] - 24.0) * 0.5,
        row.center()[1],
    ]);
    world.click(combo);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let opt_squeezed = super::super::super::world::squeezed(option_label);
    let opt = world
        .frame
        .runs
        .iter()
        .rfind(|r| super::super::super::world::squeezed(&r.text) == opt_squeezed)
        .unwrap_or_else(|| panic!("expected combo option {option_label} in {}", world.text()))
        .center();
    world.click(super::super::super::diagnostics::pointer_pixels(opt));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|e| panic!("project model point {point:?}: {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn double_click_pattern1(world: &mut ApplicationWorld) {
    let run = world.run_in_window("Model", "RectangularPattern1").center();
    let pixel = super::super::super::diagnostics::pointer_pixels(run);
    world.double_click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    if super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none() {
        let row = world.run_in_window("Model", "RectangularPattern1").center();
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
                    "expected EditFeature popup item for RectangularPattern1, saw {}",
                    world.text()
                )
            })
            .center();
        world.click(super::super::super::diagnostics::pointer_pixels(edit));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(
        super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_some(),
        "expected Rectangular Pattern panel to reopen for Rectangular Pattern1"
    );
}

pub(super) fn click_modal_button(world: &mut ApplicationWorld, button: &str) {
    let squeezed = super::super::super::world::squeezed(button);
    let (origin, size) = super::super::super::diagnostics::window_geometry(FAILED_MODAL)
        .expect("expected failure modal geometry");
    let run = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            let c = r.center();
            c[0] >= origin[0]
                && c[0] <= origin[0] + size[0]
                && c[1] >= origin[1]
                && c[1] <= origin[1] + size[1]
                && super::super::super::world::squeezed(&r.text) == squeezed
        })
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .cloned()
        .unwrap_or_else(|| world.run_in_window(FAILED_MODAL, button).clone());
    world.click(super::super::super::diagnostics::pointer_pixels(
        run.center(),
    ));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn collapse_section_if_open(world: &mut ApplicationWorld, header: &str) {
    let squeezed = super::super::super::world::squeezed(header);
    let Some((origin, size)) = super::super::super::diagnostics::window_geometry(PATTERN_WINDOW)
    else {
        return;
    };
    if let Some(run) = world
        .frame
        .runs
        .iter()
        .find(|r| {
            let c = r.center();
            c[0] >= origin[0]
                && c[0] <= origin[0] + size[0]
                && c[1] >= origin[1]
                && c[1] <= origin[1] + size[1]
                && super::super::super::world::squeezed(&r.text) == squeezed
        })
        .cloned()
    {
        world.click(super::super::super::diagnostics::pointer_pixels(
            run.center(),
        ));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

pub(super) fn preview_occurrence_count(world: &mut ApplicationWorld) -> Option<usize> {
    match world.state().rectangular_pattern_preview?.result {
        GuiRectangularPatternPreview::Ready {
            occurrence_count, ..
        } => Some(occurrence_count),
        _ => None,
    }
}

pub(super) fn create_base_emboss_pattern(world: &mut ApplicationWorld) {
    open_rectangular_pattern_ribbon(world);
    click_browser_row(world, "Emboss1");
    select_origin_row(world, "Y Axis");
    click_pattern_control(world, "Flip");
    enter_labeled_field(world, "Distance A", "5 mm");
    assert_eq!(preview_occurrence_count(world), Some(1));
    click_pattern_control(world, "OK");
    assert!(
        super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none(),
        "expected Rectangular Pattern panel closed after create"
    );
}
