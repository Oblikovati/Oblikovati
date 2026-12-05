// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Cross-Tool Probes P9–P12 (#4253, #4261):
//! - P9: Mirror and rectangular-pattern a `Surfacing` surface body
//! - P10: Save & reopen `.opd` with `Skin1` + `SurfacePrimitive1` + `Stitch1`, plus undo/redo
//! - P11: Drawing HLR base view projection of a `Surfacing` surface body
//! - P12: Assembly mate/flush face constraint attaching to a `Surfacing` surface face

use super::{
    add_feature, assert_healthy, create_doc, extrude_centered_box, hex_decode, identity_matrix,
    new_harness, translated_matrix,
};
use crate::body_brep::{SilentObserver, TestExtrudeAccess, approx, wire_call};
use oblikovati_api::{json::EmptyObject, types::BASE_VIEW_ISO, wire::*};
use oblikovati_automation::{
    FileHost, MirrorInputs, PartUpdateAccess, RectangularPatternInputs, prepare_mirror_definition,
    prepare_rectangular_pattern_definition,
};
use oblikovati_martensite::drawing_base_view_solids;
use oblikovati_model::{
    drawing::DrawingBaseViewDefinition,
    feature::{
        mirror::{MirrorComputeMethod, MirrorMode, MirrorSolidOperation},
        rectangular_pattern::{
            PatternCreationMethod, PatternOrientation, PatternTargetMode, RectangularDistribution,
        },
    },
    surfacing::NurbsCurve3D,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;
use std::collections::BTreeSet;

#[test]
fn probe_p9_mirror_and_rectangular_pattern_surfacing_body() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(900);

    let (doc_id, skin_id, skin_body_key) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        let doc_id = create_doc(&host, "part", "probe-p9-mirror-pattern");

        // Skin1 spanning x in [1..5], y in [0..3], z = 0 (area = 12 cm^2).
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([1.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                    NurbsCurve3D::line([1.0, 3.0, 0.0], [5.0, 3.0, 0.0]),
                ]
            }),
        );
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let body_key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        drop(host);
        let skin_id = files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()[0]
            .id();
        (doc_id, skin_id, body_key)
    };

    // 1. Mirror Skin1 across YZ plane (x = 0) -> mirrored copy at x in [-5..-1].
    let mirror_inputs = MirrorInputs {
        mode: MirrorMode::Solid,
        sources: Vec::new(),
        target_body: Some(skin_body_key),
        origin: [0.0, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
        plane_ref: None,
        remove_original: false,
        solid_operation: MirrorSolidOperation::NewSolid,
        compute_method: MirrorComputeMethod::Identical,
        included_surfaces: Vec::new(),
    };
    let prepared_mirror = prepare_mirror_definition(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &mirror_inputs,
    )
    .expect("prepare mirror");
    files
        .commands(doc_id)
        .unwrap()
        .run("Mirror Surface", |snap, ids| {
            prepared_mirror.create(snap, ids)
        })
        .expect("commit mirror");

    // 2. Rectangular-pattern Skin1 along +Y (2 copies, spacing 50 mm = 5 cm).
    let pattern_inputs = RectangularPatternInputs {
        mode: PatternTargetMode::Solid,
        sources: vec![skin_id],
        direction_axes: [None, None],
        direction_vectors: [Some([0.0, 1.0, 0.0]), None],
        direction_reversed: [false, false],
        counts: [2, 1],
        distances: ["50 mm".into(), "0 mm".into()],
        distribution: [
            RectangularDistribution::Spacing,
            RectangularDistribution::Spacing,
        ],
        mid_plane: [false, false],
        irregular: [Vec::new(), Vec::new()],
        creation_method: PatternCreationMethod::Identical,
        orientation: PatternOrientation::Identical,
        boundary: None,
        suppressed: BTreeSet::new(),
    };
    let prepared_pat = prepare_rectangular_pattern_definition(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &pattern_inputs,
    )
    .expect("prepare rectangular pattern");
    files
        .commands(doc_id)
        .unwrap()
        .run("Pattern Surface", |snap, ids| {
            prepared_pat.create(snap, ids)
        })
        .expect("commit rectangular pattern");

    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        assert_healthy(&host);
    }

    replay.ensure_part(&mut files, doc_id).unwrap();
    let eval = replay.current_part(&files, doc_id).unwrap();
    let session = files.workspace().session(doc_id).unwrap();
    let guid = files.workspace().identity(doc_id).unwrap().internal_name;
    let surfaces: Vec<_> = eval
        .ordered_body_outputs()
        .filter(|(_, b)| b.is_surface())
        .collect();
    assert_eq!(
        surfaces.len(),
        2,
        "expected patterned Skin1 + mirrored copy"
    );

    let mut infos: Vec<(usize, [f64; 3])> = surfaces
        .iter()
        .map(|(_, b)| {
            let key = b.body_reference_key(session.history(), guid).unwrap();
            let faces = b
                .topology_summary(session.history(), guid, key)
                .unwrap()
                .faces;
            let center = b.body_bounds_center(session.history(), guid, key).unwrap();
            (faces, center)
        })
        .collect();
    infos.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));

    // Mirrored copy on -X: 1 face centered at x = -3.0 cm.
    assert_eq!(infos[0].0, 1, "mirrored surface should have 1 face");
    approx(infos[0].1[0], -3.0, 1e-2);

    // Patterned Skin1 on +X: 2 faces centered at x = +3.0 cm, y = 4.0 cm ([0..3] U [5..8]).
    assert_eq!(infos[1].0, 2, "patterned surface should have 2 faces");
    approx(infos[1].1[0], 3.0, 1e-2);
    approx(infos[1].1[1], 4.0, 1e-2);
}

#[test]
fn probe_p10_save_reopen_and_undo_redo_surfacing_and_stitch() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(1000);

    let reopened_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        let doc_id = create_doc(&host, "part", "probe-p10-save-reopen");

        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 4.0, 0.0], [5.0, 4.0, 0.0]),
                ]
            }),
        );
        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [5.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 5.0,
                "height": 4.0,
            }),
        );
        add_feature(
            &host,
            featureargs::KIND_STITCH,
            json!({
                "surfaceRefs": ["Skin1", "SurfacePrimitive1"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
        assert_healthy(&host);

        let path = "/virtual/probe-p10-surfacing.opd";
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_SAVE_AS,
            &SaveDocumentAsArgs {
                document: doc_id,
                new_full_document_name: path.into(),
            },
        )
        .expect("saveAs");
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_DOCUMENTS_CLOSE,
            &CloseDocumentArgs {
                id: doc_id,
                force: true,
            },
        )
        .expect("close");
        let reopened: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            &OpenDocumentArgs {
                full_document_name: path.into(),
                visible: true,
                ..Default::default()
            },
        )
        .expect("reopen");
        reopened.id
    };

    let feature_names = |f: &FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>| {
        f.workspace()
            .session(reopened_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .map(|feat| feat.name().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        feature_names(&files),
        vec!["Skin1", "SurfacePrimitive1", "Stitch Surface1"]
    );

    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        assert_healthy(&host);
        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [0.0, 6.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 3.0,
                "height": 2.0,
            }),
        );
    }
    assert_eq!(feature_names(&files).len(), 4);
    files.commands(reopened_id).unwrap().undo().expect("undo");
    assert_eq!(
        feature_names(&files),
        vec!["Skin1", "SurfacePrimitive1", "Stitch Surface1"]
    );
    files.commands(reopened_id).unwrap().redo().expect("redo");
    assert_eq!(feature_names(&files).len(), 4);
}

#[test]
fn probe_p11_drawing_base_view_projects_surfacing_body_edges() {
    let (mut files, mut guids, _policy, mut replay, mut registry, mut factory) = new_harness(1100);

    let doc_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_transient_brep(&mut registry);
        let doc_id = create_doc(&host, "part", "probe-p11-drawing");
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [8.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 5.0, 1.5], [8.0, 5.0, 1.5]),
                ]
            }),
        );
        doc_id
    };

    replay.ensure_part(&mut files, doc_id).unwrap();
    let eval = replay.current_part(&files, doc_id).unwrap();
    let session = files.workspace().session(doc_id).unwrap();
    let guid = files.workspace().identity(doc_id).unwrap().internal_name;
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1);

    let view = DrawingBaseViewDefinition::new("Iso", BASE_VIEW_ISO, 1.0, [100.0, 100.0])
        .expect("base view def");
    let projection =
        drawing_base_view_solids(session.history(), guid, &bodies, &view).expect("HLR projection");
    assert!(
        projection.curves.visible.len() >= 4,
        "expected >= 4 projected boundary edges for Skin1, got {}",
        projection.curves.visible.len()
    );
    let first = &projection.curves.visible[0];
    let range = first
        .parameter_range(session.history(), guid)
        .expect("curve range");
    let pt = first
        .point_at(session.history(), guid, 0.5 * (range[0] + range[1]))
        .expect("point_at");
    assert!(pt[0].is_finite() && pt[1].is_finite());
}

#[test]
fn probe_p12_assembly_mate_and_flush_on_surfacing_face() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(1200);
    let extrude = TestExtrudeAccess(policy);

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);

    let part_a = create_doc(&host, "part", "probe-p12-surface-part");
    add_feature(
        &host,
        "surfacePrimitive",
        json!({
            "primitive": "plane",
            "origin": [0.0, 0.0, 0.0],
            "uAxis": [1.0, 0.0, 0.0],
            "vAxis": [0.0, 1.0, 0.0],
            "width": 10.0,
            "height": 10.0,
        }),
    );
    let refs_a: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let surf_face_key = refs_a.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: part_a,
            new_full_document_name: "/virtual/p12-surface-part.opd".into(),
        },
    )
    .expect("save part_a");

    let part_b = create_doc(&host, "part", "probe-p12-solid-part");
    extrude_centered_box(&host, "40 mm", "40 mm", "20 mm");
    let refs_b: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let solid_face_key = refs_b.bodies.as_ref().unwrap()[0].faces.as_ref().unwrap()[0]
        .key
        .clone();
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: part_b,
            new_full_document_name: "/virtual/p12-solid-part.opd".into(),
        },
    )
    .expect("save part_b");

    let _asm = create_doc(&host, "assembly", "probe-p12-assembly");
    let occ_a: OccurrenceResult = wire_call(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_a,
            name: "SurfacePart:1".into(),
            transform: identity_matrix(),
        },
    )
    .expect("place surface part");
    let occ_b: OccurrenceResult = wire_call(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_b,
            name: "SolidPart:1".into(),
            transform: translated_matrix(0.0, 0.0, 10.0),
        },
    )
    .expect("place solid part");

    let ref_surf = ConstraintGeomRef {
        occurrence: occ_a.occurrence.id,
        entity: surf_face_key,
    };
    let ref_solid = ConstraintGeomRef {
        occurrence: occ_b.occurrence.id,
        entity: solid_face_key,
    };
    let mate: ConstraintResult = wire_call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        &AddMateArgs {
            a: ref_surf.clone(),
            b: ref_solid.clone(),
            offset: 0.0,
            solution: "opposed".into(),
        },
    )
    .expect("add mate to surfacing face");
    assert_eq!(mate.constraint.type_, "mate");

    let flush: ConstraintResult = wire_call(
        &host,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        &AddFlushArgs {
            a: ref_surf,
            b: ref_solid,
            offset: 1.0,
        },
    )
    .expect("add flush to surfacing face");
    assert_eq!(flush.constraint.type_, "flush");

    let listed: ConstraintsResult =
        wire_call(&host, METHOD_ASSEMBLY_CONSTRAINTS_LIST, &EmptyObject {})
            .expect("list assembly constraints");
    assert_eq!(listed.constraints.unwrap_or_default().len(), 2);
}
