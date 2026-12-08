// SPDX-License-Identifier: GPL-2.0-only
use super::{approx, part_with_4x2x3_cm_block, wire_call};
use oblikovati_api::wire::*;
use oblikovati_automation::FileHost;

#[test]
fn body_queries_end_to_end_on_extruded_block() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);

    // 1. body.rangeBox (default, precise, oriented)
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
    let min = aabb.min.unwrap();
    let max = aabb.max.unwrap();
    approx(min[0], 0.0, 1e-3);
    approx(min[1], 0.0, 1e-3);
    approx(min[2], 0.0, 1e-3);
    approx(max[0], 4.0, 1e-3);
    approx(max[1], 2.0, 1e-3);
    approx(max[2], 3.0, 1e-3);

    let precise: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 0,
            precise: true,
            oriented: false,
            ..Default::default()
        },
    )
    .unwrap();
    approx(precise.max.unwrap()[0], 4.0, 1e-4);

    let obb: BodyRangeBoxResult = wire_call(
        &host,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 0,
            precise: false,
            oriented: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(obb.corner.as_ref().unwrap().len(), 3);
    let mut lens = [
        obb.direction_one.unwrap(),
        obb.direction_two.unwrap(),
        obb.direction_three.unwrap(),
    ]
    .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt());
    lens.sort_by(f64::total_cmp);
    approx(lens[0], 2.0, 1e-2);
    approx(lens[1], 3.0, 1e-2);
    approx(lens[2], 4.0, 1e-2);

    // 2. body.isPointInside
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

    let on_face: IsPointInsideResult = wire_call(
        &host,
        METHOD_BODY_IS_POINT_INSIDE,
        &IsPointInsideArgs {
            body_index: 0,
            shell_index: Some(Box::new(0)),
            point: Some(vec![0.0, 1.0, 1.5]),
            on_tolerance: 1e-5,
        },
    )
    .unwrap();
    assert_eq!(on_face.containment, "on");

    let outside: IsPointInsideResult = wire_call(
        &host,
        METHOD_BODY_IS_POINT_INSIDE,
        &IsPointInsideArgs {
            body_index: 0,
            shell_index: None,
            point: Some(vec![20.0, 0.0, 0.0]),
            on_tolerance: 0.0,
        },
    )
    .unwrap();
    assert_eq!(outside.containment, "outside");

    // 3. body.validate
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
    assert!(val.problems.is_none());

    // 4. body.facetTolerances / body.calculateFacets / body.existingFacets
    let tols_before: FacetTolerancesResult = wire_call(
        &host,
        METHOD_BODY_FACET_TOLERANCES,
        &BodyIndexArgs { body_index: 0 },
    )
    .unwrap();
    assert!(tols_before.tolerances.is_none());

    let facets: FacetSetResult = wire_call(
        &host,
        METHOD_BODY_CALCULATE_FACETS,
        &CalculateFacetsArgs {
            body_index: 0,
            tolerance: 0.05,
            include_texture_map: true,
        },
    )
    .unwrap();
    assert!(facets.vertex_count >= 8);
    assert!(facets.facet_count >= 12);
    assert_eq!(facets.index_count_per_face.as_ref().unwrap().len(), 6);
    assert!(facets.texture_coordinates.is_some());

    let tols_after: FacetTolerancesResult = wire_call(
        &host,
        METHOD_BODY_FACET_TOLERANCES,
        &BodyIndexArgs { body_index: 0 },
    )
    .unwrap();
    assert_eq!(tols_after.tolerances, Some(vec![0.05]));

    let cached: FacetSetResult = wire_call(
        &host,
        METHOD_BODY_EXISTING_FACETS,
        &CalculateFacetsArgs {
            body_index: 0,
            tolerance: 0.05,
            include_texture_map: false,
        },
    )
    .unwrap();
    assert_eq!(cached.facet_count, facets.facet_count);
    assert!(cached.texture_coordinates.is_none());
    assert!(
        wire_call::<_, FacetSetResult>(
            &host,
            METHOD_BODY_EXISTING_FACETS,
            &CalculateFacetsArgs {
                body_index: 0,
                tolerance: 0.25,
                include_texture_map: false,
            },
        )
        .is_err()
    );

    // 5. body.shells & body.wires
    let shells: BodyShellsResult =
        wire_call(&host, METHOD_BODY_SHELLS, &BodyIndexArgs { body_index: 0 }).unwrap();
    let shell_list = shells.shells.unwrap();
    assert_eq!(shell_list.len(), 1);
    assert!(shell_list[0].closed);
    assert!(!shell_list[0].void);
    assert_eq!(shell_list[0].faces, 6);
    assert_eq!(shell_list[0].edges, 12);
    approx(shell_list[0].volume, 24.0, 1e-3);

    let wires: BodyWiresResult =
        wire_call(&host, METHOD_BODY_WIRES, &BodyIndexArgs { body_index: 0 }).unwrap();
    assert!(wires.wires.is_none());

    // 6. body.locateUsingPoint
    let loc_v: LocateUsingPointResult = wire_call(
        &host,
        METHOD_BODY_LOCATE_USING_POINT,
        &LocateUsingPointArgs {
            body_index: 0,
            point: Some(vec![0.01, 0.0, 0.0]),
            entity_kind: "vertex".into(),
            proximity_tolerance: 0.1,
        },
    )
    .unwrap();
    assert!(loc_v.found);
    assert_eq!(loc_v.entity.kind, "vertex");
    approx(loc_v.entity.distance, 0.01, 1e-4);

    let loc_f: LocateUsingPointResult = wire_call(
        &host,
        METHOD_BODY_LOCATE_USING_POINT,
        &LocateUsingPointArgs {
            body_index: 0,
            point: Some(vec![2.0, 1.0, 3.05]),
            entity_kind: "face".into(),
            proximity_tolerance: 0.2,
        },
    )
    .unwrap();
    assert!(loc_f.found);
    assert_eq!(loc_f.entity.kind, "face");
    approx(loc_f.entity.distance, 0.05, 1e-4);

    // 7. body.findUsingRay
    let ray: FindUsingRayResult = wire_call(
        &host,
        METHOD_BODY_FIND_USING_RAY,
        &FindUsingRayArgs {
            body_index: 0,
            origin: Some(vec![2.0, 1.0, -5.0]),
            direction: Some(vec![0.0, 0.0, 1.0]),
            radius: 0.0,
            find_first_only: false,
        },
    )
    .unwrap();
    let hits = ray.hits.unwrap();
    assert_eq!(hits.len(), 2);
    approx(hits[0].distance, 5.0, 1e-4);
    approx(hits[1].distance, 8.0, 1e-4);

    let ray_first: FindUsingRayResult = wire_call(
        &host,
        METHOD_BODY_FIND_USING_RAY,
        &FindUsingRayArgs {
            body_index: 0,
            origin: Some(vec![2.0, 1.0, -5.0]),
            direction: Some(vec![0.0, 0.0, 1.0]),
            radius: 0.0,
            find_first_only: true,
        },
    )
    .unwrap();
    assert_eq!(ray_first.hits.unwrap().len(), 1);

    // 8. body.minimumDistance
    let dist: MinimumDistanceResult = wire_call(
        &host,
        METHOD_BODY_MINIMUM_DISTANCE,
        &MinimumDistanceArgs {
            body_index: 0,
            points: Some(vec![6.0, 1.0, 1.5, 6.0, 1.0, 5.0]),
            radius: 0.5,
        },
    )
    .unwrap();
    approx(dist.distance, 1.5, 1e-4);

    let inside_dist: MinimumDistanceResult = wire_call(
        &host,
        METHOD_BODY_MINIMUM_DISTANCE,
        &MinimumDistanceArgs {
            body_index: 0,
            points: Some(vec![2.0, 1.0, 1.5]),
            radius: 0.0,
        },
    )
    .unwrap();
    approx(inside_dist.distance, 0.0, 1e-6);
}
