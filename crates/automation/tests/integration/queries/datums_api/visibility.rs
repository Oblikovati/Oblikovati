// SPDX-License-Identifier: GPL-2.0-only
//! Typed visibility commands preserve datum identity and history.
use super::*;
use oblikovati_model::origin_visibility::OriginItem;

fn set(
    files: &mut DiscoveryWorkspace,
    source: &mut QueryGuids,
    key: &str,
    visible: bool,
) -> Result<OKResult, oblikovati_api::Error> {
    Client::new(FileHost::new(files, source, "test"))
        .work_features()
        .set_visible(&SetWorkFeatureVisibleArgs {
            ref_: key.into(),
            visible,
        })
}

fn flags(files: &DiscoveryWorkspace, document: u64) -> Vec<bool> {
    files
        .workspace()
        .session(document)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .map(|feature| feature.is_visible())
        .collect()
}

#[test]
fn point_axis_and_plane_visibility_are_idempotent_undoable_and_saved() {
    assert!(DATUM_COMMAND_METHODS.contains(&METHOD_WORK_FEATURES_SET_VISIBLE));
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let point = create_point(&mut files, &mut source, [1., 2., 3.], true);
    let axis = create_line(&mut files, &mut source);
    let plane = super::planes::fixed(&mut files, &mut source, false, true);
    let before = files
        .workspace()
        .session(document)
        .unwrap()
        .snapshot()
        .clone();
    for key in [&point.ref_, &axis.ref_, &plane.ref_] {
        assert!(set(&mut files, &mut source, key, false).unwrap().ok);
    }
    assert_eq!(flags(&files, document), [false, false, false]);
    let unchanged = owner_revision(&files, document);
    assert!(set(&mut files, &mut source, &plane.ref_, false).unwrap().ok);
    assert_eq!(owner_revision(&files, document), unchanged);
    files.commands(document).unwrap().undo().unwrap();
    assert_eq!(flags(&files, document), [false, false, true]);
    files.commands(document).unwrap().redo().unwrap();
    assert_eq!(flags(&files, document), [false, false, false]);
    assert_datum_metadata_unchanged(&files, document, &before);
    let saved = files
        .workspace()
        .session(document)
        .unwrap()
        .snapshot()
        .work_geometry
        .clone();
    let reopened =
        reopen_with_observer(&mut files, document, &mut source, QueryObserver::default());
    assert_eq!(flags(&files, reopened), [false, false, false]);
    assert!(
        files
            .workspace()
            .session(reopened)
            .unwrap()
            .snapshot()
            .work_geometry
            .same_work_geometry_recipe(&saved)
    );
    assert_eq!(point_rows(&files, true)[1].ref_, point.ref_);
    assert!(!point_rows(&files, true)[1].visible);
    assert_eq!(super::planes::plane_rows(&files, true)[3].ref_, plane.ref_);
    assert!(!super::planes::plane_rows(&files, true)[3].visible);
}

fn assert_datum_metadata_unchanged(
    files: &DiscoveryWorkspace,
    document: u64,
    before: &oblikovati_model::history::DocumentSnapshot,
) {
    let now = files.workspace().session(document).unwrap().snapshot();
    for (old, current) in before
        .work_geometry
        .features()
        .iter()
        .zip(now.work_geometry.features())
    {
        assert_eq!(old.id(), current.id());
        assert_eq!(old.name(), current.name());
        assert_eq!(old.definition(), current.definition());
        assert_eq!(old.is_construction_datum(), current.is_construction_datum());
    }
}

#[test]
fn missing_and_malformed_references_are_refused_without_mutation() {
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    create_point(&mut files, &mut source, [0., 0., 0.], false);
    let before = owner_revision(&files, document);
    for key in [
        "",
        "datum/v1/0",
        "datum/v1/999",
        "datum/v2/not-a-guid/1",
        "plane/1",
        "origin/plane/bad",
    ] {
        assert!(set(&mut files, &mut source, key, false).is_err(), "{key}");
    }
    assert_eq!(owner_revision(&files, document), before);
    assert_eq!(flags(&files, document), [true]);
}

#[test]
fn visibility_refuses_a_live_non_datum_feature() {
    use oblikovati_model::feature::{
        AuthoredFeature,
        part::{DeleteBodyDefinition, PartFeatureDefinition},
    };
    use oblikovati_model::identity::SemanticReferenceName;
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    create_point(&mut files, &mut source, [0., 0., 0.], false);
    let guid = files.workspace().identity(document).unwrap().internal_name;
    let key = SemanticReferenceName::new(guid, 1, 4, "sketch-prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let delete_id = files
        .commands(document)
        .unwrap()
        .run("Test non-datum", |snapshot, ids| {
            let id = ids.allocate_feature().map_err(|cause| cause.to_string())?;
            let def = PartFeatureDefinition::DeleteBody(DeleteBodyDefinition::new(key)?);
            snapshot
                .work_geometry
                .append(AuthoredFeature::datum(id, "Delete1", def))
                .map_err(|cause| cause.to_string())?;
            Ok::<_, String>(id)
        })
        .unwrap();
    let before = owner_revision(&files, document);
    let non_datum_ref = format!("datum/v2/{guid}/{}", delete_id.0);
    assert!(set(&mut files, &mut source, &non_datum_ref, false).is_err());
    assert_eq!(owner_revision(&files, document), before);
}

#[test]
fn cross_document_unqualified_and_copied_document_datum_refs_are_rejected() {
    let (mut files, first, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let first_point = create_point(&mut files, &mut source, [1., 2., 3.], false);
    let first_plane = super::planes::fixed(&mut files, &mut source, false, true);
    let first_guid = files.workspace().identity(first).unwrap().internal_name;
    assert_eq!(first_point.ref_, format!("datum/v2/{first_guid}/1"));
    // Unqualified v1 mutation reference is rejected even when local feature ID 1 exists.
    assert!(set(&mut files, &mut source, "datum/v1/1", false).is_err());
    // Create a second document with the same local feature IDs (1 and 2).
    let package = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let second = files
        .create(
            Path::new("/fixtures/second-datum-doc.obk"),
            package,
            QueryObserver::default(),
            "test",
            &mut source,
        )
        .unwrap()
        .session_id;
    let second_point = create_point(&mut files, &mut source, [4., 5., 6.], false);
    let second_plane = super::planes::fixed(&mut files, &mut source, false, true);
    let second_guid = files.workspace().identity(second).unwrap().internal_name;
    assert_ne!(first_guid, second_guid);
    assert_eq!(second_point.ref_, format!("datum/v2/{second_guid}/1"));
    assert_ne!(first_point.ref_, second_point.ref_);
    let before = owner_revision(&files, second);
    // Reject first document's datum refs while second document is active (visibility, plane create, redefine).
    assert!(set(&mut files, &mut source, &first_point.ref_, false).is_err());
    assert!(set(&mut files, &mut source, &first_plane.ref_, false).is_err());
    assert!(set(&mut files, &mut source, "datum/v1/1", false).is_err());
    let cross_offset = Client::new(FileHost::new(&mut files, &mut source, "test"))
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.into_owned(),
            refs: Some(vec![first_plane.ref_.clone()]),
            offset: "1 cm".into(),
            ..Default::default()
        });
    assert!(cross_offset.is_err());
    // Wrong-kind input (point ref where plane ref is expected) is rejected.
    let wrong_kind = Client::new(FileHost::new(&mut files, &mut source, "test"))
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: WORK_PLANE_OFFSET.0.into_owned(),
            refs: Some(vec![second_point.ref_.clone()]),
            offset: "1 cm".into(),
            ..Default::default()
        });
    assert!(wrong_kind.is_err());
    assert_eq!(owner_revision(&files, second), before);
    // Active document's own v2 reference succeeds.
    assert!(
        set(&mut files, &mut source, &second_plane.ref_, false)
            .unwrap()
            .ok
    );
    // True document copy (Save Copy As + open) gets a new GUID and rejects original refs.
    let copy_path = Path::new("/fixtures/copied-datum-doc.obk");
    files
        .save_copy(second, copy_path, None, "test", &mut source)
        .unwrap();
    let copied = files
        .open(
            copy_path,
            QueryObserver::default(),
            "test",
            &mut source,
            OpenActivation::Activate,
        )
        .unwrap()
        .session_id();
    let copied_guid = files.workspace().identity(copied).unwrap().internal_name;
    assert_ne!(copied_guid, second_guid);
    assert!(set(&mut files, &mut source, &second_point.ref_, false).is_err());
    assert_eq!(
        point_rows(&files, true)[1].ref_,
        format!("datum/v2/{copied_guid}/1")
    );
}

#[test]
fn origin_visibility_is_undoable_idempotent_reported_and_saved() {
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    for key in [WORK_REF_XY_PLANE, WORK_REF_CENTER, WORK_REF_X_AXIS] {
        assert!(set(&mut files, &mut source, key, true).unwrap().ok);
    }
    let current = |files: &DiscoveryWorkspace, doc| {
        files
            .workspace()
            .session(doc)
            .unwrap()
            .snapshot()
            .origin_visibility
            .clone()
    };
    let visibility = current(&files, document);
    for item in [
        OriginItem::XyPlane,
        OriginItem::CenterPoint,
        OriginItem::XAxis,
    ] {
        assert!(visibility.is_visible(item));
    }
    assert!(!visibility.is_visible(OriginItem::XzPlane));
    assert!(point_rows(&files, true)[0].visible);
    assert!(super::planes::plane_rows(&files, true)[0].visible);
    let revision = owner_revision(&files, document);
    set(&mut files, &mut source, WORK_REF_X_AXIS, true).unwrap();
    assert_eq!(owner_revision(&files, document), revision);
    files.commands(document).unwrap().undo().unwrap();
    assert!(!current(&files, document).is_visible(OriginItem::XAxis));
    files.commands(document).unwrap().redo().unwrap();
    assert_eq!(current(&files, document), visibility);
    let reopened =
        reopen_with_observer(&mut files, document, &mut source, QueryObserver::default());
    assert_eq!(current(&files, reopened), visibility);
}

#[test]
fn origin_references_apply_only_to_the_active_document() {
    let (mut files, first, mut source) = configured_files(DOCUMENT_PART, Default::default());
    set(&mut files, &mut source, WORK_REF_XY_PLANE, true).unwrap();
    let package = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n").unwrap();
    let second = files
        .create(
            Path::new("/fixtures/other-origin.obk"),
            package,
            QueryObserver::default(),
            "test",
            &mut source,
        )
        .unwrap()
        .session_id;
    assert!(
        !files
            .workspace()
            .session(second)
            .unwrap()
            .snapshot()
            .origin_visibility
            .is_visible(OriginItem::XyPlane)
    );
    set(&mut files, &mut source, WORK_REF_YZ_PLANE, true).unwrap();
    let original = &files
        .workspace()
        .session(first)
        .unwrap()
        .snapshot()
        .origin_visibility;
    assert!(original.is_visible(OriginItem::XyPlane));
    assert!(!original.is_visible(OriginItem::YzPlane));
}

#[test]
fn every_origin_reference_changes_only_its_own_item() {
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let pairs = [
        (WORK_REF_YZ_PLANE, OriginItem::YzPlane),
        (WORK_REF_XZ_PLANE, OriginItem::XzPlane),
        (WORK_REF_XY_PLANE, OriginItem::XyPlane),
        (WORK_REF_X_AXIS, OriginItem::XAxis),
        (WORK_REF_Y_AXIS, OriginItem::YAxis),
        (WORK_REF_Z_AXIS, OriginItem::ZAxis),
        (WORK_REF_CENTER, OriginItem::CenterPoint),
    ];
    for (reference, item) in pairs {
        set(&mut files, &mut source, reference, true).unwrap();
        let state = &files
            .workspace()
            .session(document)
            .unwrap()
            .snapshot()
            .origin_visibility;
        assert!(state.is_visible(item), "{reference}");
        set(&mut files, &mut source, reference, false).unwrap();
        let state = &files
            .workspace()
            .session(document)
            .unwrap()
            .snapshot()
            .origin_visibility;
        assert_eq!(*state, Default::default(), "{reference}");
    }
}
