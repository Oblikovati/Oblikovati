// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests enforcing origin-plane and custom-work-plane uniformity across Hole, Slot, and origin immutability (#4222).
#[path = "draft/harness.rs"]
mod harness;

use harness::{
    TestFiles, add_extruded_block_40x20x30_mm, current_volume_and_normals, part_workspace_mm,
};
use oblikovati_api::{
    client::Client,
    wire::{CreateWorkPlaneArgs, FeatureRefArgs},
};
use oblikovati_automation::{
    FileHost, HoleFeatureInputs, HoleSeatInput, HoleTerminationInput, PartReplayService,
    PartUpdateAccess, SlotFeatureInputs, SlotSeatInput, prepare_hole_definition,
    prepare_slot_definition,
};
use oblikovati_model::feature::{
    FeatureId, FeatureReadKey,
    hole::{HoleDrillPoint, HoleKind, HoleTerminationSurface},
    slot::{SlotCenterMarks, SlotEndMill, SlotShape},
};
use std::f64::consts::PI;

fn top_body_and_face(
    files: &mut TestFiles,
    replay: &mut PartReplayService,
    doc: u64,
) -> (Vec<u8>, Vec<u8>) {
    replay.ensure_part(files, doc).expect("evaluate part");
    let evaluation = replay.current_part(files, doc).expect("current part");
    let session = files.workspace().session(doc).expect("session");
    let guid = files.workspace().identity(doc).expect("guid").internal_name;
    let body = evaluation
        .ordered_bodies()
        .next()
        .expect("single solid body");
    let body_key = body
        .body_reference_key(session.history(), guid)
        .expect("body key")
        .to_vec();
    let top_face = body
        .face_reference_keys(session.history(), guid)
        .expect("face keys")
        .into_iter()
        .find(|key| {
            body.face_plane(session.history(), guid, key)
                .is_ok_and(|plane| plane.normal()[2] > 0.99)
        })
        .expect("top +Z face");
    (body_key, top_face)
}

fn work_plane_id_from_ref(reference: &str) -> FeatureId {
    let raw = reference
        .strip_prefix("datum/v1/")
        .expect("custom work plane ref must have datum/v1/ prefix");
    FeatureId(raw.parse::<u64>().expect("numeric feature id"))
}

#[test]
fn hole_to_surface_accepts_offset_and_fixed_custom_work_planes() {
    // Case 1: Offset work plane at z = 12 mm -> hole from top (z = 30 mm) has depth = 18 mm = 1.8 cm.
    {
        let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
        let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);

        let plane_info = {
            let client = Client::new(
                FileHost::new(&mut files, &mut guids, "test")
                    .with_extrusion(&extrude)
                    .with_part_update(&mut replay),
            );
            client
                .work_planes()
                .create(&CreateWorkPlaneArgs {
                    kind: "plane-offset".into(),
                    refs: Some(vec!["origin/plane/xy".into()]),
                    offset: "12 mm".into(),
                    ..Default::default()
                })
                .expect("create offset work plane at z=12 mm")
        };
        let plane_id = work_plane_id_from_ref(&plane_info.ref_);
        let (body, face) = top_body_and_face(&mut files, &mut replay, doc);
        let inputs = HoleFeatureInputs {
            body,
            face,
            position: None,
            diameter: "10 mm".into(),
            termination: HoleTerminationInput::ToSurface(HoleTerminationSurface::WorkPlane(
                plane_id,
            )),
            kind: HoleKind::Simple,
            seat: HoleSeatInput::None,
            drill_point: HoleDrillPoint::Flat,
            direction_flipped: false,
            extend_start: false,
            fastener: None,
            thread: None,
        };
        let prepared = {
            let snapshot = files.workspace().session(doc).expect("session").snapshot();
            prepare_hole_definition(snapshot, &inputs).expect("prepare hole to offset work plane")
        };
        assert!(
            prepared
                .definition()
                .reads()
                .keys()
                .contains(&FeatureReadKey::Feature(plane_id)),
            "hole reads() must track custom work plane dependency"
        );
        files
            .commands(doc)
            .expect("commands")
            .run("Hole", |snapshot, ids| prepared.create(snapshot, ids))
            .expect("commit hole terminating at offset work plane");

        let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
        let expected_removed_cm3 = PI * 0.5_f64.powi(2) * 1.8;
        let removed_cm3 = vol_before - vol_after;
        assert!(
            (removed_cm3 - expected_removed_cm3).abs() < 1e-3,
            "offset work plane hole removed {removed_cm3:.6} cm^3, expected {expected_removed_cm3:.6} cm^3"
        );
    }

    // Case 2: Fixed-frame custom work plane at z = 10 mm -> depth = 20 mm = 2.0 cm.
    {
        let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
        let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);

        let plane_info = {
            let client = Client::new(
                FileHost::new(&mut files, &mut guids, "test")
                    .with_extrusion(&extrude)
                    .with_part_update(&mut replay),
            );
            client
                .work_planes()
                .create(&CreateWorkPlaneArgs {
                    kind: "fixed-frame".into(),
                    origin: Some(vec![0.0, 0.0, 10.0]),
                    x_axis: Some(vec![1.0, 0.0, 0.0]),
                    y_axis: Some(vec![0.0, 1.0, 0.0]),
                    ..Default::default()
                })
                .expect("create fixed work plane at z=10 mm")
        };
        let plane_id = work_plane_id_from_ref(&plane_info.ref_);
        let (body, face) = top_body_and_face(&mut files, &mut replay, doc);
        let inputs = HoleFeatureInputs {
            body,
            face,
            position: None,
            diameter: "10 mm".into(),
            termination: HoleTerminationInput::ToSurface(HoleTerminationSurface::WorkPlane(
                plane_id,
            )),
            kind: HoleKind::Simple,
            seat: HoleSeatInput::None,
            drill_point: HoleDrillPoint::Flat,
            direction_flipped: false,
            extend_start: false,
            fastener: None,
            thread: None,
        };
        let prepared = {
            let snapshot = files.workspace().session(doc).expect("session").snapshot();
            prepare_hole_definition(snapshot, &inputs).expect("prepare hole to fixed work plane")
        };
        files
            .commands(doc)
            .expect("commands")
            .run("Hole", |snapshot, ids| prepared.create(snapshot, ids))
            .expect("commit hole terminating at fixed work plane");

        let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
        let expected_removed_cm3 = PI * 0.5_f64.powi(2) * 2.0;
        let removed_cm3 = vol_before - vol_after;
        assert!(
            (removed_cm3 - expected_removed_cm3).abs() < 1e-3,
            "fixed work plane hole removed {removed_cm3:.6} cm^3, expected {expected_removed_cm3:.6} cm^3"
        );
    }
}

#[test]
fn slot_to_surface_accepts_custom_offset_work_plane() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);

    let plane_info = {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec!["origin/plane/xy".into()]),
                offset: "15 mm".into(),
                ..Default::default()
            })
            .expect("create offset work plane at z=15 mm")
    };
    let plane_id = work_plane_id_from_ref(&plane_info.ref_);
    let (body, face) = top_body_and_face(&mut files, &mut replay, doc);
    let inputs = SlotFeatureInputs {
        body,
        face,
        position: None,
        shape: SlotShape::Rounded,
        length: "10 mm".into(),
        width: "6 mm".into(),
        rotation_deg: 0.0,
        termination: HoleTerminationInput::ToSurface(HoleTerminationSurface::WorkPlane(plane_id)),
        kind: HoleKind::Simple,
        seat: SlotSeatInput::None,
        end_mill: SlotEndMill::Flat,
        center_marks: SlotCenterMarks::None,
        direction_flipped: false,
        extend_start: false,
        imate: false,
        fastener: None,
    };
    let prepared = {
        let snapshot = files.workspace().session(doc).expect("session").snapshot();
        prepare_slot_definition(snapshot, &inputs).expect("prepare slot to offset work plane")
    };
    assert!(
        prepared
            .definition()
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(plane_id)),
        "slot reads() must track custom work plane dependency"
    );
    files
        .commands(doc)
        .expect("commands")
        .run("Slot", |snapshot, ids| prepared.create(snapshot, ids))
        .expect("commit slot terminating at offset work plane");

    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    // Rounded slot: length = 1.0 cm, width = 0.6 cm, depth = 1.5 cm.
    // Area = (L - W) * W + pi * (W / 2)^2.
    let expected_area_cm2 = (1.0 - 0.6) * 0.6 + PI * 0.3_f64.powi(2);
    let expected_removed_cm3 = expected_area_cm2 * 1.5;
    let removed_cm3 = vol_before - vol_after;
    assert!(
        (removed_cm3 - expected_removed_cm3).abs() < 1e-2,
        "offset work plane slot removed {removed_cm3:.6} cm^3, expected {expected_removed_cm3:.6} cm^3"
    );
}

#[test]
fn origin_planes_remain_seeded_grounded_and_undeletable() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    let list = {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client.work_planes().list().expect("list work planes")
    };
    let planes = list.planes.expect("origin planes listed");
    assert_eq!(planes.len(), 3, "every part starts with 3 origin planes");
    let snapshot = files.workspace().session(doc).expect("session").snapshot();
    assert!(
        snapshot.work_geometry.features().is_empty(),
        "origin planes are immutable and not stored as deletable/movable work_geometry entries"
    );
    for plane in &planes {
        assert!(plane.is_origin, "{} must be marked is_origin", plane.name);
        assert!(plane.grounded, "{} must remain grounded", plane.name);
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        assert!(
            client
                .features()
                .delete(&FeatureRefArgs {
                    id: plane.index as u64,
                })
                .is_err(),
            "origin plane {} must not be deletable",
            plane.name
        );
    }
}
