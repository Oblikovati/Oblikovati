// SPDX-License-Identifier: GPL-2.0-only
//! Save and Finish of the Projects dialog write real project files (#4429).

use super::*;
use oblikovati_gui::{GuiProjectDraft, GuiProjectSettings, GuiShellAction};
use oblikovati_workspace::NativeDocumentFiles;

type Runtime = DesktopRuntime<NativeDocumentFiles>;

/// A session with the active project `shop.opj`.
fn with_shop() -> (tempfile::TempDir, Runtime) {
    let folder = tempfile::tempdir().unwrap();
    let shop = folder.path().join("shop.opj");
    std::fs::write(&shop, "schemaVersion: 1\nname: Shop\n").unwrap();
    let mut rt = DesktopRuntime::new(NativeDocumentFiles, "0.171.0").unwrap();
    rt.open_initial_paths(&[shop]).unwrap();
    (folder, rt)
}

fn draft(folder: &Path, name: &str) -> GuiProjectDraft {
    GuiProjectDraft {
        name: name.into(),
        file: folder.join(format!("{name}.opj")),
        settings: GuiProjectSettings {
            workspace: folder.display().to_string(),
            libraries: vec![folder.join("bearings").display().to_string()],
            ..Default::default()
        },
    }
}

fn listed(rt: &Runtime) -> Vec<(String, bool)> {
    let projects = rt.build_frame_commands().projects.into_iter();
    projects.map(|it| (it.name, it.active)).collect()
}

fn reply(rt: &Runtime) -> (u64, String) {
    let reply = rt.build_frame_commands().project_reply;
    (reply.revision, reply.refusal)
}

#[test]
fn finish_writes_a_project_and_keeps_the_active_one() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = with_shop();
    let gears = GuiShellAction::CreateProject(draft(folder.path(), "Gears"));
    rt.handle_shell_action(&gears);
    assert_eq!(reply(&rt), (1, String::new()));
    assert_eq!(
        listed(&rt),
        [("Shop".into(), true), ("Gears".into(), false)]
    );
    let text = std::fs::read_to_string(folder.path().join("Gears.opj")).unwrap();
    assert!(
        text.contains("name: Gears") && text.contains("- bearings"),
        "{text}"
    );
    rt.handle_shell_action(&gears);
    let (revision, refusal) = reply(&rt);
    assert!(revision == 2 && refusal.contains("Gears.opj"), "{refusal}");
    assert_eq!(listed(&rt).len(), 2, "a refused project is not in the list");
}

#[test]
fn a_name_with_a_folder_is_refused() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = with_shop();
    for name in ["../Gears", "a/b", "a\\b", ".."] {
        let wrong = GuiShellAction::CreateProject(draft(folder.path(), name));
        rt.handle_shell_action(&wrong);
        assert!(reply(&rt).1.contains("expected a file name"), "{name}");
    }
    assert_eq!(listed(&rt).len(), 1);
}

#[test]
fn save_changes_the_active_project_immediately() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = with_shop();
    let shop = rt.build_frame_commands().projects.remove(0);
    let mut changed = GuiProjectDraft {
        name: shop.name,
        file: shop.location.into(),
        settings: shop.settings,
    };
    changed.settings.templates = "templates".into();
    rt.handle_shell_action(&GuiShellAction::SaveProject(changed.clone()));
    let shown = rt.build_frame_commands().projects.remove(0);
    let full = std::fs::canonicalize(folder.path())
        .unwrap()
        .join("templates");
    assert_eq!(shown.settings.templates, full.display().to_string());
    assert!(shown.active && reply(&rt).1.is_empty());
    assert_eq!(rt.workspace.project().template_paths(), [full]);
    std::fs::remove_file(&changed.file).unwrap();
    rt.handle_shell_action(&GuiShellAction::SaveProject(changed));
    assert!(reply(&rt).1.contains("shop.opj"), "{:?}", reply(&rt));
}

#[test]
fn a_project_that_cannot_be_opened_gives_its_cause_to_the_dialog() {
    let _guard = lock_gui_runtime();
    let (folder, mut rt) = with_shop();
    let missing = folder.path().join("missing.opj");
    rt.handle_shell_action(&GuiShellAction::OpenProject(missing));
    assert!(reply(&rt).1.contains("missing.opj"));
}
