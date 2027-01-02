// SPDX-License-Identifier: GPL-2.0-only
//! Windows of a document and the document that comes forward after a close (#4308).

use super::{host_caller::call, seq_guids::SeqGuids};
use oblikovati_api::{client::Client, wire::*};
use oblikovati_workspace::{MemoryDocumentFiles, ViewLooks, Workspace, WorkspaceHost};

type Files = Workspace<MemoryDocumentFiles>;

fn create_part(files: &mut Files, name: &str) -> u64 {
    let mut guids = SeqGuids::default();
    let client = Client::new(WorkspaceHost::new(files, &mut guids, "test"));
    let request = CreateDocumentArgs {
        type_: "part".into(),
        name: name.into(),
        ..Default::default()
    };
    client.documents().create(&request).unwrap().id
}

fn top_view() -> SetOrientationArgs {
    SetOrientationArgs {
        orientation: oblikovati_api::types::TOP_VIEW_ORIENTATION,
        ..Default::default()
    }
}

fn active(files: &Files) -> Option<u64> {
    files.active_document_id().map(|id| id.raw())
}

fn document(id: u64) -> oblikovati_foundation::DocumentId {
    oblikovati_foundation::DocumentId::new(id).unwrap()
}

#[test]
fn a_close_goes_back_to_the_document_used_before() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let first = create_part(&mut files, "First");
    let second = create_part(&mut files, "Second");
    files.set_active_document(document(first)).unwrap();
    let third = create_part(&mut files, "Third");
    files.close_document(document(third), true).unwrap();
    assert_eq!(active(&files), Some(first));
    files.close_document(document(first), true).unwrap();
    assert_eq!(active(&files), Some(second));
}

#[test]
fn a_window_keeps_its_number_when_another_one_closes() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let part = create_part(&mut files, "Bracket");
    assert!(files.document_windows().is_empty());
    let second = files.open_document_window().unwrap();
    let third = files.open_document_window().unwrap();
    files.close_document_window(second.id()).unwrap();
    let numbers: Vec<u32> = files
        .document_windows()
        .iter()
        .map(|it| it.number)
        .collect();
    assert_eq!(numbers, [1, 3]);
    assert!(files.document_windows()[1].active);
    files.close_document_window(part).unwrap();
    assert_eq!(files.document_windows(), [third]);
    let refused = files.close_document_window(third.id()).unwrap_err();
    assert!(refused.to_string().contains("expected view count > 1"));
}

#[test]
fn an_added_view_comes_forward_and_the_first_keeps_its_camera() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let part = create_part(&mut files, "Bracket");
    files.camera_mut().eye = [0., 0., 40.];
    let mut guids = SeqGuids::default();
    let client = Client::new(WorkspaceHost::new(&mut files, &mut guids, "test"));
    let add = AddViewArgs {
        document: part,
        copy_active_camera: true,
        ..Default::default()
    };
    assert!(client.views().add(&add).unwrap().active);
    client.view().set_orientation(&top_view()).unwrap();
    let back = ActivateViewArgs {
        document: part,
        index: 0,
    };
    client.views().activate(&back).unwrap();
    assert_eq!(files.camera().eye, [0., 0., 40.]);
}

/// The window behind the front one has a view too, because both can be on the screen (#4422).
#[test]
fn a_window_behind_the_front_one_shows_its_own_view() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let first = create_part(&mut files, "First");
    let second = create_part(&mut files, "Second");
    let mut camera = files.window_view(first).unwrap().0;
    camera.eye = [1., 2., 30.];
    files.set_window_camera(first, &camera).unwrap();
    assert_eq!(files.window_view(first).unwrap().0, camera);
    assert_ne!(files.window_view(second).unwrap().0, camera);
    let shown = files.window_display_snapshot(first).unwrap();
    assert_eq!((shown.title.as_str(), &shown.camera), ("First", &camera));
    assert_eq!(active(&files), Some(second));
    files.set_active_document(document(first)).unwrap();
    assert_eq!(files.camera(), &camera);
}

#[test]
fn two_windows_of_one_document_keep_two_cameras() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let first = create_part(&mut files, "Bracket");
    let second = files.open_document_window().unwrap().id();
    let mut camera = files.window_view(first).unwrap().0;
    camera.eye = [5., 5., 5.];
    camera.optics.hidden.curves = true;
    files.set_window_camera(first, &camera).unwrap();
    assert_eq!(files.window_view(first).unwrap().0, camera);
    assert!(!files.window_view(second).unwrap().0.optics.hidden.curves);
    assert_ne!(files.window_view(second).unwrap().0, camera);
    files.activate_document_window(first).unwrap();
    assert_eq!(files.camera(), &camera);
    assert!(files.window_view(second + 1).is_err());
}

/// One window can show a section with another vertical scale beside the usual view (#4405).
#[test]
fn two_windows_of_one_document_keep_their_own_scales() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let first = create_part(&mut files, "Bracket");
    files.camera_mut().optics.scales = Some([1.0, 5.0]);
    let second = files.open_document_window().unwrap().id();
    assert_eq!(files.camera().optics.scales, Some([1.0, 5.0]), "a copy");
    files.camera_mut().optics.scales = None;
    assert_eq!(
        files.window_view(first).unwrap().0.optics.scales,
        Some([1.0, 5.0])
    );
    files.activate_document_window(first).unwrap();
    assert_eq!(files.camera().optics.scales, Some([1.0, 5.0]));
    files.close_document_window(first).unwrap();
    assert!(files.camera().optics.is_usual());
    assert!(files.window_view(second).unwrap().0.optics.is_usual());
}

/// The precision is an option of the person: each window has it, and no document has a change (#4405).
#[test]
fn a_finer_picture_is_in_each_window_and_does_not_change_the_document() {
    let mut files = Files::new(MemoryDocumentFiles::default());
    let first = create_part(&mut files, "Ball");
    add_ball(&mut files);
    let count = |files: &mut Files, window: u64| {
        let shown = files.window_display_snapshot(window).unwrap();
        let triangles = shown.faces.iter().map(|face| face.triangles.len());
        (triangles.sum::<usize>(), shown.generation)
    };
    let (usual, generation) = count(&mut files, first);
    let second = files.open_document_window().unwrap().id();
    let chosen = |draw_precision| ViewLooks {
        draw_precision,
        ..ViewLooks::default()
    };
    files.keep_view_looks(chosen(1.0)).unwrap();
    let fine = count(&mut files, first);
    assert!(fine.0 > 2 * usual, "{fine:?} after {usual}");
    assert_eq!(count(&mut files, second), fine);
    files.keep_view_looks(chosen(0.5)).unwrap();
    assert_eq!(count(&mut files, second), (usual, generation));
    let refused = files.keep_view_looks(chosen(f64::NAN)).unwrap_err();
    assert!(
        refused.to_string().contains("draw precision [NaN]"),
        "{refused}"
    );
}

fn add_ball(files: &mut Files) {
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(files, &mut guids, "test");
    let args = serde_json::json!({"shape": "sphere", "radius": "3 cm"});
    let ball = serde_json::json!({"kind": "surfacePrimitive", "args": args});
    call(&host, METHOD_FEATURES_ADD, ball);
}
