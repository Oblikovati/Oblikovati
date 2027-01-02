// SPDX-License-Identifier: GPL-2.0-only
//! The curves that a feature makes on meshes (#4405).
use super::{
    CurveEditRecipe, SurfacingFeatureDefinition, SurfacingInputRefs, mesh_of_body,
    resolve::ResolveCtx, resolve_curve_ref_before,
};
use crate::{
    feature::FeatureId,
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D,
        mesh::{
            Rays, TriangleMesh, border_loops, curve_path, joined_meshes, mesh_intersection,
            projected_along, projected_normal, weld_duplicate_vertices,
        },
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use serde::{Deserialize, Serialize};

type Path = Vec<[f64; 3]>;

/// What gives the curves of a mesh curve feature.
///
/// # Example
/// ```ignore
/// let down = MeshCurveTool::ProjectAlong { direction: [0.0, 0.0, -1.0] };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum MeshCurveTool {
    /// The source curves go to the meshes along this vector, both ways.
    ProjectAlong { direction: [f64; 3] },
    /// The source curves go to the meshes along the rays from this point in cm.
    ProjectFrom { eye: [f64; 3] },
    /// The places of the meshes that are nearest to the source curves.
    ProjectNormal,
    /// Where the first `meshes` bodies cross the other ones.
    Intersect { meshes: usize },
    /// The borders with these numbers; an empty list is all of them.
    Borders { numbers: Vec<usize> },
}

impl MeshCurveTool {
    /// The curves of degree 1 for the source bodies and the source curves as they are now.
    fn paths(
        &self,
        bodies: &[TriangleMesh],
        sources: &[NurbsCurve3D],
    ) -> Result<Vec<Path>, String> {
        let mesh = || joined_meshes(bodies);
        match self {
            Self::ProjectAlong { direction } => {
                ray_paths(&mesh(), sources, Rays::Along(*direction))
            }
            Self::ProjectFrom { eye } => ray_paths(&mesh(), sources, Rays::From(*eye)),
            Self::ProjectNormal => nearest_paths(&mesh(), sources),
            Self::Intersect { meshes } => crossing_paths(bodies.split_at(*meshes)),
            Self::Borders { numbers } => border_paths(&mesh(), numbers),
        }
    }
}

fn ray_paths(
    mesh: &TriangleMesh,
    sources: &[NurbsCurve3D],
    rays: Rays,
) -> Result<Vec<Path>, String> {
    let paths = sources.iter().map(curve_path);
    let found = paths.flat_map(|it| projected_along(mesh, &it, rays));
    some_paths(
        found.collect(),
        "No projection: expected a curve that meets a mesh",
    )
}

fn crossing_paths((one, other): (&[TriangleMesh], &[TriangleMesh])) -> Result<Vec<Path>, String> {
    let found = mesh_intersection(&joined_meshes(one), &joined_meshes(other));
    some_paths(
        found,
        "expected objects that cross: there is no intersection",
    )
}

fn some_paths(found: Vec<Path>, expected: &str) -> Result<Vec<Path>, String> {
    match found.is_empty() {
        true => Err(expected.into()),
        false => Ok(found),
    }
}

fn nearest_paths(mesh: &TriangleMesh, sources: &[NurbsCurve3D]) -> Result<Vec<Path>, String> {
    let paths = sources
        .iter()
        .map(|it| projected_normal(mesh, &curve_path(it)));
    let paths = paths.collect::<Result<Vec<_>, _>>();
    paths
        .map(|found| found.concat())
        .map_err(|cause| cause.to_string())
}

fn border_paths(mesh: &TriangleMesh, numbers: &[usize]) -> Result<Vec<Path>, String> {
    let loops = border_loops(mesh).map_err(|cause| cause.to_string())?;
    if let Some(number) = numbers.iter().find(|it| **it >= loops.len()) {
        let count = loops.len();
        return Err(format!(
            "borders {number}: expected a number less than {count}"
        ));
    }
    let is_chosen = |at: usize| numbers.is_empty() || numbers.contains(&at);
    let chosen = loops.iter().enumerate().filter(|(at, _)| is_chosen(*at));
    let closed = chosen.map(|(_, border)| {
        let border = border.iter().chain(border.first());
        border.map(|at| mesh.vertices[*at]).collect()
    });
    some_paths(closed.collect(), "expected a mesh with a border")
}

/// Make the curves of the feature again from its sources. A feature without a link has no sources,
/// and keeps its curves.
pub(super) fn refresh_mesh_curves(
    curves: &mut Vec<NurbsCurve3D>,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let Some(CurveEditRecipe::OnMesh { tool }) = ctx.curve_edit_recipe {
        *curves = curves_on_meshes(tool, ctx.refs, (ctx.snapshot, ctx.self_id))?;
    }
    Ok(())
}

/// The curves that `tool` makes from the sources in `refs`, as the reader `before` sees them.
///
/// Example: `let curves = curves_on_meshes(&tool, &refs, (&snapshot, None))?;`
pub(crate) fn curves_on_meshes(
    tool: &MeshCurveTool,
    refs: &SurfacingInputRefs,
    (snapshot, before): (&DocumentSnapshot, Option<FeatureId>),
) -> Result<Vec<NurbsCurve3D>, String> {
    let bodies = refs.body_refs.iter().map(|body| {
        let mesh = mesh_of_body(snapshot, body, before)?;
        let welded = weld_duplicate_vertices(&mesh, GEOMETRIC_COINCIDENCE_TOL);
        welded.map_err(|cause| cause.to_string())
    });
    let bodies = bodies.collect::<Result<Vec<_>, _>>()?;
    let sources = refs.sketch_curve_refs.iter();
    let sources = sources.map(|curve| resolve_curve_ref_before(snapshot, curve, before));
    let paths = tool.paths(&bodies, &sources.collect::<Result<Vec<_>, _>>()?)?;
    let made = paths
        .into_iter()
        .map(|path| NurbsCurve3D::from_cvs(1, path, None));
    made.collect::<Result<_, _>>()
        .map_err(|cause| cause.to_string())
}

impl SurfacingFeatureDefinition {
    /// The tool of a mesh curve feature.
    pub(crate) fn mesh_curve_tool(&self) -> Option<&MeshCurveTool> {
        match self.curve_edit_recipe() {
            Some(CurveEditRecipe::OnMesh { tool }) => Some(tool),
            _ => None,
        }
    }
}
