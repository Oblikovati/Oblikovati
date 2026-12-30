// SPDX-License-Identifier: GPL-2.0-only
//! Export and import of the interface settings through the file dialogs.

use super::{
    checks::expect_empty,
    drive::{self, choose_target, press},
    setup::ensure_open,
    view::{CustomizeView, check, same},
};
use crate::{
    KEYSYM_CONTROL_L,
    steps::{
        expect,
        shell::{
            live_controls::{await_absent, click, control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use std::path::PathBuf;

const IMPORT: &str = "Import Customization Settings";
const EXPORT: &str = "Export Customization Settings";
/// The id of "2D Sketches" in a settings file.
const SKETCHES_ID: &str = "id=\"sketch-visibility\"";

fn new_settings_path(world: &mut BddWorld) -> PathBuf {
    let folder = world.ensure_scratch_dir().expect("folder of the scenario");
    let path = folder.join("interface-settings.xml");
    assert!(
        !path.exists(),
        "settings file {}: expected a new path",
        path.display()
    );
    world.shell.settings_file = Some(path.clone());
    path
}

fn settings_path(world: &BddWorld) -> PathBuf {
    let path = world.shell.settings_file.clone();
    path.expect("a step before this one gives the path of the settings file")
}

fn open_file_dialog(world: &mut BddWorld, button: &str) {
    press(world, button);
    let title = if button == "Export" { EXPORT } else { IMPORT };
    eventually("file dialog", || control(world, "dialog", title));
}

/// Replace the content of the field "File name" with the path.
fn enter_path(world: &mut BddWorld, path: &str) {
    ops::click_control(world, "File name");
    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'))
        .expect("select the old name");
    ops::type_live_text(world, path);
    expect::field_value(world, "File name", path);
}

fn export(world: &mut BddWorld) {
    let path = new_settings_path(world);
    open_file_dialog(world, "Export");
    enter_path(world, &path.to_string_lossy());
    click(world, "button", "Save");
    await_absent(world, "dialog", EXPORT);
    eventually("exported file", || read_settings(world).map(drop));
}

fn import(world: &mut BddWorld) {
    open_file_dialog(world, "Import");
    let path = settings_path(world);
    enter_path(world, &path.to_string_lossy());
    click(world, "button", "Open");
}

fn read_settings(world: &BddWorld) -> Result<String, String> {
    let path = settings_path(world);
    let text = std::fs::read_to_string(&path).map_err(|cause| cause.to_string());
    let text = text.map_err(|cause| format!("settings file {}: {cause}", path.display()))?;
    let complete = text.trim_end().ends_with("</ribbon-customization>");
    complete
        .then_some(text)
        .ok_or_else(|| "expected a complete settings document".to_owned())
}

#[when(regex = r#"^the user clicks "(?:Export|Import)"$"#)]
#[when(regex = r"^the user clicks (?:Export|Import)$")]
fn click_file_button(world: &mut BddWorld, step: &Step) {
    let button = if step.value.contains("Export") {
        "Export"
    } else {
        "Import"
    };
    // "the user clicks Import" is also a step of the document import scenarios.
    if CustomizeView::read(world).is_err() {
        return ops::click_control(world, button);
    }
    open_file_dialog(world, button);
}

#[given("the customization import file picker is open")]
fn import_dialog_is_open(world: &mut BddWorld) {
    ensure_open(world);
    open_file_dialog(world, "Import");
}

#[then(regex = r#"^a "(?:Import|Export) Customization Settings" file dialog opens$"#)]
#[then(regex = r"^the (?:Import|Export) Customization Settings file chooser opens$")]
fn file_dialog_opens(world: &mut BddWorld, step: &Step) {
    let title = if step.value.contains(EXPORT) {
        EXPORT
    } else {
        IMPORT
    };
    eventually("file dialog", || control(world, "dialog", title));
}

#[then("the file type is \"XML Files (*.xml)\"")]
fn file_type(world: &mut BddWorld) {
    expect::text_shown(world, &["XML Files (*.xml)"]);
}

#[then(regex = r#"^the dialog offers "(?:Save|Open)" and "Cancel"$"#)]
fn file_dialog_buttons(world: &mut BddWorld, step: &Step) {
    let accept = if step.value.contains("Save") {
        "Save"
    } else {
        "Open"
    };
    expect::widget_enabled(world, &["Cancel"], true);
    expect::text_shown(world, &[accept]);
}

#[when("the user clicks Cancel in the file chooser")]
fn cancel_file_dialog(world: &mut BddWorld) {
    ops::click_control(world, "Cancel");
}

#[then(regex = r"^the (?:file|export|import) (?:dialog|chooser|picker) closes$")]
fn file_dialog_closes(world: &mut BddWorld) {
    for title in [IMPORT, EXPORT, crate::steps::shell::appearance::CHOOSER] {
        await_absent(world, "dialog", title);
    }
}

#[given("a new XML file path is available in a writable directory")]
fn new_path(world: &mut BddWorld) {
    let _ = new_settings_path(world);
}

#[when("the user enters the new file path")]
fn enter_new_path(world: &mut BddWorld) {
    let path = settings_path(world);
    enter_path(world, &path.to_string_lossy());
}

#[when("the user clicks \"Save\"")]
fn click_save(world: &mut BddWorld) {
    ops::click_control(world, "Save");
}

#[then("a non-empty valid XML file exists at the chosen path")]
#[then("the XML file parses as a customization settings document")]
fn file_is_complete(world: &mut BddWorld) {
    let text = eventually("exported file", || read_settings(world));
    assert!(
        text.starts_with("<?xml") && text.contains("<ribbon-customization"),
        "{text}"
    );
}

#[then(regex = r"^it contains (?:ribbon state|keyboard mapping|marking menu).* settings$")]
fn file_has_sections(world: &mut BddWorld, step: &Step) {
    let named = [
        ("ribbon state", "ribbon-state"),
        ("custom panel", "custom-panels"),
        ("quick access toolbar", "quick-access-toolbar"),
        ("keyboard mapping", "keyboard-mappings"),
        ("marking menu", "marking-menu"),
        ("mini-toolbar", "mini-toolbar"),
    ];
    let text = eventually("exported file", || read_settings(world));
    for (_, section) in named
        .into_iter()
        .filter(|(words, _)| step.value.contains(words))
    {
        let found = text.contains(&format!("<{section}"));
        assert!(
            found,
            "settings file: expected the section {section:?}, got {text}"
        );
    }
}

#[given("the user has exported the current customization settings to a new XML file")]
#[given("the customization is exported to a new XML file")]
#[when("the user exports the current settings to a new XML file")]
#[when("the user exports customization to a new XML file")]
fn export_settings(world: &mut BddWorld) {
    export(world);
}

#[when("the user selects that exported XML file and clicks \"Open\"")]
fn choose_exported(world: &mut BddWorld) {
    let path = settings_path(world);
    enter_path(world, &path.to_string_lossy());
    click(world, "button", "Open");
}

#[when(regex = r"^the user imports the (?:settings|exported XML) file$")]
#[when("the user selects the file through the customization Import dialog")]
fn import_settings(world: &mut BddWorld) {
    import(world);
}

#[given("an XML file contains the incomplete text \"<invalid\"")]
fn incomplete_file(world: &mut BddWorld) {
    let path = new_settings_path(world);
    std::fs::write(&path, "<invalid").expect("write the incomplete file");
}

#[given("\"2D Sketches\" is added with Large and Text unchecked and applied")]
fn sketches_are_applied(world: &mut BddWorld) {
    ensure_open(world);
    drive::add(world, &["2D Sketches"]);
    apply(world);
}

#[given("the command is returned to the available list and the empty panel is applied")]
fn panel_is_emptied(world: &mut BddWorld) {
    drive::remove(world, &["2D Sketches"]);
    apply(world);
    expect_empty(world);
}

fn apply(world: &mut BddWorld) {
    press(world, "Apply");
    check(world, "pending mark", |view| same(view.pending, false));
}

/// The file comes from the application itself, thus it has the format that Import reads.
#[given(regex = r"^a settings file contains 2D Sketches on Part Tools .*$")]
fn settings_with_sketches(world: &mut BddWorld) {
    let shown = CustomizeView::read(world).expect("Customize dialog");
    let is_applied = shown.target == "Part | Tools" && !shown.staged.is_empty();
    choose_target(world, "Part | Tools");
    if !is_applied {
        sketches_are_applied(world);
    }
    export(world);
    if !is_applied {
        panel_is_emptied(world);
    }
    let text = read_settings(world).expect("exported file");
    assert!(text.contains(SKETCHES_ID), "expected 2D Sketches in {text}");
}

#[then("the exported settings do not contain the staged 2D Sketches command in Part Tools")]
fn staged_row_is_not_exported(world: &mut BddWorld) {
    let text = read_settings(world).expect("exported file");
    assert!(
        !text.contains(SKETCHES_ID),
        "expected no 2D Sketches in {text}"
    );
}

#[then("the customization dialog still shows 2D Sketches in the target list")]
fn staged_row_remains(world: &mut BddWorld) {
    check(world, "custom panel", |view| {
        same(view.staged_names(), vec!["2D Sketches"])
    });
}

#[when("the user enters a path to a nonexistent XML file and clicks \"Open\"")]
fn open_missing_file(world: &mut BddWorld) {
    let path = new_settings_path(world);
    enter_path(world, &path.to_string_lossy());
    click(world, "button", "Open");
}

#[then("a warning says the file was not found and asks the user to check its name")]
fn missing_file_warning(world: &mut BddWorld) {
    eventually("warning", || control(world, "dialog", "File Not Found"));
    expect::text_shown(
        world,
        &[
            "interface-settings.xml",
            "was not found",
            "Check the file name",
        ],
    );
}

/// Selected text is replaced by the next key, thus one typed letter shows the selection.
#[then("the import file picker remains open with the filename selected")]
fn name_is_selected(world: &mut BddWorld) {
    let path = settings_path(world);
    eventually("file dialog", || control(world, "dialog", IMPORT));
    expect::field_value(world, "File name", &path.to_string_lossy());
    ops::type_live_text(world, "x");
    expect::field_value(world, "File name", "x");
}
