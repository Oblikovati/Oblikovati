// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch::{Sketch2D, SketchPlane};
use crate::{PartDocument, PartEvaluationService};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};

fn circle_at(x: f64, first: u64) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let [center, circle] = [first, first + 1].map(SketchEntityId);
    sketch.add_point(center, [x, 0.0]).unwrap();
    sketch.add_circle(circle, center, 0.4).unwrap();
    sketch
}

fn add(part: &mut PartDocument, x: f64) -> DocumentSketchId {
    let name = format!("Circle{x}");
    part.add_sketch(&name, SketchPlane::xy(), circle_at(x, 1 + 2 * x as u64))
        .unwrap()
}

fn only(part: &mut PartDocument) -> Option<String> {
    let evaluated = PartEvaluationService::new().evaluate(part).unwrap();
    evaluated.only_profile(part).unwrap()
}

#[test]
fn one_profile_in_the_visible_sketches_is_the_answer() {
    let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    let first = add(&mut part, 0.0);
    let item = Some(format!("sketch:{}/profile/0", first.0));
    assert_eq!(only(&mut part), item);
    let second = add(&mut part, 3.0);
    assert_eq!(only(&mut part), None, "the user must select one of two");
    part.edit_sketches(|sketches, _, _| {
        sketches.set_visible(second, false).unwrap();
        Ok(())
    })
    .unwrap();
    assert_eq!(only(&mut part), item, "a hidden sketch does not count");
}
