// SPDX-License-Identifier: GPL-2.0-only
//! Cages that a change of the edges, faces, or vertices of another cage makes (#4405).
use super::{
    CageTargets, CageToolUse, CurveEditRecipe, SurfacingInputRefs, SurfacingOperation,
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
    /// One of the subdivision tools, which can read several bodies.
    Tool {
        #[serde(rename = "use")]
        applied: CageToolUse,
    },
}

impl CageEdit {
    /// The changed cage of the bodies in `refs`, as they are before `before`.
    pub(crate) fn operation(
        &self,
        snapshot: &PartEvalSnapshot,
        refs: &SurfacingInputRefs,
        before: Option<FeatureId>,
    ) -> Result<SurfacingOperation, String> {
        let (cages, level) = source_cages(snapshot, refs, before)?;
        let made = match self {
            Self::Tool { applied } => {
                let targets = CageTargets::read(&applied.tool, snapshot, refs, before)?;
                applied.changed(&cages, &targets)
            }
            _ => self.changed(&cages[0]),
        };
        let made = made.map_err(|cause| cause.to_string())?;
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
            Self::Tool { applied } => {
                applied.changed(std::slice::from_ref(cage), &CageTargets::default())
            }
        }
    }
}

/// The cages of the bodies, and the finest of their levels.
fn source_cages(
    snapshot: &PartEvalSnapshot,
    refs: &SurfacingInputRefs,
    before: Option<FeatureId>,
) -> Result<(Vec<SubdCage>, usize), String> {
    let sources = refs.body_refs.iter();
    let read = sources.map(|source| source_cage(snapshot, source, before));
    let (cages, levels): (Vec<_>, Vec<_>) =
        read.collect::<Result<Vec<_>, _>>()?.into_iter().unzip();
    let level = levels.into_iter().max();
    let level = level.ok_or("change of a cage: expected the body that it changes")?;
    Ok((cages, level))
}

/// Make the cage again when a change of another cage makes it. False for all other cages.
pub(super) fn refresh_edited_cage(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<bool, String> {
    let Some(CurveEditRecipe::CageEdit { edit }) = ctx.curve_edit_recipe else {
        return Ok(false);
    };
    *op = edit.operation(ctx.snapshot, ctx.refs, ctx.self_id)?;
    Ok(true)
}
