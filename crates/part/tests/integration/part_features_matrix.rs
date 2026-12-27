// SPDX-License-Identifier: GPL-2.0-only
//! Real Martensite feature matrix: Extrude (plain + tapered + multi-body + boolean Cut),
//! Draft (non-no-op), Fillet, Chamfer, Shell, Mirror, RectangularPattern, ADR-0021 lineage,
//! analytic B-Rep picking, ADR-0041 profile discovery, ADR-0042 face-hosted sketches,
//! Viewport tessellation, Drawing HLR, and Assembly body summaries.

use crate::support::{
    COORD_TOL, PICK_TOL, VOLUME_TOL, annulus_sketch, default_mesh_options, default_policy,
    part_doc, rect_sketch, three_disjoint_rects_sketch, xy_at_z, xy_projection_frame,
};
use oblikovati_foundation::WorkPlaneFaceReference;
use oblikovati_part::{PartEvaluationService, PartFeatureDefinition};

#[test]
fn extrude_taper_changes_volume_strictly_vs_untapered_prism() {
    let mut plain = part_doc(20, "Plain");
    let (s1, sel1) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk1 = plain.add_sketch("S1", xy_at_z(0.0), s1).unwrap();
    let f1 = plain
        .append_feature(
            "ExtPlain",
            PartFeatureDefinition::extrude_new_body(sk1, sel1, 2.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut tapered = part_doc(21, "Tapered");
    let (s2, sel2) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk2 = tapered.add_sketch("S2", xy_at_z(0.0), s2).unwrap();
    let f2 = tapered
        .append_feature(
            "ExtTaper",
            PartFeatureDefinition::extrude_new_body(sk2, sel2, 2.0, -0.15).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let v_plain = svc
        .evaluate(&mut plain)
        .unwrap()
        .physical_properties(f1)
        .unwrap()
        .geometry
        .volume;
    let v_taper = svc
        .evaluate(&mut tapered)
        .unwrap()
        .physical_properties(f2)
        .unwrap()
        .geometry
        .volume;
    assert!((v_plain - 32.0).abs() < VOLUME_TOL);
    assert!(
        v_taper > 0.0 && v_taper < v_plain - 1.0,
        "tapered extrude must produce real frustum volume < {v_plain}, got {v_taper}"
    );
}

#[test]
fn draft_feature_modifies_real_brep_volume_and_is_not_a_noop() {
    let mut doc = part_doc(22, "DraftPart");
    let (s, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk = doc.add_sketch("S1", xy_at_z(0.0), s).unwrap();
    let ext = doc
        .append_feature(
            "Box",
            PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let eval1 = svc.evaluate(&mut doc).unwrap();
    let vol_before = eval1.physical_properties(ext).unwrap().geometry.volume;
    let body_key = eval1.body_reference_key(ext).unwrap();
    let top = eval1
        .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap();
    let side = eval1
        .pick_face([10.0, 2.0, 2.0], [-1.0, 0.0, 0.0])
        .unwrap()
        .unwrap();

    let draft = doc
        .append_feature(
            "Draft1",
            PartFeatureDefinition::draft_faces(body_key, top.face_key, vec![side.face_key], 10.0)
                .unwrap(),
        )
        .unwrap();
    let eval2 = svc.evaluate(&mut doc).unwrap();
    let vol_after = eval2.physical_properties(draft).unwrap().geometry.volume;
    assert!(
        (vol_after - vol_before).abs() > 1.0,
        "draft must genuinely modify B-Rep geometry (before={vol_before}, after={vol_after})"
    );
}

#[test]
fn fillet_chamfer_shell_cut_mirror_and_downstream_consumers_work_with_real_lineage() {
    let mut doc = part_doc(23, "ModifyChain");
    let (s, sel) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk = doc.add_sketch("Base", xy_at_z(0.0), s).unwrap();
    let ext = doc
        .append_feature(
            "BaseBox",
            PartFeatureDefinition::extrude_new_body(sk, sel, 4.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let e1 = svc.evaluate(&mut doc).unwrap();
    assert!((e1.physical_properties(ext).unwrap().geometry.volume - 64.0).abs() < VOLUME_TOL);
    assert!(
        e1.pick_face([50.0, 50.0, 50.0], [0.0, 0.0, -1.0])
            .unwrap()
            .is_none()
    );
    assert!(
        e1.pick_edge([50.0, 50.0, 50.0], [0.0, 0.0, -1.0], PICK_TOL)
            .unwrap()
            .is_none()
    );

    let edge_hit = e1
        .pick_edge([4.0, 2.0, 10.0], [0.0, 0.0, -1.0], PICK_TOL)
        .unwrap()
        .unwrap();
    let fillet = doc
        .append_feature(
            "Fillet1",
            PartFeatureDefinition::fillet_constant(
                e1.body_reference_key(ext).unwrap(),
                vec![edge_hit.key],
                0.3,
            )
            .unwrap(),
        )
        .unwrap();
    let e2 = svc.evaluate(&mut doc).unwrap();
    let v_fillet = e2.physical_properties(fillet).unwrap().geometry.volume;
    assert!(v_fillet < 64.0 - 0.05);

    let opp_edge = e2
        .pick_edge([0.0, 2.0, 10.0], [0.0, 0.0, -1.0], PICK_TOL)
        .unwrap()
        .unwrap();
    let chamfer = doc
        .append_feature(
            "Chamfer1",
            PartFeatureDefinition::chamfer_constant(
                e2.body_reference_key(fillet).unwrap(),
                vec![opp_edge.key],
                0.3,
            )
            .unwrap(),
        )
        .unwrap();
    let e3 = svc.evaluate(&mut doc).unwrap();
    let v_chamfer = e3.physical_properties(chamfer).unwrap().geometry.volume;
    assert!(v_chamfer < v_fillet - 0.05);

    // Cut pocket into bottom wall + Mirror to second solid body.
    let (sc, selc) = rect_sketch(1.5, 1.5, 1.0, 1.0);
    let skc = doc.add_sketch("CutSketch", xy_at_z(0.0), sc).unwrap();
    let cut = doc
        .append_feature(
            "Cut1",
            PartFeatureDefinition::extrude_cut(
                skc,
                selc,
                2.0,
                e3.body_reference_key(chamfer).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    let e5 = svc.evaluate(&mut doc).unwrap();
    let v_cut = e5.physical_properties(cut).unwrap().geometry.volume;
    assert!(v_cut < v_chamfer - 1.5);

    let _mirror = doc
        .append_feature(
            "Mirror1",
            PartFeatureDefinition::mirror_new_solid(
                e5.body_reference_key(cut).unwrap(),
                [6.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
            )
            .unwrap(),
        )
        .unwrap();
    let e6 = svc.evaluate(&mut doc).unwrap();
    assert_eq!(e6.body_count(), 2);

    // Verify ADR-0021 keys & downstream Viewport, Drawing HLR, and Assembly consumers.
    assert!(e6.face_reference_keys(cut).unwrap().len() >= 10);
    assert!(!e6.subentity_reference_keys(cut).unwrap().is_empty());
    let meshes = e6
        .tessellate_body((cut, 0), default_mesh_options())
        .unwrap();
    assert!(!meshes.is_empty());
    let [visible, _] = e6.hlr_curves(xy_projection_frame(), 0.01).unwrap();
    assert!(!visible.is_empty());
    let summaries = e6.assembly_body_summaries().unwrap();
    assert_eq!(summaries.len(), 2);
}

#[test]
fn inward_shell_removes_top_face_and_computes_exact_hollow_volume() {
    let mut shell_doc = part_doc(29, "ShellBox");
    let (ss, sels) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sks = shell_doc
        .add_sketch("ShellSketch", xy_at_z(0.0), ss)
        .unwrap();
    let sbox = shell_doc
        .append_feature(
            "ShellBase",
            PartFeatureDefinition::extrude_new_body(sks, sels, 4.0, 0.0).unwrap(),
        )
        .unwrap();
    let mut svc = PartEvaluationService::new();
    let se1 = svc.evaluate(&mut shell_doc).unwrap();
    let top_face = se1
        .pick_face([2.0, 2.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap();
    let shell = shell_doc
        .append_feature(
            "Shell1",
            PartFeatureDefinition::shell_open_faces(
                se1.body_reference_key(sbox).unwrap(),
                vec![top_face.face_key],
                0.25,
            )
            .unwrap(),
        )
        .unwrap();
    let se2 = svc.evaluate(&mut shell_doc).unwrap();
    let v_shell = se2.physical_properties(shell).unwrap().geometry.volume;
    assert!(
        (v_shell - 18.0625).abs() < 0.1,
        "expected exact inward shell volume 18.0625 cm^3, got {v_shell}"
    );
}

#[test]
fn multi_body_extrude_and_rectangular_pattern_preserve_all_body_slots() {
    let mut doc = part_doc(24, "MultiBody");
    let (sketch, selections) = three_disjoint_rects_sketch();
    let sk = doc.add_sketch("ThreeRects", xy_at_z(0.0), sketch).unwrap();
    let _multi = doc
        .append_feature(
            "MultiExt",
            PartFeatureDefinition::extrude_multi_body(sk, selections, 2.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let eval = svc.evaluate(&mut doc).unwrap();
    assert_eq!(eval.body_count(), 1);
    assert_eq!(eval.live_body_slots().len(), 1);
    let vols = eval.all_body_volumes().unwrap();
    assert_eq!(vols.len(), 1);
    assert!((vols[0].2 - 6.0).abs() < VOLUME_TOL);

    let mut pat_doc = part_doc(25, "PatternPart");
    let (s, sel) = rect_sketch(0.0, 0.0, 1.0, 1.0);
    let psk = pat_doc.add_sketch("Seed", xy_at_z(0.0), s).unwrap();
    let seed = pat_doc
        .append_feature(
            "SeedBox",
            PartFeatureDefinition::extrude_new_body(psk, sel, 1.0, 0.0).unwrap(),
        )
        .unwrap();
    let _pat = pat_doc
        .append_feature(
            "Pattern3",
            PartFeatureDefinition::rectangular_pattern_solid(seed, 3, [0.5, 0.0, 0.0]).unwrap(),
        )
        .unwrap();
    let pat_eval = svc.evaluate(&mut pat_doc).unwrap();
    let vols = pat_eval.all_body_volumes().unwrap();
    let total_vol: f64 = vols.iter().map(|t| t.2).sum();
    // 3 overlapping 1x1x1 cubes stepped by 0.5 cm along +X fuse into one 2.0x1.0x1.0 cm solid.
    assert!(
        (total_vol - 2.0).abs() < VOLUME_TOL,
        "expected fused 3-instance pattern volume 2.0, got {total_vol}; vols={vols:?}; health={:?}",
        pat_eval.health()
    );
}

#[test]
fn adr0041_profile_discovery_and_adr0042_face_hosted_sketch_extrude() {
    let mut doc = part_doc(26, "Adr41And42");
    let sk = doc
        .add_sketch("Annulus", xy_at_z(0.0), annulus_sketch(2.0, 1.0))
        .unwrap();
    let regions = doc.discover_sketch_profiles(sk, default_policy()).unwrap();
    assert_eq!(
        regions.len(),
        2,
        "annulus has outer ring + inner disk regions"
    );
    let ring = regions
        .iter()
        .find(|r| !r.holes.is_empty())
        .expect("outer ring region with hole");
    let base = doc
        .append_feature(
            "RingExtrude",
            PartFeatureDefinition::extrude_new_body(sk, ring.selection(), 2.0, 0.0).unwrap(),
        )
        .unwrap();

    let mut svc = PartEvaluationService::new();
    let e1 = svc.evaluate(&mut doc).unwrap();
    let expected_ring_vol = std::f64::consts::PI * (4.0 - 1.0) * 2.0;
    assert!(
        (e1.physical_properties(base).unwrap().geometry.volume - expected_ring_vol).abs() < 0.05
    );

    // ADR-0042: Create a sketch directly on the top planar face of the extruded ring.
    let top_pick = e1
        .pick_face([1.5, 0.0, 10.0], [0.0, 0.0, -1.0])
        .unwrap()
        .unwrap();
    let face_ref = WorkPlaneFaceReference::new(top_pick.face_key.clone()).unwrap();
    let (s_boss, sel_boss) = rect_sketch(-0.4, -0.4, 0.8, 0.8);
    let sk_boss = doc
        .add_sketch_on_face("TopFaceSketch", face_ref, s_boss)
        .unwrap();
    let boss = doc
        .append_feature(
            "BossOnFace",
            PartFeatureDefinition::extrude_new_body(sk_boss, sel_boss, 1.5, 0.0).unwrap(),
        )
        .unwrap();
    let wp_on_face = doc
        .append_feature(
            "OffsetFromFace",
            PartFeatureDefinition::work_plane_offset_from_face(top_pick.face_key, 1.0).unwrap(),
        )
        .unwrap();

    let e2 = svc.evaluate(&mut doc).unwrap();
    assert!((e2.physical_properties(boss).unwrap().geometry.volume - 0.96).abs() < VOLUME_TOL);
    assert!((e2.datum_plane(wp_on_face).unwrap().recipe().origin[2] - 3.0).abs() < COORD_TOL);
}
