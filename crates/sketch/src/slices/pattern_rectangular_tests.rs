// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    SketchToolSlice,
    pattern_shape::{pattern_preview, refused_value},
    pattern_stage::{
        ASSOCIATIVE, BASE, COUNT, EDITED, INCLUSION, INCLUSIONS, REGION, REVERSE, SYMMETRIC,
    },
    test_pattern_support::{PanelValues, grid_values, sheet, sketch},
};
use super::*;
use crate::sketch::{Sketch2D, SketchPatternBoundaryRegion};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::RecipeIdAllocator;

fn recipe(fields: &[(&str, &str)]) -> SketchToolRecipe {
    SketchToolRecipe::from_values(SketchToolKind::RectangularPattern, &grid_values(fields))
}

/// The centers of the circles, sorted, in hundredths of a millimeter.
fn centers(sketch: &Sketch2D) -> Vec<[i64; 2]> {
    let circles = sketch.circles().iter();
    let places = circles.map(|circle| sketch.point(circle.center).unwrap().position);
    let mut places: Vec<_> = places
        .map(|at| at.map(|part| (part * 1000.0).round() as i64))
        .collect();
    places.sort_unstable();
    places
}

/// The columns of the preview, without the seed at 4000.
fn preview(fields: &[(&str, &str)]) -> [Vec<[i64; 2]>; 2] {
    let shown = pattern_preview(&recipe(fields), &sketch(), &sheet());
    [shown.copies, shown.skipped].map(|copies| copies.map_or_else(Vec::new, |(it, _)| centers(&it)))
}

fn place(sketch: &mut Sketch2D, values: &PanelValues) -> Result<usize, DomainError> {
    let mut ids = RecipeIdAllocator::default();
    ids.reserve_through(1000 + sketch.read_index().entity_ids().len() as u64 * 100);
    let tool = SketchToolSlice::new(SketchToolKind::RectangularPattern);
    let made = tool.edit_sketch(values, sketch, &sheet(), &mut ids, None)?;
    Ok(made.0.len())
}

const THREE_BY_TWO: [(&str, &str); 4] = [
    (COUNT, "3"),
    ("rows", "2"),
    ("secondary", "5 mm"),
    ("direction2", "0,1"),
];

#[test]
fn a_reversed_grid_has_its_copies_on_the_other_side() {
    let mut fields = THREE_BY_TWO.to_vec();
    fields.push((REVERSE, "on"));
    let [copies, skipped] = preview(&fields);
    let wanted = [[2000, 0], [2000, 500], [3000, 0], [3000, 500], [4000, 500]];
    assert_eq!(copies, wanted);
    assert!(skipped.is_empty());
}

#[test]
fn the_preview_waits_for_a_direction() {
    assert!(preview(&[("direction1", "")])[0].is_empty());
    assert_eq!(preview(&[])[0], [[5000, 0]]);
}

/// The accepted pattern has whole steps, and the preview shows the fraction (scenario 37).
#[test]
fn a_fitted_fraction_is_wider_in_the_preview() {
    let fraction = [(COUNT, "2.5"), ("primary", "100 mm"), (FITTED, "on")];
    assert_eq!(preview(&fraction)[0], [[10667, 0], [17333, 0]]);
    let mut sketch = sketch();
    assert_eq!(place(&mut sketch, &grid_values(&fraction)).unwrap(), 2);
    assert_eq!(centers(&sketch), [[4000, 0], [9000, 0], [14000, 0]]);
}

#[test]
fn an_even_symmetric_count_has_one_more_copy_on_the_first_side() {
    let mut fields = vec![(COUNT, "4"), (SYMMETRIC, "on")];
    assert_eq!(preview(&fields)[0], [[3000, 0], [5000, 0], [6000, 0]]);
    fields.push((REVERSE, "on"));
    assert_eq!(preview(&fields)[0], [[2000, 0], [3000, 0], [5000, 0]]);
}

#[test]
fn values_out_of_range_are_refused_and_named() {
    let refused = |field, value| refused_value(&recipe(&[(field, value)]), &sheet());
    assert_eq!(refused(COUNT, "0"), Some(COUNT));
    assert_eq!(refused(COUNT, "-2"), Some(COUNT));
    assert_eq!(refused(COUNT, "1"), None);
    for spacing in ["0", "-10 mm"] {
        assert_eq!(refused("primary", spacing), Some("primary"), "{spacing}");
    }
    assert_eq!(refused("rows", "0"), None, "the direction is not set");
    let large = [(COUNT, "100"), ("rows", "100"), ("direction2", "0,1")];
    assert_eq!(refused_value(&recipe(&large), &sheet()), Some("rows"));
    assert!(place(&mut sketch(), &grid_values(&[(COUNT, "0")])).is_err());
    assert!(preview(&[("primary", "0")])[0].is_empty());
    assert_eq!(preview(&[("primary", "-10 mm")])[0], [[3000, 0]]);
}

fn disk(center: [f64; 2], radius: f64) -> SketchPatternBoundaryRegion {
    SketchPatternBoundaryRegion::Circle { center, radius }
}

/// A copy can be in one region or in the other one (scenario 53).
#[test]
fn a_boundary_can_have_two_regions() {
    let regions = [disk([5.0, 0.0], 0.6), disk([7.0, 0.0], 0.6)];
    let regions = serde_json::to_string(&regions).unwrap();
    let fields = [(COUNT, "4"), (REGION, regions.as_str())];
    assert_eq!(
        preview(&fields),
        [vec![[5000, 0], [7000, 0]], vec![[6000, 0]]]
    );
}

#[test]
fn each_included_copy_shows_its_base_point() {
    let region = serde_json::to_string(&[disk([4.0, 0.0], 1.5)]).unwrap();
    let fields = [
        (COUNT, "4"),
        (REGION, region.as_str()),
        (INCLUSION, INCLUSIONS[1]),
        (BASE, "4 cm,0 cm"),
    ];
    let shown = pattern_preview(&recipe(&fields), &sketch(), &sheet());
    assert_eq!(shown.markers, [[4.0, 0.0], [5.0, 0.0]]);
}

#[test]
fn an_edit_starts_with_the_values_of_the_pattern_and_replaces_its_copies() {
    let mut sketch = sketch();
    let mut fields = THREE_BY_TWO.to_vec();
    fields.extend([(REVERSE, "on"), (SUPPRESSED, "1:1")]);
    let before = grid_values(&fields);
    assert_eq!(place(&mut sketch, &before).unwrap(), 4);
    let restored = Sketch2D::from_recipe(&sketch.recipe()).unwrap();
    assert_eq!(
        restored.rectangular_patterns(),
        sketch.rectangular_patterns()
    );
    let id = sketch.rectangular_patterns()[0].id.0;
    let stored = SketchToolSlice::circular_pattern_values(&sketch, id).unwrap();
    let mut stored: PanelValues = stored.into_iter().collect();
    let text = |raw: &str| PanelValue::Text(raw.into());
    let kept = [
        COUNT,
        "rows",
        "primary",
        "secondary",
        REVERSE,
        SUPPRESSED,
        EDITED,
    ];
    let id = id.to_string();
    let wanted = ["3 ul", "2 ul", "10 mm", "5 mm", "on", "1:1", &id];
    assert_eq!(kept.map(|field| stored[field].clone()), wanted.map(text));
    stored.insert(COUNT.into(), text("2"));
    assert_eq!(place(&mut sketch, &stored).unwrap(), 2);
    assert_eq!(centers(&sketch), [[3000, 0], [4000, 0], [4000, 500]]);
    let copies: Vec<_> = sketch.rectangular_patterns()[0].members.iter().collect();
    let copies = copies.iter().flat_map(|copy| &copy.entities).map(|id| id.0);
    assert_eq!(
        sketch.defining_points_of(copies).len(),
        2,
        "one center each"
    );
    stored.insert(ASSOCIATIVE.into(), text("off"));
    place(&mut sketch, &stored).unwrap();
    assert!(sketch.rectangular_patterns().is_empty());
    assert_eq!(sketch.circles().len(), 3);
}

/// The panel offers a new column for the count one (scenario 10).
#[test]
fn an_edit_of_one_column_shows_two() {
    let mut sketch = sketch();
    place(&mut sketch, &grid_values(&[(COUNT, "1")])).unwrap();
    let shown = rectangular_recipe(&sketch.rectangular_patterns()[0].definition);
    assert_eq!(shown.text(COUNT), "2 ul");
}

#[test]
fn a_record_of_an_old_version_is_refused() {
    let mut sketch = sketch();
    place(&mut sketch, &grid_values(&[])).unwrap();
    let mut recipe = sketch.recipe();
    recipe.version = 16;
    assert!(Sketch2D::from_recipe(&recipe).is_err());
}

/// The browser numbers the patterns by their order, thus an edit keeps it.
#[test]
fn an_edited_pattern_keeps_its_place_in_the_list() {
    let mut sketch = sketch();
    for _ in 0..2 {
        place(&mut sketch, &grid_values(&[])).unwrap();
    }
    let ids = |sketch: &Sketch2D| {
        let patterns = sketch.rectangular_patterns().iter();
        patterns.map(|pattern| pattern.id).collect::<Vec<_>>()
    };
    let before = ids(&sketch);
    let stored = SketchToolSlice::circular_pattern_values(&sketch, before[0].0).unwrap();
    place(&mut sketch, &stored.into_iter().collect()).unwrap();
    assert_eq!(ids(&sketch), before);
}
