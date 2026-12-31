// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{document_sketch::WorkPlaneOrigin, sketch::Sketch2D, spatial_sketch::SpatialSketch};

const PLANAR: DocumentSketchId = DocumentSketchId(1);
const SPATIAL: DocumentSketchId = DocumentSketchId(2);

fn two_sketches() -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    sketches
        .add_on_origin_plane(PLANAR, "Sketch1", WorkPlaneOrigin::XY, Sketch2D::default())
        .unwrap();
    let spatial = SpatialSketch::new(SPATIAL, None, Vec::new(), Vec::new()).unwrap();
    sketches.add_spatial(spatial).unwrap();
    sketches
}

#[test]
fn a_file_keeps_the_shared_sketches_of_both_kinds() {
    let mut sketches = two_sketches();
    let before = sketches.recipe();
    for id in [PLANAR, SPATIAL] {
        sketches.set_shared(id, true).unwrap();
    }
    let recipe = sketches.recipe();
    assert_eq!(recipe.version, SHARING_RECIPE_VERSION);
    let opened = DocumentSketches::from_recipe(&recipe).unwrap();
    assert!(opened.is_shared(PLANAR) && opened.is_shared(SPATIAL));
    for id in [PLANAR, SPATIAL] {
        sketches.set_shared(id, false).unwrap();
    }
    assert_eq!(
        sketches.recipe(),
        before,
        "an unshared document is as before"
    );
}

#[test]
fn a_shared_sketch_makes_the_document_different() {
    let mut sketches = two_sketches();
    let before = sketches.clone();
    sketches.set_shared(SPATIAL, true).unwrap();
    assert!(!sketches.same_recipe(&before));
}

#[test]
fn a_deleted_sketch_is_not_shared_and_the_file_opens() {
    let mut sketches = two_sketches();
    for id in [PLANAR, SPATIAL] {
        sketches.set_shared(id, true).unwrap();
    }
    sketches.remove(PLANAR).unwrap();
    sketches.remove_spatial(SPATIAL).unwrap();
    assert!(sketches.recipe().shared.is_empty());
    DocumentSketches::from_recipe(&sketches.recipe()).unwrap();
}

#[test]
fn an_older_version_with_shared_sketches_is_refused() {
    let mut sketches = two_sketches();
    sketches.set_shared(PLANAR, true).unwrap();
    let mut recipe = sketches.recipe();
    recipe.version = SHARING_RECIPE_VERSION - 1;
    let cause = DocumentSketches::from_recipe(&recipe).unwrap_err();
    assert!(cause.to_string().contains("expected version 24"), "{cause}");
}
