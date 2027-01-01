// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    sketch::SketchEntityId,
    spatial_sketch::{HelixRow, SpatialSketch},
};

const SKETCH: DocumentSketchId = DocumentSketchId(2);

fn with_rows(rows: &[HelixRow]) -> DocumentSketches {
    let spatial = SpatialSketch::new(SKETCH, None, Vec::new(), Vec::new()).unwrap();
    let axis = [[0.0; 3], [0.0, 0.0, 1.0]];
    let spatial = spatial
        .with_single_helix(SketchEntityId(5), axis, [1.0, 0.0, 0.0], 2.0, 0.5, 3.0)
        .unwrap();
    let mut helix = spatial.helices()[0].clone();
    helix.variation.rows = rows.to_vec();
    let mut sketches = DocumentSketches::default();
    sketches
        .add_spatial(spatial.with_helices(vec![helix]).unwrap())
        .unwrap();
    sketches
}

fn two_rows() -> [HelixRow; 2] {
    [(0.0, 0.5), (3.0, 1.5)].map(|(revolution, pitch)| HelixRow {
        revolution,
        pitch,
        diameter: 2.0,
    })
}

#[test]
fn only_a_helix_with_rows_has_the_new_version() {
    let constant = with_rows(&[]).recipe();
    assert_eq!(constant.version, 14);
    let recipe = with_rows(&two_rows()).recipe();
    assert_eq!(recipe.version, HELIX_ROWS_RECIPE_VERSION);
    let opened = DocumentSketches::from_recipe(&recipe).unwrap();
    assert_eq!(opened.recipe(), recipe);
    let mut shared = opened;
    shared.set_shared(SKETCH, true).unwrap();
    DocumentSketches::from_recipe(&shared.recipe()).unwrap();
}

#[test]
fn an_older_version_with_rows_is_refused() {
    let mut recipe = with_rows(&two_rows()).recipe();
    recipe.version = HELIX_ROWS_RECIPE_VERSION - 1;
    let cause = DocumentSketches::from_recipe(&recipe).unwrap_err();
    assert!(cause.to_string().contains("expected version 25"), "{cause}");
}
