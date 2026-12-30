// SPDX-License-Identifier: GPL-2.0-only
//! Cages that a change of the edges, faces, or vertices of another cage makes (#4405).
use super::{
    CurveEditRecipe, SurfacingGeometryRef, SurfacingOperation,
    cage_thicken::{source_cage, to_operation},
    resolve::ResolveCtx,
};
use crate::{
    eval_source::PartEvalSnapshot,
    feature::FeatureId,
    surfacing::subd::{EdgeInsertion, FaceDivision, SubdCage, SubdError, VertexWeld},
};
use serde::{Deserialize, Serialize};

/// One change of a cage. An edge has the number of its first use in the order of the faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CageEdit {
    /// New edges beside the selected edges.
    InsertEdges {
        edges: Vec<usize>,
        insertion: EdgeInsertion,
    },
    /// A grid of new faces in each selected face.
    DivideFaces {
        faces: Vec<usize>,
        division: FaceDivision,
    },
    WeldVertices {
        vertices: Vec<usize>,
        weld: VertexWeld,
    },
    /// Equal distances between the edges.
    MakeUniform,
}

impl CageEdit {
    /// The changed cage of the body that `source` names, as it is before `before`.
    pub(crate) fn operation(
        &self,
        snapshot: &PartEvalSnapshot,
        source: &SurfacingGeometryRef,
        before: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let (cage, level) = source_cage(snapshot, source, before)?;
        let made = self.changed(&cage).map_err(|cause| cause.to_string())?;
        // A change can make irregular points, which need one level to be smooth.
        Ok(to_operation(made, level.max(1)))
    }

    fn changed(&self, cage: &SubdCage) -> Result<SubdCage, SubdError> {
        match self {
            Self::InsertEdges { edges, insertion } => {
                cage.with_inserted_edges(&cage.edges_numbered(edges)?, *insertion)
            }
            Self::DivideFaces { faces, division } => cage.with_divided_faces(faces, *division),
            Self::WeldVertices { vertices, weld } => cage.welded_at(vertices, *weld),
            Self::MakeUniform => cage.with_equal_intervals(),
        }
    }
}

/// Make the cage again when a change of another cage makes it. False for all other cages.
pub(super) fn refresh_edited_cage(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    let Some(CurveEditRecipe::CageEdit { edit }) = ctx.curve_edit_recipe else {
        return Ok(false);
    };
    let source = ctx.first_surf_ref();
    let source = source.ok_or("change of a cage: expected the body that it changes")?;
    *op = edit.operation(ctx.snapshot, source, ctx.self_id)?;
    Ok(true)
}
