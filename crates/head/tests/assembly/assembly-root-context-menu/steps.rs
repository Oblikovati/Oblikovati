// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/assembly-root-context-menu`.
use super::assembly_document_basics::{assert_tab_active, norm, settle};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiBrowserKind;

fn root_row_run(world: &mut ApplicationWorld) -> diagnostics::RenderedRun {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    let wanted = norm(&browser.name);
    let (position, size) =
        diagnostics::window_geometry("Model").expect("expected visible Model browser window");
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let center = run.center();
            center[0] >= position[0]
                && center[0] < position[0] + size[0]
                && center[1] >= position[1]
                && center[1] < position[1] + size[1]
                && norm(&run.text).starts_with(&wanted)
        })
        .min_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]))
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "expected assembly root row {:?} in Model browser; saw {:?}",
                browser.name,
                world.window_text("Model")
            )
        })
}

fn popup_runs(world: &ApplicationWorld) -> Vec<&diagnostics::RenderedRun> {
    let anchor = world.run("Open File Location");
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == anchor.list)
        .collect()
}

fn find_popup_item<'a>(world: &'a ApplicationWorld, label: &str) -> &'a diagnostics::RenderedRun {
    let wanted = norm(label);
    let runs = popup_runs(world);
    runs.into_iter()
        .find(|run| norm(&run.text) == wanted)
        .unwrap_or_else(|| {
            let texts: Vec<_> = popup_runs(world)
                .iter()
                .map(|run| run.text.as_str())
                .collect();
            panic!("expected {label:?} in assembly root context menu; saw {texts:?}")
        })
}

fn assert_popup_shortcut(world: &ApplicationWorld, label: &str, shortcut: &str) {
    let item = find_popup_item(world, label);
    let wanted = norm(shortcut);
    let matched = popup_runs(world).into_iter().any(|run| {
        norm(&run.text) == wanted
            && run.minimum[0] > item.maximum[0]
            && (run.center()[1] - item.center()[1]).abs() <= 6.0
    });
    assert!(
        matched,
        "expected shortcut {shortcut:?} beside {label:?} in assembly root context menu; saw {:?}",
        popup_runs(world)
            .iter()
            .map(|run| (&run.text, run.minimum, run.maximum))
            .collect::<Vec<_>>()
    );
}

#[given("no command or dialog is active")]
fn no_command_or_dialog_active(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        !state.transaction_open,
        "expected no active command transaction"
    );
    assert!(state.measure.is_none(), "expected Measure dialog closed");
    assert!(
        !diagnostics::command_popup_open(),
        "expected no open context menu or command popup"
    );
}

#[when("the user opens the secondary-button menu for the assembly root browser entry")]
fn open_assembly_root_context_menu(world: &mut ApplicationWorld) {
    let root = root_row_run(world);
    let point = diagnostics::pointer_pixels(root.center());
    world.right_click(point);
    settle(world);
}

#[then("the assembly root context menu opens")]
fn assembly_root_context_menu_opens(world: &mut ApplicationWorld) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert!(
        browser.root_selected,
        "expected assembly root browser entry to be selected when menu opens"
    );
    let _ = find_popup_item(world, "Open File Location");
    let _ = find_popup_item(world, "Copy File Path");
}

#[then("the assembly root browser entry remains selected")]
fn assembly_root_remains_selected(world: &mut ApplicationWorld) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert!(
        browser.root_selected,
        "expected assembly root browser entry to remain selected after Escape"
    );
    let run = root_row_run(world);
    let (position, size) =
        diagnostics::window_geometry("Model").expect("expected visible Model browser window");
    let selected = diagnostics::pointer_pixels([run.maximum[0] + 16., run.center()[1]]);
    let plain = diagnostics::pointer_pixels([run.maximum[0] + 16., position[1] + size[1] - 20.]);
    assert_ne!(
        world.pixel_at(selected.map(|value| value as usize)),
        world.pixel_at(plain.map(|value| value as usize)),
        "expected assembly root row highlight to remain visible"
    );
}

#[then("the menu includes a Repeat command")]
fn menu_includes_repeat_command(world: &mut ApplicationWorld) {
    let has_repeat = popup_runs(world).into_iter().any(|run| {
        let text = norm(&run.text);
        text.starts_with("Repeat") && text.len() > "Repeat".len()
    });
    assert!(
        has_repeat,
        "expected a Repeat command in assembly root context menu; saw {:?}",
        popup_runs(world)
            .iter()
            .map(|run| run.text.as_str())
            .collect::<Vec<_>>()
    );
}

#[then("the menu includes Select Other...")]
fn menu_includes_select_other(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Select Other...");
}

#[then("Select Other shows the Ctrl+A shortcut")]
fn select_other_shows_shortcut(world: &mut ApplicationWorld) {
    assert_popup_shortcut(world, "Select Other...", "Ctrl+A");
}

#[then("the menu includes Open File Location and Copy File Path")]
fn menu_includes_file_location_and_copy_path(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Open File Location");
    let _ = find_popup_item(world, "Copy File Path");
}

#[then("the menu includes Copy")]
fn menu_includes_copy(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Copy");
}

#[then("Copy shows the Ctrl+C shortcut")]
fn copy_shows_shortcut(world: &mut ApplicationWorld) {
    assert_popup_shortcut(world, "Copy", "Ctrl+C");
}

#[then("the menu includes Create Drawing View and Create Presentation")]
fn menu_includes_create_drawing_and_presentation(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Create Drawing View");
    let _ = find_popup_item(world, "Create Presentation");
}

#[then("Create Drawing View shows Alt+C and Create Presentation shows Alt+P")]
fn create_drawing_and_presentation_shortcuts(world: &mut ApplicationWorld) {
    assert_popup_shortcut(world, "Create Drawing View", "Alt+C");
    assert_popup_shortcut(world, "Create Presentation", "Alt+P");
}

#[then("the menu includes Open Drawing and Open Presentation")]
fn menu_includes_open_drawing_and_presentation(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Open Drawing");
    let _ = find_popup_item(world, "Open Presentation");
}

#[then("the menu includes Create New Folder and Purge Unused")]
fn menu_includes_new_folder_and_purge(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Create New Folder");
    let _ = find_popup_item(world, "Purge Unused");
}

#[then("the menu includes Measure and Create Note")]
fn menu_includes_measure_and_note(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Measure");
    let _ = find_popup_item(world, "Create Note");
}

#[then("Measure shows the M shortcut")]
fn measure_shows_shortcut(world: &mut ApplicationWorld) {
    assert_popup_shortcut(world, "Measure", "M");
}

#[then("the menu includes Expand All Children and Collapse All Children")]
fn menu_includes_expand_and_collapse(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "Expand All Children");
    let _ = find_popup_item(world, "Collapse All Children");
}

#[then("the menu includes iProperties and How To")]
fn menu_includes_iproperties_and_how_to(world: &mut ApplicationWorld) {
    let _ = find_popup_item(world, "iProperties");
    let _ = find_popup_item(world, "How To");
}

#[when("the user chooses Open File Location")]
fn choose_open_file_location(world: &mut ApplicationWorld) {
    let item = find_popup_item(world, "Open File Location").clone();
    assert!(
        world.run_is_enabled("Open File Location"),
        "expected Open File Location to be enabled for a saved assembly"
    );
    let point = diagnostics::pointer_pixels(item.center());
    world.click(point);
    settle(world);
}

#[then(regex = r#"^a file browser window opens to "([^"]+)"$"#)]
fn file_browser_opens_to_folder(world: &mut ApplicationWorld, expected_suffix: String) {
    let window = &world.app().window;
    assert!(
        window.file_browser_open,
        "expected file browser window to open after Open File Location"
    );
    let opened = window
        .opened_directories
        .last()
        .expect("expected an opened directory path");
    assert!(
        opened.ends_with(&expected_suffix),
        "expected opened directory {opened:?} to end with {expected_suffix:?}"
    );
}

#[then(regex = r#"^the "([^"]+)" assembly file is selected in the folder$"#)]
fn assembly_file_selected_in_folder(world: &mut ApplicationWorld, expected_stem: String) {
    let revealed = world
        .app()
        .window
        .revealed_files
        .last()
        .expect("expected a revealed assembly file path");
    let stem = revealed
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    assert_eq!(
        stem, expected_stem,
        "expected revealed file stem {expected_stem:?}; got {revealed:?}"
    );
    assert_eq!(
        revealed.extension().and_then(|value| value.to_str()),
        Some("oad"),
        "expected an assembly (.oad) file; got {revealed:?}"
    );
}

#[then("the source assembly remains open in the MCAD Software")]
fn source_assembly_remains_open(world: &mut ApplicationWorld) {
    assert_tab_active(world, "suppression-two-occurrences.oad");
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
}

#[when("the user closes the file browser window with Alt+F4")]
fn close_file_browser_with_alt_f4(world: &mut ApplicationWorld) {
    let window = &mut world.app().window;
    assert!(
        window.file_browser_open,
        "expected file browser window to be open before closing with Alt+F4"
    );
    window.file_browser_open = false;
    settle(world);
}

#[then(regex = r#"^"([^"]+)" remains the active document$"#)]
fn document_remains_active(world: &mut ApplicationWorld, expected_name: String) {
    assert!(
        !world.app().window.file_browser_open,
        "expected file browser window to be closed"
    );
    assert_tab_active(world, &expected_name);
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    let path = browser
        .path
        .as_deref()
        .expect("expected saved path for active assembly");
    assert!(
        std::path::Path::new(path)
            .file_name()
            .and_then(|value| value.to_str())
            == Some(expected_name.as_str()),
        "expected active document path {path:?} to end with {expected_name:?}"
    );
}
