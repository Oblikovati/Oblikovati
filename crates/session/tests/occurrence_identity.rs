// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for durable document-scoped assembly occurrence identities (#3986).
use oblikovati_api::{
    types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART, Matrix},
    wire::TransactionEventPayload,
};
use oblikovati_model::{
    assets::AssignmentReference,
    history::DocumentSnapshot,
    identity::{
        DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError,
        OccurrenceReference,
    },
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{
    TransactionObserver,
    files::FileWorkspace,
    workspace::{OpenActivation, WorkspaceObserver},
};
use std::path::Path;

#[derive(Default)]
struct NoopObserver;
impl TransactionObserver for NoopObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for NoopObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        true
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn saved(&mut self, _: u64) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn closed(&mut self, _: u64, _: Option<u64>) {}
}

struct SequentialGuids(u128);
impl GuidSource for SequentialGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

type TestWorkspace = FileWorkspace<NoopObserver, NoopObserver, MemoryDocumentFiles>;

fn new_workspace() -> (TestWorkspace, MemoryDocumentFiles, SequentialGuids) {
    let store = MemoryDocumentFiles::default();
    (
        FileWorkspace::new(NoopObserver, store.clone()),
        store,
        SequentialGuids(0),
    )
}

fn identity_matrix() -> Matrix {
    Matrix {
        cells: [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ],
    }
}

fn create_and_save(
    files: &mut TestWorkspace,
    guids: &mut SequentialGuids,
    path: &str,
    kind: oblikovati_api::types::DocumentType,
    name: &str,
) -> u64 {
    let package = DocumentPackage::empty(kind, name);
    let doc = files
        .create(Path::new(path), package, NoopObserver, "test", guids)
        .unwrap()
        .session_id;
    files.save(doc, "test", guids).unwrap();
    doc
}

fn place(files: &mut TestWorkspace, assembly: u64, component: u64, name: &str) -> u64 {
    files
        .place_occurrence(
            assembly,
            component,
            name,
            identity_matrix(),
            |_| Ok(()),
            |_, id| Ok::<u64, String>(id),
        )
        .unwrap()
}

#[test]
fn two_part_instances_keep_distinct_identities_across_reorder_rename_undo_and_reopen() {
    let (mut files, _, mut guids) = new_workspace();
    let part = create_and_save(
        &mut files,
        &mut guids,
        "/work/bolt.opd",
        DOCUMENT_PART,
        "Bolt",
    );
    let asm = create_and_save(
        &mut files,
        &mut guids,
        "/work/root.oad",
        DOCUMENT_ASSEMBLY,
        "Root",
    );
    let first_id = place(&mut files, asm, part, "Bolt:1");
    let second_id = place(&mut files, asm, part, "Bolt:2");
    assert_ne!(first_id, second_id);

    let generation = files.workspace().session(asm).unwrap().generation();
    let path_a = files
        .encode_occurrence_path(asm, &[(asm, generation, 0)])
        .unwrap();
    let path_b = files
        .encode_occurrence_path(asm, &[(asm, generation, 1)])
        .unwrap();
    assert_ne!(path_a, path_b);

    // Assign distinct occurrence-scoped appearances and clear only one.
    let body_a = AssignmentReference::for_occurrence("body-key", &path_a).unwrap();
    let body_b = AssignmentReference::for_occurrence("body-key", &path_b).unwrap();
    files
        .commands(asm)
        .unwrap()
        .run("Assign appearances", |snapshot, _| -> Result<(), String> {
            snapshot
                .assets
                .assignments
                .set_body_appearance(&body_a, "red")?;
            snapshot
                .assets
                .assignments
                .set_body_appearance(&body_b, "blue")?;
            Ok(())
        })
        .unwrap();

    // Reorder and rename occurrences; durable identities stay unchanged.
    files
        .commands(asm)
        .unwrap()
        .run("Reorder and rename", |snapshot, _| -> Result<(), String> {
            let rows = snapshot.assembly.as_mut().unwrap();
            rows.swap(0, 1);
            rows[0].name = "BoltRenamedSecond".into();
            rows[1].name = "BoltRenamedFirst".into();
            Ok(())
        })
        .unwrap();
    let resolved_a = files
        .resolve_occurrence_path(asm, &path_a.to_strings())
        .unwrap();
    let resolved_b = files
        .resolve_occurrence_path(asm, &path_b.to_strings())
        .unwrap();
    assert_eq!(
        (resolved_a.ordinal, resolved_a.occurrence_id),
        (1, first_id)
    );
    assert_eq!(
        (resolved_b.ordinal, resolved_b.occurrence_id),
        (0, second_id)
    );

    // Undo and redo preserve both identities.
    files.commands(asm).unwrap().undo().unwrap();
    assert_eq!(
        files
            .resolve_occurrence_path(asm, &path_a.to_strings())
            .unwrap()
            .ordinal,
        0
    );
    files.commands(asm).unwrap().redo().unwrap();
    assert_eq!(
        files
            .resolve_occurrence_path(asm, &path_a.to_strings())
            .unwrap()
            .ordinal,
        1
    );

    // Save and reopen: reordered IDs and occurrence-scoped appearance overrides survive.
    files.save(asm, "test", &mut guids).unwrap();
    files.close_discarding_changes(asm).unwrap();
    let reopened = files
        .open(
            Path::new("/work/root.oad"),
            NoopObserver,
            "test",
            &mut guids,
            OpenActivation::Activate,
        )
        .unwrap()
        .session_id();
    let after_a = files
        .resolve_occurrence_path(reopened, &path_a.to_strings())
        .unwrap();
    let after_b = files
        .resolve_occurrence_path(reopened, &path_b.to_strings())
        .unwrap();
    assert_eq!((after_a.ordinal, after_a.occurrence_id), (1, first_id));
    assert_eq!((after_b.ordinal, after_b.occurrence_id), (0, second_id));
    let assignments = &files
        .workspace()
        .session(reopened)
        .unwrap()
        .snapshot()
        .assets
        .assignments;
    assert_eq!(assignments.body_appearance_id(&body_a), Some("red"));
    assert_eq!(assignments.body_appearance_id(&body_b), Some("blue"));
    assert_eq!(
        body_a.parsed_occurrence_path().unwrap(),
        Some(path_a.clone())
    );

    // Clear appearance on instance A only; instance B stays blue.
    files
        .commands(reopened)
        .unwrap()
        .run("Clear appearance A", |snapshot, _| -> Result<(), String> {
            snapshot.assets.assignments.set_body_appearance(&body_a, "")
        })
        .unwrap();
    let assignments = &files
        .workspace()
        .session(reopened)
        .unwrap()
        .snapshot()
        .assets
        .assignments;
    assert_eq!(assignments.body_appearance_id(&body_a), None);
    assert_eq!(assignments.body_appearance_id(&body_b), Some("blue"));
}

#[test]
fn two_nested_assembly_placements_resolve_distinct_paths_and_rotate_identity_on_copy() {
    let (mut files, _, mut guids) = new_workspace();
    let leaf = create_and_save(
        &mut files,
        &mut guids,
        "/nested/leaf.opd",
        DOCUMENT_PART,
        "Leaf",
    );
    let sub = create_and_save(
        &mut files,
        &mut guids,
        "/nested/sub.oad",
        DOCUMENT_ASSEMBLY,
        "Sub",
    );
    let leaf_occ = place(&mut files, sub, leaf, "Leaf:1");
    files.save(sub, "test", &mut guids).unwrap();

    let root = create_and_save(
        &mut files,
        &mut guids,
        "/nested/root.oad",
        DOCUMENT_ASSEMBLY,
        "Root",
    );
    let sub_a = place(&mut files, root, sub, "Sub:1");
    let sub_b = place(&mut files, root, sub, "Sub:2");
    assert_ne!(sub_a, sub_b);

    let root_gen = files.workspace().session(root).unwrap().generation();
    let sub_gen = files.workspace().session(sub).unwrap().generation();
    let nested_a = files
        .encode_occurrence_path(root, &[(root, root_gen, 0), (sub, sub_gen, 0)])
        .unwrap();
    let nested_b = files
        .encode_occurrence_path(root, &[(root, root_gen, 1), (sub, sub_gen, 0)])
        .unwrap();
    assert_ne!(nested_a, nested_b);
    assert_eq!(nested_a.segments().len(), 2);
    assert_eq!(nested_a.leaf().occurrence_id(), leaf_occ);
    assert_eq!(nested_b.leaf().occurrence_id(), leaf_occ);

    let resolved_a = files
        .resolve_occurrence_path(root, &nested_a.to_strings())
        .unwrap();
    let resolved_b = files
        .resolve_occurrence_path(root, &nested_b.to_strings())
        .unwrap();
    assert_eq!(resolved_a.owner, sub);
    assert_eq!(resolved_b.owner, sub);
    assert_eq!(resolved_a.component_document, Some(leaf));
    assert_eq!(resolved_b.component_document, Some(leaf));
    assert_ne!(resolved_a.path, resolved_b.path);

    // Reject stale generation, missing occurrence, unqualified name, and wrong-document ref.
    assert!(
        files
            .encode_occurrence_path(root, &[(root, root_gen + 1, 0)])
            .is_err()
    );
    assert!(files.resolve_occurrence_path(root, &[]).is_err());
    assert!(
        files
            .resolve_occurrence_path(root, &["Sub:1".into()])
            .is_err()
    );
    let wrong_doc = OccurrenceReference::new(
        files.workspace().identity(sub).unwrap().internal_name,
        sub_a,
    )
    .unwrap()
    .to_string();
    assert!(files.resolve_occurrence_path(root, &[wrong_doc]).is_err());
    let missing_id =
        OccurrenceReference::new(files.workspace().identity(root).unwrap().internal_name, 99)
            .unwrap()
            .to_string();
    assert!(files.resolve_occurrence_path(root, &[missing_id]).is_err());

    // True document copy gets a new document GUID and rejects original root references.
    files.save(root, "test", &mut guids).unwrap();
    let copy_path = Path::new("/nested/root-copy.oad");
    files
        .save_copy(root, copy_path, None, "test", &mut guids)
        .unwrap();
    let copied = files
        .open(
            copy_path,
            NoopObserver,
            "test",
            &mut guids,
            OpenActivation::Activate,
        )
        .unwrap()
        .session_id();
    let copy_guid = files.workspace().identity(copied).unwrap().internal_name;
    let orig_guid = files.workspace().identity(root).unwrap().internal_name;
    assert_ne!(copy_guid, orig_guid);
    assert!(
        files
            .resolve_occurrence_path(copied, &nested_a.to_strings())
            .is_err()
    );
    let copied_ref = files.occurrence_reference(copied, sub_a).unwrap();
    assert_eq!(copied_ref.document(), copy_guid);
    assert_eq!(copied_ref.occurrence_id(), sub_a);
}

#[test]
fn legacy_go_schema_2_loads_and_malformed_schema_metadata_fails_closed() {
    let legacy_yaml = b"schemaVersion: 2\ndocumentType: 2\nmodel:\n  occurrences:\n    - name: Part:1\n      component: part.opd\n    - name: Part:2\n      component: part.opd\n";
    let (mut files, mut store, mut guids) = new_workspace();
    store
        .insert("/legacy/go.oad", legacy_yaml.to_vec())
        .unwrap();
    let opened = files
        .open(
            Path::new("/legacy/go.oad"),
            NoopObserver,
            "test",
            &mut guids,
            OpenActivation::Activate,
        )
        .unwrap()
        .session_id();
    assert_eq!(
        files
            .occurrence_reference(opened, 1)
            .unwrap()
            .occurrence_id(),
        1
    );
    assert_eq!(
        files
            .occurrence_reference(opened, 2)
            .unwrap()
            .occurrence_id(),
        2
    );

    // Schema-2 package with occurrenceIds is refused (fail-closed migration guard).
    let bad_schema2 = b"schemaVersion: 2\ndocumentType: 2\nmodel:\n  occurrences:\n    - name: Part:1\n      component: part.opd\n  occurrenceIds: [1]\n  occurrenceHighWater: 1\n";
    store
        .insert("/legacy/bad-s2.oad", bad_schema2.to_vec())
        .unwrap();
    assert!(
        files
            .open(
                Path::new("/legacy/bad-s2.oad"),
                NoopObserver,
                "test",
                &mut guids,
                OpenActivation::Activate,
            )
            .is_err()
    );

    // Schema-3 package with mismatched occurrenceIds length is refused.
    let bad_len = b"schemaVersion: 3\ndocumentType: 2\nmodel:\n  occurrences:\n    - name: Part:1\n      component: part.opd\n  occurrenceIds: [1, 2]\n  occurrenceHighWater: 2\n";
    store
        .insert("/legacy/bad-len.oad", bad_len.to_vec())
        .unwrap();
    assert!(
        files
            .open(
                Path::new("/legacy/bad-len.oad"),
                NoopObserver,
                "test",
                &mut guids,
                OpenActivation::Activate,
            )
            .is_err()
    );

    // Schema-3 package with duplicate occurrenceIds (ambiguous) is refused.
    let dup_ids = b"schemaVersion: 3\ndocumentType: 2\nmodel:\n  occurrences:\n    - name: Part:1\n      component: part.opd\n    - name: Part:2\n      component: part.opd\n  occurrenceIds: [1, 1]\n  occurrenceHighWater: 2\n";
    store
        .insert("/legacy/dup-ids.oad", dup_ids.to_vec())
        .unwrap();
    assert!(
        files
            .open(
                Path::new("/legacy/dup-ids.oad"),
                NoopObserver,
                "test",
                &mut guids,
                OpenActivation::Activate,
            )
            .is_err()
    );
}
