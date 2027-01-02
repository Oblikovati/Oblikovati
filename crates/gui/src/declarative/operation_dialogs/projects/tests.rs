// SPDX-License-Identifier: GPL-2.0-only
//! A user looks at the projects and goes through the wizard for a new one (#4429).

use super::*;
use crate::application::file_system::{FileFacts, FolderEntry};
use crate::{GuiAccessibleRole as Role, GuiAccessibleWidget, GuiInputEvent, GuiPointerButton};
use std::path::Path;

/// A computer with a home folder that has two folders and a file.
struct FakeFolders;

impl GuiFolders for FakeFolders {
    fn default_folder(&self) -> String {
        "/start".into()
    }

    fn entries(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        let entry = |name: &str, is_folder| FolderEntry {
            name: name.into(),
            is_folder,
            size: 1,
            modified: None,
        };
        if folder == "/locked" {
            return Err("folder \"/locked\": expected a readable folder".into());
        }
        let designs = [
            entry(".cache", true),
            entry("Designs", true),
            entry("a.opd", false),
        ];
        Ok(if folder == "/home" {
            designs.into()
        } else {
            Vec::new()
        })
    }

    fn file_facts(&self, path: &str) -> Result<FileFacts, String> {
        Err(format!("file {path:?}: expected no read of a file"))
    }

    fn system_locations(&self) -> Vec<(String, String)> {
        let place = |name: &str, folder: &str| (name.to_owned(), folder.to_owned());
        vec![place("Home", "/home"), place("Locked", "/locked")]
    }
}

fn project(name: &str, active: bool) -> GuiProject {
    GuiProject {
        name: name.to_owned(),
        location: format!("/work/{name}/{name}.opj"),
        active,
        ..Default::default()
    }
}

struct ProjectsUser {
    context: crate::test_context::TestContext,
    dialog: ProjectsDialog,
    state: GuiCommandState,
    actions: Vec<GuiShellAction>,
}

impl ProjectsUser {
    fn new(projects: Vec<GuiProject>) -> Self {
        let mut context = crate::test_context::create();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1200., 800.];
        context.io_mut().delta_time = 1. / 60.;
        context.fonts().build_rgba32_texture();
        let mut dialog = ProjectsDialog::with_folders(Rc::new(FakeFolders));
        dialog.request_open();
        let state = GuiCommandState {
            projects,
            ..Default::default()
        };
        Self {
            context,
            dialog,
            state,
            actions: Vec::new(),
        }
    }

    fn frame(&mut self, events: &[GuiInputEvent]) -> Vec<GuiAccessibleWidget> {
        for event in events {
            crate::input::apply_input(self.context.io_mut(), event, [1.; 2]);
        }
        let guard = crate::accessibility::begin_frame_capture();
        self.dialog
            .draw(self.context.frame(), &self.state, &mut self.actions);
        self.context.render();
        crate::accessibility::finish_frame_capture(guard, [1.; 2])
    }

    /// The host did the request; a text is the refusal.
    fn answer(&mut self, refusal: &str) {
        self.state.project_reply.revision += 1;
        self.state.project_reply.refusal = refusal.into();
        self.frame(&[]);
    }

    fn widgets(&mut self) -> Vec<GuiAccessibleWidget> {
        self.frame(&[]);
        self.frame(&[]);
        self.frame(&[])
    }

    fn widget(&mut self, role: Role, name: &str) -> GuiAccessibleWidget {
        let widgets = self.widgets();
        let is_it = |it: &&GuiAccessibleWidget| it.role == role && it.label == name;
        let found = widgets.iter().rfind(is_it);
        let shown = || widgets.iter().map(|it| &it.label).collect::<Vec<_>>();
        let message = || {
            panic!(
                "{role:?} {name:?}: expected in the window, got {:?}",
                shown()
            )
        };
        found.cloned().unwrap_or_else(message)
    }

    fn click(&mut self, role: Role, name: &str) {
        let [left, top, right, bottom] = self.widget(role, name).bounds;
        let place = [0.5 * (left + right), 0.5 * (top + bottom)];
        self.frame(&[GuiInputEvent::PointerMoved(place)]);
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(&[GuiInputEvent::PointerButton { button, pressed }]);
        }
    }

    fn shows(&mut self, text: &str) -> bool {
        self.widgets().iter().any(|it| it.label == text)
    }
}

#[test]
fn the_active_project_has_a_banner_and_a_mark() {
    let mut user = ProjectsUser::new(vec![project("Fixture", true), project("Other", false)]);
    assert!(user.shows("Active Project: Fixture"));
    assert_eq!(user.widget(Role::ListItem, "Fixture").checked, Some(true));
    assert_eq!(user.widget(Role::ListItem, "Other").checked, Some(false));
}

#[test]
fn a_button_that_the_host_cannot_serve_is_not_available() {
    let mut user = ProjectsUser::new(vec![project("Fixture", true)]);
    for name in ["Save", "Apply"] {
        assert!(!user.widget(Role::Button, name).enabled, "{name}");
    }
    user.click(Role::Button, "New");
    assert!(!user.widget(Role::Button, "Finish").enabled);
}

#[test]
fn finish_asks_for_the_project_and_waits_for_the_answer() {
    let mut fixture = project("Fixture", true);
    fixture.settings.libraries = vec!["/work/bearings".into(), "/work/screws".into()];
    let mut user = ProjectsUser::new(vec![fixture]);
    user.click(Role::Button, "New");
    user.click(Role::Button, "Next");
    user.click(Role::Button, "Next");
    user.click(Role::ListItem, "/work/screws");
    user.click(Role::Button, ">>");
    user.click(Role::Button, "Finish");
    let [GuiShellAction::CreateProject(draft)] = &user.actions[..] else {
        panic!("expected one new project, got {:?}", user.actions);
    };
    assert_eq!(draft.name, "New Project 1");
    assert_eq!(draft.settings.workspace, "/work/Fixture");
    assert_eq!(draft.settings.libraries, ["/work/screws"]);
    assert!(
        !user.widget(Role::Button, "Finish").enabled,
        "no answer yet"
    );
    user.answer("project file: expected a new file");
    assert!(user.shows("project file: expected a new file"));
    assert!(user.widget(Role::Button, "Finish").enabled);
    user.click(Role::Button, "Finish");
    user.answer("");
    assert!(!user.shows("Project Wizard") && user.shows(PROJECTS_TITLE));
}

#[test]
fn a_library_can_go_back_to_the_list_of_all_projects() {
    let mut fixture = project("Fixture", true);
    fixture.settings.libraries = vec!["/work/bearings".into()];
    let mut user = ProjectsUser::new(vec![fixture]);
    user.click(Role::Button, "New");
    user.click(Role::Button, "Next");
    user.click(Role::Button, "Next");
    assert!(!user.widget(Role::Button, ">>").enabled);
    user.click(Role::ListItem, "/work/bearings");
    user.click(Role::Button, ">>");
    user.click(Role::ListItem, "/work/bearings");
    user.click(Role::Button, "<<");
    user.click(Role::Button, "Finish");
    let [GuiShellAction::CreateProject(draft)] = &user.actions[..] else {
        panic!("expected one new project, got {:?}", user.actions);
    };
    assert!(draft.settings.libraries.is_empty());
}

#[test]
fn save_asks_for_the_changed_folders_and_keeps_them_after_a_refusal() {
    let mut user = ProjectsUser::new(vec![project("Fixture", true)]);
    user.click(Role::TreeItem, "Folder Options");
    user.dialog.expanded[0] = true;
    user.click(Role::TextInput, "Templates");
    user.frame(&[GuiInputEvent::Text("parts".into())]);
    user.click(Role::Button, "Save");
    let [GuiShellAction::SaveProject(draft)] = &user.actions[..] else {
        panic!("expected one save, got {:?}", user.actions);
    };
    assert_eq!(draft.file, PathBuf::from("/work/Fixture/Fixture.opj"));
    assert_eq!(draft.settings.templates, "parts");
    user.answer("project file: expected a file that can be written");
    assert!(user.shows("project file: expected a file that can be written"));
    assert!(user.widget(Role::Button, "Save").enabled);
    user.click(Role::Button, "Save");
    user.state.projects[0].settings.templates = "/work/Fixture/parts".into();
    user.answer("");
    assert!(!user.widget(Role::Button, "Save").enabled);
}

#[test]
fn a_new_project_starts_beside_the_active_project_or_in_the_home_folder() {
    let state = |projects| GuiCommandState {
        projects,
        ..Default::default()
    };
    let active = state(vec![project("Other", false), project("Fixture", true)]);
    assert_eq!(new_project_folder(&active, &FakeFolders), "/work/Fixture");
    assert_eq!(
        new_project_folder(&state(Vec::new()), &FakeFolders),
        "/home"
    );
}

#[test]
fn the_folder_browser_shows_the_folders_of_the_computer() {
    let mut user = ProjectsUser::new(Vec::new());
    user.click(Role::Button, "New");
    user.click(Role::Button, "Next");
    user.click(Role::Button, "Browse");
    user.click(Role::TreeItem, "Home");
    assert!(user.shows("Folder: /home") && !user.shows(".cache") && !user.shows("a.opd"));
    user.click(Role::TreeItem, "Designs");
    assert!(!user.widget(Role::Button, "Make New Folder").enabled);
    user.click(Role::Button, "OK");
    let chosen = Path::new("/home").join("Designs");
    assert!(user.shows(&chosen.display().to_string()));
    let file = chosen.join("New Project 1.opj");
    assert!(user.shows(&file.display().to_string()));
}

#[test]
fn a_folder_that_cannot_be_read_gives_its_cause_and_is_not_accepted() {
    let mut user = ProjectsUser::new(Vec::new());
    user.click(Role::Button, "New");
    user.click(Role::Button, "Next");
    user.click(Role::Button, "Browse");
    user.click(Role::TreeItem, "Locked");
    assert!(user.shows("folder \"/locked\": expected a readable folder"));
    assert!(!user.widget(Role::Button, "OK").enabled);
}

#[test]
fn apply_asks_for_the_selected_project_that_is_not_active() {
    let mut user = ProjectsUser::new(vec![project("Fixture", true), project("Other", false)]);
    user.click(Role::ListItem, "Other");
    assert!(user.actions.is_empty(), "a selection activates nothing");
    user.click(Role::Button, "Apply");
    let file = PathBuf::from("/work/Other/Other.opj");
    assert_eq!(user.actions, [GuiShellAction::OpenProject(file)]);
}

#[test]
fn browse_opens_a_file_window_that_can_be_canceled() {
    let mut user = ProjectsUser::new(vec![project("Fixture", true)]);
    user.click(Role::Button, "Browse");
    assert!(user.shows("Open Project"));
    let escape = |pressed| GuiInputEvent::Key {
        key: crate::GuiKey::Escape,
        pressed,
    };
    user.click(Role::Button, "Cancel");
    assert!(!user.shows("Open Project") && user.shows(PROJECTS_TITLE));
    user.frame(&[escape(true)]);
    user.frame(&[escape(false)]);
    assert!(!user.shows(PROJECTS_TITLE) && user.actions.is_empty());
}

#[test]
fn a_group_shows_the_rows_that_the_host_gives() {
    let mut fixture = project("Fixture", true);
    fixture.groups = vec![crate::GuiProjectGroup {
        label: "Options".into(),
        rows: vec!["Old Versions To Keep On Save = 4".into()],
    }];
    let mut user = ProjectsUser::new(vec![fixture]);
    user.dialog.expanded = [false, true, true, false];
    assert!(user.shows("Old Versions To Keep On Save = 4"));
    assert!(user.shows("(empty)"), "a group without rows says so");
}
