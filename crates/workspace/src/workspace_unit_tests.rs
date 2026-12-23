// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests covering Workspace core: DesignProject, Preferences, SelectionEngine,
//! DomainEventBus, DocumentSession, OpenDocument, and OwnerDispatch/QueuedCaller.

use crate::{
    ApplicationOptions, DesignProject, DispatchWakeup, DomainEvent, DomainEventBus, OpenDocument,
    PollingDispatchWakeup, PresentationDocument, SelectionEngine, SelectionItem, SelectionKind,
    UiScale, Workspace, WorkspacePreferences, owner_dispatch,
};
use oblikovati_api::{Error, client::Caller};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{
    Document, DocumentGuid, DocumentId, DocumentKind, GuidSource, IdentityTransitionError,
};
use oblikovati_storage::MemoryDocumentFiles;
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

#[test]
fn design_project_resolves_relative_and_absolute_references_deterministically() {
    let mut project = DesignProject::new("Gearbox", "/proj");
    project.set_root("/proj/root");
    project.add_search_path("/proj/parts");
    project.add_search_path("/proj/parts");
    project.add_library_path("/proj/lib");
    project.add_template_path("/proj/templates");
    assert_eq!(project.name(), "Gearbox");
    assert_eq!(project.root(), Some(Path::new("/proj/root")));
    assert_eq!(project.search_paths().len(), 1);
    assert_eq!(project.library_paths().len(), 1);
    assert_eq!(project.template_paths().len(), 1);

    let rel = project.resolve_reference("shaft.opd", Some(Path::new("/proj/asm")));
    assert_eq!(rel.requested, "shaft.opd");
    assert_eq!(rel.candidates[0], Path::new("/proj/asm/shaft.opd"));
    assert_eq!(rel.candidates[1], Path::new("/proj/root/shaft.opd"));
    assert_eq!(rel.candidates[2], Path::new("/proj/parts/shaft.opd"));
    assert_eq!(rel.candidates[3], Path::new("/proj/lib/shaft.opd"));

    let abs = project.resolve_reference("/abs/part.opd", None);
    assert_eq!(abs.candidates, vec![Path::new("/abs/part.opd")]);
}

#[test]
fn workspace_preferences_validate_themes_ui_scale_and_defaults() {
    let mut prefs = WorkspacePreferences::default();
    assert_eq!(prefs.themes.active().name(), "Dark");
    prefs.themes.duplicate("Light", "Solar").unwrap();
    assert_eq!(prefs.themes.active().name(), "Solar");
    assert!(!prefs.themes.set_active("missing"));

    assert_eq!(UiScale::default().factor(), 1.0);
    assert_eq!(UiScale::new(1.5).unwrap().factor(), 1.5);
    assert!(UiScale::new(0.1).is_err());
    assert!(UiScale::new(9.0).is_err());
    assert!(UiScale::new(f64::NAN).is_err());
    assert_eq!(ApplicationOptions::default().undo_depth, 128);
    assert!(prefs.builtin_assets.materials().ordered().next().is_some());
}

#[test]
fn selection_engine_respects_ambient_mode_and_active_tool_filters() {
    let doc = DocumentId::new(1).unwrap();
    let mut engine = SelectionEngine::new();
    let face = SelectionItem {
        document: doc,
        kind: SelectionKind::Face,
        reference_key: "face:1".into(),
        label: "Top Face".into(),
    };
    let edge = SelectionItem {
        document: doc,
        kind: SelectionKind::Edge,
        reference_key: "edge:1".into(),
        label: "Edge 1".into(),
    };
    assert!(engine.is_empty());
    assert!(engine.select_single(face.clone()));
    assert!(engine.toggle(edge.clone()));
    assert_eq!(engine.items().len(), 2);
    assert!(engine.toggle(edge.clone()));
    assert_eq!(engine.items().len(), 1);

    engine.set_filter(Some(SelectorKind::Edge));
    assert_eq!(engine.active_filter(), Some(SelectorKind::Edge));
    assert!(!engine.select_single(face.clone()));
    assert!(engine.toggle(face.clone()));
    assert!(!engine.toggle(face));
    assert!(engine.select_single(edge));
    assert!(engine.remove_document(doc));
    assert!(!engine.clear());

    for (kind, filter, expected) in [
        (SelectionKind::Profile, SelectorKind::Profile, true),
        (SelectionKind::Plane, SelectorKind::WorkPlane, true),
        (SelectionKind::Axis, SelectorKind::Axis, true),
        (SelectionKind::Occurrence, SelectorKind::Body, true),
        (SelectionKind::WorkPoint, SelectorKind::Vertex, true),
        (
            SelectionKind::SketchEntity,
            SelectorKind::SketchEntity,
            true,
        ),
        (SelectionKind::DrawingView, SelectorKind::AnyEntity, true),
        (SelectionKind::DrawingView, SelectorKind::Face, false),
    ] {
        assert_eq!(kind.matches_filter(filter), expected);
    }
}

#[test]
fn domain_event_bus_and_document_lifecycle_cover_all_four_kinds() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let mut sub = ws.events().subscribe();
    assert_eq!(sub.cursor(), 0);

    let p = ws
        .create_document(DocumentKind::Part, "P1", "1.0", &mut guids)
        .unwrap();
    let a = ws
        .create_document(DocumentKind::Assembly, "A1", "1.0", &mut guids)
        .unwrap();
    let d = ws
        .create_document(DocumentKind::Drawing, "D1", "1.0", &mut guids)
        .unwrap();
    let r = ws
        .create_document(DocumentKind::Presentation, "R1", "1.0", &mut guids)
        .unwrap();
    assert_eq!(ws.active_document_id(), Some(r));
    ws.set_active_document(p).unwrap();
    ws.set_active_document(p).unwrap();

    let item = SelectionItem {
        document: p,
        kind: SelectionKind::Body,
        reference_key: "body:1".into(),
        label: "Body 1".into(),
    };
    assert!(ws.select_single(item));
    assert!(ws.clear_selection());
    assert!(!ws.clear_selection());

    let mut pres = PresentationDocument::new(r, "R1");
    let _ = pres.parameters_mut();
    let _ = pres.assets_mut();
    assert!(pres.on_parameters_changed(&[]).is_ok());
    assert!(pres.generation() > 1);
    assert!(ws.document(r).unwrap().parameters().is_some());
    assert!(ws.document(r).unwrap().assets().is_some());
    assert!(ws.document(d).unwrap().parameters().is_none());
    assert!(ws.document(d).unwrap().assets().is_none());

    ws.save_document_as(p, Path::new("/p.opd"), "1.0", &mut guids)
        .unwrap();
    ws.save_document(p, "1.0", &mut guids).unwrap();
    ws.save_document_as(a, Path::new("/a.oad"), "1.0", &mut guids)
        .unwrap();
    ws.save_document_as(d, Path::new("/d.odd"), "1.0", &mut guids)
        .unwrap();
    ws.save_document_as(r, Path::new("/r.ord"), "1.0", &mut guids)
        .unwrap();

    assert!(ws.close_document(a, false).is_ok());
    let reopened = ws
        .open_document(Path::new("/a.oad"), "1.0", &mut guids)
        .unwrap();
    assert_eq!(
        ws.document(reopened).unwrap().kind(),
        DocumentKind::Assembly
    );
    assert!(ws.close_document(p, true).is_ok());

    let drained = ws.events().drain_for(&mut sub);
    assert!(
        drained
            .iter()
            .any(|e| matches!(e, DomainEvent::DocumentOpened { .. }))
    );
    assert!(
        drained
            .iter()
            .any(|e| matches!(e, DomainEvent::DocumentClosed { .. }))
    );
    assert!(
        drained
            .iter()
            .any(|e| matches!(e, DomainEvent::SelectionChanged { .. }))
    );
    let mut replay = ws.events().subscribe_from_start();
    assert_eq!(
        ws.events().drain_for(&mut replay).len(),
        ws.events().events().len()
    );
    ws.events_mut().clear();
    assert!(ws.events().events().is_empty());

    let mut bus = DomainEventBus::new();
    bus.publish(DomainEvent::CommandStarted {
        command_id: "Create.Extrude".into(),
    });
    assert_eq!(bus.events().len(), 1);
    assert!(!ws.router().search_operations("extrude").is_empty());
    let _ = OpenDocument::Presentation;
}

struct EchoCaller;
impl Caller for EchoCaller {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        if method == "panic" {
            panic!("intentional test panic");
        }
        Ok(request.to_vec())
    }
}

struct CountingWake(Arc<AtomicUsize>, Arc<AtomicBool>);
impl DispatchWakeup for CountingWake {
    fn wake(&self) -> Result<(), String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        if self.1.load(Ordering::SeqCst) {
            return Err("wake refused".into());
        }
        Ok(())
    }
}

#[test]
fn owner_dispatch_enforces_worker_thread_queue_timeout_deferral_and_panic_containment() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let fail_wake = Arc::new(AtomicBool::new(false));
    let (mut owner, caller) = owner_dispatch(
        2,
        Duration::from_millis(80),
        CountingWake(Arc::clone(&wakes), Arc::clone(&fail_wake)),
    );
    assert!(caller.call("reentry", b"{}").is_err());
    assert!(caller.in_progress().unwrap().is_none());
    assert!(owner.in_progress().unwrap().is_none());
    assert!(caller.wake().is_ok());

    let c1 = caller.clone();
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        tx.send(()).unwrap();
        c1.call("echo", b"hello")
    });
    rx.recv().unwrap();
    while owner.pending().unwrap() == 0 {
        thread::yield_now();
    }
    assert_eq!(owner.drain_ready(4, &EchoCaller, |_, _| false).unwrap(), 0);
    assert_eq!(owner.drain(0, &EchoCaller).unwrap(), 1);
    assert_eq!(worker.join().unwrap().unwrap(), b"hello");
    assert!(wakes.load(Ordering::SeqCst) >= 1);

    let c2 = caller.clone();
    let timed_out = thread::spawn(move || c2.call("slow", b"x")).join().unwrap();
    assert!(timed_out.unwrap_err().0.contains("timed out"));

    let c3 = caller.clone();
    let panic_worker = thread::spawn(move || c3.call("panic", b""));
    while owner.pending().unwrap() == 0 {
        thread::yield_now();
    }
    assert_eq!(owner.drain(1, &EchoCaller).unwrap(), 1);
    assert!(
        panic_worker
            .join()
            .unwrap()
            .unwrap_err()
            .0
            .contains("panicked")
    );

    let c4 = caller.clone();
    let after_close = thread::spawn(move || c4.call("after", b"")).join().unwrap();
    assert!(after_close.unwrap_err().0.contains("closed"));
    owner.close();
    let _ = PollingDispatchWakeup.wake();
}

#[test]
fn new_documents_default_to_isometric_and_saved_documents_restore_latest_camera() {
    use crate::CameraState;
    use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
    use oblikovati_storage::{PackageFileReader as _, RawDocumentPackage};

    let mut guids = SeqGuids(900);
    let mut ws = Workspace::new(MemoryDocumentFiles::default());

    // New Part defaults to isometric camera.
    let part_id = ws
        .create_document(DocumentKind::Part, "PartA", "0.170.0", &mut guids)
        .unwrap();
    assert_eq!(*ws.camera(), CameraState::default());

    // Move camera on PartA and save it.
    let custom_part = CameraState {
        eye: [18.0, 5.0, 22.0],
        target: [1.0, 2.0, 3.0],
        up: [0.0, 1.0, 0.0],
        fov_degrees: 35.0,
        orthographic: false,
    };
    *ws.camera_mut() = custom_part.clone();
    ws.state.set_camera_projection(PERSPECTIVE_PROJECTION);
    ws.save_document_as(part_id, Path::new("/cam_part.opd"), "0.170.0", &mut guids)
        .unwrap();

    // Creating a new Assembly resets the active camera to isometric default.
    let asm_id = ws
        .create_document(DocumentKind::Assembly, "AsmA", "0.170.0", &mut guids)
        .unwrap();
    assert_eq!(*ws.camera(), CameraState::default());
    assert_eq!(ws.state.camera_projection(), ORTHOGRAPHIC_PROJECTION);

    // Move camera on Assembly and save it.
    let custom_asm = CameraState {
        eye: [-14.0, 19.0, 7.0],
        target: [0.0, -1.0, 2.0],
        up: [0.0, 1.0, 0.0],
        fov_degrees: 50.0,
        orthographic: true,
    };
    *ws.camera_mut() = custom_asm.clone();
    ws.save_document_as(asm_id, Path::new("/cam_asm.oad"), "0.170.0", &mut guids)
        .unwrap();

    // Close both, then re-open saved Part and Assembly: each restores its latest saved camera.
    ws.close_document(asm_id, true).unwrap();
    ws.close_document(part_id, true).unwrap();

    let reopened_part = ws
        .open_document(Path::new("/cam_part.opd"), "0.170.0", &mut guids)
        .unwrap();
    assert_eq!(ws.camera().eye, custom_part.eye);
    assert_eq!(ws.camera().target, custom_part.target);
    assert_eq!(ws.camera().up, custom_part.up);
    assert!((ws.camera().fov_degrees - custom_part.fov_degrees).abs() < 1e-9);
    assert!(!ws.camera().orthographic);
    assert_eq!(ws.state.camera_projection(), PERSPECTIVE_PROJECTION);

    let reopened_asm = ws
        .open_document(Path::new("/cam_asm.oad"), "0.170.0", &mut guids)
        .unwrap();
    assert_eq!(ws.camera().eye, custom_asm.eye);
    assert_eq!(ws.camera().target, custom_asm.target);
    assert!((ws.camera().fov_degrees - custom_asm.fov_degrees).abs() < 1e-9);
    assert!(ws.camera().orthographic);
    assert_eq!(ws.state.camera_projection(), ORTHOGRAPHIC_PROJECTION);
    ws.close_document(reopened_asm, true).unwrap();
    ws.close_document(reopened_part, true).unwrap();

    // Opening a pre-existing file with NO saved camera defaults to isometric.
    let legacy = RawDocumentPackage::empty(DocumentKind::Part, "LegacyNoCam")
        .encode()
        .unwrap();
    ws.files_mut()
        .insert(Path::new("/legacy_no_cam.opd"), legacy)
        .unwrap();
    let legacy_id = ws
        .open_document(Path::new("/legacy_no_cam.opd"), "0.170.0", &mut guids)
        .unwrap();
    assert_eq!(*ws.camera(), CameraState::default());
    assert_eq!(ws.state.camera_projection(), ORTHOGRAPHIC_PROJECTION);
    ws.close_document(legacy_id, true).unwrap();

    // Drawings do not persist a 3D viewport camera.
    let drawing_id = ws
        .create_document(DocumentKind::Drawing, "Sheet1", "0.170.0", &mut guids)
        .unwrap();
    ws.save_document_as(drawing_id, Path::new("/sheet.odd"), "0.170.0", &mut guids)
        .unwrap();
    let drawing_bytes = ws.files.read(Path::new("/sheet.odd")).unwrap();
    let drawing_pkg = RawDocumentPackage::decode(&drawing_bytes).unwrap();
    assert_eq!(drawing_pkg.restore_saved_camera().unwrap(), None);
}

#[test]
fn untouched_new_document_is_clean_until_edited() {
    let mut guids = SeqGuids(500);
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let id = ws
        .create_document(DocumentKind::Part, "FreshPart", "0.170.0", &mut guids)
        .unwrap();
    assert!(!ws.document(id).unwrap().is_dirty());
    ws.document_mut(id)
        .unwrap()
        .set_display_name("EditedPart".to_owned());
    assert!(ws.document(id).unwrap().is_dirty());
}

/// The part codec gave every opened part the identifier 1. A second part then answered with the
/// identifier of another document, and its panels and its work features were refused.
#[test]
fn an_opened_document_has_the_identifier_of_its_workspace_entry() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let kinds = [
        (DocumentKind::Part, "/first.opd"),
        (DocumentKind::Part, "/second.opd"),
        (DocumentKind::Assembly, "/third.oad"),
        (DocumentKind::Drawing, "/fourth.odd"),
        (DocumentKind::Presentation, "/fifth.ord"),
    ];
    for (kind, path) in kinds {
        let id = ws.create_document(kind, "D", "1.0", &mut guids).unwrap();
        ws.save_document_as(id, Path::new(path), "1.0", &mut guids)
            .unwrap();
        ws.close_document(id, true).unwrap();
        let reopened = ws
            .open_document(Path::new(path), "1.0", &mut guids)
            .unwrap();
        assert_eq!(ws.document(reopened).unwrap().id(), reopened, "{path}");
    }
}
