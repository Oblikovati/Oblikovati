// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end Martensite integration tests for `chamfer` and `fillet` face selection
//! (`faceRefs` and `facesGeom`), seam-edge filtering on cylinders, inner-bore planar loops,
//! combined face+edge deduplication, error reporting, and distance-and-angle chamfer (#4235).
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::{CertifiedFilletAccess, FileHost, PartReplayService, PartUpdateAccess};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use serde_json::json;
use std::f64::consts::PI;

#[path = "draft/harness.rs"]
mod harness;
use harness::{
    SilentObserver, TestExtrudeAccess, TestFiles, TestGuids, add_extruded_block_40x20x30_mm,
    current_volume_and_normals, part_workspace_mm,
};

struct BlendFixture {
    files: TestFiles,
    doc: u64,
    guids: TestGuids,
    replay: PartReplayService,
    extrude: TestExtrudeAccess,
    fillet: CertifiedFilletAccess,
}

impl BlendFixture {
    fn new() -> Self {
        let (files, doc, guids, replay, extrude) = part_workspace_mm();
        let policy = <PartReplayService as PartUpdateAccess<
            SilentObserver,
            SilentObserver,
            MemoryDocumentFiles,
        >>::resolution_policy(&replay)
        .expect("policy");
        let fillet = CertifiedFilletAccess::new(policy).expect("fillet access");
        Self {
            files,
            doc,
            guids,
            replay,
            extrude,
            fillet,
        }
    }

    fn extrude_circle(&mut self, diameter_mm: f64, height_mm: f64, operation: &str) {
        let client = Client::new(
            FileHost::new(&mut self.files, &mut self.guids, "test")
                .with_extrusion(&self.extrude)
                .with_part_update(&mut self.replay),
        );
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .expect("create XY sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![0.0, 0.0])]),
                radius: format!("{} mm", diameter_mm * 0.5),
                ..Default::default()
            })
            .expect("add circle");
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk.sketch_index,
                    "profileIndex": 0,
                    "distance": format!("{height_mm} mm"),
                    "operation": operation,
                }))),
            })
            .expect("extrude circle");
    }

    fn cylinder(diameter_mm: f64, height_mm: f64) -> Self {
        let mut fx = Self::new();
        fx.extrude_circle(diameter_mm, height_mm, "new");
        fx
    }

    fn disc_with_bore(outer_mm: f64, bore_mm: f64, height_mm: f64) -> Self {
        let mut fx = Self::cylinder(outer_mm, height_mm);
        fx.extrude_circle(bore_mm, height_mm, "cut");
        fx
    }

    fn block() -> Self {
        let mut fx = Self::new();
        add_extruded_block_40x20x30_mm(&mut fx.files, &mut fx.guids, &mut fx.replay, &fx.extrude);
        fx
    }

    fn volume(&mut self) -> f64 {
        current_volume_and_normals(&mut self.files, self.doc, &mut self.replay).0
    }

    fn add_feature(
        &mut self,
        kind: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, oblikovati_api::Error> {
        Client::new(
            FileHost::new(&mut self.files, &mut self.guids, "test")
                .with_extrusion(&self.extrude)
                .with_fillet(&self.fillet)
                .with_part_update(&mut self.replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue(Some(args)),
        })
        .map(|reply| reply.0.unwrap_or_default())
    }

    fn face_ref_by_normal(&mut self, target_normal: [f64; 3]) -> String {
        self.replay.ensure_part(&mut self.files, self.doc).unwrap();
        let guid = self
            .files
            .workspace()
            .identity(self.doc)
            .unwrap()
            .internal_name;
        let session = self.files.workspace().session(self.doc).unwrap();
        let eval = self.replay.current_part(&self.files, self.doc).unwrap();
        let body = eval.ordered_bodies().next().expect("solid body");
        for key in body.face_reference_keys(session.history(), guid).unwrap() {
            if let Ok(plane) = body.face_plane(session.history(), guid, &key) {
                let n = plane.normal();
                if n[0] * target_normal[0] + n[1] * target_normal[1] + n[2] * target_normal[2]
                    > 0.99
                {
                    return key.iter().map(|b| format!("{b:02x}")).collect();
                }
            }
        }
        panic!("no planar face with normal {target_normal:?}");
    }
}

#[test]
fn issue_4235_repro_disc_planar_end_faces_chamfer_exact_volume() {
    let mut fx = BlendFixture::cylinder(26.0, 5.0);
    let vol_before = fx.volume();
    let (r_cm, h_cm, d_cm) = (1.3_f64, 0.5_f64, 0.04_f64);
    assert!((vol_before - PI * r_cm * r_cm * h_cm).abs() < 1e-4);

    let reply = fx
        .add_feature(
            "chamfer",
            json!({
                "distance": "0.4 mm",
                "facesGeom": [
                    { "point": [0.0, 0.0, 5.0], "normal": [0.0, 0.0, 1.0] },
                    { "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, -1.0] }
                ]
            }),
        )
        .expect("chamfer both planar end faces via facesGeom");
    assert_eq!(reply["kind"], "chamfer");
    assert_eq!(reply["healthy"], true);
    assert_eq!(reply["bodies"], 1);

    let expected_removed = 2.0 * PI * (r_cm * d_cm * d_cm - d_cm.powi(3) / 3.0);
    let removed = vol_before - fx.volume();
    assert!(
        (removed - expected_removed).abs() < 1e-4,
        "expected removed {expected_removed}, got {removed}"
    );
}

#[test]
fn planar_face_with_inner_bore_blends_both_outer_and_inner_loops() {
    let (r_outer, r_inner, d) = (1.3_f64, 0.5_f64, 0.04_f64);

    // 1. Chamfer via facesGeom using centroid (which falls inside the 10 mm bore!).
    let mut fx = BlendFixture::disc_with_bore(26.0, 10.0, 5.0);
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "chamfer",
            json!({
                "distance": "0.4 mm",
                "facesGeom": [{ "centroid": [0.0, 0.0, 5.0], "normal": [0.0, 0.0, 1.0] }]
            }),
        )
        .expect("chamfer annular face with bore via centroid facesGeom");
    assert_eq!(reply["healthy"], true);
    let expected_removed = PI * d * d * (r_outer + r_inner);
    let removed = vol_before - fx.volume();
    assert!(
        (removed - expected_removed).abs() < 1e-4,
        "annular chamfer: expected removed {expected_removed}, got {removed}"
    );

    // 2. Fillet via facesGeom using point on the annulus.
    let mut fx = BlendFixture::disc_with_bore(26.0, 10.0, 5.0);
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "fillet",
            json!({
                "radius": "0.4 mm",
                "facesGeom": [{ "point": [9.0, 0.0, 5.0], "normal": [0.0, 0.0, 1.0] }]
            }),
        )
        .expect("fillet annular face with bore via point facesGeom");
    assert_eq!(reply["healthy"], true);
    let removed = vol_before - fx.volume();
    let outer_only_approx = (1.0 - PI * 0.25) * d * d * (2.0 * PI * r_outer);
    assert!(
        removed > outer_only_approx * 1.25 && removed < expected_removed,
        "annular fillet removed {removed} (outer-only approx {outer_only_approx})"
    );
}

#[test]
fn cylindrical_face_skips_seam_and_blends_both_end_circles() {
    let (r_cm, d_cm) = (1.3_f64, 0.05_f64);
    let expected_chamfer_removed = 2.0 * PI * (r_cm * d_cm * d_cm - d_cm.powi(3) / 3.0);

    let mut fx = BlendFixture::cylinder(26.0, 5.0);
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "chamfer",
            json!({
                "distance": "0.5 mm",
                "facesGeom": [{ "point": [13.0, 0.0, 2.5], "normal": [1.0, 0.0, 0.0] }]
            }),
        )
        .expect("chamfer cylindrical face via facesGeom");
    assert_eq!(reply["healthy"], true);
    let removed = vol_before - fx.volume();
    assert!(
        (removed - expected_chamfer_removed).abs() < 1e-4,
        "cylinder chamfer: expected removed {expected_chamfer_removed}, got {removed}"
    );

    let mut fx = BlendFixture::cylinder(26.0, 5.0);
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "fillet",
            json!({
                "radius": "0.5 mm",
                "facesGeom": [{ "point": [13.0, 0.0, 2.5], "normal": [1.0, 0.0, 0.0] }]
            }),
        )
        .expect("fillet cylindrical face via facesGeom");
    assert_eq!(reply["healthy"], true);
    let removed = vol_before - fx.volume();
    let approx_both = 2.0 * (1.0 - PI * 0.25) * d_cm * d_cm * (2.0 * PI * r_cm);
    assert!(
        (removed - approx_both).abs() / approx_both < 0.05,
        "cylinder fillet: expected ~{approx_both}, got {removed}"
    );
}

#[test]
fn face_refs_and_combined_selectors_work_for_chamfer_and_fillet() {
    let (r_cm, d_cm) = (1.3_f64, 0.04_f64);
    let expected_one_end = PI * (r_cm * d_cm * d_cm - d_cm.powi(3) / 3.0);

    // 1. Chamfer via faceRefs + duplicate facesGeom (deduplicates cleanly).
    let mut fx = BlendFixture::cylinder(26.0, 5.0);
    let top_face = fx.face_ref_by_normal([0.0, 0.0, 1.0]);
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "chamfer",
            json!({
                "distance": "0.4 mm",
                "faceRefs": [top_face],
                "facesGeom": [{ "point": [0.0, 0.0, 5.0], "normal": [0.0, 0.0, 1.0] }]
            }),
        )
        .expect("chamfer via faceRefs + duplicate facesGeom");
    assert_eq!(reply["healthy"], true);
    assert!(((vol_before - fx.volume()) - expected_one_end).abs() < 1e-4);

    // 2. Fillet via faceRefs.
    let mut fx = BlendFixture::cylinder(26.0, 5.0);
    let top_face = fx.face_ref_by_normal([0.0, 0.0, 1.0]);
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "fillet",
            json!({ "radius": "0.4 mm", "faceRefs": [top_face] }),
        )
        .expect("fillet via faceRefs");
    assert_eq!(reply["healthy"], true);
    assert!(vol_before - fx.volume() > 1e-4);

    // 3. Combine facesGeom (top face of 40x20x30 block) + overlapping edgesGeom.
    let mut fx = BlendFixture::block();
    let vol_before = fx.volume();
    let reply = fx
        .add_feature(
            "chamfer",
            json!({
                "distance": "2 mm",
                "facesGeom": [{ "point": [20.0, 10.0, 30.0], "normal": [0.0, 0.0, 1.0] }],
                "edgesGeom": [{ "midpoint": [20.0, 0.0, 30.0], "direction": [1.0, 0.0, 0.0] }]
            }),
        )
        .expect("chamfer combining facesGeom and overlapping edgesGeom");
    assert_eq!(reply["healthy"], true);
    let expected_removed = 4.0 * 2.0 * 0.2
        - (0.2 / 3.0) * (4.0 * 2.0 + 3.6 * 1.6 + (4.0 * 2.0 * 3.6 * 1.6_f64).sqrt());
    assert!(((vol_before - fx.volume()) - expected_removed).abs() < 1e-3);
}

#[test]
fn unresolved_face_selectors_return_readable_errors_without_raw_bytes() {
    let mut fx = BlendFixture::cylinder(26.0, 5.0);
    let gen_before = fx.files.workspace().session(fx.doc).unwrap().generation();

    for kind in ["chamfer", "fillet"] {
        let param_key = if kind == "chamfer" {
            "distance"
        } else {
            "radius"
        };
        let err_geom = fx
            .add_feature(
                kind,
                json!({
                    param_key: "0.4 mm",
                    "facesGeom": [{ "point": [999.0, 888.0, 777.0], "normal": [0.0, 0.0, 1.0] }]
                }),
            )
            .expect_err("unmatched facesGeom must fail");
        let msg = err_geom.to_string();
        assert!(
            msg.contains("999.0") && msg.contains("matched no face"),
            "{msg}"
        );

        let err_ref = fx
            .add_feature(
                kind,
                json!({ param_key: "0.4 mm", "faceRefs": ["deadbeef"] }),
            )
            .expect_err("unmatched faceRefs must fail");
        let ref_msg = err_ref.to_string();
        assert!(
            ref_msg.contains("deadbeef")
                && ref_msg.contains("matched no face")
                && !ref_msg.contains("[222, 173, 190, 239]"),
            "error must be readable without raw byte arrays: {ref_msg}"
        );
    }
    assert_eq!(
        fx.files.workspace().session(fx.doc).unwrap().generation(),
        gen_before
    );
}

#[test]
fn distance_and_angle_45_deg_chamfer_matches_equal_distance_on_cylinder() {
    let mut removed = Vec::new();
    for args in [
        json!({
            "distance": "0.5 mm",
            "facesGeom": [{ "point": [5.0, 0.0, 6.0], "normal": [1.0, 0.0, 0.0] }]
        }),
        json!({
            "chamferType": "distance-and-angle",
            "distance": "0.5 mm",
            "angle": "45 deg",
            "facesGeom": [{ "point": [5.0, 0.0, 6.0], "normal": [1.0, 0.0, 0.0] }]
        }),
    ] {
        let mut fx = BlendFixture::cylinder(10.0, 12.0);
        let vol_before = fx.volume();
        let reply = fx.add_feature("chamfer", args).expect("chamfer cylinder");
        assert_eq!(reply["healthy"], true);
        removed.push(vol_before - fx.volume());
    }
    assert!(
        (removed[0] - removed[1]).abs() < 1e-5,
        "equal-distance ({}) vs 45-deg distance-and-angle ({})",
        removed[0],
        removed[1]
    );
}
