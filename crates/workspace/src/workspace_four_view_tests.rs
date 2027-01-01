// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{CameraState, MemoryDocumentFiles, WorkspaceHost};
use oblikovati_api::wire::{METHOD_DOCUMENTS_CREATE, METHOD_VIEWS_LIST, ViewsResult};

fn views(ws: &mut Workspace<MemoryDocumentFiles>) -> ViewsResult {
    let reply = ws.handle(METHOD_VIEWS_LIST, b"{}").unwrap();
    serde_json::from_slice(&reply).unwrap()
}

#[test]
fn four_views_look_at_the_same_place_from_the_same_distance() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    ws.handle(METHOD_DOCUMENTS_CREATE, br#"{"type":"part","name":"P"}"#)
        .unwrap();
    *ws.camera_mut() = CameraState {
        eye: [1.0, 2.0, 8.0],
        target: [1.0, 2.0, 3.0],
        orthographic: true,
        ..CameraState::default()
    };
    ws.open_four_views().unwrap();
    let list = views(&mut ws).views.unwrap();
    let names: Vec<_> = list.iter().map(|it| it.name.as_str()).collect();
    assert_eq!(names, ["Perspective", "Top", "Front", "Right"]);
    let eyes = [
        [1.0, 2.0, 8.0],
        [1.0, 7.0, 3.0],
        [1.0, 2.0, 8.0],
        [6.0, 2.0, 3.0],
    ];
    for (view, eye) in list.iter().zip(eyes) {
        let at = &view.camera.eye;
        assert_eq!([at.x, at.y, at.z], eye, "{}", view.name);
    }
    assert!(!ws.camera().orthographic, "the first window is in front");
    assert_eq!(ws.named_windows().len(), 4);
    // The user moves the front window, and asks again.
    ws.camera_mut().eye = [1.0, 2.0, 13.0];
    ws.open_four_views().unwrap();
    assert_eq!(ws.camera().eye, [1.0, 2.0, 13.0]);
    assert_eq!(views(&mut ws).views.unwrap().len(), 4);
}
