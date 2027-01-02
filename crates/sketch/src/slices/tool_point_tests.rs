// SPDX-License-Identifier: GPL-2.0-only
//! The tool Point at a place that already has a sketch point (point-10, #4430).

use super::{SketchToolKind, SketchToolSlice};
use crate::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

const OWNED: SketchEntityId = SketchEntityId(1);

/// Place a point on the point `OWNED` of `sketch`.
fn place_on_owned(sketch: &mut Sketch2D) -> Vec<u64> {
    let sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::restore(Some(100), &[]).unwrap();
    let picked = PanelValue::Selection(vec![format!("#{}", OWNED.0)]);
    let values = BTreeMap::from([("points".to_owned(), picked)]);
    let session = Default::default();
    let tool = SketchToolSlice::new(SketchToolKind::Point);
    let made = tool.edit_sketch(&values, sketch, &sheet, &mut ids, Some((&session, 1)));
    made.expect("a point").0
}

#[test]
fn a_visible_point_gets_a_second_point_that_stays_there() {
    let mut sketch = Sketch2D::default();
    sketch.add_point(OWNED, [1.0, 2.0]).unwrap();
    let made = place_on_owned(&mut sketch);
    assert_eq!(made.len(), 1);
    let new = SketchEntityId(made[0]);
    assert_ne!(new, OWNED);
    assert_eq!(sketch.point(new).unwrap().position, [1.0, 2.0]);
    let relations = sketch.constraints().iter().map(|row| &row.relation);
    let joined = PlanarConstraint::Coincident {
        points: [OWNED, new],
    };
    assert_eq!(relations.collect::<Vec<_>>(), [&joined]);
}

#[test]
fn a_hidden_point_of_a_curve_becomes_visible() {
    let mut sketch = Sketch2D::default();
    sketch.add_defining_point(OWNED, [1.0, 2.0]).unwrap();
    assert_eq!(place_on_owned(&mut sketch), [OWNED.0]);
    assert!(!sketch.is_defining_point(OWNED));
    assert!(sketch.constraints().is_empty());
}
