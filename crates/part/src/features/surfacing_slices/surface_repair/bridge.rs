// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Bridge: a band of triangles between two border runs of one mesh or of two (#4405).
use super::{KIND_EDIT_MESH, curves::mesh_of_key};
use crate::{
    feature::surfacing_feature::MeshToolInputs,
    features::{
        field::{note, picks, toggle},
        panel_input::{EdgeSide, PanelInput, PanelRequest},
        spec::{InitialPanelValues, prelude::*},
        surfacing_slices::{
            panel_parts::{number, quantity},
            source_args::SourceArgs,
            surface_repair::wire_inputs::listed_numbers,
        },
        wire_helpers::wire_err,
    },
    surfacing::mesh::{
        MeshBridge, MeshError, TriangleMesh, border_run, crossing_places, joined_meshes,
        vertices_at_places, weld_duplicate_vertices,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
    vec3,
};
use serde_json::{Value, json};

pub(super) const BRIDGE: &str = "bridge";
const FIRST: &str = "firstRun";
const SECOND: &str = "secondRun";
const SPANS: &str = "spans";
const TO_CORNERS: &str = "toCorners";
/// The runs of a feature that exists. It has no control, because an edge of the source is gone.
const RUNS: &str = "bridgeRuns";
const ADDED: &str = "newTriangles";
const CROSSINGS: &str = "bridgeCrossings";
pub(super) const KEYS: &[&str] = &["operation", "surface", "surfaces", FIRST, SECOND, SPANS];
pub(super) const RESULTS: &[&str] = &[ADDED, CROSSINGS];
pub(super) const FIELDS: &[&str] = &[FIRST, SECOND, TO_CORNERS, SPANS, ADDED, CROSSINGS];
const MOST_SPANS: usize = 20;

pub(super) const ROWS: &[FieldBlueprint] = &[
    picks(FIRST, "First Border", SelectorKind::Edge, 0, None),
    picks(SECOND, "Second Border", SelectorKind::Edge, 0, None),
    toggle(TO_CORNERS, "Extend to corners", true),
    quantity(SPANS, "Spans", Dimension::Unitless, "1"),
    note(RUNS, "Runs"),
    note(ADDED, "New triangles"),
    note(CROSSINGS, "Places where the mesh crosses itself"),
];

/// The selections are for a new bridge only.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    !matches!(field, FIRST | SECOND | TO_CORNERS) || !values.contains_key(RUNS)
}

/// Whether the panel has the two runs.
pub(super) fn is_ready(values: &InitialPanelValues) -> bool {
    let has =
        |field| matches!(values.get(field), Some(PanelValue::Selection(it)) if !it.is_empty());
    values.contains_key(RUNS) || (has(FIRST) && has(SECOND))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (keys, runs) = match input.note(RUNS)? {
        Some(text) => (input.surfaces("surfaces")?, runs_of_text(input, &text)?),
        None => picked_runs(input)?,
    };
    let mut args = json!({
        "operation": BRIDGE, FIRST: runs[0], SECOND: runs[1], SPANS: input.count(SPANS)?,
    });
    match &keys[..] {
        [only] => args["surface"] = json!(only),
        _ => args["surfaces"] = json!(keys),
    }
    Ok(PanelRequest::feature(KIND_EDIT_MESH, args))
}

type Runs = [Vec<usize>; 2];

/// The meshes of the picked sides, the first one first, and the runs along these sides.
fn picked_runs(input: &mut PanelInput<'_>) -> Result<(Vec<String>, Runs), DomainError> {
    // The sides give the meshes, and a selection from before the tool can be another mesh.
    input.not_applicable(&["surfaces"]);
    let to_corners = input.toggle(TO_CORNERS)?;
    let picked = [input.edge_sides(FIRST)?, input.edge_sides(SECOND)?];
    let mut keys: Vec<String> = Vec::new();
    let sides = picked.iter().flatten();
    sides.for_each(|(key, _)| keys.extend((!keys.contains(key)).then(|| key.clone())));
    let meshes = keys.iter().map(|key| mesh_of_key(input, key.clone()));
    let meshes = PickedMeshes::new(&meshes.collect::<Result<Vec<_>, _>>()?);
    let run = |(field, sides): (&str, &[EdgeSide])| {
        let run = meshes.as_ref().map_err(Clone::clone);
        let run = run.and_then(|meshes| meshes.run(sides, to_corners));
        run.map_err(|cause| input.refuse(field, cause))
    };
    let runs = [run((FIRST, &picked[0]))?, run((SECOND, &picked[1]))?];
    Ok((keys, runs))
}

/// The selected meshes as one, and its copy with one vertex for each place.
struct PickedMeshes {
    source: TriangleMesh,
    welded: TriangleMesh,
}

impl PickedMeshes {
    fn new(meshes: &[TriangleMesh]) -> Result<Self, MeshError> {
        let source = joined_meshes(meshes);
        let welded = weld_duplicate_vertices(&source, GEOMETRIC_COINCIDENCE_TOL)?;
        Ok(Self { source, welded })
    }

    /// The numbers in the source of the run along these sides.
    fn run(&self, sides: &[EdgeSide], to_corners: bool) -> Result<Vec<usize>, MeshError> {
        let number = |at| nearest_vertex(&self.welded, at);
        let ends = sides.iter().map(|(_, ends)| ends.map(number));
        let run = border_run(&self.welded, &ends.collect::<Vec<_>>(), to_corners)?;
        vertices_at_places(&self.welded, &run, &self.source)
    }
}

fn nearest_vertex(mesh: &TriangleMesh, place: [f64; 3]) -> usize {
    let gap = |at: &usize| vec3::dist(mesh.vertices[*at], place);
    let nearest = (0..mesh.vertices.len()).min_by(|a, b| gap(a).total_cmp(&gap(b)));
    nearest.unwrap_or_default()
}

/// The text that [`runs_of_text`] reads, such as "3,4;9,8".
fn text_of_runs(bridge: &MeshBridge) -> String {
    let text = |run: &[usize]| {
        let numbers: Vec<String> = run.iter().map(ToString::to_string).collect();
        numbers.join(",")
    };
    [text(&bridge.first), text(&bridge.second)].join(";")
}

fn runs_of_text(input: &PanelInput<'_>, text: &str) -> Result<Runs, DomainError> {
    let numbers = |run: &str| {
        run.split(',')
            .map(|it| it.parse().ok())
            .collect::<Option<Vec<_>>>()
    };
    let runs = text.split_once(';');
    let runs = runs.and_then(|(one, other)| Some([numbers(one)?, numbers(other)?]));
    runs.ok_or_else(|| input.refuse(RUNS, "two lists of vertex numbers"))
}

pub(super) fn inputs(source: SourceArgs<'_>) -> Result<MeshToolInputs, DomainError> {
    let run = |key| match listed_numbers(source, key)? {
        run if run.is_empty() => Err(wire_err(source.label(key), "two or more vertex numbers")),
        run => Ok(run),
    };
    let bridge = MeshBridge {
        first: run(FIRST)?,
        second: run(SECOND)?,
        spans: source.count(SPANS, 1)?.max(1),
    };
    if bridge.spans > MOST_SPANS {
        let label = format!("{} {}", source.label(SPANS), bridge.spans);
        return Err(wire_err(label, format!("1 to {MOST_SPANS}")));
    }
    Ok(MeshToolInputs {
        bridge: Some(bridge),
        ..Default::default()
    })
}

/// The selected meshes of a bridge, the one that gives the orientation first.
pub(super) fn mesh_keys(source: SourceArgs<'_>) -> Result<Vec<String>, DomainError> {
    let given = source.args.get("surfaces").and_then(Value::as_array);
    let keys = given.into_iter().flatten().filter_map(Value::as_str);
    let keys: Vec<String> = keys.map(str::to_owned).collect();
    match (keys.len(), source.text("surface")) {
        (0, _) => Ok(vec![source.required("surface")?.to_owned()]),
        (1 | 2, None) => Ok(keys),
        _ => Err(wire_err(
            format!("{} {keys:?}", source.label("surfaces")),
            "one or two meshes, and no surface beside them",
        )),
    }
}

pub(super) fn result_lines(source: &TriangleMesh, made: &TriangleMesh) -> Vec<String> {
    let added = made.triangles.len() - source.triangles.len();
    let crossings = crossing_places(made).len();
    vec![
        format!("New triangles: {added}"),
        format!("Places where the mesh crosses itself: {crossings}"),
    ]
}

pub(super) fn shown(inputs: &MeshToolInputs) -> InitialPanelValues {
    let Some(bridge) = &inputs.bridge else {
        return InitialPanelValues::new();
    };
    panel_map([
        (RUNS, PanelValue::Text(text_of_runs(bridge))),
        (SPANS, number(bridge.spans as f64)),
    ])
}

#[cfg(test)]
#[path = "bridge_tests.rs"]
mod tests;
