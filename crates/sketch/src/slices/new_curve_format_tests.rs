// SPDX-License-Identifier: GPL-2.0-only
//! The format of a new curve (#4430).

use crate::{Sketch2D, SketchToolKind, SketchToolSlice, SketchWireSession};
use oblikovati_api::types::SketchEntityFormat;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterSheet;

fn thick() -> SketchEntityFormat {
    SketchEntityFormat {
        line_weight: 0.61,
        ..Default::default()
    }
}

/// Draw one line from `points`, and return its identity.
fn line(sketch: &mut Sketch2D, session: &SketchWireSession, points: [&str; 2]) -> u64 {
    let ids = sketch.owned_entity_ids().len() as u64;
    let mut ids = RecipeIdAllocator::restore(Some(100 + ids), &[]).unwrap();
    let points = PanelValue::Selection(points.map(str::to_owned).to_vec());
    let values = [("points".to_owned(), points)].into();
    let sheet = ParameterSheet::new(Default::default());
    let tool = SketchToolSlice::new(SketchToolKind::Line);
    let made = tool.edit_sketch(&values, sketch, &sheet, &mut ids, Some((session, 1)));
    made.expect("a line").0[0]
}

#[test]
fn only_the_next_curve_gets_the_format_that_waits() {
    let (mut sketch, mut session) = (Sketch2D::default(), SketchWireSession::default());
    let first = line(&mut sketch, &session, ["0,0", "10 mm,0"]);
    session.set_curve_format(thick());
    let second = line(&mut sketch, &session, ["0,20 mm", "10 mm,20 mm"]);
    let format = |id| sketch.entity_format(crate::SketchEntityId(id)).unwrap();
    assert_eq!(format(first), None);
    assert_eq!(format(second), Some(&thick()));
    assert_eq!(sketch.entity_format_overrides().len(), 1, "no point has it");
}
