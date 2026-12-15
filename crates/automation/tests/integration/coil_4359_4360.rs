// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end `features.add("coil")` regression tests for #4359 and #4360.
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkAxisArgs},
};
use oblikovati_automation::{FileHost, PartReplayService, PartUpdateAccess};
use serde_json::json;

use crate::draft_harness::{TestFiles, TestGuids, part_workspace_mm};

fn create_xz_circle_sketch(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    major_r_mm: f64,
    profile_r_mm: f64,
) {
    let client = Client::new(FileHost::new(files, guids, "test").with_part_update(replay));
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XZ".into(),
            ..Default::default()
        })
        .expect("create XZ sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "circle".into(),
            points: Some(vec![Some(vec![major_r_mm, 0.0])]),
            radius: format!("{profile_r_mm} mm"),
            ..Default::default()
        })
        .expect("add coil profile circle");
}

fn current_volume_and_centroid_cm(
    files: &mut TestFiles,
    doc: u64,
    replay: &mut PartReplayService,
) -> (f64, [f64; 3]) {
    replay.ensure_part(files, doc).unwrap();
    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let session = files.workspace().session(doc).unwrap();
    let eval = replay.current_part(files, doc).unwrap();
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1, "expected 1 solid body");
    let body = bodies[0];
    let key = body.body_reference_key(session.history(), guid).unwrap();
    let props = body
        .physical_properties(session.history(), guid, key)
        .unwrap();
    (props.geometry.volume, props.geometry.centroid)
}

#[test]
fn coil_wire_api_handles_all_six_issue_4359_cases() {
    let cases = [
        ("case1_r0.3_R2.4_p1_rev6", 0.3, 2.4, 1.0, 6.0),
        ("case2_r0.5_R10_p8_rev1", 0.5, 10.0, 8.0, 1.0),
        ("case3_r0.8_R5.7_p4_rev9.5", 0.8, 5.7, 4.0, 9.5),
        ("case4_r1.0_R5_p2.4_rev5", 1.0, 5.0, 2.4, 5.0),
        ("case5a_r2.0_R10_p8_rev1", 2.0, 10.0, 8.0, 1.0),
        ("case5b_r2.0_R10_p8_rev0.25", 2.0, 10.0, 8.0, 0.25),
        ("case6_r2.0_R10_p409_rev0.11", 2.0, 10.0, 409.0, 0.11),
    ];
    for (name, r_mm, major_r_mm, pitch_mm, revs) in cases {
        let (mut files, doc, mut guids, mut replay, _extrude) = part_workspace_mm();
        create_xz_circle_sketch(&mut files, &mut guids, &mut replay, major_r_mm, r_mm);
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "coil".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": 0,
                "profileIndex": 0,
                "type": "helical",
                "axisRef": "origin/axis/z",
                "pitch": format!("{pitch_mm} mm"),
                "revolutions": format!("{revs}"),
                "operation": "new",
            }))),
        })
        .unwrap_or_else(|err| panic!("{name}: coil failed: {err:?}"));
        let reply_json = reply.0.expect("coil reply");
        assert_eq!(reply_json["healthy"], true, "{name}");
        assert_eq!(reply_json["bodies"], 1, "{name}");
        let (vol_cm3, com_cm) = current_volume_and_centroid_cm(&mut files, doc, &mut replay);
        let expected_z_cm = 0.5 * (pitch_mm * 0.1) * revs;
        let (r_cm, major_r_cm) = (r_mm * 0.1, major_r_mm * 0.1);
        let expected_vol_cm3 =
            std::f64::consts::TAU * major_r_cm * std::f64::consts::PI * r_cm * r_cm * revs;
        assert!(
            (com_cm[2] - expected_z_cm).abs() < 1e-3,
            "{name}: centroid Z expected {expected_z_cm:.6} cm, got {:.6} cm",
            com_cm[2]
        );
        let rel_vol = (vol_cm3 - expected_vol_cm3).abs() / expected_vol_cm3;
        assert!(
            rel_vol < 1e-3,
            "{name}: volume expected {expected_vol_cm3:.6} cm^3, got {vol_cm3:.6} cm^3 (rel {rel_vol:.6})"
        );
    }
}

#[test]
fn coil_wire_api_accepts_sketch_line_work_axis_and_direction_flip_4360() {
    // 1) Sketch construction line axis (`entity/<id>`) with `flipDirection: false` vs `true`
    let mut sketch_line_z = Vec::new();
    for flip in [false, true] {
        let (mut files, doc, mut guids, mut replay, _extrude) = part_workspace_mm();
        create_xz_circle_sketch(&mut files, &mut guids, &mut replay, 10.0, 2.0);
        let line_id = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay),
        )
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 10.0])]),
            construction: true,
            ..Default::default()
        })
        .expect("add construction axis line")
        .entity_id;
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "coil".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": 0,
                "profileIndex": 0,
                "type": "helical",
                "axisRef": format!("entity/{line_id}"),
                "pitch": "8 mm",
                "revolutions": "1",
                "flipDirection": flip,
                "handedness": "right",
                "operation": "new",
            }))),
        })
        .expect("coil with sketch construction line should succeed");
        let reply_json = reply.0.expect("coil reply");
        assert_eq!(reply_json["healthy"], true);
        assert_eq!(reply_json["bodies"], 1);
        let (_, com_cm) = current_volume_and_centroid_cm(&mut files, doc, &mut replay);
        sketch_line_z.push(com_cm[2]);
    }
    assert!(
        (sketch_line_z[0].abs() - 0.4).abs() < 1e-3,
        "unflipped sketch-line coil centroid |Z| expected 0.4 cm, got {:.6} cm",
        sketch_line_z[0]
    );
    assert!(
        (sketch_line_z[0] + sketch_line_z[1]).abs() < 1e-3,
        "flipDirection should negate axial advance: unflipped={:.6}, flipped={:.6}",
        sketch_line_z[0],
        sketch_line_z[1]
    );

    // 2) Work axis (`axis/<id>`) + `direction: "negative"` with left handedness
    let (mut files, doc, mut guids, mut replay, _extrude) = part_workspace_mm();
    create_xz_circle_sketch(&mut files, &mut guids, &mut replay, 10.0, 2.0);
    let created_axis =
        Client::new(FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay))
            .work_axes()
            .create(&CreateWorkAxisArgs {
                kind: "line".into(),
                origin: Some(vec![0.0, 0.0, 0.0]),
                direction: Some(vec![0.0, 0.0, 1.0]),
                ..Default::default()
            })
            .expect("create work axis");
    let axis_num = created_axis
        .ref_
        .rsplit('/')
        .next()
        .expect("axis feature id");
    let short_axis_ref = format!("axis/{axis_num}");
    let reply =
        Client::new(FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay))
            .features()
            .add(&AddFeatureArgs {
                kind: "coil".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": 0,
                    "profileIndex": 0,
                    "type": "helical",
                    "axisRef": short_axis_ref,
                    "pitch": "8 mm",
                    "revolutions": "1",
                    "direction": "negative",
                    "handedness": "left",
                    "operation": "new",
                }))),
            })
            .expect("coil with axis/<id> + direction=negative should succeed");
    assert_eq!(reply.0.expect("coil reply")["healthy"], true);
    let (_, com_cm) = current_volume_and_centroid_cm(&mut files, doc, &mut replay);
    assert!(
        (com_cm[2] - (-0.4)).abs() < 1e-3,
        "negative-direction left-handed coil centroid Z expected -0.4 cm (-4.0 mm), got {:.6} cm",
        com_cm[2]
    );
}

#[test]
fn coil_multiturn_wire_perf_4366() {
    use oblikovati_api::wire::BodyPhysicalPropertiesArgs;
    use std::time::{Duration, Instant};

    let cases = [
        ("r0.3_d2.4_p1_rev6", 0.3, 2.4, 1.0, 6.0),
        ("r0.8_d5.7_p4_rev9.5", 0.8, 5.7, 4.0, 9.5),
        ("r1.0_d5.0_p2.4_rev5", 1.0, 5.0, 2.4, 5.0),
    ];
    for (name, r_mm, d_mm, p_mm, revs) in cases {
        let (mut files, doc, mut guids, mut replay, _extrude) = part_workspace_mm();
        create_xz_circle_sketch(&mut files, &mut guids, &mut replay, d_mm, r_mm);

        let t_add = Instant::now();
        let reply = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "coil".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": 0,
                "profileIndex": 0,
                "type": "helical",
                "axisRef": "origin/axis/z",
                "pitch": format!("{p_mm} mm"),
                "revolutions": format!("{revs}"),
                "operation": "new",
            }))),
        })
        .unwrap_or_else(|err| panic!("{name}: coil failed: {err:?}"));
        let add_ms = t_add.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(reply.0.expect("coil reply")["healthy"], true, "{name}");

        let t_m1 = Instant::now();
        let m1 = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_topology(&mut replay),
        )
        .materials()
        .physical_properties()
        .expect("model.physicalProperties #1");
        let m1_dt = t_m1.elapsed();

        let t_m2 = Instant::now();
        let m2 = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_topology(&mut replay),
        )
        .materials()
        .physical_properties()
        .expect("model.physicalProperties #2");
        let m2_dt = t_m2.elapsed();

        let t_b1 = Instant::now();
        let b1 = Client::new(
            FileHost::new(&mut files, &mut guids, "test").with_part_topology(&mut replay),
        )
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs::default())
        .expect("body.physicalProperties #1");
        let b1_dt = t_b1.elapsed();

        let expected_vol_cm3 = std::f64::consts::TAU
            * (d_mm * 0.1)
            * std::f64::consts::PI
            * (r_mm * 0.1)
            * (r_mm * 0.1)
            * revs;
        let rel_err = (m1.volume - expected_vol_cm3).abs() / expected_vol_cm3;

        let eval = replay.current_part(&files, doc).unwrap();
        let body = eval.ordered_bodies().next().unwrap();
        let t_mesh = Instant::now();
        let tris = oblikovati_martensite::BodyPresentationSource::body_face_display_triangles(
            body,
            oblikovati_martensite::PrismMeshOptions {
                chord_error: 0.002,
                angular_error: 0.1,
            },
        )
        .expect("display mesh");
        let mesh_ms = t_mesh.elapsed().as_secs_f64() * 1000.0;
        let tri_count: usize = tris.iter().map(Vec::len).sum();

        eprintln!(
            "{name}: add={add_ms:.1}ms, model1={:.1}ms, model2={:.2}ms, body1={:.2}ms, mesh={mesh_ms:.1}ms ({tri_count} tris), vol={:.6}cm3 (rel={rel_err:.2e})",
            m1_dt.as_secs_f64() * 1000.0,
            m2_dt.as_secs_f64() * 1000.0,
            b1_dt.as_secs_f64() * 1000.0,
            m1.volume
        );
        assert_eq!(m1.volume, m2.volume);
        assert!((m1.volume * 1000.0 - b1.volume_mm3).abs() < 1e-9);
        assert!(rel_err < 1e-4, "{name}: rel_err={rel_err}");
        assert!(
            m2_dt < Duration::from_millis(10),
            "{name}: repeated model.physicalProperties took {m2_dt:?}"
        );
        assert!(
            b1_dt < Duration::from_millis(10),
            "{name}: cached body.physicalProperties took {b1_dt:?}"
        );
        assert!(
            tri_count < 60_000,
            "{name}: display mesh triangle count {tri_count} exceeded bound"
        );
    }
}
