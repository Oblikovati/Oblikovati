// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    surfacing::mesh::{TriangleMesh, border_loops},
};
use oblikovati_command_core::{InteractiveTool, ToolStepOutcome};
use oblikovati_parameters::ParameterSheet;
use serde_json::json;
use std::fmt::Write;

/// Add flat squares of 2 x 2 cells of 1 cm as one mesh, each with its first corner at an X of
/// `starts`; gives the selection of the mesh.
fn add_squares(part: &mut Fixture, starts: &[f64]) -> String {
    let mut text = String::from("solid mesh\n");
    for (x, cell) in starts
        .iter()
        .flat_map(|x| (0..4).map(move |cell| (x, cell)))
    {
        let [low, y] = [x + f64::from(cell / 2), f64::from(cell % 2)];
        let [a, b] = [[low, y], [low + 1.0, y]];
        let [c, d] = [[low + 1.0, y + 1.0], [low, y + 1.0]];
        for corners in [[a, b, c], [a, c, d]] {
            text.push_str("facet normal 0 0 1\nouter loop\n");
            for [x, y] in corners {
                writeln!(text, "vertex {x} {y} 0").unwrap();
            }
            text.push_str("endloop\nendfacet\n");
        }
    }
    let args = json!({ "path": text + "endsolid mesh\n", "solid": false });
    format!("body:{}", part.add("mesh", args)["id"])
}

/// Add a mesh as one feature; gives the selection of it.
///
/// Example: `let mesh = add_mesh(&mut part, &sheet(4, |_, _| 0.0));`
pub(crate) fn add_mesh(part: &mut Fixture, mesh: &TriangleMesh) -> String {
    let mut text = String::from("solid mesh\n");
    for corners in &mesh.triangles {
        text.push_str("facet normal 0 0 1\nouter loop\n");
        for [x, y, z] in corners.map(|at| mesh.vertices[at]) {
            writeln!(text, "vertex {x} {y} {z}").unwrap();
        }
        text.push_str("endloop\nendfacet\n");
    }
    let args = json!({ "path": text + "endsolid mesh\n", "solid": false });
    format!("body:{}", part.add("mesh", args)["id"])
}

/// The mesh of the newest feature after its operation.
pub(in super::super) fn newest_mesh(part: &mut Fixture) -> TriangleMesh {
    let id = part.doc.features().features().last().unwrap().id().0;
    mesh_of(part, id)
}

/// The mesh of the feature `id` after its operation.
///
/// Example: `let area = mesh_of(&mut part, 3).surface_area();`
pub(in super::super) fn mesh_of(part: &mut Fixture, id: u64) -> TriangleMesh {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let selector = oblikovati_api::wire::featureargs::SurfacingEntityRef {
        feature_id: id,
        ..Default::default()
    };
    let place = (&part.doc, &evaluated);
    let surface =
        crate::features::wire_surfacing_refs::surface_reference_in(place, &selector, "mesh");
    let sources = crate::features::wire_surfacing_refs::live_snapshot(&part.doc, &evaluated, &[]);
    let surface = surface.unwrap();
    crate::feature::surfacing_feature::mesh_of_body(&sources, &surface, None).unwrap()
}

pub(in super::super) fn values<'a>(
    operation: &str,
    meshes: &[&str],
    more: &[(&'a str, PanelValue)],
) -> Vec<(&'a str, PanelValue)> {
    let fixed = [
        ("operation", chosen(operation)),
        (
            "surfaces",
            PanelValue::Selection(meshes.iter().map(|it| (*it).to_owned()).collect()),
        ),
    ];
    fixed.into_iter().chain(more.iter().cloned()).collect()
}

#[test]
fn a_merge_makes_one_mesh_of_all_and_needs_two() {
    let mut part = fixture();
    let meshes = [0.0, 3.0, 6.0].map(|x| add_squares(&mut part, &[x]));
    let keys = meshes.each_ref().map(String::as_str);
    part.assert_panel_refused(
        Kind::EditMesh,
        &values("Merge", &keys[..1], &[]),
        "two or more",
    );
    part.panel(Kind::EditMesh, &values("Merge", &keys, &[]));
    let merged = newest_mesh(&mut part);
    assert_eq!(merged.triangles.len(), 24);
    assert_eq!(border_loops(&merged).unwrap().len(), 3);
}

#[test]
fn a_weld_closes_a_seam_of_duplicated_vertices() {
    let mut part = fixture();
    let mesh = add_squares(&mut part, &[0.0, 2.0005]);
    let weld = |size: &str| values("Weld Vertices", &[&mesh], &[("weldTolerance", typed(size))]);
    part.assert_panel_refused(Kind::EditMesh, &weld("0.001 mm"), "no vertices");
    part.panel(Kind::EditMesh, &weld("0.01 mm"));
    assert_eq!(border_loops(&newest_mesh(&mut part)).unwrap().len(), 1);
}

#[test]
fn a_stitch_closes_a_gap_in_the_tolerance_only() {
    let mut part = fixture();
    let mesh = add_squares(&mut part, &[0.0, 2.02]);
    let stitch = |size: &str| values("Stitch", &[&mesh], &[("stitchTolerance", typed(size))]);
    part.assert_panel_refused(Kind::EditMesh, &stitch("0.1 mm"), "open");
    part.panel(Kind::EditMesh, &stitch("0.5 mm"));
    assert_eq!(border_loops(&newest_mesh(&mut part)).unwrap().len(), 1);
}

#[test]
fn the_boundaries_are_one_closed_curve_for_each_border() {
    let mut part = fixture();
    let mesh = add_squares(&mut part, &[0.0, 3.0]);
    let before = part.doc.features().features().len();
    let made = part.try_panel(Kind::EditMesh, &values("Boundaries", &[&mesh], &[]));
    made.unwrap();
    let curves = &part.doc.features().features()[before..];
    assert_eq!(curves.len(), 2);
    for curve in curves {
        let PartFeatureDefinition::Surfacing(made) = curve.definition() else {
            panic!("{curve:?}");
        };
        let SurfacingOperation::Curve3D { curve, .. } = made.operation() else {
            panic!("{made:?}");
        };
        assert_eq!((curve.degree, curve.control_points.len()), (1, 9));
        assert_eq!(curve.control_points.first(), curve.control_points.last());
    }
}

fn tool_with(operation: &str) -> (Box<dyn InteractiveTool>, ToolStepOutcome) {
    let slice = PartFeatureSlice::new(Kind::EditMesh);
    let sheet = ParameterSheet::new(Default::default());
    let mut tool = slice.start_tool_with_parameters(ToolLaunchMode::Create, sheet);
    let outcome = tool.on_panel_edit("operation", chosen(operation));
    (tool, outcome)
}

#[test]
fn each_operation_has_its_title_its_prompt_and_only_its_fields() {
    for operation in &TOOLS {
        let (tool, _) = tool_with(operation.label);
        let panel = tool.panel_spec();
        assert_eq!(panel.title, operation.title);
        assert_eq!(tool.prompt(), operation.prompt);
        let controls = panel.sections.iter().flat_map(|it| &it.controls);
        let shown: Vec<&str> = controls.map(PanelControlSpec::id).collect();
        let button: &[&str] = match operation.button {
            "" => &[],
            _ => &[PanelControlSpec::ACCEPT],
        };
        let values = tool.commit_values();
        let fields = ["surfaces", "operation"].iter().chain(operation.fields);
        let fields = fields.copied().filter(|it| is_shown(it, &values));
        let expected: Vec<&str> = fields.chain(button.iter().copied()).collect();
        assert_eq!(
            shown.len(),
            expected.len(),
            "{}: {shown:?}",
            operation.label
        );
        assert!(expected.iter().all(|it| shown.contains(it)), "{shown:?}");
    }
}

#[test]
fn reset_keeps_the_operation_and_the_mesh() {
    let (mut tool, _) = tool_with("Fill Holes");
    tool.on_panel_edit("surfaces", selected(["body:1"]));
    tool.on_panel_edit("holeSize", typed("20"));
    tool.on_panel_edit("reset", PanelValue::Toggle(true));
    let kept = tool.commit_values();
    assert_eq!(kept.keys().collect::<Vec<_>>(), ["operation", "surfaces"]);
}

#[test]
fn the_merge_button_has_its_name_and_the_merge_needs_two_meshes() {
    let (tool, _) = tool_with("Merge");
    let panel = tool.panel_spec();
    let mut controls = panel.sections.iter().flat_map(|it| &it.controls);
    let is_button = |it: &&PanelControlSpec| it.id() == PanelControlSpec::ACCEPT;
    let Some(PanelControlSpec::Button { label, .. }) = controls.clone().find(is_button) else {
        panic!("expected a button in {panel:?}");
    };
    assert_eq!(label, "Merge");
    let needs_two =
        |it: &PanelControlSpec| matches!(it, PanelControlSpec::Selector { min_count: 2, .. });
    assert!(controls.any(needs_two), "{panel:?}");
}

fn normals(mesh: &TriangleMesh) -> Vec<f64> {
    let up = |[a, b, c]: &[usize; 3]| {
        let [a, b, c] = [a, b, c].map(|at| mesh.vertices[*at]);
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    mesh.triangles.iter().map(|it| up(it).signum()).collect()
}

#[test]
fn a_reverse_turns_the_selected_component_or_all_of_them() {
    let mut part = fixture();
    let mesh = add_squares(&mut part, &[0.0, 3.0]);
    let second = values("Reverse", &[&mesh], &[("component", typed("2"))]);
    part.panel(Kind::EditMesh, &second);
    assert_eq!(
        normals(&newest_mesh(&mut part)),
        [[1.0; 8], [-1.0; 8]].concat()
    );

    let mut part = fixture();
    let mesh = add_squares(&mut part, &[0.0, 3.0]);
    let reverse = |number: &str| values("Reverse", &[&mesh], &[("component", typed(number))]);
    part.assert_panel_refused(Kind::EditMesh, &reverse("3"), "1 to 2");
    part.panel(Kind::EditMesh, &reverse("0"));
    assert_eq!(normals(&newest_mesh(&mut part)), [-1.0; 16]);
}

#[test]
fn ok_of_a_repair_needs_the_repair_and_not_only_the_check() {
    let (mut tool, _) = tool_with("Repair");
    for (button, can_ok) in [("check", false), ("repair", true), ("check", false)] {
        tool.on_panel_edit(button, PanelValue::Toggle(true));
        assert_eq!(tool.panel_spec().actions.can_ok, can_ok, "{button}");
    }
}

#[test]
fn an_intersection_gives_the_curve_where_two_meshes_cross_and_refuses_two_apart() {
    let mut part = fixture();
    let meshes = [0.0, 1.0].map(|x| add_squares(&mut part, &[x]));
    let keys = meshes.each_ref().map(String::as_str);
    part.assert_panel_refused(
        Kind::EditMesh,
        &values("Intersect", &keys, &[]),
        "no intersection",
    );
    let wall = "solid mesh\nfacet normal 1 0 0\nouter loop\nvertex 0.7 -5 -1\nvertex 0.7 5 -1\n\
                vertex 0.7 1 9\nendloop\nendfacet\nendsolid mesh\n";
    let wall = part.add("mesh", json!({ "path": wall, "solid": false }));
    let wall = format!("body:{}", wall["id"]);
    let crossed = values("Intersect", &[keys[0], &wall], &[]);
    part.try_panel(Kind::EditMesh, &crossed).unwrap();
    let PartFeatureDefinition::Surfacing(made) =
        part.doc.features().features().last().unwrap().definition()
    else {
        panic!("expected a curve");
    };
    let SurfacingOperation::Curve3D { curve, .. } = made.operation() else {
        panic!("{made:?}");
    };
    assert!(
        curve
            .control_points
            .iter()
            .all(|at| (at[0] - 0.7).abs() < 1.0e-9)
    );
}

/// The plane goes through a row of vertices of the mesh.
#[test]
fn a_mesh_and_a_network_surface_cross_in_one_curve() {
    let mut part = fixture();
    let mesh = add_squares(&mut part, &[4.0]);
    let row = |z: f64| [-1.0, 5.0, 11.0].map(|y| [5.0, y, z]);
    let wall = json!({ "uCurves": [row(-2.0), row(0.0), row(2.0)] });
    let wall = format!("body:{}", part.add("networkSurface", wall)["id"]);
    let before = part.doc.features().features().len();
    let crossed = values("Intersect", &[&mesh, &wall], &[]);
    part.try_panel(Kind::EditMesh, &crossed).unwrap();
    assert_eq!(part.doc.features().features().len(), before + 1);
}

/// Each triangle of a mesh is a face. Two clicks on one mesh gave "no intersection", and a merge
/// joined the mesh with itself.
#[test]
fn two_faces_of_one_mesh_are_not_two_meshes() {
    let mut part = fixture();
    add_squares(&mut part, &[0.0]);
    let feature = part.doc.features().features().last().unwrap().id();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let faces = evaluated.face_reference_keys(feature).unwrap();
    let key = |at: usize| format!("face:{}", crate::kernel::body_queries::hex_key(&faces[at]));
    let keys = [key(0), key(1)];
    let keys = keys.each_ref().map(String::as_str);
    assert_ne!(keys[0], keys[1]);
    for operation in ["Intersect", "Merge"] {
        part.assert_panel_refused(
            Kind::EditMesh,
            &values(operation, &keys, &[]),
            "different meshes",
        );
    }
}
