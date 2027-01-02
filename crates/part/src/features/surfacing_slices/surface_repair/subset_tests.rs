// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::mesh_tools::tests::{add_mesh, values},
    *,
};
use crate::{
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, fixture, selected, typed},
    },
    surfacing::mesh::{TriangleMesh, test_sheets::sheet},
};

/// 4 x 4 cells with two triangles each: half of them flat, and half of them in a steep plane.
fn bent() -> TriangleMesh {
    sheet(4, |x, _| (x - 5.0).max(0.0))
}

/// The key of a flat triangle, which is a face of the newest feature.
fn flat_face(part: &mut Fixture) -> String {
    let feature = part.doc.features().features().last().unwrap().id();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let faces = evaluated.face_reference_keys(feature).unwrap();
    format!("face:{}", crate::kernel::body_queries::hex_key(&faces[0]))
}

fn made(part: &mut Fixture, more: &[(&'static str, PanelValue)]) -> usize {
    let mesh = add_mesh(part, &bent());
    let face = flat_face(part);
    let before = part.doc.features().features().len();
    let region = [("region", selected([face.as_str()]))];
    let all = [&region, more].concat();
    part.panel(Kind::EditMesh, &values("Subset", &[&mesh], &all));
    before
}

fn sizes(part: &mut Fixture, before: usize) -> Vec<usize> {
    let made = &part.doc.features().features()[before..];
    let made: Vec<u64> = made.iter().map(|it| it.id().0).collect();
    let meshes = made
        .into_iter()
        .map(|id| super::super::mesh_tools::tests::mesh_of(part, id));
    meshes.map(|mesh| mesh.triangles.len()).collect()
}

#[test]
fn a_subset_makes_a_mesh_of_the_region_and_the_source_loses_it() {
    let mut part = fixture();
    let before = made(&mut part, &[]);
    assert_eq!(sizes(&mut part, before), [16, 16]);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    assert_eq!(evaluated.evaluation().ordered_bodies().count(), 2);
}

#[test]
fn a_deleted_region_leaves_only_the_rest() {
    let mut part = fixture();
    let only_one = [
        (DELETES, PanelValue::Toggle(true)),
        ("selectionMode", PanelValue::Choice("Lasso".into())),
    ];
    let before = made(&mut part, &only_one);
    assert_eq!(sizes(&mut part, before), [31]);
}

#[test]
fn the_meshes_of_a_subset_have_the_name_of_the_source_and_a_number() {
    let mut part = fixture();
    let before = made(&mut part, &[]);
    let source = part.doc.features().features()[before - 1].id().0;
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let rows = PartFeatureSlice::body_rows(&part.doc, &evaluated).unwrap();
    let mut names: Vec<_> = rows
        .iter()
        .map(|row| (row.feature_id - source, row.name.as_str()))
        .collect();
    names.sort_unstable();
    assert_eq!(names, [(1, "Srf1_2"), (2, "Srf1_1")]);
}

#[test]
fn a_subset_can_stay_hidden() {
    let mut part = fixture();
    made(&mut part, &[(INVISIBLE, PanelValue::Toggle(true))]);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let rows = PartFeatureSlice::body_rows(&part.doc, &evaluated).unwrap();
    let shown: Vec<bool> = rows
        .iter()
        .map(|row| part.doc.body_visible(&row.key))
        .collect();
    assert_eq!(shown.iter().filter(|it| !**it).count(), 1, "{shown:?}");
}

#[test]
fn a_region_with_all_triangles_or_without_one_is_refused() {
    let mut part = fixture();
    let mesh = add_mesh(&mut part, &bent());
    let face = flat_face(&mut part);
    part.assert_panel_refused(Kind::EditMesh, &values("Subset", &[&mesh], &[]), "region");
    let all = [
        ("region", selected([face.as_str()])),
        ("maxAngle", typed("80 deg")),
    ];
    part.assert_panel_refused(
        Kind::EditMesh,
        &values("Subset", &[&mesh], &all),
        "all triangles",
    );
}
