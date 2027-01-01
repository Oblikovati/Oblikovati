// SPDX-License-Identifier: GPL-2.0-only
//! The health of a sketch whose projected geometry did not follow its source (#4405).
use super::*;
use crate::{
    document_sketch::PlacedSketchHealth,
    parameter::ParameterCollection,
    sketch::{Sketch2D, SketchPlane},
};
use oblikovati_foundation::UnitsOfMeasure;

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const LINK: (DocumentSketchId, &str) = (SKETCH, "cut edges");

#[test]
fn a_sketch_is_failed_until_its_geometry_follows_the_source_again() {
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Section", SketchPlane::xy(), Sketch2D::default());
    added.unwrap();
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let cause = SketchError::Definition("a pattern uses line 4".into());
    assert!(
        sketches
            .set_source_failure(LINK, Some(cause.clone()))
            .unwrap()
    );
    assert!(
        !sketches
            .set_source_failure(LINK, Some(cause.clone()))
            .unwrap()
    );
    let placed = sketches.get(SKETCH).unwrap();
    let failed = SketchEvaluation::Failed(cause);
    assert_eq!(
        placed.health(&parameters),
        PlacedSketchHealth::Current(&failed)
    );
    assert!(placed.solve_failure(&parameters, &Ok(Vec::new())).is_some());
    assert!(sketches.set_source_failure(LINK, None).unwrap());
    let placed = sketches.get(SKETCH).unwrap();
    assert!(placed.solve_failure(&parameters, &Ok(Vec::new())).is_none());
}
