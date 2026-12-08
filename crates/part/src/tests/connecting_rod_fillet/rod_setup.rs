// SPDX-License-Identifier: GPL-2.0-only
//! Connecting rod setup through `Estrusione6` for fillet diagnostic regression tests (#4234).
use super::fixture::{Seg, build_rod_3_features, ln};
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftRecipe},
        sketch_prism::{
            PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection,
            SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    history::DocumentEditHistory,
    identity::DocumentGuid,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

pub fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-3,
    })
}

pub fn arc_dir(c0: [f64; 2], p: [f64; 2], q: [f64; 2], ccw: bool, rev: bool) -> Seg {
    Seg::Arc(c0, p, q, ccw, rev)
}

fn rod_plane() -> SketchPlane {
    SketchPlane::new(
        [0.0; 3],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, -1.0],
        Default::default(),
    )
    .unwrap()
}

fn add_circle_sketch(
    history: &mut DocumentEditHistory,
    name: &str,
    center_mm: [f64; 2],
    radius_mm: f64,
) -> (DocumentSketchId, SketchPrismSelection) {
    let tok = history.begin(name).unwrap();
    let out = history
        .edit(&tok, |snap, ids| {
            let sketch_id = ids.allocate_sketch().unwrap();
            let mut sketch = Sketch2D::default();
            let c = ids.allocate_sketch_entity().unwrap();
            let cir = ids.allocate_sketch_entity().unwrap();
            sketch
                .add_point(c, [center_mm[0] / 10.0, center_mm[1] / 10.0])
                .unwrap();
            sketch.add_circle(cir, c, radius_mm / 10.0).unwrap();
            snap.sketches
                .add(sketch_id, name, rod_plane(), sketch)
                .unwrap();
            snap.sketches = snap
                .solve_document_sketches(Default::default(), || false)
                .candidate;
            Ok::<_, String>((
                sketch_id,
                SketchPrismSelection {
                    outer: vec![SketchDirectedCurve {
                        curve: cir,
                        reversed: false,
                    }],
                    holes: Vec::new(),
                },
            ))
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    out
}

fn add_segs_sketch(
    history: &mut DocumentEditHistory,
    name: &str,
    segs: &[Seg],
) -> (DocumentSketchId, SketchPrismSelection) {
    let tok = history.begin(name).unwrap();
    let out = history
        .edit(&tok, |snap, ids| {
            let sketch_id = ids.allocate_sketch().unwrap();
            let mut sketch = Sketch2D::default();
            let mut pts: Vec<([f64; 2], SketchEntityId)> = Vec::new();
            let mut intern =
                |sk: &mut Sketch2D,
                 ids: &mut crate::tests::harness::oblikovati_model::history::RecipeReservations<
                    '_,
                >,
                 xy_mm: [f64; 2]| {
                    let xy = [xy_mm[0] / 10.0, xy_mm[1] / 10.0];
                    if let Some((_, id)) = pts.iter().find(|(pos, _)| {
                        (pos[0] - xy[0]).abs() < 1e-6 && (pos[1] - xy[1]).abs() < 1e-6
                    }) {
                        return *id;
                    }
                    let id = ids.allocate_sketch_entity().unwrap();
                    sk.add_point(id, xy).unwrap();
                    pts.push((xy, id));
                    id
                };
            let mut outer = Vec::new();
            for seg in segs {
                let cid = ids.allocate_sketch_entity().unwrap();
                let rev = match *seg {
                    Seg::Line(p, q, rev) => {
                        let a = intern(&mut sketch, ids, p);
                        let b = intern(&mut sketch, ids, q);
                        sketch.add_line(cid, [a, b]).unwrap();
                        rev
                    }
                    Seg::Arc(c0, p, q, ccw, rev) => {
                        let c = intern(&mut sketch, ids, c0);
                        let a = intern(&mut sketch, ids, p);
                        let b = intern(&mut sketch, ids, q);
                        sketch.add_arc(cid, c, [a, b], ccw).unwrap();
                        rev
                    }
                };
                outer.push(SketchDirectedCurve {
                    curve: cid,
                    reversed: rev,
                });
            }
            snap.sketches
                .add(sketch_id, name, rod_plane(), sketch)
                .unwrap();
            snap.sketches = snap
                .solve_document_sketches(Default::default(), || false)
                .candidate;
            Ok::<_, String>((
                sketch_id,
                SketchPrismSelection {
                    outer,
                    holes: Vec::new(),
                },
            ))
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    out
}

fn add_sym_join(
    history: &mut DocumentEditHistory,
    document: DocumentGuid,
    name: &str,
    sketch_id: DocumentSketchId,
    sel: SketchPrismSelection,
    target: Vec<u8>,
    depth_and_taper: (f64, Option<f64>),
) -> (FeatureId, Vec<u8>) {
    let (depth_cm, taper_deg) = depth_and_taper;
    let mut def = SketchPrismDefinition::new(
        sketch_id,
        sel,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(depth_cm),
        ],
    )
    .unwrap()
    .with_direction(SketchPrismDirection::Symmetric)
    .unwrap()
    .with_boolean_target(PrismBoolean::Join, target)
    .unwrap();
    if let Some(deg) = taper_deg {
        def = def
            .with_taper(Some(DatumAngle::constant(deg.to_radians()).unwrap()))
            .unwrap();
    }
    let tok = history.begin(name).unwrap();
    let id = history
        .edit(&tok, |snap, ids| snap.create_sketch_prism(name, def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let key = res
        .body(id)
        .unwrap()
        .body_reference_key(history, document)
        .unwrap()
        .to_vec();
    (id, key)
}

fn add_rod_draft(
    history: &mut DocumentEditHistory,
    document: DocumentGuid,
    name: &str,
    prev_id: FeatureId,
    side: f64,
) -> (FeatureId, Vec<u8>) {
    let (body_key, pull, flanks) = {
        let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
        let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
        let body = res.body(prev_id).unwrap();
        let bk = body.body_reference_key(history, document).unwrap().to_vec();
        let (mut pull, mut flanks) = (None, Vec::new());
        for key in body.face_reference_keys(history, document).unwrap() {
            let c = body.face_bounds_center(history, document, &key).unwrap();
            if let Ok(pl) = body.face_plane(history, document, &key) {
                let n = pl.normal();
                if n[0].abs() > 0.999 && (c[0] - side * 0.97).abs() < 0.05 {
                    pull = Some(key.clone());
                }
                if c[0] * side > 0.0 && n[2] < -0.5 && n[1].abs() > 0.5 && n[0].abs() < 0.2 {
                    flanks.push(key);
                }
            }
        }
        (bk, pull.unwrap(), flanks)
    };
    let def = DraftDefinition::from_recipe(DraftRecipe {
        version: 1,
        body: body_key,
        mode: DraftMode::FixedPlane,
        pull_direction: pull,
        parting_tool: None,
        faces: flanks,
        angle_deg: 60.0,
        angle_mode: DraftAngleMode::Absolute,
        direction_flipped: false,
        automatic_blending: false,
        tangent_propagation: true,
    })
    .unwrap();
    let tok = history.begin(name).unwrap();
    let id = history
        .edit(&tok, |snap, ids| snap.create_draft(name, def, ids))
        .unwrap();
    history.commit(&tok, false).unwrap();
    let mut ev = CertifiedNamedSolidEvaluator::with_policy(history, document, resolution());
    let res = history.snapshot().evaluate_part_features(&mut ev).unwrap();
    let key = res
        .body(id)
        .unwrap()
        .body_reference_key(history, document)
        .unwrap()
        .to_vec();
    (id, key)
}

pub fn build_rod_through_estrusione6() -> (DocumentEditHistory, DocumentGuid, FeatureId, Vec<u8>) {
    let (mut history, document, id3) = build_rod_3_features();
    let (id4, _) = add_rod_draft(&mut history, document, "Sformo1", id3, 1.0);
    let (_, k5) = add_rod_draft(&mut history, document, "Sformo2", id4, -1.0);
    let r7 = (16.400627_f64.powi(2) + (144.014175 - 139.0_f64).powi(2)).sqrt();
    let (sk7, s7) = add_circle_sketch(&mut history, "Schizzo7", [0.0, 139.0], r7);
    let (_, k6) = add_sym_join(
        &mut history,
        document,
        "Estrusione4",
        sk7,
        s7,
        k5,
        (1.8, Some(-4.0)),
    );
    let (sk8, s8) = add_segs_sketch(
        &mut history,
        "Schizzo8",
        &[
            arc_dir(
                [0.0, 0.0],
                [22.497556, -19.845906],
                [-22.497556, -19.845906],
                true,
                false,
            ),
            arc_dir(
                [-23.997393, -21.168966],
                [-22.497556, -19.845906],
                [-22.583180, -22.583180],
                false,
                false,
            ),
            ln([-22.583180, -22.583180], [-24.234759, -24.234759], false),
            arc_dir(
                [-22.820545, -25.648972],
                [-24.234759, -24.234759],
                [-23.556445, -27.508664],
                true,
                false,
            ),
            arc_dir(
                [0.0, 32.020833],
                [23.556445, -27.508664],
                [-23.556445, -27.508664],
                false,
                true,
            ),
            arc_dir(
                [22.820545, -25.648972],
                [24.234759, -24.234759],
                [23.556445, -27.508664],
                false,
                true,
            ),
            ln([22.583180, -22.583180], [24.234759, -24.234759], true),
            arc_dir(
                [23.997393, -21.168966],
                [22.497556, -19.845906],
                [22.583180, -22.583180],
                true,
                true,
            ),
        ],
    );
    let (_, k7) = add_sym_join(
        &mut history,
        document,
        "Estrusione5",
        sk8,
        s8,
        k6,
        (2.5, None),
    );
    let (sk6, s6) = add_segs_sketch(
        &mut history,
        "Schizzo6",
        &[
            arc_dir(
                [0.0, 139.0],
                [15.834015, 132.411642],
                [-15.834015, 132.411642],
                true,
                false,
            ),
            arc_dir(
                [-62.391293, 113.039673],
                [-12.0, 111.15],
                [-15.834015, 132.411642],
                true,
                true,
            ),
            ln([-12.0, 111.15], [-13.5, 71.15], false),
            arc_dir(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-13.5, 71.15],
                true,
                true,
            ),
            ln([-39.715178, 15.716772], [-42.0, 19.0], true),
            arc_dir(
                [-80.027701, 73.644789],
                [-39.715178, 15.716772],
                [-9.502810, 71.000105],
                true,
                false,
            ),
            ln([-8.002810, 111.000105], [-9.502810, 71.000105], true),
            arc_dir(
                [-62.391293, 113.039673],
                [-8.002810, 111.000105],
                [-12.140950, 133.948285],
                true,
                false,
            ),
            ln([-12.140950, 133.948285], [12.140950, 133.948285], false),
            arc_dir(
                [62.391293, 113.039673],
                [12.140950, 133.948285],
                [8.002810, 111.000105],
                true,
                false,
            ),
            ln([8.002810, 111.000105], [9.502810, 71.000105], false),
            arc_dir(
                [80.027701, 73.644789],
                [9.502810, 71.000105],
                [39.715178, 15.716772],
                true,
                false,
            ),
            ln([39.715178, 15.716772], [42.0, 19.0], false),
            arc_dir(
                [80.027701, 73.644789],
                [13.5, 71.15],
                [42.0, 19.0],
                true,
                true,
            ),
            ln([12.0, 111.15], [13.5, 71.15], true),
            arc_dir(
                [62.391293, 113.039673],
                [15.834015, 132.411642],
                [12.0, 111.15],
                true,
                true,
            ),
        ],
    );
    let (id8, bk) = add_sym_join(
        &mut history,
        document,
        "Estrusione6",
        sk6,
        s6,
        k7,
        (1.25, Some(-4.0)),
    );
    (history, document, id8, bk)
}
