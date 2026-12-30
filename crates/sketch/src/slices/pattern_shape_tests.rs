// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    pattern_stage::{ANGLE, COUNT, FITTED, SUPPRESSED, SYMMETRIC},
    test_pattern_support::{sheet, sketch, values},
};
use super::*;
use crate::{
    SketchKernelService, SketchWireSession,
    sketch::{SketchPlane, SketchPlaneOptions},
};
use oblikovati_command_core::{SketchRenderPlane, ToolPick};

const SKETCH: DocumentSketchId = DocumentSketchId(1);

fn document() -> DocumentSketches {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let plane = SketchPlane::new([0.0; 3], axes[0], axes[1], SketchPlaneOptions::default());
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", plane.unwrap(), sketch());
    added.unwrap();
    sketches
}

fn place(sketches: &mut DocumentSketches, values: &PanelValues) -> Result<(), DomainError> {
    let mut ids = RecipeIdAllocator::default();
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    let used = geometry
        .read_index()
        .entity_ids()
        .iter()
        .map(|id| id.0)
        .max();
    let patterns = geometry.circular_patterns().iter().map(|it| it.id.0).max();
    ids.reserve_through(used.max(patterns).unwrap());
    let tool = SketchToolSlice::new(SketchToolKind::CircularPattern);
    tool.place_circular_pattern(values, (sketches, SKETCH), &sheet(), &mut ids)
}

fn circles(sketches: &DocumentSketches) -> usize {
    sketches.get(SKETCH).unwrap().geometry().circles().len()
}

fn refused(fields: &[(&str, &str)]) -> Option<&'static str> {
    let recipe = SketchToolRecipe::from_values(SketchToolKind::CircularPattern, &values(fields));
    refused_value(&recipe, &sheet())
}

fn preview(fields: &[(&str, &str)]) -> [usize; 2] {
    let recipe = SketchToolRecipe::from_values(SketchToolKind::CircularPattern, &values(fields));
    let shown = pattern_preview(&recipe, &sketch(), &sheet());
    [shown.copies, shown.skipped].map(|copies| copies.map_or(0, |(_, ids)| ids.len()))
}

#[test]
fn a_count_below_one_and_a_negative_angle_are_refused() {
    for count in ["0", "-2", "x", "1001"] {
        assert_eq!(refused(&[(COUNT, count)]), Some(COUNT), "{count}");
    }
    assert_eq!(refused(&[(ANGLE, "-1 deg")]), Some(ANGLE));
    assert_eq!(refused(&[(COUNT, "2.5"), (ANGLE, "0")]), None);
    assert_eq!(preview(&[(COUNT, "0")]), [0, 0]);
}

#[test]
fn the_preview_has_the_copies_and_the_suppressed_ones() {
    assert_eq!(preview(&[]), [5, 0]);
    assert_eq!(preview(&[(SUPPRESSED, "1,3")]), [3, 2]);
}

#[test]
fn a_boundary_leaves_out_the_copies_outside_it() {
    let square = SketchPatternBoundaryRegion::Polygon(vec![
        [-4.0, -3.0],
        [4.0, -3.0],
        [4.0, 3.0],
        [-4.0, 3.0],
    ]);
    let region = serde_json::to_string(&[square]).unwrap();
    let quarter = [(COUNT, "4"), (REGION, region.as_str())];
    // The centers of the copies are at (0, 4), (-4, 0), and (0, -4).
    assert_eq!(preview(&quarter), [0, 3]);
    let by_center = [quarter[0], quarter[1], (INCLUSION, INCLUSIONS[2])];
    assert_eq!(preview(&by_center), [1, 2]);
}

#[test]
fn an_edit_replaces_the_copies_and_keeps_the_other_values() {
    let mut sketches = document();
    let fields = [
        (COUNT, "2.5"),
        (ANGLE, "120 deg"),
        (SYMMETRIC, "on"),
        (FITTED, "off"),
    ];
    place(&mut sketches, &values(&fields)).unwrap();
    assert_eq!(circles(&sketches), 2);
    let id = sketches.get(SKETCH).unwrap().geometry().circular_patterns()[0]
        .id
        .0;
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    let stored = SketchToolSlice::circular_pattern_values(geometry, id).unwrap();
    let mut stored: PanelValues = stored.into_iter().collect();
    let text = |raw: &str| PanelValue::Text(raw.into());
    assert_eq!(stored[COUNT], text("2.5 ul"));
    assert_eq!(stored[ANGLE], text("120 deg"));
    assert_eq!(
        [&stored[SYMMETRIC], &stored[FITTED]],
        [&text("on"), &text("off")]
    );
    stored.insert(COUNT.into(), text("4"));
    place(&mut sketches, &stored).unwrap();
    assert_eq!(circles(&sketches), 4);
    let patterns = sketches.get(SKETCH).unwrap().geometry().circular_patterns();
    assert_eq!((patterns.len(), patterns[0].id.0), (1, id));
}

#[test]
fn copies_without_associative_have_no_pattern() {
    let mut sketches = document();
    place(&mut sketches, &values(&[(ASSOCIATIVE, "off")])).unwrap();
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    assert!(geometry.circular_patterns().is_empty());
    let circles = geometry.circles().iter();
    let construction = circles.filter(|it| geometry.is_construction(it.id) == Ok(true));
    assert_eq!(construction.count(), 6);
}

#[test]
fn the_sketch_shows_the_copies_that_its_patterns_leave_out() {
    let mut sketches = document();
    place(&mut sketches, &values(&[(SUPPRESSED, "2")])).unwrap();
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    let shown = skipped_copies(geometry, None);
    assert_eq!(shown.iter().map(|(_, ids)| ids.len()).sum::<usize>(), 1);
    let id = geometry.circular_patterns()[0].id;
    assert!(
        skipped_copies(geometry, Some(id)).is_empty(),
        "the edit shows it"
    );
}

#[test]
fn base_points_need_a_base_point() {
    let region = serde_json::to_string(&[SketchPatternBoundaryRegion::Circle {
        center: [-4.0, 0.0],
        radius: 1.0,
    }]);
    let region = region.unwrap();
    let rule = [
        (COUNT, "4"),
        (REGION, region.as_str()),
        (INCLUSION, INCLUSIONS[1]),
    ];
    assert!(place(&mut document(), &values(&rule)).is_err());
    let with_base = [rule[0], rule[1], rule[2], (BASE, "3.5 cm,0 cm")];
    assert_eq!(preview(&with_base), [1, 2]);
}

/// The pointer stays on a copy after the click that suppresses it. The old copy is still in the
/// sketch, and its picked color must not cover the new look.
#[test]
fn an_edit_does_not_draw_the_old_copy_at_the_pointer() {
    let mut sketches = document();
    place(&mut sketches, &values(&[(COUNT, "3")])).unwrap();
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    let pattern = &geometry.circular_patterns()[0];
    let edit = SketchToolSlice::circular_pattern_values(geometry, pattern.id.0).unwrap();
    let edit: PanelValues = edit.into_iter().collect();
    let old_copy = ToolPick::Entity {
        id: geometry.circles()[1].id.0.to_string(),
        role: "curve".into(),
    };
    let drawn = |pick: Option<&ToolPick>| {
        let strokes = SketchKernelService::preview_click(
            (Some(("Sketch.CircularPattern", &edit)), pick),
            (&[], &[], &[]),
            (geometry, SketchRenderPlane::XY),
            &sheet(),
            (&SketchWireSession::default(), 1),
        );
        strokes
            .sample(0.01, &Default::default())
            .unwrap()
            .items
            .len()
    };
    assert_eq!(drawn(Some(&old_copy)), drawn(None));
}
