// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Repair in the Edit Mesh panel: its rows, its two stages, and the report of its result
//! (#4405).
//!
//! Check tells the problems and keeps the mesh. Repair changes the mesh, and then OK can accept it.
use crate::{
    feature::surfacing_feature::MeshToolInputs,
    features::{
        field::{note, toggle},
        panel_input::PanelInput,
        spec::{InitialPanelValues, prelude::*},
    },
    surfacing::mesh::{MeshDefects, TriangleMesh, border_loops, mended_mesh, shell_numbers},
};
use serde_json::{Value, json};

const STAGE: &str = "isRepaired";
const CROSSINGS: &str = "checkCrossings";
const FOLDED: &str = "checkFolded";
const PROBLEMS: &str = "showProblems";

pub(super) const FIELDS: &[&str] = &[
    "meshTriangles",
    "meshVertices",
    "meshBoundaries",
    "meshComponents",
    "hasArea",
    "isManifold",
    "isOriented",
    CROSSINGS,
    FOLDED,
    PROBLEMS,
    "check",
    "repair",
];
/// The fields that the host writes.
pub(super) const RESULTS: &[&str] = &[
    "meshTriangles",
    "meshVertices",
    "meshBoundaries",
    "meshComponents",
    "hasArea",
    "isManifold",
    "isOriented",
];
pub(super) const ROWS: &[FieldBlueprint] = &[
    note("meshTriangles", TRIANGLES),
    note("meshVertices", VERTICES),
    note("meshBoundaries", BOUNDARIES),
    note("meshComponents", COMPONENTS),
    note("hasArea", HAS_AREA),
    note("isManifold", IS_MANIFOLD),
    note("isOriented", IS_ORIENTED),
    toggle(CROSSINGS, "Check self intersecting", false),
    toggle(FOLDED, "Check folded edges", false),
    toggle(PROBLEMS, "Display problem locators", true),
    toggle(STAGE, "Repaired", false),
    FieldBlueprint::Button {
        id: "check",
        label: "Check",
        press: |values| {
            values.insert(STAGE.into(), PanelValue::Toggle(false));
        },
    },
    FieldBlueprint::Button {
        id: "repair",
        label: "Repair",
        press: |values| {
            values.insert(STAGE.into(), PanelValue::Toggle(true));
        },
    },
];

const TRIANGLES: &str = "Number of triangles";
const VERTICES: &str = "Number of vertices";
const BOUNDARIES: &str = "Number of boundaries";
const COMPONENTS: &str = "Number of components";
const HAS_AREA: &str = "Non-degenerate triangles";
const IS_MANIFOLD: &str = "Manifold";
const IS_ORIENTED: &str = "Consistent triangle orientation";

/// Whether the view shows the places of the problems. The switch is on in a new panel.
pub(super) fn shows_problems(values: &InitialPanelValues) -> bool {
    let is_repair =
        matches!(values.get("operation"), Some(PanelValue::Choice(name)) if name == "Repair");
    is_repair && values.get(PROBLEMS) != Some(&PanelValue::Toggle(false))
}

/// Whether the user started the repair, thus OK has a result to accept.
pub(super) fn is_repaired(values: &InitialPanelValues) -> bool {
    matches!(values.get(STAGE), Some(PanelValue::Toggle(true)))
}

/// Write the switches of the panel into the arguments of the feature.
pub(super) fn add_settings(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    args["onlyCheck"] = json!(!input.toggle(STAGE)?);
    args[CROSSINGS] = json!(input.toggle(CROSSINGS)?);
    args[FOLDED] = json!(input.toggle(FOLDED)?);
    Ok(())
}

/// The switches of a feature that exists.
pub(super) fn shown(inputs: &MeshToolInputs) -> InitialPanelValues {
    panel_map([
        (STAGE, PanelValue::Toggle(!inputs.only_check)),
        (CROSSINGS, PanelValue::Toggle(inputs.finds_crossings)),
        (FOLDED, PanelValue::Toggle(inputs.unfolds)),
    ])
}

/// The sizes of the mesh, the three checks, and one line for each kind of problem that the mesh has.
/// `source` has one vertex for each place.
///
/// Example: `result_lines(&mesh, &inputs)[0]` is "Number of triangles: 32".
pub(super) fn result_lines(source: &TriangleMesh, inputs: &MeshToolInputs) -> Vec<String> {
    let mended = match inputs.only_check {
        true => source.clone(),
        false => mended_mesh(source, inputs.unfolds),
    };
    let before = MeshDefects::of(source, inputs.finds_crossings);
    let after = MeshDefects::of(&mended, inputs.finds_crossings);
    let mut lines = size_lines(&mended).to_vec();
    let passed = |is_right| if is_right { "Yes" } else { "No" };
    let is_manifold = after.non_manifold_edges + after.non_manifold_vertices == 0;
    lines.extend([
        format!("{HAS_AREA}: {}", passed(after.degenerate_triangles == 0)),
        format!("{IS_MANIFOLD}: {}", passed(is_manifold)),
        format!("{IS_ORIENTED}: {}", passed(after.turned_edges == 0)),
    ]);
    lines.extend(problem_lines([&before, &after], inputs.only_check));
    lines
}

fn problem_lines(found: [&MeshDefects; 2], only_check: bool) -> Vec<String> {
    let [before, after] = found.map(named_counts);
    let pairs = before.into_iter().zip(after);
    let lines =
        pairs.filter_map(|((name, was), (_, is))| problem_line(name, [was, is], only_check));
    lines.collect()
}

fn size_lines(mesh: &TriangleMesh) -> [String; 4] {
    // A border with a non-manifold vertex has no order, and then its loops have no number.
    let borders = border_loops(mesh).map_or_else(|_| "-".into(), |all| all.len().to_string());
    let components = shell_numbers(mesh).iter().max().map_or(0, |last| last + 1);
    [
        format!("{TRIANGLES}: {}", mesh.triangles.len()),
        format!("{VERTICES}: {}", mesh.vertices.len()),
        format!("{BOUNDARIES}: {borders}"),
        format!("{COMPONENTS}: {components}"),
    ]
}

fn named_counts(found: &MeshDefects) -> [(&'static str, usize); 6] {
    [
        ("Degenerate triangles", found.degenerate_triangles),
        ("Non-manifold edges", found.non_manifold_edges),
        ("Non-manifold vertices", found.non_manifold_vertices),
        ("Turned edges", found.turned_edges),
        ("Folded edges", found.folded_edges),
        ("Crossing triangles", found.crossing_triangles.unwrap_or(0)),
    ]
}

/// A problem stays in the report when the repair did not remove it.
fn problem_line(name: &str, [before, after]: [usize; 2], only_check: bool) -> Option<String> {
    match (only_check, before, after) {
        (_, 0, 0) => None,
        (true, ..) => Some(format!("{name}: {before}")),
        (false, _, 0) => Some(format!("{name}: {before} repaired")),
        (false, ..) => Some(format!("{name}: {after} not repaired")),
    }
}

#[cfg(test)]
#[path = "repair_tests.rs"]
mod tests;
