// SPDX-License-Identifier: GPL-2.0-only
//! What the accessible controls report, and the guard against raw controls.

use super::AccessibleControls;
use crate::{GuiAccessibleRole as Role, GuiAccessibleWidget};
use std::path::{Path, PathBuf};

/// The second frame: Dear ImGui lays tab labels out in the first one.
fn reported(draw: impl Fn(&imgui::Ui)) -> Vec<GuiAccessibleWidget> {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [800., 600.];
    ctx.fonts().build_rgba32_texture();
    let _layout = reported_frame(&mut ctx, &draw);
    reported_frame(&mut ctx, &draw)
}

fn reported_frame(ctx: &mut imgui::Context, draw: impl Fn(&imgui::Ui)) -> Vec<GuiAccessibleWidget> {
    let ui = ctx.frame();
    let guard = crate::accessibility::begin_frame_capture();
    ui.window("probe")
        .size([400., 400.], imgui::Condition::Always)
        .build(|| draw(ui));
    let widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
    ctx.render();
    widgets
}

fn states(widgets: &[GuiAccessibleWidget]) -> Vec<(Role, &str, bool, Option<bool>)> {
    let state = |it: &'_ GuiAccessibleWidget| (it.role, it.enabled, it.checked);
    let rows = widgets.iter().map(|it| (state(it), it.label.as_str()));
    rows.map(|((role, enabled, checked), label)| (role, label, enabled, checked))
        .collect()
}

#[test]
fn menu_rows_report_their_state_and_shortcut() {
    let widgets = reported(|ui| {
        ui.menu_row("Close All");
        ui.menu_row_config("Save##7").shortcut("Ctrl+S").build();
        ui.menu_row_config("Tile").enabled(false).build();
        let mut shown = true;
        ui.menu_row_config("Grid").build_with_ref(&mut shown);
    });
    let expected = [
        (Role::ListItem, "Close All", true, None),
        (Role::ListItem, "Save", true, None),
        (Role::StaticText, "Ctrl+S", true, None),
        (Role::ListItem, "Tile", false, None),
        (Role::ListItem, "Grid", true, Some(true)),
    ];
    assert_eq!(states(&widgets), expected);
}

#[test]
fn choices_checks_and_text_report_their_state() {
    let widgets = reported(|ui| {
        ui.check_row("Status Bar", &mut false);
        ui.radio_row("Automatic", true);
        ui.choice_row("Metric");
        ui.choice_row_config("English")
            .selected(true)
            .disabled(true)
            .build();
        ui.plain_text("Size: 12 bytes");
        ui.plain_text_wrapped("Save changes?");
    });
    let expected = [
        (Role::CheckBox, "Status Bar", true, Some(false)),
        (Role::RadioButton, "Automatic", true, Some(true)),
        (Role::ListItem, "Metric", true, None),
        (Role::ListItem, "English", false, Some(true)),
        (Role::StaticText, "Size: 12 bytes", true, None),
        (Role::StaticText, "Save changes?", true, None),
    ];
    assert_eq!(states(&widgets), expected);
}

#[test]
fn only_the_open_page_tab_is_checked() {
    let widgets = reported(|ui| {
        let _bar = ui.tab_bar("##pages").expect("tab bar in an open window");
        drop(ui.page_tab("General"));
        drop(ui.page_tab("Custom"));
    });
    let expected = [
        (Role::Tab, "General", true, Some(true)),
        (Role::Tab, "Custom", true, Some(false)),
    ];
    assert_eq!(states(&widgets), expected);
}

const RAW_CONTROLS: [&str; 10] = [
    "ui.menu_item(",
    "ui.menu_item_config(",
    "ui.checkbox(",
    "ui.radio_button(",
    "ui.radio_button_bool(",
    "ui.selectable(",
    "ui.selectable_config(",
    "ui.tab_item(",
    "ui.text(",
    "ui.text_wrapped(",
];

fn production_sources(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).expect("source folder");
    for path in entries.map(|entry| entry.expect("source entry").path()) {
        let name = path.file_name().and_then(|name| name.to_str());
        let test = name.is_some_and(|name| name.contains("test"));
        if path.is_dir() {
            production_sources(&path, found);
        } else if !test && path.extension().is_some_and(|it| it == "rs") {
            found.push(path);
        }
    }
}

/// Without this guard a new menu is again invisible to screen readers and UI tests.
#[test]
fn production_code_draws_no_control_that_stays_silent() {
    let mut sources = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    production_sources(&root, &mut sources);
    let own = ["accessible_controls.rs", "accessibility.rs"];
    sources.retain(|path| !own.iter().any(|name| path.ends_with(name)));
    let silent: Vec<String> = sources
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("source text");
            let production = text.split("#[cfg(test)]\nmod ").next().unwrap_or("");
            let compact: String = production.split_whitespace().collect();
            let raw = RAW_CONTROLS
                .iter()
                .filter(move |raw| compact.contains(*raw));
            raw.map(|raw| format!("{}: {raw}…)", path.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        silent.is_empty(),
        "expected AccessibleControls instead of: {silent:#?}"
    );
}
