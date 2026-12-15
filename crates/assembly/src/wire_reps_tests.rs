// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for all 44 Wave 3B assembly wire methods on `AssemblyCommandSlice` (#4308).

use crate::{AssemblyCommandSlice, AssemblyDocument, identity_transform};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;
mod reps_and_drive;

fn two_occ_assembly() -> (AssemblyDocument, u64, u64) {
    let mut doc = AssemblyDocument::new(DocumentId::new(1).unwrap(), "MainAsm");
    let a = doc
        .place_occurrence("PartA:1", "/a.ipt", identity_transform())
        .unwrap();
    let b = doc
        .place_occurrence("PartB:1", "/b.ipt", identity_transform())
        .unwrap();
    (doc, a, b)
}

fn wire<Req: Serialize, Res: DeserializeOwned>(
    doc: &mut AssemblyDocument,
    method: &str,
    args: &Req,
) -> Res {
    let req = serde_json::to_string(args).expect("encode");
    let raw = AssemblyCommandSlice::dispatch_wire(doc, method, &req)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&raw).expect("decode")
}

fn query<Req: Serialize, Res: DeserializeOwned>(
    doc: &AssemblyDocument,
    method: &str,
    args: &Req,
) -> Res {
    let req = serde_json::to_string(args).expect("encode");
    let raw = AssemblyCommandSlice::dispatch_query(doc, method, &req)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&raw).expect("decode")
}

#[test]
fn assembly_features_all_14_methods_and_declines_round_trip() {
    let (mut doc, a, b) = two_occ_assembly();
    let cut: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD,
        &AddAssemblyFeatureArgs {
            operation: "difference".into(),
            tool_min: [0.0, 0.0, 0.0],
            tool_max: [1.0, 1.0, 1.0],
        },
    );
    assert_eq!(cut.feature.kind, "AssemblyCut");

    let proxy: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
        &AddProxyCutFeatureArgs {
            source: a,
            operation: "difference".into(),
        },
    );
    assert_eq!(proxy.feature.participants.unwrap(), vec![b]);

    let hole: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
        &AddAssemblyHoleArgs {
            center: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            diameter: 0.5,
            depth: 2.0,
        },
    );
    assert_eq!(hole.feature.kind, "AssemblyHole");

    let extrude: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        &AddAssemblyExtrudeArgs {
            sketch_index: 0,
            profile_index: 0,
            distance: 1.5,
            operation: "difference".into(),
        },
    );
    let edited: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_EDIT,
        &EditAssemblyFeatureArgs {
            id: extrude.feature.id,
            scalars: Some(vec![ScalarEdit {
                index: 0,
                value: "3.25".into(),
            }]),
        },
    );
    assert_eq!(edited.feature.scalars.unwrap()[0].value, 3.25);

    let rev: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        &AddAssemblyRevolveArgs {
            sketch_index: 0,
            profile_index: 0,
            origin: [0.0, 0.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            angle: 1.5,
            operation: "union".into(),
        },
    );
    assert_eq!(rev.feature.kind, "AssemblyRevolve");

    let sweep: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        &AddAssemblySweepArgs {
            sketch_index: 0,
            profile_index: 0,
            path: Some(vec![[0.0, 0.0, 0.0], [0.0, 0.0, 5.0]]),
            operation: "intersect".into(),
        },
    );
    assert_eq!(sweep.feature.kind, "AssemblySweep");

    let _chamfer: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        &AddAssemblyChamferArgs {
            edges: Some(vec![AssemblyEdgeRef {
                occurrence: a,
                edge: "e0".into(),
            }]),
            distance: 0.2,
        },
    );
    let _fillet: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        &AddAssemblyFilletArgs {
            edges: Some(vec![AssemblyEdgeRef {
                occurrence: a,
                edge: "e1".into(),
            }]),
            radius: 0.3,
            ..Default::default()
        },
    );
    let _mf: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
        &AddAssemblyMoveFaceArgs {
            faces: Some(vec![AssemblyFaceRef {
                occurrence: b,
                face: "f0".into(),
            }]),
            translation: [1.0, 0.0, 0.0],
        },
    );

    let part_set: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
        &SetAssemblyParticipantsArgs {
            id: cut.feature.id,
            participants: Some(vec![a]),
        },
    );
    assert_eq!(part_set.feature.participants.unwrap(), vec![a]);

    let path_set: AssemblyFeatureResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
        &SetAssemblyParticipantPathsArgs {
            id: cut.feature.id,
            paths: Some(vec![Some(vec!["PartA:1".into()])]),
        },
    );
    assert_eq!(path_set.feature.participant_paths.unwrap().len(), 1);

    let supp: AssemblyFeaturesResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
        &SetAssemblyFeaturesSuppressedArgs {
            i_ds: Some(vec![cut.feature.id]),
            suppressed: true,
        },
    );
    assert!(supp.features.unwrap()[0].suppressed);

    let listed: AssemblyFeaturesResult = query(&doc, METHOD_ASSEMBLY_FEATURES_LIST, &json!({}));
    assert_eq!(listed.features.unwrap().len(), 9);

    // Validation declines.
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD,
            r#"{"operation":"bad","toolMin":[0,0,0],"toolMax":[1,1,1]}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD,
            r#"{"operation":"difference","toolMin":[2,0,0],"toolMax":[1,1,1]}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
            r#"{"origin":[0,0,0],"axis":[0,0,0],"diameter":1,"depth":1}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
            r#"{"origin":[0,0,0],"axis":[0,0,1],"diameter":0,"depth":1}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
            r#"{"edges":[],"distance":1}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
            r#"{"edges":[],"radius":0}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
            r#"{"faces":[],"translation":[1,0,0]}"#
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_EDIT,
            &json!({"id": cut.feature.id, "scalars": []}).to_string()
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_EDIT,
            &json!({"id": extrude.feature.id, "scalars": [{"index": 0, "value": "-1"}]})
                .to_string()
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
            &json!({"id": cut.feature.id, "participants": [999]}).to_string()
        )
        .is_err()
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
            &json!({"id": cut.feature.id, "paths": [["Missing:1"]]}).to_string()
        )
        .is_err()
    );
}

#[test]
fn assembly_parity_12_single_doc_methods_round_trip() {
    let (mut doc, a, b) = two_occ_assembly();
    let ga = ConstraintGeomRef {
        occurrence: a,
        entity: "face:0".into(),
    };
    let gb = ConstraintGeomRef {
        occurrence: b,
        entity: "face:1".into(),
    };

    // Extended constraints (6).
    let _: ConstraintResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
        &AddTransitionalArgs {
            a: ga.clone(),
            b: gb.clone(),
        },
    );
    let _: ConstraintResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
        &AddRotateRotateArgs {
            a: ga.clone(),
            b: gb.clone(),
            ratio: 2.0,
        },
    );
    let _: ConstraintResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
        &AddRotateTranslateArgs {
            a: ga.clone(),
            b: gb.clone(),
            distance: 5.0,
        },
    );
    let _: ConstraintResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
        &AddTranslateTranslateArgs {
            a: ga.clone(),
            b: gb.clone(),
            ratio: 1.5,
        },
    );
    let _: ConstraintResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
        &AddCustomArgs {
            a: ga.clone(),
            b: gb.clone(),
            kind: "gear".into(),
            params: Some(vec![1.0]),
        },
    );
    let _: ConstraintResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
        &SnapConstraintArgs {
            a: ga.clone(),
            b: gb.clone(),
            prefer: "flush".into(),
        },
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
            r#"{"a":{"occurrence":1,"entity":"f"},"b":{"occurrence":2,"entity":"f"},"kind":""}"#
        )
        .is_err()
    );
    assert!(AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_CONSTRAINTS_SNAP, r#"{"a":{"occurrence":1,"entity":"f"},"b":{"occurrence":2,"entity":"f"},"prefer":"bogus"}"#).is_err());

    // Joint origin.
    let jr: AssemblyJointResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        &json!({"a": ga, "b": gb, "gap": 0.0}),
    );
    let upd: AssemblyJointResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
        &SetJointOriginArgs {
            id: jr.joint.id,
            which: 1,
            mode: "offset".into(),
            x_offset: 1.5,
            y_offset: 2.5,
            ..Default::default()
        },
    );
    assert_eq!(upd.joint.origin_one_mode, "offset");
    let _: AssemblyJointResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
        &SetJointOriginArgs {
            id: jr.joint.id,
            which: 2,
            mode: "betweenTwoFaces".into(),
            face_a: ga.clone(),
            face_b: gb.clone(),
            ..Default::default()
        },
    );
    assert!(
        AssemblyCommandSlice::dispatch_wire(
            &mut doc,
            METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
            r#"{"id":1,"which":3,"mode":"infer"}"#
        )
        .is_err()
    );

    // End of features.
    let eof: AssemblyFeaturesResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_SET_END_OF_FEATURES,
        &SetEndOfFeaturesArgs { position: 2 },
    );
    assert!(eof.rolled_back);
    let got_eof: EndOfFeaturesResult = query(&doc, METHOD_ASSEMBLY_GET_END_OF_FEATURES, &json!({}));
    assert_eq!(got_eof.position, 2);

    // Flexible child.
    let _: OccurrenceResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_SET_FLEXIBLE,
        &SetFlexibleOccurrenceArgs {
            id: b,
            flexible: true,
        },
    );
    let _: OccurrenceResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
        &SetFlexibleChildArgs {
            occurrence: b,
            child: "Sub:1".into(),
            ..Default::default()
        },
    );

    // Pattern reposition.
    let pat: CreatePatternResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        &json!({"seed": a, "kind": "rectangular", "count1": 2, "spacing1": 5.0, "direction1": [1,0,0], "count2": 1, "spacing2": 1.0, "direction2": [0,1,0]}),
    );
    let repos: CreatePatternResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
        &RepositionPatternElementArgs {
            pattern: pat.pattern.id,
            element: 1,
            ..Default::default()
        },
    );
    assert!(
        repos
            .pattern
            .elements
            .unwrap()
            .iter()
            .any(|e| e.repositioned)
    );

    // Substitute component.
    let sub: OccurrenceResult = wire(
        &mut doc,
        METHOD_ASSEMBLY_SUBSTITUTE,
        &SubstituteComponentsArgs {
            sources: Some(vec![b]),
            document: 99,
            name: "ProxySub:1".into(),
            ..Default::default()
        },
    );
    assert!(sub.occurrence.substitute);
}
