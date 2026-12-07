// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for live Wayland Assembly Component Pattern BDD scenarios.
use super::super::*;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const CREATE_TITLE: &str = "Pattern Component";
pub(super) const EDIT_TITLE: &str = "Edit Component Pattern";
pub(super) const PATTERN_NAME: &str = "Component Pattern 1:1";

pub(super) fn norm(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn active_dialog_title() -> Option<&'static str> {
    if diagnostics::window_geometry(EDIT_TITLE).is_some() {
        Some(EDIT_TITLE)
    } else if diagnostics::window_geometry(CREATE_TITLE).is_some() {
        Some(CREATE_TITLE)
    } else {
        None
    }
}

pub(super) fn click_point(world: &mut ApplicationWorld, position: [i32; 2]) {
    click_button(world, position, ViewportButton::Left);
}

pub(super) fn right_click_point(world: &mut ApplicationWorld, position: [i32; 2]) {
    click_button(world, position, ViewportButton::Right);
}

fn click_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn double_click_point(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let button = ViewportButton::Left;
    for _ in 0..2 {
        world.pump(vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: true,
                position,
                modifiers,
            }),
        ]);
        world.pump(vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: false,
                position,
                modifiers,
            }),
        ]);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn runs_in_window<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> Vec<&'a diagnostics::RenderedRun> {
    let Some(([x0, y0], [w, h])) = diagnostics::window_geometry(title) else {
        return Vec::new();
    };
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let [cx, cy] = run.center();
            cx >= x0 && cx <= x0 + w && cy >= y0 && cy <= y0 + h
        })
        .collect()
}

pub(super) fn find_run_in_window<'a>(
    world: &'a ApplicationWorld,
    title: &str,
    label: &str,
) -> &'a diagnostics::RenderedRun {
    let target = norm(label);
    let runs = runs_in_window(world, title);
    runs.iter()
        .copied()
        .find(|run| norm(&run.text) == target)
        .unwrap_or_else(|| {
            let shown: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("expected {label:?} in window {title:?}, which shows {shown:?}")
        })
}

pub(super) fn dialog_runs(world: &ApplicationWorld) -> Vec<&diagnostics::RenderedRun> {
    let title = active_dialog_title().expect("expected Pattern Component or Edit dialog open");
    runs_in_window(world, title)
}

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, label: &str) {
    let title = active_dialog_title().expect("expected Pattern Component or Edit dialog open");
    let center = find_run_in_window(world, title, label).center();
    click_point(world, diagnostics::pointer_pixels(center));
}

pub(super) fn click_browser_row(world: &mut ApplicationWorld, label: &str) {
    let center = find_run_in_window(world, "Model", label).center();
    click_point(world, diagnostics::pointer_pixels(center));
}

pub(super) fn right_click_browser_row(world: &mut ApplicationWorld, label: &str) {
    let center = find_run_in_window(world, "Model", label).center();
    right_click_point(world, diagnostics::pointer_pixels(center));
}

pub(super) fn double_click_browser_row(world: &mut ApplicationWorld, label: &str) {
    let center = find_run_in_window(world, "Model", label).center();
    double_click_point(world, diagnostics::pointer_pixels(center));
}

pub(super) fn expand_browser_node(world: &mut ApplicationWorld, label: &str) {
    let run = find_run_in_window(world, "Model", label);
    let arrow = [run.minimum[0] - 10.0, run.center()[1]];
    click_point(world, diagnostics::pointer_pixels(arrow));
}

pub(super) fn open_pattern_dialog(world: &mut ApplicationWorld) {
    let center = find_run_in_window(world, "##application-ribbon", "Pattern").center();
    click_point(world, diagnostics::pointer_pixels(center));
    assert!(
        diagnostics::window_geometry(CREATE_TITLE).is_some(),
        "expected {CREATE_TITLE} dialog to open"
    );
}

pub(super) fn replace_dialog_input(world: &mut ApplicationWorld, label: &str, value: &str) {
    let title = active_dialog_title().expect("expected Pattern Component or Edit dialog open");
    let label_run = find_run_in_window(world, title, label);
    let label_center = label_run.center();
    let click_pos = [label_run.minimum[0] - 24.0, label_center[1]];
    click_point(world, diagnostics::pointer_pixels(click_pos));
    let ctrl = ViewportModifiers {
        control: !cfg!(target_os = "macos"),
        super_key: cfg!(target_os = "macos"),
        ..Default::default()
    };
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::A,
            layout_key: ViewportPhysicalKey::A,
            pressed: true,
            command: None,
            modifiers: ctrl,
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::A,
            layout_key: ViewportPhysicalKey::A,
            pressed: false,
            command: None,
            modifiers: ctrl,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Backspace,
            layout_key: ViewportPhysicalKey::Backspace,
            pressed: true,
            command: None,
            modifiers: Default::default(),
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Backspace,
            layout_key: ViewportPhysicalKey::Backspace,
            pressed: false,
            command: None,
            modifiers: Default::default(),
        }),
    ]);
    world.type_text(value);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_point(world, diagnostics::pointer_pixels(label_center));
}

pub(super) fn create_rect_pattern(
    world: &mut ApplicationWorld,
    cols: u32,
    row_y: Option<u32>,
    expand: bool,
) {
    open_pattern_dialog(world);
    click_browser_row(world, "LayoutComponent:2");
    click_dialog_control(world, "Rectangular");
    click_dialog_control(world, "Column Direction");
    click_browser_row(world, "X Axis");
    if cols != 2 {
        replace_dialog_input(world, "Column Count", &cols.to_string());
    }
    if let Some(rows) = row_y {
        click_dialog_control(world, "Row Direction");
        click_browser_row(world, "Y Axis");
        if rows != 2 {
            replace_dialog_input(world, "Row Count", &rows.to_string());
        }
    }
    click_dialog_control(world, "OK");
    if expand {
        expand_browser_node(world, PATTERN_NAME);
    }
}

pub(super) fn create_fitted_circular_pattern(world: &mut ApplicationWorld) {
    open_pattern_dialog(world);
    click_browser_row(world, "LayoutComponent:2");
    click_dialog_control(world, "Circular");
    click_dialog_control(world, "Axis");
    click_browser_row(world, "Z Axis");
    click_dialog_control(world, "Fitted");
    click_dialog_control(world, "OK");
}

pub(super) fn popup_runs(world: &ApplicationWorld) -> Vec<&diagnostics::RenderedRun> {
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            matches!(
                run.text.as_str(),
                "Suppress" | "Independent" | "Edit" | "Visibility"
            )
        })
        .collect()
}

pub(super) fn click_popup_item(world: &mut ApplicationWorld, label: &str) {
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| norm(&run.text) == norm(label))
        .unwrap_or_else(|| panic!("expected popup item {label:?}"));
    click_point(world, diagnostics::pointer_pixels(run.center()));
}
