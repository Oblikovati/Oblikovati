// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/common-occurrence-context-menu`.
use super::assembly_document_basics::{norm, settle};
use super::*;
use cucumber::{given, then, when};
use std::cell::RefCell;

thread_local! {
    static TARGET_OCCURRENCE: RefCell<String> = const { RefCell::new(String::new()) };
}

pub(super) fn set_target_occurrence(name: &str) {
    TARGET_OCCURRENCE.with(|cell| *cell.borrow_mut() = name.to_string());
}

fn target_name() -> String {
    TARGET_OCCURRENCE.with(|cell| {
        let name = cell.borrow().clone();
        assert!(!name.is_empty(), "expected target occurrence to be set");
        name
    })
}

pub(super) fn find_occurrence(
    world: &mut ApplicationWorld,
    name: &str,
) -> oblikovati_gui::GuiBrowserOccurrence {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    browser
        .occurrences
        .into_iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("expected occurrence {name:?} in assembly browser"))
}

pub(super) fn occurrence_row_run(
    world: &mut ApplicationWorld,
    name: &str,
) -> diagnostics::RenderedRun {
    let wanted = norm(name);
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
                && norm(&run.text) == wanted
        })
        .min_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]))
        .cloned()
        .unwrap_or_else(|| {
            panic!(
                "expected occurrence row {name:?} in Model browser; saw {:?}",
                world.window_text("Model")
            )
        })
}

pub(super) fn open_target_context_menu(world: &mut ApplicationWorld) {
    let name = target_name();
    let row = occurrence_row_run(world, &name);
    let point = diagnostics::pointer_pixels(row.center());
    world.right_click(point);
    settle(world);
    assert!(
        diagnostics::command_popup_open(),
        "expected occurrence context menu to open for {name:?}"
    );
}

pub(super) fn choose_popup_command(world: &mut ApplicationWorld, command: &str) {
    let run = world.run(command).clone();
    let point = diagnostics::pointer_pixels(run.center());
    world.click(point);
    settle(world);
}

pub(super) fn assert_command_checked(world: &mut ApplicationWorld, command: &str, expected: bool) {
    assert!(
        diagnostics::command_popup_open(),
        "expected occurrence context menu to be open when checking {command:?}"
    );
    assert_eq!(
        world.checked(command),
        expected,
        "expected {command:?} checked={expected} in occurrence context menu"
    );
    let name = target_name();
    let occ = find_occurrence(world, &name);
    let model_state = match command {
        "Visibility" => !occ.hidden,
        "Grounded" => occ.grounded,
        "Enabled" => !occ.disabled,
        "Suppress" => occ.suppressed,
        other => panic!("unexpected occurrence menu command {other:?}"),
    };
    assert_eq!(
        model_state, expected,
        "expected model state for {command:?} on {name:?} to be {expected}"
    );
}

#[given(regex = r#"^the visible occurrence `([^`]+)` is the browser target$"#)]
fn visible_occurrence_is_browser_target(world: &mut ApplicationWorld, name: String) {
    let occ = find_occurrence(world, &name);
    assert!(
        !occ.hidden && !occ.suppressed,
        "expected target occurrence {name:?} to be visible and unsuppressed"
    );
    let _ = occurrence_row_run(world, &name);
    TARGET_OCCURRENCE.with(|cell| *cell.borrow_mut() = name);
}

#[given(regex = r"^that occurrence has (Visibility|Grounded|Enabled) enabled$")]
fn target_occurrence_has_command_enabled(world: &mut ApplicationWorld, command: String) {
    let name = target_name();
    let occ = find_occurrence(world, &name);
    let enabled = match command.as_str() {
        "Visibility" => !occ.hidden,
        "Grounded" => occ.grounded,
        "Enabled" => !occ.disabled,
        other => panic!("unexpected occurrence command {other:?}"),
    };
    assert!(
        enabled,
        "expected target occurrence {name:?} to start with {command:?} enabled"
    );
}

#[when("the user opens the occurrence browser entry's secondary-button menu")]
fn open_occurrence_secondary_menu(world: &mut ApplicationWorld) {
    open_target_context_menu(world);
}

#[then(regex = r"^(Visibility|Grounded|Enabled) is checked in the menu$")]
fn command_is_checked_in_menu(world: &mut ApplicationWorld, command: String) {
    assert_command_checked(world, &command, true);
}

#[when(regex = r"^the user chooses (Grounded|Enabled)$")]
fn user_chooses_occurrence_command(world: &mut ApplicationWorld, command: String) {
    choose_popup_command(world, &command);
}

#[then("the menu closes and the occurrence remains listed in the browser")]
fn menu_closes_and_occurrence_remains_listed(world: &mut ApplicationWorld) {
    assert!(
        !diagnostics::command_popup_open(),
        "expected occurrence context menu to close after choosing a command"
    );
    let name = target_name();
    let _ = find_occurrence(world, &name);
    let _ = occurrence_row_run(world, &name);
}

#[when("the user opens the occurrence context menu again")]
fn reopen_occurrence_context_menu(world: &mut ApplicationWorld) {
    open_target_context_menu(world);
}

#[then(regex = r"^(Grounded|Enabled) is unchecked$")]
fn occurrence_command_is_unchecked(world: &mut ApplicationWorld, command: String) {
    assert_command_checked(world, &command, false);
}

#[when(regex = r"^the user chooses (Visibility|Grounded|Enabled) and opens the menu again$")]
fn choose_command_and_reopen_menu(world: &mut ApplicationWorld, command: String) {
    choose_popup_command(world, &command);
    assert!(
        !diagnostics::command_popup_open(),
        "expected occurrence context menu to close after choosing {command:?}"
    );
    open_target_context_menu(world);
}

#[then("Enabled is checked")]
fn enabled_is_checked(world: &mut ApplicationWorld) {
    assert_command_checked(world, "Enabled", true);
}
