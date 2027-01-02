// SPDX-License-Identifier: GPL-2.0-only
//! Measure reads the curves of the placed blocks at their places in the sketch (#4430).

use super::*;
use crate::sketch::SketchPlane;

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const LINE: SketchEntityId = SketchEntityId(3);
const LOWER: SketchEntityId = SketchEntityId(20);
const UPPER: SketchEntityId = SketchEntityId(21);

/// The block "Bar" is a line of 4 cm along X, and the sketch has a line of 1 cm.
fn two_bars() -> DocumentSketches {
    let mut line = Sketch2D::default();
    line.add_point(SketchEntityId(1), [0.0, 0.0]).unwrap();
    line.add_point(SketchEntityId(2), [4.0, 0.0]).unwrap();
    let ends = [SketchEntityId(1), SketchEntityId(2)];
    line.add_line(LINE, ends).unwrap();
    let mut own = Sketch2D::default();
    own.add_point(SketchEntityId(1), [0.0, -5.0]).unwrap();
    own.add_point(SketchEntityId(2), [1.0, -5.0]).unwrap();
    own.add_line(LINE, ends).unwrap();
    let mut sketches = DocumentSketches::default();
    sketches
        .add(SKETCH, "Sketch1", SketchPlane::xy(), own)
        .unwrap();
    sketches.define_block_geometry("Bar", line).unwrap();
    for (id, at) in [(LOWER, [0.0, 0.0]), (UPPER, [0.0, 2.5])] {
        let bar = SketchBlockInstance::new(id, "Bar", at, 0.0, 1.0).unwrap();
        sketches.insert_block_instance(SKETCH, bar).unwrap();
    }
    sketches
}

fn item(sketches: &DocumentSketches, at: [f64; 2]) -> SketchMeasureItem {
    let geometry = sketches.measure_geometry(SKETCH).unwrap();
    let found = geometry.item_at(at, 0.1);
    let near = sketches.measured_item_at(SKETCH, at, 0.1).unwrap();
    assert_eq!(near, found, "the near blocks and all blocks at {at:?}");
    found.expect("an item")
}

fn report(sketches: &DocumentSketches, items: &[SketchMeasureItem]) -> Result<Vec<String>, String> {
    let units = UnitsOfMeasure::default();
    let geometry = sketches.measure_geometry(SKETCH).unwrap();
    geometry.report(items, (SketchPlane::xy(), &units))
}

#[test]
fn two_placed_lines_report_their_lengths_spacing_and_angle() {
    let sketches = two_bars();
    let items = [[1.0, 0.0], [1.0, 2.5]].map(|at| item(&sketches, at));
    assert_eq!(items.map(|it| it.entity()), [LINE; 2]);
    let blocks = items.map(SketchMeasureItem::block_instance);
    assert_eq!(blocks, [Some(LOWER), Some(UPPER)]);
    let rows = report(&sketches, &items).unwrap();
    let lengths = rows.iter().filter(|row| *row == "Length 40.000 mm");
    assert_eq!(lengths.count(), 2, "{rows:?}");
    for expected in ["Minimum Distance 25.000 mm", "Angle 0.00 deg"] {
        assert!(rows.contains(&expected.to_owned()), "{expected}: {rows:?}");
    }
}

#[test]
fn a_block_uses_its_rotation_and_scale_and_the_sketch_keeps_its_own_items() {
    let mut sketches = two_bars();
    let turned = std::f64::consts::FRAC_PI_2;
    let bar = SketchBlockInstance::new(SketchEntityId(22), "Bar", [9.0, 0.0], turned, 2.0).unwrap();
    sketches.insert_block_instance(SKETCH, bar).unwrap();
    let long = item(&sketches, [9.0, 2.0]);
    assert_eq!(report(&sketches, &[long]).unwrap()[1], "Length 80.000 mm");
    let own = item(&sketches, [0.2, -5.0]);
    assert_eq!(own.block_instance(), None);
    assert_eq!(report(&sketches, &[own]).unwrap()[1], "Length 10.000 mm");
    let geometry = sketches.measure_geometry(SKETCH).unwrap();
    assert_eq!(geometry.item_of_entity(LINE), own);
}

#[test]
fn an_item_stays_on_its_block_when_another_block_goes_away() {
    let mut sketches = two_bars();
    let items = [[1.0, 0.0], [1.0, 2.5]].map(|at| item(&sketches, at));
    sketches.remove_block_instances(SKETCH, &[LOWER]).unwrap();
    assert_eq!(item(&sketches, [1.0, 2.5]), items[1]);
    assert!(report(&sketches, &items[1..]).is_ok());
    let cause = report(&sketches, &items[..1]).unwrap_err();
    assert!(cause.contains("placed block"), "{cause}");
}

#[test]
fn an_empty_block_adds_nothing_and_does_not_stop_measure() {
    let mut sketches = two_bars();
    sketches.define_empty_block("Empty").unwrap();
    let empty = SketchBlockInstance::new(SketchEntityId(23), "Empty", [0.0; 2], 0.0, 1.0).unwrap();
    sketches.insert_block_instance(SKETCH, empty).unwrap();
    assert_eq!(item(&sketches, [1.0, 0.0]).block_instance(), Some(LOWER));
}

#[test]
fn a_selected_block_gives_its_own_curves_and_not_those_of_the_other_block() {
    let sketches = two_bars();
    let (all, shown) = sketches.geometry_with_blocks(SKETCH, &[UPPER.0]).unwrap();
    let ids = shown.into_iter().map(SketchEntityId);
    let points: Vec<_> = ids
        .filter_map(|id| all.point(id).ok().map(|point| point.position))
        .collect();
    assert_eq!(points.len(), 2, "{points:?}");
    assert!(points.contains(&[0.0, 2.5]) && points.contains(&[4.0, 2.5]));
}

#[test]
fn a_place_is_near_only_the_block_that_has_a_curve_there() {
    let mut sketches = two_bars();
    let turned = SketchBlockInstance::new(SketchEntityId(22), "Bar", [9.0, 0.0], 1.0, -2.0);
    sketches
        .insert_block_instance(SKETCH, turned.unwrap())
        .unwrap();
    let on_turned = [9.0 - 4.0 * 1.0_f64.cos(), -4.0 * 1.0_f64.sin()];
    for (at, blocks) in [
        ([1.0, 2.55], vec![UPPER]),
        (on_turned, vec![SketchEntityId(22)]),
        ([1.0, 1.2], vec![]),
    ] {
        let near = sketches.geometry_with(
            SKETCH,
            |instance, definition| is_near(instance, definition.geometry(), (at, 0.1)),
            |_| false,
        );
        let near = near.unwrap();
        let mut found: Vec<_> = near.members.values().map(|(block, _)| *block).collect();
        found.dedup();
        assert_eq!(found, blocks, "{at:?}");
        assert_eq!(matches!(near.geometry, Cow::Borrowed(_)), blocks.is_empty());
    }
}
