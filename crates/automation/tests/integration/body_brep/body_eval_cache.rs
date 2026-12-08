// SPDX-License-Identifier: GPL-2.0-only
//! Tests for body query caching/fast-reject and newly wired `body.*` / `face.*` methods (#4217).
use super::{approx, part_with_4x2x3_cm_block, wire_call};
use oblikovati_api::{client::Client, wire::*};
use oblikovati_automation::FileHost;

#[test]
fn body_query_caches_persist_across_file_hosts_and_invalidate_on_edit() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();

    // Call 1 on Host A: populate rangeBox, validate, facets, strokes caches.
    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);

        let val: ValidateBodyResult = wire_call(
            &host,
            METHOD_BODY_VALIDATE,
            &ValidateBodyArgs {
                body_index: 0,
                check_level: 2,
            },
        )
        .unwrap();
        assert!(val.valid);

        let aabb: BodyRangeBoxResult = wire_call(
            &host,
            METHOD_BODY_RANGE_BOX,
            &BodyRangeBoxArgs {
                body_index: 0,
                precise: false,
                oriented: false,
                ..Default::default()
            },
        )
        .unwrap();
        approx(aabb.max.as_ref().unwrap()[0], 4.0, 1e-3);

        let facets: FacetSetResult = wire_call(
            &host,
            METHOD_BODY_CALCULATE_FACETS,
            &CalculateFacetsArgs {
                body_index: 0,
                tolerance: 0.08,
                include_texture_map: false,
            },
        )
        .unwrap();
        assert!(facets.facet_count >= 12);

        // Repeat calculateFacets hits cache and returns identical counts.
        let facets_repeat: FacetSetResult = wire_call(
            &host,
            METHOD_BODY_CALCULATE_FACETS,
            &CalculateFacetsArgs {
                body_index: 0,
                tolerance: 0.08,
                include_texture_map: true,
            },
        )
        .unwrap();
        assert_eq!(facets_repeat.facet_count, facets.facet_count);
        assert!(facets_repeat.texture_coordinates.is_some());
    }

    // Call 2 on a brand-new Host B (simulating DesktopOwner::document_host() per-RPC host):
    // caches MUST still hit for the unchanged document generation!
    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);

        let tols: FacetTolerancesResult = wire_call(
            &host,
            METHOD_BODY_FACET_TOLERANCES,
            &BodyIndexArgs { body_index: 0 },
        )
        .unwrap();
        assert_eq!(tols.tolerances, Some(vec![0.08]));

        let existing: FacetSetResult = wire_call(
            &host,
            METHOD_BODY_EXISTING_FACETS,
            &CalculateFacetsArgs {
                body_index: 0,
                tolerance: 0.08,
                include_texture_map: false,
            },
        )
        .unwrap();
        assert!(existing.facet_count >= 12);

        // Fast AABB reject for far-outside point, and exact classification for inside point.
        let far_out: IsPointInsideResult = wire_call(
            &host,
            METHOD_BODY_IS_POINT_INSIDE,
            &IsPointInsideArgs {
                body_index: 0,
                shell_index: None,
                point: Some(vec![100.0, 100.0, 100.0]),
                on_tolerance: 0.0,
            },
        )
        .unwrap();
        assert_eq!(far_out.containment, "outside");

        let inside: IsPointInsideResult = wire_call(
            &host,
            METHOD_BODY_IS_POINT_INSIDE,
            &IsPointInsideArgs {
                body_index: 0,
                shell_index: None,
                point: Some(vec![2.0, 1.0, 1.5]),
                on_tolerance: 0.0,
            },
        )
        .unwrap();
        assert_eq!(inside.containment, "inside");

        // Mutate document (create a new sketch) -> bumps history.generation() -> invalidates cache.
        let client = Client::new(host);
        client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .unwrap();
    }

    // Call 3 after edit: new generation has no stale cached facet tolerances.
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);
    let tols_after_edit: FacetTolerancesResult = wire_call(
        &host,
        METHOD_BODY_FACET_TOLERANCES,
        &BodyIndexArgs { body_index: 0 },
    )
    .unwrap();
    assert!(tols_after_edit.tolerances.is_none());
}

#[test]
fn body_strokes_face_evaluate_convexity_and_transient_key_end_to_end() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);

    // 1. body.strokeTolerances / body.calculateStrokes / body.existingStrokes
    let empty_strokes: FacetTolerancesResult = wire_call(
        &host,
        METHOD_BODY_STROKE_TOLERANCES,
        &BodyIndexArgs { body_index: 0 },
    )
    .unwrap();
    assert!(empty_strokes.tolerances.is_none());
    assert!(
        wire_call::<_, StrokeSetResult>(
            &host,
            METHOD_BODY_EXISTING_STROKES,
            &CalculateStrokesArgs {
                body_index: 0,
                tolerance: 0.05,
            },
        )
        .is_err()
    );

    let strokes: StrokeSetResult = wire_call(
        &host,
        METHOD_BODY_CALCULATE_STROKES,
        &CalculateStrokesArgs {
            body_index: 0,
            tolerance: 0.05,
        },
    )
    .unwrap();
    assert_eq!(strokes.polyline_count, 12);
    assert!(strokes.vertex_count >= 24);
    assert_eq!(strokes.polyline_lengths.as_ref().unwrap().len(), 12);

    let existing_strokes: StrokeSetResult = wire_call(
        &host,
        METHOD_BODY_EXISTING_STROKES,
        &CalculateStrokesArgs {
            body_index: 0,
            tolerance: 0.05,
        },
    )
    .unwrap();
    assert_eq!(existing_strokes.vertex_count, strokes.vertex_count);

    let stroke_tols: FacetTolerancesResult = wire_call(
        &host,
        METHOD_BODY_STROKE_TOLERANCES,
        &BodyIndexArgs { body_index: 0 },
    )
    .unwrap();
    assert_eq!(stroke_tols.tolerances, Some(vec![0.05]));

    // 2. Locate top face (z = 3.0) to obtain its face_key and transient_key
    let loc_face: LocateUsingPointResult = wire_call(
        &host,
        METHOD_BODY_LOCATE_USING_POINT,
        &LocateUsingPointArgs {
            body_index: 0,
            point: Some(vec![2.0, 1.0, 3.0]),
            entity_kind: "face".into(),
            proximity_tolerance: 0.1,
        },
    )
    .unwrap();
    assert!(loc_face.found);
    let top_face_key = loc_face.entity.key.clone();
    let top_face_tkey = loc_face.entity.transient_key;

    // 3. face.calculateFacets & face.calculateStrokes
    let face_facets: FacetSetResult = wire_call(
        &host,
        METHOD_FACE_CALCULATE_FACETS,
        &FaceFacetsArgs {
            body_index: 0,
            face_key: top_face_key.clone(),
            tolerance: 0.05,
        },
    )
    .unwrap();
    assert!(face_facets.facet_count >= 2);

    let face_strokes: StrokeSetResult = wire_call(
        &host,
        METHOD_FACE_CALCULATE_STROKES,
        &FaceFacetsArgs {
            body_index: 0,
            face_key: top_face_key.clone(),
            tolerance: 0.05,
        },
    )
    .unwrap();
    assert_eq!(face_strokes.polyline_count, 4);

    // 4. body.faceEvaluate (pointAtParam, normalAtParam, tangents, closestPoint)
    let closest: FaceEvaluateResult = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &FaceEvaluateArgs {
            body_index: 0,
            face_key: top_face_key.clone(),
            mode: FACE_EVAL_CLOSEST_POINT.into(),
            inputs: Some(vec![2.0, 1.0, 5.0]),
            ..Default::default()
        },
    )
    .unwrap();
    let c_pts = closest.points.as_ref().unwrap();
    approx(c_pts[0], 2.0, 1e-3);
    approx(c_pts[1], 1.0, 1e-3);
    approx(c_pts[2], 3.0, 1e-3);
    let uvs = closest.u_vs.as_ref().unwrap();
    assert_eq!(uvs.len(), 2);
    assert_eq!(closest.param_range.as_ref().unwrap().len(), 4);

    let eval_pt: FaceEvaluateResult = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &FaceEvaluateArgs {
            body_index: 0,
            face_key: top_face_key.clone(),
            mode: FACE_EVAL_POINT_AT_PARAM.into(),
            inputs: Some(uvs.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    approx(eval_pt.points.as_ref().unwrap()[2], 3.0, 1e-3);

    let eval_norm: FaceEvaluateResult = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &FaceEvaluateArgs {
            body_index: 0,
            face_key: top_face_key.clone(),
            mode: FACE_EVAL_NORMAL_AT_PARAM.into(),
            inputs: Some(uvs.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    let n = eval_norm.normals.as_ref().unwrap();
    approx(n[2].abs(), 1.0, 1e-3);

    let eval_tan: FaceEvaluateResult = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &FaceEvaluateArgs {
            body_index: 0,
            face_key: top_face_key,
            mode: FACE_EVAL_TANGENTS.into(),
            inputs: Some(uvs.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(eval_tan.u_tangents.as_ref().unwrap().len(), 3);
    assert_eq!(eval_tan.v_tangents.as_ref().unwrap().len(), 3);

    // 5. body.convexityEdges (a rectangular block has 12 convex edges, 0 concave, 0 tangent)
    let convex: ConvexityEdgesResult = wire_call(
        &host,
        METHOD_BODY_CONVEXITY_EDGES,
        &ConvexityEdgesArgs {
            body_index: 0,
            collection: "allConvex".into(),
        },
    )
    .unwrap();
    assert_eq!(convex.edges.as_ref().unwrap().len(), 12);

    let concave: ConvexityEdgesResult = wire_call(
        &host,
        METHOD_BODY_CONVEXITY_EDGES,
        &ConvexityEdgesArgs {
            body_index: 0,
            collection: "allConcave".into(),
        },
    )
    .unwrap();
    assert!(concave.edges.is_none());

    // 6. body.bindTransientKey (round-trip face + shell + missing key)
    let bound_face: BindTransientKeyResult = wire_call(
        &host,
        METHOD_BODY_BIND_TRANSIENT_KEY,
        &BindTransientKeyArgs {
            body_index: 0,
            transient_key: top_face_tkey,
        },
    )
    .unwrap();
    assert!(bound_face.found);
    assert_eq!(bound_face.kind, "face");
    assert_eq!(bound_face.key, loc_face.entity.key);

    let shells: BodyShellsResult =
        wire_call(&host, METHOD_BODY_SHELLS, &BodyIndexArgs { body_index: 0 }).unwrap();
    let shell_tkey = shells.shells.as_ref().unwrap()[0].transient_key;
    let bound_shell: BindTransientKeyResult = wire_call(
        &host,
        METHOD_BODY_BIND_TRANSIENT_KEY,
        &BindTransientKeyArgs {
            body_index: 0,
            transient_key: shell_tkey,
        },
    )
    .unwrap();
    assert!(bound_shell.found);
    assert_eq!(bound_shell.kind, "shell");

    let missing: BindTransientKeyResult = wire_call(
        &host,
        METHOD_BODY_BIND_TRANSIENT_KEY,
        &BindTransientKeyArgs {
            body_index: 0,
            transient_key: 99999,
        },
    )
    .unwrap();
    assert!(!missing.found);
}
