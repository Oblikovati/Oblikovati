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
    // A tooltip stands at the pointer; this place is outside the probe window.
    ctx.io_mut().mouse_pos = [700., 500.];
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
fn a_tool_window_reports_its_title_as_a_dialog() {
    struct Probe;
    impl crate::dockable_window::DockableWindow for Probe {}
    use crate::dockable_window::DockableWindow;
    let widgets = reported(|ui| {
        let mut open = true;
        Probe::dockable_window(ui, "Customize###tool", &mut open).build(|| ui.plain_text("Ready"));
    });
    let expected = [
        (Role::Dialog, "Customize", true, None),
        (Role::StaticText, "Ready", true, None),
    ];
    assert_eq!(states(&widgets), expected);
}

#[test]
fn a_modal_dialog_a_tooltip_and_a_submenu_row_are_told() {
    let widgets = reported(|ui| {
        ui.tip_text("Finish the sketch");
        let _closed = ui.sub_menu("Button Size");
        ui.open_popup("##row");
        if let Some(_menu) = ui.popup_menu("##row") {
            ui.menu_row("Close");
        }
        ui.open_popup("Save As");
        if let Some(_dialog) = ui.modal_dialog("Save As") {
            ui.plain_text("File name");
        }
    });
    let expected = [
        (Role::StaticText, "Finish the sketch", true, None),
        (Role::ListItem, "Button Size", true, None),
        (Role::Menu, "Menu", true, None),
        (Role::ListItem, "Close", true, None),
        (Role::ModalDialog, "Save As", true, None),
        (Role::StaticText, "File name", true, None),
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

#[test]
fn section_headers_and_bullet_lines_report_their_state() {
    let widgets = reported(|ui| {
        let _closed = ui.section_header("Constraint Policies", imgui::TreeNodeFlags::empty());
        let _open = ui.section_header("Parameter Groups", imgui::TreeNodeFlags::DEFAULT_OPEN);
        ui.bullet_line("d0 = 10 mm");
    });
    let expected = [
        (Role::TreeItem, "Constraint Policies", true, Some(false)),
        (Role::TreeItem, "Parameter Groups", true, Some(true)),
        (Role::StaticText, "d0 = 10 mm", true, None),
    ];
    assert_eq!(states(&widgets), expected);
}

const RAW_CONTROLS: [&str; 26] = [
    "ui.begin_menu_with_enabled(",
    "ui.menu(",
    "ui.menu_with_enabled(",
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
    "ui.text_disabled(",
    "ui.tooltip_text(",
    "ui.begin_modal_popup(",
    "ui.begin_popup(",
    "ui.begin_popup_context_item(",
    "ui.begin_menu(",
    "ui.text_colored(",
    "ui.button(",
    "ui.small_button(",
    "ui.button_with_size(",
    "ui.combo_simple_string(",
    "ui.collapsing_header(",
    "ui.bullet_text(",
];

/// A field or a list keeps its raw builder, which has many options; a later call tells the text.
const RAW_FIELDS: [&str; 5] = [
    "input_text(",
    "input_float(",
    "input_scalar(",
    ".slider(",
    "begin_combo(",
];
const TOLD_FIELD: [&str; 6] = [
    "tell_field(",
    "tell_slider(",
    "record_input(",
    "record_input_box(",
    "record_field(",
    "record_last_value(",
];

/// A row of a tree also has many options; a later call tells its name. The folder of the solids and
/// its rows told nothing, thus no test and no screen reader could find a body (#4404).
const RAW_ROWS: [&str; 2] = [".tree_node(", ".tree_node_config("];
const TOLD_ROW: [&str; 4] = [
    "record_tree_item(",
    "record_last_item(",
    "record_last_item_checked(",
    "record_last_value(",
];

fn production_sources(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).expect("source folder");
    for path in entries.map(|entry| entry.expect("source entry").path()) {
        let name = path.file_name().and_then(|name| name.to_str());
        let test = name.is_some_and(|name| name.contains("test"));
        if test {
            continue;
        }
        if path.is_dir() {
            production_sources(&path, found);
        } else if path.extension().is_some_and(|it| it == "rs") {
            found.push(path);
        }
    }
}

/// Each `raw` control of `source` (without spaces) that no `telling` call follows before the next.
fn untold(source: &str, raw: &[&str], telling: &[&str]) -> usize {
    let starts = |raw: &&str| {
        let found = source.match_indices(*raw);
        found.map(|(at, _)| at).collect::<Vec<_>>()
    };
    let mut controls: Vec<usize> = raw.iter().flat_map(starts).collect();
    controls.sort_unstable();
    controls.push(source.len());
    let told = |text: &str| telling.iter().any(|call| text.contains(call));
    let pairs = controls.windows(2);
    pairs
        .filter(|pair| !told(&source[pair[0]..pair[1]]))
        .count()
}

/// Without this guard a new menu is again invisible to screen readers and UI tests.
#[test]
fn production_code_draws_no_control_that_stays_silent() {
    let mut sources = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    production_sources(&root, &mut sources);
    let own = [
        "accessible_controls.rs",
        "accessibility.rs",
        "accessible_values.rs",
    ];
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

/// Before, 175 buttons, lists, and fields told nothing: no test could find their OK (#4404).
#[test]
fn buttons_lists_and_fields_report_their_name_and_value() {
    let widgets = reported(|ui| {
        ui.push_button("OK##dialog");
        ui.small_push_button("Clear");
        ui.sign_button("×##clear", "Clear search", [20., 20.]);
        ui.drop_list("##kind", "Text")
            .name("Kind")
            .choose(&mut 1, &["Numeric", "Text"]);
        ui.input_text("##name", &mut "Width".to_owned()).build();
        ui.tell_field("Name", "Width");
        ui.slider_config("##height", 0, 100).build(&mut 40);
        ui.tell_slider("Height", "40");
    });
    let shown = |it: &GuiAccessibleWidget| (it.role, it.label.clone(), it.value.clone());
    let expected = [
        (Role::Button, "OK", None),
        (Role::Button, "Clear", None),
        (Role::Button, "Clear search", None),
        (Role::ListItem, "Kind", Some("Text")),
        (Role::TextInput, "Name", Some("Width")),
        (Role::Slider, "Height", Some("40")),
    ];
    let expected = expected.map(|(role, name, value)| (role, name.into(), value.map(String::from)));
    assert_eq!(widgets.iter().map(shown).collect::<Vec<_>>(), expected);
    let has_area = |it: &GuiAccessibleWidget| it.bounds[2] > it.bounds[0];
    assert!(widgets.iter().all(has_area), "{widgets:?}");
}

/// The open list is a small window of its own, and its area does not hide the field (#4433).
#[test]
fn a_field_keeps_its_place_while_its_list_is_open() {
    let widgets = reported(|ui| {
        let field = crate::declarative::accessible_values::ShownValue {
            role: Role::ListItem,
            label: "Kind",
            value: "Text",
            bounds: [10., 10., 90., 30.],
            clip: [0., 0., 50., 100.],
        };
        ui.child_window("##list").size([5., 5.]).build(|| {
            crate::declarative::accessible_values::record_value(ui, field, true);
        });
    });
    assert_eq!(widgets[0].bounds, [10., 10., 50., 30.]);
}

#[test]
fn production_code_tells_the_text_of_each_field() {
    let silent = silent_sources(&RAW_FIELDS, &TOLD_FIELD);
    assert!(
        silent.is_empty(),
        "expected tell_field after each field of: {silent:#?}"
    );
}

#[test]
fn production_code_tells_the_name_of_each_tree_row() {
    let silent = silent_sources(&RAW_ROWS, &TOLD_ROW);
    assert!(
        silent.is_empty(),
        "expected record_tree_item after each tree row of: {silent:#?}"
    );
}

fn silent_sources(raw: &[&str], telling: &[&str]) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    production_sources(&root, &mut sources);
    let own = [
        "accessible_controls.rs",
        "widget_abi.rs",
        "widget_control_abi.rs",
    ];
    sources.retain(|path| !own.iter().any(|name| path.ends_with(name)));
    sources.retain(|path| {
        let text = std::fs::read_to_string(path).expect("source text");
        let code = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"));
        let code: String = code.flat_map(str::split_whitespace).collect();
        untold(&code, raw, telling) > 0
    });
    sources
}
