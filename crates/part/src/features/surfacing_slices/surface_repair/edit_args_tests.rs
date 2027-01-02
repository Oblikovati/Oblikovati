// SPDX-License-Identifier: GPL-2.0-only
//! Arguments of Edit Mesh that have no control in the panel (#4405).
use super::mesh_tools::tests::{add_mesh, newest_mesh, values};
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, fixture, selected},
    },
    surfacing::mesh::{TriangleMesh, border_loops, joined_meshes, test_sheets::sheet},
};
use serde_json::{Value, json};

/// 5 x 5 cells of 2 cm without the cells in `open`.
fn sheet_with_holes(open: &[usize]) -> TriangleMesh {
    let mut mesh = sheet(5, |_, _| 0.0);
    let triangles = std::mem::take(&mut mesh.triangles);
    let kept = triangles.into_iter().enumerate();
    let kept = kept.filter(|(at, _)| !open.contains(&(at / 2)));
    mesh.triangles = kept.map(|(_, corners)| corners).collect();
    mesh
}

fn surface(selection: &str) -> Value {
    json!(format!("#{}", &selection["body:".len()..]))
}

fn edit(part: &mut Fixture, mesh: &str, mut args: Value) -> TriangleMesh {
    args["surface"] = surface(mesh);
    part.add("editMesh", args);
    newest_mesh(part)
}

#[test]
fn a_patch_fills_only_the_selected_borders_and_its_edit_keeps_them() {
    let mut part = fixture();
    let open = sheet_with_holes(&[6, 18]);
    let hole = border_loops(&open).unwrap();
    let hole = hole.iter().rposition(|it| it.len() == 4).unwrap();
    let mesh = add_mesh(&mut part, &open);
    let args = json!({ "operation": "patch", "borders": [hole] });
    let patched = edit(&mut part, &mesh, args);
    assert_eq!(border_loops(&patched).unwrap().len(), 2);
    part.assert_panel_shows_all_inputs();
    let base = json!({ "operation": "patch", "surface": surface(&mesh) });
    part.assert_refused("editMesh", &base, "borders", json!([-1]));
    part.assert_refused("editMesh", &base, "borders", json!([9]));
}

#[test]
fn a_delete_removes_the_region_and_reads_no_other_argument() {
    let mut part = fixture();
    let mesh = add_mesh(&mut part, &sheet(4, |_, _| 0.0));
    let region = json!({ "seeds": [[1.0, 0.5, 0.0]], "reach": "triangle" });
    let args = json!({ "operation": "delete", "region": region });
    assert_eq!(edit(&mut part, &mesh, args.clone()).triangles.len(), 31);
    part.assert_panel_shows_all_inputs();
    let mut base = args;
    base["surface"] = surface(&mesh);
    part.assert_refused("editMesh", &base, "piece", json!(0));
    part.assert_refused("editMesh", &base, "region", Value::Null);
}

#[test]
fn the_panel_deletes_the_triangles_of_a_click() {
    let mut part = fixture();
    let mesh = add_mesh(&mut part, &sheet(4, |x, _| (x - 5.0).max(0.0)));
    part.assert_panel_refused(Kind::EditMesh, &values("Delete", &[&mesh], &[]), "region");
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let feature = part.doc.features().features().last().unwrap().id();
    let face = &evaluated.face_reference_keys(feature).unwrap()[0];
    let face = format!("face:{}", crate::kernel::body_queries::hex_key(face));
    let region = [("region", selected([face.as_str()]))];
    let before = part.body_count();
    part.panel(Kind::EditMesh, &values("Delete", &[&mesh], &region));
    assert_eq!(newest_mesh(&mut part).triangles.len(), 16);
    assert_eq!(part.body_count(), before);
}

#[test]
fn a_cut_or_a_subset_without_a_piece_keeps_both_parts_in_one_mesh() {
    let mut part = fixture();
    let mesh = add_mesh(&mut part, &sheet(4, |_, _| 0.0));
    let region = json!({ "seeds": [[1.0, 0.5, 0.0]], "reach": "triangle" });
    let both = edit(
        &mut part,
        &mesh,
        json!({ "operation": "subset", "region": region }),
    );
    assert_eq!((both.triangles.len(), both.vertices.len()), (32, 25 + 3));
}

/// The curve of degree 3 is above two layers, thus it is on neither of them.
#[test]
fn a_cut_along_a_direction_takes_a_curve_that_is_not_on_the_mesh() {
    let mut part = fixture();
    let layers = [sheet(8, |_, _| 0.0), sheet(8, |x, _| 2.0 + x * 0.1)];
    let mesh = add_mesh(&mut part, &joined_meshes(&layers));
    let points = [
        [-1.0, 2.0, 9.0],
        [3.0, 5.0, 9.0],
        [7.0, 1.0, 9.0],
        [11.0, 6.0, 9.0],
    ];
    let curve = part.add("cvCurve", json!({ "points": points, "degree": 3 }));
    let curve = json!({ "featureId": curve["id"] });
    let piece = |piece: usize, way: Value| {
        json!({ "operation": "cut", "curve": curve, "piece": piece, "direction": way,
                "keepOriginal": true })
    };
    let whole = layers.iter().map(TriangleMesh::surface_area).sum::<f64>();
    let areas =
        [0, 1].map(|it| edit(&mut part, &mesh, piece(it, json!([0, 0, -1]))).surface_area());
    assert!(
        (areas[0] + areas[1] - whole).abs() < 1e-9,
        "{areas:?} of {whole}"
    );
    assert!(areas.iter().all(|area| *area > 0.3 * whole), "{areas:?}");
    part.assert_panel_shows_all_inputs();
    let mut base = piece(0, Value::Null);
    base["surface"] = surface(&mesh);
    part.assert_refused("editMesh", &base, "direction", json!([0, 0, 0]));
    part.assert_refused("editMesh", &base, "direction", Value::Null);
}
