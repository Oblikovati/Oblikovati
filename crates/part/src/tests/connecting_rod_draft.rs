// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for connecting rod 60° flank+cone draft and failure diagnostics (#4232).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
#[path = "connecting_rod_draft/fixture.rs"]
pub(crate) mod fixture;

use crate::tests::harness::oblikovati_martensite::CertifiedNamedSolidEvaluator;
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureEvaluationStatus,
        draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftRecipe},
        sketch_prism::SketchPrismDefinition,
        work_geometry::{DatumAngle, DatumLength},
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::SketchPlane,
};
use fixture::{DOC, arc, build_rod_3_features, build_sketch, empty_snapshot, ln, resolution};

struct DraftCall<'a> {
    name: &'a str,
    body_key: Vec<u8>,
    pull: Vec<u8>,
    faces: Vec<Vec<u8>>,
    angle_deg: f64,
    flipped: bool,
    tangent: bool,
}

fn run_draft(
    history: &mut DocumentEditHistory,
    document: DocumentGuid,
    call: DraftCall<'_>,
) -> Result<(f64, [f64; 3]), String> {
    let tok = history.begin(call.name).unwrap();
    let def = DraftDefinition::from_recipe(DraftRecipe {
        version: 1,
        body: call.body_key,
        mode: DraftMode::FixedPlane,
        pull_direction: call.pull,
        parting_tool: None,
        faces: call.faces,
        angle_deg: call.angle_deg,
        angle_mode: DraftAngleMode::Absolute,
        direction_flipped: call.flipped,
        automatic_blending: false,
        tangent_propagation: call.tangent,
    })
    .unwrap();
    let did = history
        .edit(&tok, |snap, ids| snap.create_draft(call.name, def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let out = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        if let Some(drafted) = res.body(did) {
            let k = drafted.body_reference_key(history, document).unwrap();
            let p = drafted.physical_properties(history, document, k).unwrap();
            Ok((p.geometry.volume, p.geometry.centroid))
        } else {
            let status = res
                .health()
                .iter()
                .find(|r| r.feature == did)
                .map(|r| match &r.status {
                    FeatureEvaluationStatus::Failed(e) => format!("{e:?}"),
                    other => format!("{other:?}"),
                })
                .unwrap_or_else(|| "missing status".into());
            Err(status)
        }
    };
    history.undo().unwrap();
    out
}

#[test]
fn connecting_rod_60_deg_draft_flanks_and_tangent_cones_succeed() {
    let (mut history, document, id3) = build_rod_3_features();
    let (base_vol, body_key, pull, pos_flanks, pos_cones) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id3).expect("rod 3-feature body");
        let body_key = body
            .body_reference_key(&history, document)
            .unwrap()
            .to_vec();
        let props = body
            .physical_properties(&history, document, &body_key)
            .unwrap();
        assert!((props.geometry.volume - 95.7762).abs() < 0.01);
        let (mut flanks, mut cones, mut pull) = (Vec::new(), Vec::new(), None);
        for key in body.face_reference_keys(&history, document).unwrap() {
            let c = body.face_bounds_center(&history, document, &key).unwrap();
            if let Ok(pl) = body.face_plane(&history, document, &key) {
                let n = pl.normal();
                if n[0].abs() > 0.999 && (c[0] - 0.97).abs() < 0.05 {
                    pull = Some(key.clone());
                }
                if c[0] > 0.0 && n[2] < -0.5 && n[1].abs() > 0.5 && n[0].abs() < 0.2 {
                    flanks.push(key);
                }
            } else if c[0] > 0.4
                && body.face_cylinder_radius(&history, document, &key).ok() == Some(None)
                && c[2] < -1.5
                && c[2] > -3.5
                && c[1].abs() > 2.5
            {
                cones.push(key);
            }
        }
        (
            props.geometry.volume,
            body_key,
            pull.unwrap(),
            flanks,
            cones,
        )
    };
    assert_eq!((pos_flanks.len(), pos_cones.len()), (2, 2));

    // SolidWorks Sformo1: 60° draft of the two planar flanks -> ΔV ≈ +2.9292 cm3, COM_x ≈ 0.1504 mm.
    let (vol, com) = run_draft(
        &mut history,
        document,
        DraftCall {
            name: "Sformo1",
            body_key: body_key.clone(),
            pull: pull.clone(),
            faces: pos_flanks.clone(),
            angle_deg: 60.0,
            flipped: false,
            tangent: true,
        },
    )
    .expect("flanks-only 60° draft must succeed");
    assert!((vol - base_vol - 2.9292).abs() < 0.01);
    assert!((com[0] * 10.0 - 0.1504).abs() < 0.005);

    // AC1: 60° draft of BOTH planar flanks AND BOTH conical faces succeeds cleanly.
    let mut all_four = pos_flanks;
    all_four.extend(pos_cones);
    let (vol4, _) = run_draft(
        &mut history,
        document,
        DraftCall {
            name: "Sformo1All4",
            body_key,
            pull,
            faces: all_four,
            angle_deg: 60.0,
            flipped: false,
            tangent: false,
        },
    )
    .expect("60° draft of 2 flanks + 2 cones must succeed");
    assert!(vol4 > base_vol + 5.0);
}

#[test]
fn tilted_plane_plus_tangent_cone_60_deg_and_failure_diagnostic() {
    let document: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = empty_snapshot();
    let sel = build_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Stadium",
        SketchPlane::xy(),
        &[
            ln([0.0, 0.0], [40.0, 0.0], false),
            arc([40.0, 10.0], [40.0, 0.0], [40.0, 20.0], false),
            ln([40.0, 20.0], [0.0, 20.0], false),
            ln([0.0, 20.0], [0.0, 0.0], false),
        ],
    );
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let taper = DatumAngle::constant((-4.0_f64).to_radians()).unwrap();
    let def = SketchPrismDefinition::new(
        DocumentSketchId(1),
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.8),
        ],
    )
    .unwrap()
    .with_taper(Some(taper))
    .unwrap();
    let tok = history.begin("Ext1").unwrap();
    let id1 = history
        .edit(&tok, |snap, ids| snap.create_sketch_prism("Ext1", def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();

    let (body_key, pull, faces) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(&history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(id1).unwrap();
        let bk = body
            .body_reference_key(&history, document)
            .unwrap()
            .to_vec();
        let (mut top, mut plane, mut cone) = (None, None, None);
        for key in body.face_reference_keys(&history, document).unwrap() {
            let c = body.face_bounds_center(&history, document, &key).unwrap();
            if let Ok(pl) = body.face_plane(&history, document, &key) {
                if pl.normal()[2] > 0.99 {
                    top = Some(key);
                } else if pl.normal()[1] < -0.5 {
                    plane = Some(key);
                }
            } else if c[0] > 4.0 {
                cone = Some(key);
            }
        }
        (bk, top.unwrap(), vec![plane.unwrap(), cone.unwrap()])
    };

    run_draft(
        &mut history,
        document,
        DraftCall {
            name: "DraftOk",
            body_key: body_key.clone(),
            pull: pull.clone(),
            faces: faces.clone(),
            angle_deg: 60.0,
            flipped: false,
            tangent: true,
        },
    )
    .expect("outward 60° draft of tilted plane + tangent cone must succeed");

    // AC2: Self-intersecting inward 60° draft fails naming the failing edge/face (not only EdgeRecomputation).
    let err = run_draft(
        &mut history,
        document,
        DraftCall {
            name: "DraftFail",
            body_key,
            pull,
            faces,
            angle_deg: 60.0,
            flipped: true,
            tangent: true,
        },
    )
    .expect_err("self-intersecting inward 60° draft must fail");
    assert!(
        err.contains("failing edge") || err.contains("failing face"),
        "AC2: expected failing edge/face diagnostic, got: {err}"
    );
    assert!(
        err.contains("between faces [face#") || err.contains("face#"),
        "AC2: expected named source face in diagnostic, got: {err}"
    );
}
