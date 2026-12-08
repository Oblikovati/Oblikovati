// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for Wave 1 CAR-01..CAR-04 remediation:
//! - CAR-01: `features.add kind=mirror` on surfacing features (skinned + trimmed)
//! - CAR-02: chained `trimSurface` via `bodyRefs` accumulates both cuts
//! - CAR-03: `body.rangeBox` on trimmed surface reflects trimmed geometry
//! - CAR-04: plane trim `keepInside` (negative normal side) vs `keepOutside` (positive normal side)

use super::{SilentObserver, TestExtrudeAccess, TestGuids, approx, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;

struct SilentFactory;
impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
    }
}

fn test_policy() -> PrismResolutionPolicy {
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

fn make_part_host<'a>(
    files: &'a mut FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    guids: &'a mut TestGuids,
    factory: &'a mut SilentFactory,
    replay: &'a mut PartReplayService,
    extrude: &'a TestExtrudeAccess,
    registry: &'a mut TransientBrepRegistry,
    name: &str,
) -> FileHost<'a, SilentObserver, SilentObserver, MemoryDocumentFiles> {
    let host = FileHost::new(files, guids, "test")
        .with_observer_factory(factory)
        .with_part_update(replay)
        .with_extrusion(extrude)
        .with_transient_brep(registry);
    let _doc: DocumentInfo = wire_call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            ..Default::default()
        },
    )
    .expect("create part");
    host
}

#[test]
fn car03_and_car04_trimmed_plane_range_box_and_keep_semantics() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(950);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let host = make_part_host(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "car03-car04",
    );

    // 100x100 plane: x in [0, 100], y in [0, 100], z = 0.
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "plane",
                "origin": [0.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 100.0,
                "height": 100.0,
                "name": "BasePlane"
            }))),
        },
    )
    .expect("add BasePlane");

    // Trim in half at x = 50 with normal +X and keep="keepInside" -> keeps x in [0, 50] (CAR-04).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "BasePlane"}],
                "tool": {
                    "kind": "plane",
                    "params": {"origin": [50.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0]}
                },
                "keep": "keepInside",
                "name": "HalfInside"
            }))),
        },
    )
    .expect("trim HalfInside");

    // CAR-03: body.rangeBox must shrink from 100x100 to ~50x100.
    let rb: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 0,
            precise: false,
            oriented: false,
            ..Default::default()
        },
    )
    .expect("body.rangeBox");
    let min = rb.min.expect("min");
    let max = rb.max.expect("max");
    approx(min[0], 0.0, 0.5);
    approx(max[0], 50.0, 0.5);
    approx(min[1], 0.0, 0.5);
    approx(max[1], 100.0, 0.5);

    // Also test keep="keepOutside" on a second plane -> keeps x in [30, 100] (CAR-04).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfacePrimitive".into(),
            args: JsonValue(Some(json!({
                "primitive": "plane",
                "origin": [0.0, 0.0, 10.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 100.0,
                "height": 100.0,
                "name": "BasePlane2"
            }))),
        },
    )
    .expect("add BasePlane2");

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "BasePlane2"}],
                "tool": {
                    "kind": "plane",
                    "params": {"origin": [30.0, 0.0, 10.0], "normal": [1.0, 0.0, 0.0]}
                },
                "keep": "keepOutside",
                "name": "OutsideTrim"
            }))),
        },
    )
    .expect("trim OutsideTrim");

    let rb2: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 1,
            precise: false,
            oriented: false,
            ..Default::default()
        },
    )
    .expect("body.rangeBox body 1");
    let min2 = rb2.min.expect("min2");
    let max2 = rb2.max.expect("max2");
    approx(min2[0], 30.0, 0.5);
    approx(max2[0], 100.0, 0.5);
    approx(min2[1], 0.0, 0.5);
    approx(max2[1], 100.0, 0.5);
}

#[test]
fn car01_and_car02_chained_trim_and_mirror_surfacing_via_features_add() {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(980);
    let policy = test_policy();
    let mut replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    let mut registry = TransientBrepRegistry::new();
    let mut factory = SilentFactory;
    let host = make_part_host(
        &mut files,
        &mut guids,
        &mut factory,
        &mut replay,
        &extrude,
        &mut registry,
        "car01-car02",
    );

    // 1. Create a skinned surface on x in [2, 12], y in [0, 10], with a gentle crown in Z.
    let s0 = NurbsCurve3D::line([2.0, 0.0, 0.0], [12.0, 0.0, 0.0]);
    let s1 = NurbsCurve3D::from_cvs(
        2,
        vec![[2.0, 5.0, 0.0], [7.0, 5.0, 1.5], [12.0, 5.0, 0.0]],
        None,
    )
    .unwrap();
    let s2 = NurbsCurve3D::line([2.0, 10.0, 0.0], [12.0, 10.0, 0.0]);

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [s0, s1, s2],
                "name": "HoodSkin"
            }))),
        },
    )
    .expect("add HoodSkin");

    // 2. First trim: keep x <= 8.0
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "HoodSkin"}],
                "tool": {
                    "kind": "plane",
                    "params": {"origin": [8.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0]}
                },
                "keep": "keepInside",
                "name": "TrimX"
            }))),
        },
    )
    .expect("add TrimX");

    // 3. CAR-02: Second chained trim referencing TrimX via bodyRefs, keep y <= 6.0.
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "trimSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": [{"kind": "surfaceBody", "feature": "TrimX"}],
                "tool": {
                    "kind": "plane",
                    "params": {"origin": [0.0, 6.0, 0.0], "normal": [0.0, 1.0, 0.0]}
                },
                "keep": "keepInside",
                "name": "TrimXY"
            }))),
        },
    )
    .expect("add TrimXY");

    let rb_trimmed: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 0,
            precise: false,
            oriented: false,
            ..Default::default()
        },
    )
    .expect("trimmed rangeBox");
    let tmin = rb_trimmed.min.expect("tmin");
    let tmax = rb_trimmed.max.expect("tmax");
    approx(tmin[0], 2.0, 0.25);
    approx(tmax[0], 8.0, 0.25);
    approx(tmin[1], 0.0, 0.25);
    approx(tmax[1], 6.0, 0.25);

    // 4. CAR-01: Mirror the trimmed surfacing feature across the YZ plane (x = 0).
    let mirror_feat: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "mirror".into(),
            args: JsonValue(Some(json!({
                "sourceFeatures": ["TrimXY"],
                "origin": [0.0, 0.0, 0.0],
                "normal": [1.0, 0.0, 0.0]
            }))),
        },
    )
    .expect("CAR-01 mirror surfacing feature");
    assert_eq!(mirror_feat.kind, "mirror");

    // Verify original body (0) is preserved AND mirrored body (1) is reflected to x in [-8, -2].
    let rb_mirrored: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 1,
            precise: false,
            oriented: false,
            ..Default::default()
        },
    )
    .expect("mirrored rangeBox");
    let mmin = rb_mirrored.min.expect("mmin");
    let mmax = rb_mirrored.max.expect("mmax");
    approx(mmin[0], -8.0, 0.25);
    approx(mmax[0], -2.0, 0.25);
    approx(mmin[1], 0.0, 0.25);
    approx(mmax[1], 6.0, 0.25);

    let val: ValidateBodyResult = wire_call(
        &host,
        METHOD_BODY_VALIDATE,
        &ValidateBodyArgs {
            body_index: 1,
            check_level: 2,
        },
    )
    .expect("validate mirrored body");
    assert!(
        val.valid,
        "mirrored surface body must pass B-Rep validation"
    );
}
