// SPDX-License-Identifier: GPL-2.0-only
//! A saved custom theme comes back in the next session (#4422).

use super::*;
use oblikovati_api::types::{Rgba, TOKEN_CHROME_TEXT};
use oblikovati_gui::GuiShellAction;
use std::path::Path;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn session(folder: &Path) -> Runtime {
    let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let options = folder.join("options.yaml");
    rt.with_prompt_prefs_path(Some(options)).unwrap()
}

fn act(rt: &mut Runtime, actions: &[GuiShellAction]) {
    for action in actions {
        rt.handle_shell_action(action);
    }
}

fn duplicate(name: &str) -> GuiShellAction {
    GuiShellAction::DuplicateTheme {
        base: "Light".into(),
        name: name.into(),
    }
}

fn save(name: &str) -> GuiShellAction {
    GuiShellAction::SaveTheme { name: name.into() }
}

fn active(rt: &Runtime) -> (&str, Rgba) {
    let theme = rt.workspace().preferences().themes.active();
    (theme.name(), theme.color(&TOKEN_CHROME_TEXT))
}

fn names(rt: &Runtime) -> Vec<&str> {
    let customs = rt.workspace().preferences().themes.customs();
    customs.map(|theme| theme.name()).collect()
}

#[test]
fn a_saved_theme_and_the_selection_come_back() {
    let _guard = lock_gui_runtime();
    let folder = tempfile::tempdir().unwrap();
    let mut rt = session(folder.path());
    let red = Rgba {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let edit = GuiShellAction::EditThemeColor {
        name: "Workshop".into(),
        token: TOKEN_CHROME_TEXT,
        value: red.clone(),
    };
    act(&mut rt, &[duplicate("Workshop"), edit]);
    rt.refresh_theme();
    assert!(save("Workshop").enabled(&rt.build_frame_commands()));
    act(&mut rt, &[save("Workshop")]);
    drop(rt);
    let mut rt = session(folder.path());
    assert_eq!(active(&rt), ("Workshop", red));
    act(&mut rt, &[GuiShellAction::SetTheme("Light".into())]);
    drop(rt);
    assert_eq!(active(&session(folder.path())).0, "Light");
}

#[test]
fn a_theme_without_a_save_does_not_come_back_and_a_deleted_theme_is_gone() {
    let _guard = lock_gui_runtime();
    let folder = tempfile::tempdir().unwrap();
    let mut rt = session(folder.path());
    act(&mut rt, &[duplicate("A b"), save("A b")]);
    act(
        &mut rt,
        &[duplicate("A-b"), save("A-b"), duplicate("Draft")],
    );
    drop(rt);
    let mut rt = session(folder.path());
    assert_eq!(names(&rt), ["A-b", "A b"], "each theme has its own file");
    let delete = GuiShellAction::DeleteTheme { name: "A-b".into() };
    act(&mut rt, &[delete]);
    drop(rt);
    let rt = session(folder.path());
    assert_eq!(names(&rt), ["A b"]);
    assert_eq!(active(&rt).0, "Dark");
}

#[test]
fn a_damaged_theme_file_is_named_and_the_other_themes_stay() {
    let _guard = lock_gui_runtime();
    let folder = tempfile::tempdir().unwrap();
    let mut rt = session(folder.path());
    act(&mut rt, &[duplicate("Workshop"), save("Workshop")]);
    std::fs::write(folder.path().join("themes/broken.xml"), "no theme").unwrap();
    drop(rt);
    let rt = session(folder.path());
    assert_eq!(names(&rt), ["Workshop"]);
    let status = rt.status_message();
    assert!(status.contains("broken.xml"), "{status}");
}

#[test]
fn without_a_settings_folder_a_theme_cannot_be_saved() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    act(&mut rt, &[duplicate("Workshop")]);
    rt.refresh_theme();
    assert!(!save("Workshop").enabled(&rt.build_frame_commands()));
    act(&mut rt, &[save("Workshop")]);
    let status = rt.status_message();
    assert!(status.contains("expected a settings folder"), "{status}");
}
