// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for associative planar-to-spatial endpoint links (#4190).
use super::*;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches, SketchPlacement},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    spatial_sketch::{SpatialSketch, SpatialSketchLine, SpatialSketchPoint},
};

fn sample_spatial_line() -> SpatialSketch {
    SpatialSketch::new(
        DocumentSketchId(20),
        Some("3D Sketch1".into()),
        vec![
            SpatialSketchPoint {
                id: SketchEntityId(201),
                position: [0.0, 0.0, 0.0],
            },
            SpatialSketchPoint {
                id: SketchEntityId(202),
                position: [0.0, 0.0, 5.0],
            },
        ],
        vec![SpatialSketchLine {
            id: SketchEntityId(203),
            endpoints: [SketchEntityId(201), SketchEntityId(202)],
            construction: false,
        }],
    )
    .expect("valid spatial line")
}

#[test]
fn planar_link_roundtrips_recipe_and_updates_endpoint_on_recompute() {
    let link = SpatialSketchPlanarPointLink {
        id: SketchEntityId(210),
        spatial_point: SketchEntityId(201),
        source_sketch: DocumentSketchId(10),
        source_point: SketchEntityId(101),
    };
    let linked = sample_spatial_line()
        .with_planar_point_links(vec![link])
        .expect("attach link");
    assert_eq!(linked.planar_point_links(), &[link]);
    assert!(
        linked
            .linked_planar_sketches()
            .contains(&DocumentSketchId(10))
    );

    let restored = SpatialSketch::from_recipe(&linked.recipe()).expect("restore recipe");
    assert!(linked.same_recipe(&restored));

    let recomputed = restored
        .recompute_planar_point_links(|sk, pt| {
            assert_eq!((sk, pt), (DocumentSketchId(10), SketchEntityId(101)));
            Ok([3.0, 4.0, 0.0])
        })
        .expect("recompute linked point");
    assert_eq!(
        recomputed.point(SketchEntityId(201)).expect("p1").position,
        [3.0, 4.0, 0.0]
    );

    let unlinked = recomputed
        .without_planar_point_link(SketchEntityId(210))
        .expect("remove link");
    assert!(unlinked.planar_point_links().is_empty());
    assert!(
        unlinked
            .without_planar_point_link(SketchEntityId(210))
            .is_err()
    );
}

#[test]
fn planar_link_validation_rejects_missing_zero_and_duplicate_entries() {
    let base = sample_spatial_line();
    let zero_id = SpatialSketchPlanarPointLink {
        id: SketchEntityId(0),
        spatial_point: SketchEntityId(201),
        source_sketch: DocumentSketchId(10),
        source_point: SketchEntityId(101),
    };
    assert!(base.clone().with_planar_point_links(vec![zero_id]).is_err());

    let missing_pt = SpatialSketchPlanarPointLink {
        id: SketchEntityId(211),
        spatial_point: SketchEntityId(999),
        source_sketch: DocumentSketchId(10),
        source_point: SketchEntityId(101),
    };
    assert!(
        base.clone()
            .with_planar_point_links(vec![missing_pt])
            .is_err()
    );

    let link_a = SpatialSketchPlanarPointLink {
        id: SketchEntityId(212),
        spatial_point: SketchEntityId(201),
        source_sketch: DocumentSketchId(10),
        source_point: SketchEntityId(101),
    };
    let dup_id = SpatialSketchPlanarPointLink {
        spatial_point: SketchEntityId(202),
        ..link_a
    };
    assert!(
        base.clone()
            .with_planar_point_links(vec![link_a, dup_id])
            .is_err()
    );

    let dup_pt = SpatialSketchPlanarPointLink {
        id: SketchEntityId(213),
        ..link_a
    };
    assert!(base.with_planar_point_links(vec![link_a, dup_pt]).is_err());
}

#[test]
fn document_sketches_recompute_spatial_planar_links_tracks_2d_edits() {
    let mut sketches = DocumentSketches::default();
    let mut planar = Sketch2D::default();
    let p_id = SketchEntityId(101);
    planar.add_point(p_id, [2.5, -1.5]).expect("add 2D point");
    let planar_id = DocumentSketchId(10);
    sketches
        .add(planar_id, "Sketch1", SketchPlane::xy(), planar)
        .expect("add planar sketch");

    let link = SpatialSketchPlanarPointLink {
        id: SketchEntityId(210),
        spatial_point: SketchEntityId(201),
        source_sketch: planar_id,
        source_point: p_id,
    };
    let spatial = sample_spatial_line()
        .with_planar_point_links(vec![link])
        .expect("attach link");
    sketches.add_spatial(spatial).expect("add spatial sketch");

    let count = sketches
        .recompute_spatial_planar_links(|placed| match placed.placement() {
            SketchPlacement::Fixed(plane) => Ok(plane),
            other => Err(format!("unexpected placement {other:?}")),
        })
        .expect("recompute spatial links");
    assert_eq!(count, 1);
    let moved = sketches
        .spatial(DocumentSketchId(20))
        .expect("spatial sketch")
        .point(SketchEntityId(201))
        .expect("linked point")
        .position;
    assert!((moved[0] - 2.5).abs() < 1e-12);
    assert!((moved[1] + 1.5).abs() < 1e-12);
    assert!(moved[2].abs() < 1e-12);
}
