// SPDX-License-Identifier: GPL-2.0-only
//! Assembly producer lookup stays on the Express path and never blocks the owner (#4081, #4083).
use super::*;
use oblikovati_persistence::package::SavedAssemblyView;
use std::time::Instant;

fn stage_saved_express_assembly(owner: &mut TestOwner, producer_digest: String) -> String {
    let created = Client::new(owner.document_host())
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "Express assembly".into(),
            ..Default::default()
        })
        .unwrap();
    let path_str = document_fixture_path!("/memory/express-async.oad");
    let path = std::path::PathBuf::from(path_str);
    let view = SavedAssemblyView {
        version: SavedAssemblyView::VERSION,
        occurrences: Vec::new(),
        sources: Vec::new(),
        catalog_digest: owner.files.assembly_view_catalog_digest().unwrap(),
        producer_digest,
        chord_error: crate::part_scene::DISPLAY_MESH.chord_error,
        angular_error: crate::part_scene::DISPLAY_MESH.angular_error,
        triangles: Vec::new(),
    };
    owner
        .files
        .stage_assembly_view(created.id, &path, view)
        .unwrap();
    owner
        .files
        .save_as(created.id, &path, "test", &mut owner.guids)
        .unwrap();
    owner.files.close_discarding_changes(created.id).unwrap();
    path_str.to_owned()
}

#[test]
fn part_creation_does_not_hash_the_assembly_producer() {
    let (mut owner, awake) = owner();
    assert!(!owner.part_scenes.has_assembly_producer_digest());
    let document = create(&mut owner, &awake);
    assert!(!owner.part_scenes.has_assembly_producer_digest());
    assert_eq!(
        owner.documents().workspace().active_document(),
        Some(document)
    );
}

#[test]
fn express_open_requests_the_injected_assembly_producer() {
    let (mut owner, _) = owner();
    owner
        .part_scenes
        .set_test_producer_digest(Err("test producer unavailable".into()));
    let error = Client::new(owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: document_fixture_path!("/memory/missing.oad").into(),
            express: true,
            ..Default::default()
        })
        .unwrap_err();
    assert!(
        error.to_string().contains("test producer unavailable"),
        "{error}"
    );
}

#[test]
fn queued_express_open_defers_without_blocking_owner_or_unrelated_calls() {
    let digest = "a".repeat(64);
    let (mut owner, awake) = owner();
    let path = stage_saved_express_assembly(&mut owner, digest.clone());
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let digest_for_worker = digest.clone();
    owner.part_scenes.set_test_producer_loader(move || {
        let _ = release_rx.recv();
        Ok(digest_for_worker)
    });

    let express_caller = owner.caller();
    let express_path = path.clone();
    let express_worker = thread::spawn(move || {
        Client::new(express_caller)
            .documents()
            .open(&OpenDocumentArgs {
                full_document_name: express_path,
                visible: true,
                express: true,
                ..Default::default()
            })
    });
    awake.recv_timeout(Duration::from_secs(2)).unwrap();

    let started = Instant::now();
    let status = owner.poll(8).unwrap();
    assert!(started.elapsed() < Duration::from_millis(200));
    assert!(!status.pending);
    assert!(status.wake_after.is_some());
    assert!(owner.part_scenes.has_assembly_producer_digest());
    assert!(owner.part_scenes.assembly_producer_mut().is_pending());

    let list_caller = owner.caller();
    let list_worker = thread::spawn(move || Client::new(list_caller).documents().list());
    awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let list_status = owner.poll(8).unwrap();
    assert!(list_status.changed);
    let listed = list_worker.join().unwrap().unwrap();
    assert!(listed.documents.unwrap_or_default().is_empty());

    release_tx.send(()).unwrap();
    awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let done = owner.poll(8).unwrap();
    assert!(done.changed);
    let opened = express_worker.join().unwrap().unwrap();
    assert_eq!(
        owner.documents().workspace().active_document(),
        Some(opened.id)
    );
}

#[test]
fn queued_express_open_timeout_cancels_cleanly_before_producer_finishes() {
    let digest = "b".repeat(64);
    let observations = DesktopObservations::default();
    let files = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let (signal, awake) = mpsc::channel();
    let mut owner = DesktopOwner::new(
        files,
        OwnerThreadGuids::default(),
        observations,
        "alpha".into(),
        RecordedWake(signal),
        DesktopDispatchOptions {
            timeout: Duration::from_millis(80),
            ..Default::default()
        },
    );
    let path = stage_saved_express_assembly(&mut owner, digest.clone());
    let (release_tx, release_rx) = mpsc::channel::<()>();
    owner.part_scenes.set_test_producer_loader(move || {
        let _ = release_rx.recv();
        Ok(digest)
    });

    let caller = owner.caller();
    let worker = thread::spawn(move || {
        Client::new(caller).documents().open(&OpenDocumentArgs {
            full_document_name: path,
            visible: true,
            express: true,
            ..Default::default()
        })
    });
    awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let status = owner.poll(8).unwrap();
    assert!(!status.pending);

    let err = worker.join().unwrap().unwrap_err();
    assert!(err.to_string().contains("timed out"), "{err}");

    release_tx.send(()).unwrap();
    awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let _ = owner.poll(8).unwrap();
    assert!(owner.documents().workspace().documents().is_empty());
}

#[test]
fn gui_express_open_defers_and_propagates_success_and_error() {
    let digest = "c".repeat(64);
    let (mut owner, awake) = owner();
    let path = stage_saved_express_assembly(&mut owner, digest.clone());
    let (release_tx, release_rx) = mpsc::channel::<()>();
    owner.part_scenes.set_test_producer_loader(move || {
        let _ = release_rx.recv();
        Ok(digest)
    });

    let request = OpenDocumentArgs {
        full_document_name: path.clone(),
        visible: true,
        express: true,
        ..Default::default()
    };
    assert!(owner.open_document_from_gui(&request).unwrap());
    assert!(owner.documents().workspace().active_document().is_none());
    assert!(!owner.close_allowed().unwrap());
    assert!(owner.gui_document_loading().is_some());

    release_tx.send(()).unwrap();
    awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let status = owner.poll(8).unwrap();
    assert!(status.changed);
    assert!(owner.documents().workspace().active_document().is_some());
    assert!(matches!(
        owner.take_command_notice(),
        Some(DesktopCommandNotice::DocumentOpened { .. })
    ));

    let (mut err_owner, err_awake) = super::owner();
    let (err_tx, err_rx) = mpsc::channel::<()>();
    err_owner.part_scenes.set_test_producer_loader(move || {
        let _ = err_rx.recv();
        Err("async producer failed".into())
    });
    assert!(err_owner.open_document_from_gui(&request).unwrap());
    assert!(err_owner.gui_document_loading().is_some());
    err_tx.send(()).unwrap();
    err_awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let status = err_owner.poll(8).unwrap();
    assert!(status.changed);
    assert!(err_owner.gui_document_loading().is_none());
    assert!(matches!(
        err_owner.take_command_notice(),
        Some(DesktopCommandNotice::AuthoringFailed { cause }) if cause.contains("async producer failed")
    ));
}

#[cfg(target_os = "linux")]
#[test]
fn queued_express_open_with_real_executable_digest_does_not_block_owner() {
    let digest = crate::assembly_producer::current_executable_digest().unwrap();
    let (mut owner, awake) = owner();
    let path = stage_saved_express_assembly(&mut owner, digest);
    assert!(!owner.part_scenes.has_assembly_producer_digest());

    let caller = owner.caller();
    let worker = thread::spawn(move || {
        Client::new(caller).documents().open(&OpenDocumentArgs {
            full_document_name: path,
            visible: true,
            express: true,
            ..Default::default()
        })
    });
    awake.recv_timeout(Duration::from_secs(2)).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !worker.is_finished() {
        assert!(Instant::now() < deadline, "real Express open timed out");
        let tick = Instant::now();
        let status = owner.poll(8).unwrap();
        assert!(
            tick.elapsed() < Duration::from_millis(500),
            "owner poll blocked for {:?}",
            tick.elapsed()
        );
        if worker.is_finished() {
            break;
        }
        let wait = status.wake_after.unwrap_or(Duration::from_millis(25));
        let _ = awake.recv_timeout(wait);
    }
    let opened = worker.join().unwrap().unwrap();
    assert_eq!(
        owner.documents().workspace().active_document(),
        Some(opened.id)
    );
}
