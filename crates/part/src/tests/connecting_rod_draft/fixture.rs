// SPDX-License-Identifier: GPL-2.0-only
//! Connecting rod 3-feature fixture (`Estrusione1`, `Estrusione2`, `Estrusione3`) for #4232.
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_prism::{
            PrismBoolean, SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection,
            SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};

pub const DOC: &str = "11111111-2222-3333-4444-555555555555";

pub fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

pub enum Seg {
    Line([f64; 2], [f64; 2], bool),
    Arc([f64; 2], [f64; 2], [f64; 2], bool, bool),
}

pub fn ln(p: [f64; 2], q: [f64; 2], rev: bool) -> Seg {
    Seg::Line(p, q, rev)
}

pub fn arc(c0: [f64; 2], p: [f64; 2], q: [f64; 2], rev: bool) -> Seg {
    Seg::Arc(c0, p, q, true, rev)
}

fn intern_pt(
    sk: &mut Sketch2D,
    pts: &mut Vec<([f64; 2], SketchEntityId)>,
    next_id: &mut u64,
    xy_mm: [f64; 2],
) -> SketchEntityId {
    let xy = [xy_mm[0] / 10.0, xy_mm[1] / 10.0];
    if let Some((_, id)) = pts
        .iter()
        .find(|(pos, _)| (pos[0] - xy[0]).abs() < 1e-6 && (pos[1] - xy[1]).abs() < 1e-6)
    {
        return *id;
    }
    let id = SketchEntityId(*next_id);
    *next_id += 1;
    sk.add_point(id, xy).unwrap();
    pts.push((xy, id));
    id
}

pub fn build_sketch(
    snapshot: &mut DocumentSnapshot,
    sketch_id: DocumentSketchId,
    name: &str,
    plane: SketchPlane,
    segs: &[Seg],
) -> SketchPrismSelection {
    let mut sketch = Sketch2D::default();
    let mut next_id = sketch_id.0 * 1000;
    let mut pts = Vec::new();
    let mut outer = Vec::new();
    for seg in segs {
        let cid = SketchEntityId(next_id);
        next_id += 1;
        let rev = match *seg {
            Seg::Line(p, q, rev) => {
                let a = intern_pt(&mut sketch, &mut pts, &mut next_id, p);
                let b = intern_pt(&mut sketch, &mut pts, &mut next_id, q);
                sketch.add_line(cid, [a, b]).unwrap();
                rev
            }
            Seg::Arc(c0, p, q, ccw, rev) => {
                let c = intern_pt(&mut sketch, &mut pts, &mut next_id, c0);
                let a = intern_pt(&mut sketch, &mut pts, &mut next_id, p);
                let b = intern_pt(&mut sketch, &mut pts, &mut next_id, q);
                sketch.add_arc(cid, c, [a, b], ccw).unwrap();
                rev
            }
        };
        outer.push(SketchDirectedCurve {
            curve: cid,
            reversed: rev,
        });
    }
    snapshot
        .sketches
        .add(sketch_id, name, plane, sketch)
        .unwrap();
    snapshot.sketches = snapshot
        .solve_document_sketches(Default::default(), || false)
        .candidate;
    SketchPrismSelection {
        outer,
        holes: Vec::new(),
    }
}

pub fn empty_snapshot() -> DocumentSnapshot {
    document_snapshot::empty_snapshot()
}

fn add_sym_extrude(
    history: &mut DocumentEditHistory,
    document: DocumentGuid,
    name: &str,
    sketch_id: DocumentSketchId,
    sel: SketchPrismSelection,
    depth_cm: f64,
    join_and_taper: (Option<Vec<u8>>, Option<f64>),
) -> (FeatureId, Vec<u8>) {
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
    .unwrap();
    if let Some(target) = join_and_taper.0 {
        def = def.with_boolean_target(PrismBoolean::Join, target).unwrap();
    }
    if let Some(deg) = join_and_taper.1 {
        let taper = DatumAngle::constant(deg.to_radians()).unwrap();
        def = def.with_taper(Some(taper)).unwrap();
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
        .expect("expected body")
        .body_reference_key(history, document)
        .unwrap()
        .to_vec();
    (id, key)
}

pub fn build_rod_3_features() -> (DocumentEditHistory, DocumentGuid, FeatureId) {
    let document: DocumentGuid = DOC.parse().unwrap();
    let mut snapshot = empty_snapshot();
    let rp = || {
        SketchPlane::new(
            [0.0; 3],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, -1.0],
            Default::default(),
        )
        .unwrap()
    };
    let s2 = build_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Schizzo2",
        rp(),
        &[
            arc(
                [62.391293, 113.039673],
                [15.834015, 132.411642],
                [12.0, 111.15],
                false,
            ),
            ln([12.0, 111.15], [13.5, 71.15], false),
            arc([80.027701, 73.644789], [13.5, 71.15], [42.0, 19.0], false),
            ln([42.0, -28.0], [42.0, 19.0], true),
            ln([27.5, -28.0], [42.0, -28.0], true),
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0], true),
            ln([-27.5, -28.0], [-42.0, -28.0], false),
            ln([-42.0, -28.0], [-42.0, 19.0], false),
            arc(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-13.5, 71.15],
                false,
            ),
            ln([-12.0, 111.15], [-13.5, 71.15], true),
            arc(
                [-62.391293, 113.039673],
                [-12.0, 111.15],
                [-15.834015, 132.411642],
                false,
            ),
            arc(
                [0.0, 139.0],
                [15.834015, 132.411642],
                [-15.834015, 132.411642],
                true,
            ),
        ],
    );
    let s4 = build_sketch(
        &mut snapshot,
        DocumentSketchId(2),
        "Schizzo4",
        rp(),
        &[
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0], false),
            ln([27.5, -28.0], [42.0, -28.0], false),
            ln([42.0, -28.0], [42.0, 19.0], false),
            arc(
                [80.027701, 73.644789],
                [36.815847, 23.0],
                [42.0, 19.0],
                true,
            ),
            ln([-36.815847, 23.0], [36.815847, 23.0], true),
            arc(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-36.815847, 23.0],
                true,
            ),
            ln([-42.0, 19.0], [-42.0, -28.0], false),
            ln([-27.5, -28.0], [-42.0, -28.0], true),
        ],
    );
    let s5 = build_sketch(
        &mut snapshot,
        DocumentSketchId(3),
        "Schizzo5",
        rp(),
        &[
            arc(
                [80.027701, 73.644789],
                [29.869298, 29.869298],
                [42.0, 19.0],
                false,
            ),
            ln([42.0, -28.0], [42.0, 19.0], true),
            ln([27.5, -28.0], [42.0, -28.0], true),
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0], true),
            ln([-27.5, -28.0], [-42.0, -28.0], false),
            ln([-42.0, -28.0], [-42.0, 19.0], false),
            arc(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-29.869298, 29.869298],
                false,
            ),
            ln([0.0, 0.0], [-29.869298, 29.869298], true),
            ln([0.0, 0.0], [29.869298, 29.869298], false),
        ],
    );

    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let (_, k1) = add_sym_extrude(
        &mut history,
        document,
        "Estrusione1",
        DocumentSketchId(1),
        s2,
        0.35,
        (None, None),
    );
    let (_, k2) = add_sym_extrude(
        &mut history,
        document,
        "Estrusione2",
        DocumentSketchId(2),
        s4,
        0.80,
        (Some(k1), None),
    );
    let (id3, _) = add_sym_extrude(
        &mut history,
        document,
        "Estrusione3",
        DocumentSketchId(3),
        s5,
        1.94,
        (Some(k2), Some(-4.0)),
    );
    (history, document, id3)
}
