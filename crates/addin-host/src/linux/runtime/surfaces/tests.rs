// SPDX-License-Identifier: GPL-2.0-only
//! Only the panels of the stopped add-in go away.

use super::*;

#[derive(Default)]
struct RecordingDesktop(Mutex<Vec<(String, String)>>);

impl Caller for RecordingDesktop {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let request = String::from_utf8(request.to_vec()).unwrap();
        self.0.lock().unwrap().push((method.to_owned(), request));
        Err(Error("the person closed it".into()))
    }
}

#[test]
fn a_stopped_addin_leaves_no_panel() {
    let surfaces = OwnedSurfaces::default();
    let window = br#"{"window":{"id":"results"}}"#;
    surfaces.note(Some("cam"), METHOD_DOCKABLE_WINDOWS_SET, (window, b"{}"));
    surfaces.note(Some("cam"), METHOD_DOCKABLE_WINDOWS_SET, (window, b"{}"));
    let bolt = br#"{"panel":{"id":"bolt"}}"#;
    surfaces.note(Some("cam"), METHOD_TASK_PANEL_SHOW, (bolt, b"{}"));
    surfaces.note(
        Some("fea"),
        METHOD_DIALOGS_SHOW_MODAL,
        (br#"{"dialog":{"id":"setup"}}"#, b"{}"),
    );
    surfaces.note(
        Some("cam"),
        METHOD_DOCUMENTS_CREATE,
        (br#"{"window":{"id":"none"}}"#, b"{}"),
    );
    let desktop = RecordingDesktop::default();
    surfaces.remove("cam", &desktop);
    surfaces.remove("cam", &desktop);
    let calls = desktop.0.lock().unwrap().clone();
    let expected = [
        (METHOD_DOCKABLE_WINDOWS_DELETE, r#"{"id":"results"}"#),
        (METHOD_TASK_PANEL_CLOSE, r#"{"id":"bolt"}"#),
    ];
    let expected = expected.map(|(method, request)| (method.to_owned(), request.to_owned()));
    assert_eq!(calls, expected);
}

#[test]
fn a_stopped_addin_leaves_no_toolbar_and_gives_its_graphics_to_the_owner() {
    let surfaces = OwnedSurfaces::default();
    let shown = [
        (
            METHOD_CLIENT_GRAPHICS_SET,
            r#"{"clientId":"mesh","nodes":[]}"#,
        ),
        (
            METHOD_CLIENT_GRAPHICS_SET_LEGEND,
            r#"{"legend":{"id":"s"}}"#,
        ),
        (METHOD_INTERACTION_GRAPHICS_UPDATE, r#"{"lane":"overlay"}"#),
        (METHOD_MINI_TOOLBAR_SET, r#"{"toolbar":{"id":"tools"}}"#),
        (METHOD_CLIENT_GRAPHICS_SET, "{}"),
        (METHOD_BROWSER_SET_PANE, r#"{"pane":{"id":"cam"}}"#),
        (
            METHOD_UI_SET_CONTEXT_MENU,
            r#"{"addin":"fea","kind":"body","items":[1]}"#,
        ),
        (METHOD_TRIAD_SHOW, r#"{"triad":{}}"#),
        (METHOD_MANIPULATORS_SET, r#"{"id":"depth"}"#),
    ];
    for (method, request) in shown {
        surfaces.note(Some("fea"), method, (request.as_bytes(), b"{}"));
    }
    let desktop = RecordingDesktop::default();
    let left = surfaces.remove("fea", &desktop);
    let mut expected = AddInLeavings::default();
    for (method, request) in shown {
        let request = serde_json::from_str(request).unwrap();
        expected.note(Some("fea"), method, &request);
    }
    assert_eq!(left, expected);
    assert!(!left.is_empty());
    assert!(surfaces.remove("fea", &desktop).is_empty());
    let calls = desktop.0.lock().unwrap().clone();
    let expected = [
        (METHOD_BROWSER_DELETE_PANE, r#"{"id":"cam"}"#),
        (METHOD_MANIPULATORS_REMOVE, r#"{"id":"depth"}"#),
        (METHOD_MINI_TOOLBAR_REMOVE, r#"{"id":"tools"}"#),
        (METHOD_TRIAD_HIDE, "{}"),
        (
            METHOD_UI_SET_CONTEXT_MENU,
            r#"{"addin":"fea","items":[],"kind":"body"}"#,
        ),
    ];
    let expected = expected.map(|(method, request)| (method.to_owned(), request.to_owned()));
    assert_eq!(calls, expected);
}

/// Note `(owner, method, request, reply)` for each call, and return what the end of `stopped`
/// closes and leaves.
fn end_of(
    stopped: &str,
    calls: &[(Option<&str>, &str, &str, &str)],
) -> (Vec<(String, String)>, AddInLeavings) {
    let surfaces = OwnedSurfaces::default();
    for (owner, method, request, reply) in calls {
        surfaces.note(*owner, method, (request.as_bytes(), reply.as_bytes()));
    }
    let desktop = RecordingDesktop::default();
    let left = surfaces.remove(stopped, &desktop);
    (desktop.0.into_inner().unwrap(), left)
}

const REPLACED: [(&str, &str); 9] = [
    (METHOD_DOCKABLE_WINDOWS_SET, r#"{"window":{"id":"a"}}"#),
    (METHOD_TASK_PANEL_SHOW, r#"{"panel":{"id":"a"}}"#),
    (METHOD_DIALOGS_SHOW_MODAL, r#"{"dialog":{"id":"a"}}"#),
    (METHOD_MINI_TOOLBAR_SET, r#"{"toolbar":{"id":"a"}}"#),
    (METHOD_BROWSER_SET_PANE, r#"{"pane":{"id":"a"}}"#),
    (METHOD_MANIPULATORS_SET, r#"{"id":"a"}"#),
    (METHOD_TRIAD_SHOW, r#"{"triad":{}}"#),
    (METHOD_PROMPTS_SHOW, r#"{"id":"a"}"#),
    (
        METHOD_UI_SET_CONTEXT_MENU,
        r#"{"addin":"x","kind":"body","items":[1]}"#,
    ),
];

/// The end of the first add-in once closed the surface that the second one had replaced.
#[test]
fn a_surface_belongs_to_the_last_addin_that_showed_it() {
    for (method, request) in REPLACED {
        let calls = ["first", "second"].map(|owner| (Some(owner), method, request, "{}"));
        let (closed, left) = end_of("first", &calls);
        assert!(closed.is_empty() && left.is_empty(), "{method}: {closed:?}");
        let (closed, left) = end_of("second", &calls);
        let count = closed.len() + usize::from(!left.is_empty());
        assert_eq!(count, 1, "{method}");
    }
}

#[test]
fn a_surface_that_no_addin_shows_stays() {
    for (method, request) in REPLACED {
        let calls = [Some("first"), None].map(|owner| (owner, method, request, "{}"));
        let (closed, left) = end_of("first", &calls);
        assert!(closed.is_empty() && left.is_empty(), "{method}: {closed:?}");
    }
}

#[test]
fn a_surface_that_the_addin_closed_has_no_owner() {
    let closings = [
        (METHOD_DOCKABLE_WINDOWS_DELETE, r#"{"id":"a"}"#),
        (METHOD_TASK_PANEL_CLOSE, r#"{"id":"a"}"#),
        (METHOD_DIALOGS_CLOSE_MODAL, r#"{"id":"a"}"#),
        (METHOD_MINI_TOOLBAR_REMOVE, r#"{"id":"a"}"#),
        (METHOD_BROWSER_DELETE_PANE, r#"{"id":"a"}"#),
        (METHOD_MANIPULATORS_REMOVE, r#"{"id":"a"}"#),
        (METHOD_TRIAD_HIDE, "{}"),
    ];
    for ((shows, request), (closes, id)) in REPLACED.into_iter().zip(closings) {
        let owner = Some("cam");
        let calls = [(owner, shows, request, "{}"), (owner, closes, id, "{}")];
        let (closed, _) = end_of("cam", &calls);
        assert!(closed.is_empty(), "{closes}: {closed:?}");
    }
    let menu = |items| format!(r#"{{"addin":"x","kind":"body","items":{items}}}"#);
    let (full, empty) = (menu("[1]"), menu("[]"));
    let set = METHOD_UI_SET_CONTEXT_MENU;
    let calls = [&full, &empty].map(|request| (Some("cam"), set, request.as_str(), "{}"));
    assert!(end_of("cam", &calls).0.is_empty());
}

/// The host gives the number of a progress bar, thus only its reply names the bar.
#[test]
fn a_stopped_addin_ends_its_open_progress_bars() {
    let begin = METHOD_PROGRESS_BEGIN;
    let calls = [
        (Some("cam"), begin, r#"{"steps":4}"#, r#"{"id":1}"#),
        (Some("cam"), begin, r#"{"steps":4}"#, r#"{"id":2}"#),
        (Some("fea"), begin, r#"{"steps":4}"#, r#"{"id":3}"#),
        (Some("cam"), METHOD_PROGRESS_END, r#"{"id":1}"#, "{}"),
    ];
    let expected = (METHOD_PROGRESS_END.to_owned(), r#"{"id":2}"#.to_owned());
    assert_eq!(end_of("cam", &calls).0, [expected]);
}

/// The contract cannot close these, thus the owner of the documents gets them.
#[test]
fn a_stopped_addin_gives_its_questions_and_tips_to_the_owner() {
    let calls = [
        (METHOD_BALLOON_TIP_REGISTER, r#"{"id":"tip"}"#),
        (METHOD_DIALOGS_SHOW_FILE_DIALOG, r#"{"id":"open"}"#),
        (METHOD_PROMPTS_SHOW, r#"{"id":"save"}"#),
    ];
    let calls = calls.map(|(method, request)| (Some("cam"), method, request, "{}"));
    let (closed, left) = end_of("cam", &calls);
    assert!(closed.is_empty(), "{closed:?}");
    let mut expected = AddInLeavings::default();
    for (owner, method, request, _) in calls {
        expected.note(owner, method, &serde_json::from_str(request).unwrap());
    }
    assert!(!left.is_empty());
    assert_eq!(left, expected);
}
