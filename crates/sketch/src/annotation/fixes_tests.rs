// SPDX-License-Identifier: GPL-2.0-only
//! The Fix relations of the items of a sketch (#4430).

use crate::sketch::{Sketch2D, SketchConstraintId, SketchEntityId};
use crate::slices::SketchConstraintSlice;
use crate::tests::shape_fixture::*;
use oblikovati_api::wire::AddConstraintArgs;

fn fixed(kind: &str, entity: u64) -> Sketch2D {
    let mut sketch = sketch_of_each_shape();
    let request = AddConstraintArgs {
        kind: kind.into(),
        entities: Some(vec![entity]),
        ..Default::default()
    };
    let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    SketchConstraintSlice::add_constraint(&mut sketch, &request, 90, &sheet, &[])
        .unwrap_or_else(|cause| panic!("{kind} of {entity}: {cause}"));
    sketch
}

#[test]
fn each_kind_of_fix_is_found_on_the_item_that_it_holds() {
    let wanted = [SketchConstraintId(90)];
    for (kind, entity) in [("fix", CIRCLE), ("fix", FREE_POINT), ("ground", FREE_POINT)] {
        let sketch = fixed(kind, entity);
        assert_eq!(sketch.fixes_on(&[SketchEntityId(entity)]), wanted, "{kind}");
        assert!(sketch.fixes_on(&[SketchEntityId(STEEP_LINE)]).is_empty());
    }
    let line = fixed("ground", FLAT_LINE);
    assert_eq!(line.fixes_on(&line.lines()[0].endpoints), wanted);
    let level = fixed("horizontal", FLAT_LINE);
    assert!(level.fixes_on(&[SketchEntityId(FLAT_LINE)]).is_empty());
}
