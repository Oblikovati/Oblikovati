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
    surfaces.note("cam", METHOD_DOCKABLE_WINDOWS_SET, window);
    surfaces.note("cam", METHOD_DOCKABLE_WINDOWS_SET, window);
    surfaces.note("cam", METHOD_TASK_PANEL_SHOW, br#"{"panel":{"id":"bolt"}}"#);
    surfaces.note(
        "fea",
        METHOD_DIALOGS_SHOW_MODAL,
        br#"{"dialog":{"id":"setup"}}"#,
    );
    surfaces.note(
        "cam",
        METHOD_DOCUMENTS_CREATE,
        br#"{"window":{"id":"none"}}"#,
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
        surfaces.note("fea", method, request.as_bytes());
    }
    let desktop = RecordingDesktop::default();
    let left = surfaces.remove("fea", &desktop);
    let mut expected = GraphicsOwners::default();
    for (method, request) in shown {
        let request = serde_json::from_str(request).unwrap();
        expected.note("fea".to_owned(), method, &request);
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
