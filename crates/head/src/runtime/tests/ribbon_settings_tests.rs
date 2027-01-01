// SPDX-License-Identifier: GPL-2.0-only
//! The next start has the ribbon of the last session (#4405).

use super::{
    ribbon_area_tests::{bounds, click_on},
    sketch_tool_input_tests::{Runtime, frame},
    viewport_menu_tests::right_click,
};
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::MemoryDocumentFiles;
use std::path::Path;

const APPEARANCE: &str = "Ribbon Appearance";

fn started(options: &Path) -> Runtime {
    let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let mut rt = rt.with_prompt_prefs_path(Some(options.into())).unwrap();
    rt.handle_shell_action(&oblikovati_gui::GuiShellAction::NewPart);
    frame(&mut rt);
    frame(&mut rt);
    rt
}

fn open_appearance_list(rt: &mut Runtime) {
    let [left, top, right, bottom] = bounds(rt, "Modify panel").expect("the title of the panel");
    let title = [(left + right) / 2., (top + bottom) / 2.].map(|it| it as i32);
    right_click(rt, title);
    frame(rt);
    frame(rt);
    click_on(rt, APPEARANCE);
}

fn is_checked(rt: &Runtime, name: &str) -> Option<bool> {
    let mut widgets = rt.frame.accessible_widgets.iter();
    widgets.find(|it| it.label == name)?.checked
}

#[test]
fn the_second_session_has_the_ribbon_appearance_of_the_first_one() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    let mut first = started(&options);
    open_appearance_list(&mut first);
    assert_eq!(is_checked(&first, "Compact"), Some(false));
    click_on(&mut first, "Compact");
    drop(first);
    let mut second = started(&options);
    open_appearance_list(&mut second);
    assert_eq!(is_checked(&second, "Compact"), Some(true));
}

#[test]
fn a_wrong_ribbon_section_keeps_the_usual_ribbon_and_tells_why() {
    let _lease = crate::test_context::acquire();
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    std::fs::write(&options, "ribbon: \"<wrong\"\n").unwrap();
    let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let rt = rt.with_prompt_prefs_path(Some(options)).unwrap();
    let status = rt.status_message.to_lowercase();
    assert!(status.contains("ribbon"), "got {status:?}");
}
