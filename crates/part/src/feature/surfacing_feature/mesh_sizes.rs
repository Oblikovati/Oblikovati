// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a mesh tool that follow a model parameter (#4405).
use super::{MeshToolInputs, SurfacingMeshKind, SurfacingOperation};

/// Give the size `key` of a mesh tool the length `cm`. The names are those of the `editMesh`
/// arguments. It gives `false` when the tool does not use such a size now: a reduction to a number of
/// triangles has no deviation, and a tool must not change its limit because a parameter changed.
pub(super) fn apply_mesh_size(op: &mut SurfacingOperation, key: &str, cm: f64) -> bool {
    let SurfacingOperation::MeshSurface {
        kind,
        factor,
        inputs,
        ..
    } = op
    else {
        return false;
    };
    match size_of_tool((*kind, key), factor, inputs) {
        Some(size) => *size = cm,
        None => return false,
    }
    true
}

fn size_of_tool<'a>(
    tool: (SurfacingMeshKind, &str),
    factor: &'a mut f64,
    inputs: &'a mut MeshToolInputs,
) -> Option<&'a mut f64> {
    use SurfacingMeshKind as K;
    match tool {
        (K::MeshReduce, "deviation") => (*factor > 0.0).then_some(factor),
        (K::MeshOffset, "distance")
        | (K::MeshWeld | K::MeshStitch, "tolerance")
        | (K::MeshPatch, "maxEdgeLength") => Some(factor),
        (K::MeshPatch, "tolerance") => Some(&mut inputs.tolerance),
        (K::MeshPosition, "tolerance") => Some(&mut inputs.position.as_mut()?.tolerance),
        (K::MeshSmooth, "maxMovement") => inputs.smooth.most_travel.as_mut(),
        (K::MeshSmooth, "radius") => Some(&mut inputs.smooth.feather),
        _ => None,
    }
}

#[cfg(test)]
#[path = "mesh_sizes_tests.rs"]
mod tests;
