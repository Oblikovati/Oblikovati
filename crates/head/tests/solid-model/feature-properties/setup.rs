// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `solid-model/feature-properties` BDD scenarios.
use super::super::super::*;
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

pub(super) fn open_fixture_copy(world: &mut ApplicationWorld, relative: &str) {
    let source = scenario_root().join(relative);
    let name = source.file_name().unwrap();
    let copy = world.scratch_folder().join(name);
    std::fs::copy(&source, &copy).unwrap();
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
}

pub(super) fn panel_window_for(command: &str) -> &'static str {
    match command {
        "Extrude" | "Extrusion1" => "Extrude",
        "Revolve" | "Revolution" | "Revolution1" => "Revolution",
        "Sweep" => "Sweep",
        "Coil" => "Coil",
        "Unwrap" => "Unwrap",
        "Hole" => "Hole",
        "Slot" => "Slot",
        "Fillet" => "Fillet",
        "Chamfer" => "Chamfer",
        "Thread" => "Thread",
        "Combine" => "Combine",
        "Thicken/Offset" => "Thicken/Offset",
        "Delete Face" => "Delete Face",
        "Mark" => "Mark",
        "Finish" => "Finish",
        "Circular Pattern" => "Circular Pattern",
        "Rectangular Pattern" => "Rectangular Pattern",
        "Decal" => "Decal",
        "Shell" => "Shell",
        "Split" => "Split",
        "Sketch Driven Pattern" => "Sketch Driven Pattern",
        other => panic!("unsupported command panel mapping: {other}"),
    }
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = world.run_in_window(window, label).center();
    world.click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_advanced_settings_menu(world: &mut ApplicationWorld, window: &str) {
    let ([left, top], [width, _]) = diagnostics::window_geometry(window)
        .unwrap_or_else(|| panic!("expected open window {window:?}"));
    let y = world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [rx, ry] = run.center();
            rx >= left && rx <= left + width && ry > top + 20. && ry < top + 64.
        })
        .map_or(top + 42., |run| run.center()[1]);
    let gear = diagnostics::pointer_pixels([left + width - 22., y]);
    world.hover(gear);
    world.click(gear);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_popup_row(world: &mut ApplicationWorld, label: &str) {
    let row = world
        .frame
        .runs
        .iter()
        .find(|row| row.text == label && world.frame.is_popup_row(row))
        .unwrap_or_else(|| panic!("expected popup row {label:?}, saw {}", world.text()))
        .center();
    world.click(diagnostics::pointer_pixels(row));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn popup_row<'a>(
    world: &'a ApplicationWorld,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    world
        .frame
        .runs
        .iter()
        .find(|row| row.text == label && world.frame.is_popup_row(row))
        .unwrap_or_else(|| panic!("expected popup row {label:?}, saw {}", world.text()))
}

pub(super) fn pick_revolve_bottom_axis(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.25 },
    )
    .unwrap();
    world.pump(Vec::new());
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, [0., 0., 0.]).unwrap();
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_revolve_angle_a(world: &mut ApplicationWorld, value: &str) {
    if world.window_text("Revolution").contains("(360deg)") {
        click_in_window(world, "Revolution", "Angle");
    }
    let label = world.run_in_window("Revolution", "AngleA").clone();
    let (origin, size) = diagnostics::window_geometry("Revolution").unwrap();
    let field = diagnostics::pointer_pixels([origin[0] + size[0] * 0.56, label.center()[1]]);
    world.hover(field);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn replace_extrude_distance_a(world: &mut ApplicationWorld, value: &str) {
    let label = world.run_in_window("Extrude", "DistanceA").clone();
    let (origin, size) = diagnostics::window_geometry("Extrude").unwrap();
    let field = diagnostics::pointer_pixels([origin[0] + size[0] * 0.65, label.center()[1]]);
    world.click(field);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn active_properties_window() -> &'static str {
    if diagnostics::window_geometry("Revolution").is_some() {
        "Revolution"
    } else if diagnostics::window_geometry("Extrude").is_some() {
        "Extrude"
    } else {
        panic!("expected Extrude or Revolution Properties panel to be open")
    }
}

pub(super) fn open_feature_edit_from_browser(world: &mut ApplicationWorld, feature: &str) {
    let center = world.run_in_window("Model", feature).center();
    world.right_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    click_popup_row(world, "EditFeature");
}

pub(super) fn feature_names(world: &mut ApplicationWorld) -> Vec<String> {
    world
        .state()
        .browser
        .map(|browser| {
            browser
                .features
                .into_iter()
                .map(|row| row.name)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

pub(super) fn scene_bounds(world: &mut ApplicationWorld) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for tri in &world.app().window.scene_triangles {
        for p in tri.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
    }
    (min, max)
}

pub(super) fn add_revolve_named_preset(
    world: &mut ApplicationWorld,
    current_label: &str,
    name: &str,
) {
    let row = world.run_in_window("Revolution", current_label).center();
    let plus = world
        .frame
        .runs
        .iter()
        .find(|run| run.text == "+" && (run.center()[1] - row[1]).abs() < 6.)
        .expect("expected preset add (+) button on Revolve preset row")
        .center();
    world.click(diagnostics::pointer_pixels(plus));
    world.pump(Vec::new());
    let label = world.run_in_window("Revolution", "Presetname").clone();
    let input = diagnostics::pointer_pixels([label.minimum[0] - 40., label.center()[1]]);
    world.click(input);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::A, true);
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(name);
    world.pump(Vec::new());
    click_in_window(world, "Revolution", "Savepreset");
}
