// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn two_squares() -> [SketchRegionPick; 2] {
    [
        SketchRegionPick {
            measure: SketchRegionMeasure {
                area: 1.,
                perimeter: 4.,
                centroid: [0.5, 0.5],
            },
            inertia: [1. / 12., 1. / 12., 0.],
            triangles: vec![[[0., 0.], [1., 0.], [1., 1.]]],
        },
        SketchRegionPick {
            measure: SketchRegionMeasure {
                area: 1.,
                perimeter: 4.,
                centroid: [2.5, 0.5],
            },
            inertia: [1. / 12., 1. / 12., 0.],
            triangles: vec![[[2., 0.], [3., 0.], [3., 1.]]],
        },
    ]
}

#[test]
fn one_loop_reads_in_millimetres_and_optional_inches() {
    let squares = two_squares();
    let (rows, dual) = region_report_sections(
        &squares[..1],
        &UnitsOfMeasure::default(),
        GuiRegionDualUnits::None,
    );
    assert_eq!(rows[0], "Area 100.000 mm^2");
    assert_eq!(rows[1], "Perimeter 40.000 mm");
    assert_eq!(rows[2], "Centroid X 5.000 Y 5.000 mm");
    assert!(dual.is_empty());

    let (_, inch_rows) = region_report_sections(
        &squares[..1],
        &UnitsOfMeasure::default(),
        GuiRegionDualUnits::Inch,
    );
    assert_eq!(inch_rows[0], "Area 0.155 in^2");
    assert_eq!(inch_rows[1], "Perimeter 1.575 in");
}

#[test]
fn two_loops_add_and_weigh_their_centroids() {
    let squares = two_squares();
    let (rows, _) = region_report_sections(
        &squares,
        &UnitsOfMeasure::default(),
        GuiRegionDualUnits::None,
    );
    assert_eq!(rows[0], "Area 200.000 mm^2");
    assert_eq!(rows[2], "Centroid X 15.000 Y 5.000 mm");
}

#[test]
fn clicking_an_accepted_loop_again_releases_it_and_any_change_drops_the_result() {
    let edit = crate::HeadSketchEdit {
        document: 1,
        sketch: oblikovati_model::document_sketch::DocumentSketchId(1),
        plane: oblikovati_model::sketch::SketchPlane::xy(),
        look_at_plane: true,
    };
    let mut state = SketchRegionState {
        edit,
        generation: 0,
        loops: Vec::new(),
        dual_units: GuiRegionDualUnits::None,
        click_to_add_active: false,
        calculated: false,
        results: vec!["old".into()],
        dual_results: Vec::new(),
        highlight_triangles: Vec::new(),
    };
    let pick = two_squares()[0].clone();
    state.toggle_loop(pick.clone());
    assert!(state.results.is_empty());
    assert_eq!(state.loop_names(), ["Sketch Loop1"]);
    assert_eq!(state.highlight_triangles.len(), 1);
    state.toggle_loop(pick);
    assert!(state.loops.is_empty());
    assert!(state.highlight_triangles.is_empty());
    assert_eq!(state.edit.document, 1);
    assert_eq!(state.generation, 0);
}
