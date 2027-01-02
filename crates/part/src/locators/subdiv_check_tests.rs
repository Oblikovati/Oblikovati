// SPDX-License-Identifier: GPL-2.0-only
//! Each check of Subdiv Check Model with good and bad cages (#4405).
use super::{
    LocatorOptions,
    subdiv_check::{CageCheck, CageFaults, NamedCage, SubdivCheck},
    tests::Model,
};
use crate::surfacing::subd::SubdCage;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;
use serde_json::json;

type Field = (String, PanelValue);

fn switch(field: &str, is_on: bool) -> Field {
    (field.into(), PanelValue::Toggle(is_on))
}

fn typed(field: &str, text: &str) -> Field {
    (field.into(), PanelValue::Expression(text.into()))
}

fn run(cages: &[SubdCage], fields: &[Field]) -> CageFaults {
    let units = &UnitsOfMeasure::default();
    let options = &LocatorOptions::shown(fields, units);
    let named = cages.iter().enumerate();
    let named: Vec<_> = named
        .map(|(index, cage)| NamedCage {
            form: index as u64,
            name: format!("Form{}", index + 1),
            cage: cage.clone(),
        })
        .collect();
    SubdivCheck { options, units }.run(&named)
}

/// The problems of one cage with only `check` on.
fn problems(cage: SubdCage, check: &str, limit: Option<Field>) -> Vec<String> {
    let mut fields = vec![switch("checkTriangles", false), switch(check, true)];
    fields.extend(limit);
    let found = run(&[cage], &fields);
    assert_eq!(found.counts.values().sum::<usize>(), found.faults.len());
    found.faults.into_iter().map(|it| it.problem).collect()
}

fn sheet(faces: usize, side: f64) -> SubdCage {
    SubdCage::plane_grid(faces, faces, side, side).unwrap()
}

/// A square that one diagonal divides into two triangles.
fn two_triangles() -> SubdCage {
    let corners = vec![[0.0; 3], [4.0, 0.0, 0.0], [4.0, 4.0, 0.0], [0.0, 4.0, 0.0]];
    SubdCage::new(corners, vec![vec![0, 1, 2], vec![0, 2, 3]]).unwrap()
}

#[test]
fn only_the_triangles_are_checked_at_the_start() {
    let found = run(&[two_triangles(), sheet(2, 10.0)], &[]);
    assert_eq!(found.counts, [(CageCheck::Triangles, 2)].into());
    assert_eq!(found.cages, 2);
    let first = &found.faults[0];
    assert_eq!((first.object.as_str(), first.corners.len()), ("Form1", 3));
}

/// The eight corners of a box have three edges, and a border has three edges at its regular points.
#[test]
fn a_regular_vertex_is_no_star_point() {
    let solid = SubdCage::box_cage(4.0, 4.0, 4.0).unwrap();
    let found = problems(solid.clone(), "checkStarPoints", None);
    assert_eq!(found, ["Star Point with 3 edges"; 8]);
    let found = problems(sheet(3, 10.0), "checkStarPoints", None);
    assert_eq!(found, ["Star Point with 2 edges"; 4], "the corners only");
    let least = Some(typed("leastValence", "4"));
    assert!(problems(solid, "checkStarPoints", least).is_empty());
}

#[test]
fn a_face_with_many_sides_is_found_from_the_limit_on() {
    let ring = |count: usize| {
        let at = |index: usize| std::f64::consts::TAU * index as f64 / count as f64;
        let corners = (0..count).map(|index| [at(index).cos(), at(index).sin(), 0.0]);
        SubdCage::new(corners.collect(), vec![(0..count).collect()]).unwrap()
    };
    assert_eq!(
        problems(ring(5), "checkFaceSides", None),
        ["Face with 5 sides"]
    );
    let least = Some(typed("leastSides", "6"));
    assert!(problems(ring(5), "checkFaceSides", least).is_empty());
}

#[test]
fn an_edge_is_short_below_its_tolerance() {
    let found = problems(sheet(2, 1.0), "checkCageEdges", None);
    assert_eq!(found.len(), 12);
    assert_eq!(found[0], "Short Edge 5 mm");
    let limit = Some(typed("cageEdgeTolerance", "5 mm"));
    assert!(problems(sheet(2, 1.0), "checkCageEdges", limit).is_empty());
}

/// The second sheet is 0.5 mm above the first one, thus each vertex has one neighbour there.
#[test]
fn vertices_overlap_in_one_cage_and_between_two() {
    let mut upper = sheet(2, 10.0);
    for at in &mut upper.vertices {
        at[2] = 0.05;
    }
    let fields = [switch("checkOverlappingCvs", true)];
    let found = run(&[sheet(2, 10.0), upper.clone()], &fields);
    assert_eq!(found.counts[&CageCheck::OverlappingCvs], 9);
    assert_eq!(found.faults[0].object, "Form1, Form2");
    assert_eq!(found.faults[0].problem, "Overlapping CVs 0.5 mm");
    let narrow = typed("cvTolerance", "0.4 mm");
    let found = run(&[sheet(2, 10.0), upper], &[fields[0].clone(), narrow]);
    assert!(found.faults.is_empty());
    let found = problems(sheet(1, 0.05), "checkOverlappingCvs", None);
    assert_eq!(found.len(), 6, "each pair of the four corners");
}

fn panel(fields: &[Field]) -> PropertyPanelSpec {
    let mut model = Model::with("freeformBox", &json!({}));
    model.eval.evaluate(&mut model.doc).unwrap();
    let forms = model.doc.shown_forms();
    let found = model.doc.cage_faults(fields, &forms);
    assert_eq!((found.cages, found.unread.len()), (1, 0));
    let command = "Surface.SubdivCheckModel";
    model.doc.subdiv_check_panel(command, fields, &found)
}

fn rows_of(panel: &PropertyPanelSpec) -> Option<usize> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::Table { rows, .. } => Some(rows.len()),
        _ => None,
    })
}

#[test]
fn the_window_lists_the_faults_and_reset_removes_them() {
    let first = panel(&[]);
    assert_eq!(rows_of(&first), None, "a box has no triangle");
    let limits = [
        "leastValence",
        "leastSides",
        "cvTolerance",
        "cageEdgeTolerance",
    ];
    assert_eq!(first.disabled_fields.len(), limits.len());
    let fields = [switch("checkStarPoints", true)];
    let open = panel(&fields);
    assert_eq!(rows_of(&open), Some(8));
    assert!(!open.disabled_fields.contains("leastValence"));
    let reset = ("reset".to_owned(), PanelValue::Toggle(true));
    assert_eq!(panel(&[fields[0].clone(), reset]), first);
}

#[test]
fn a_feature_without_a_cage_is_told() {
    let model = Model::with(
        "networkSurface",
        &json!({
            "uCurves": [[[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]], [[0.0, 5.0, 0.0], [5.0, 5.0, 0.0]]]
        }),
    );
    let surface = model.doc.features().features()[0].id().0;
    let found = model.doc.cage_faults(&[], &[surface, 99]);
    assert_eq!((found.cages, found.unread.len()), (0, 2), "{found:?}");
    let picked = (
        "checkedForms".to_owned(),
        PanelValue::Choice("Picked".into()),
    );
    assert!(model.doc.checks_picked_forms(&[picked]));
}
