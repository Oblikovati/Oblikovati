// SPDX-License-Identifier: GPL-2.0-only
//! Ruled surface B-rep construction, boundary edge chaining, and preview direction arrows (#3918).
use super::extrusion_boolean::BooleanFailure;
use super::thicken_offset_chain::collect_shapes;
use super::*;
use crate::feature::{FeatureId, ruled_surface::ResolvedRuledSurface};
use martensite_tkbrep::topods::{Builder, Shape, Shell};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Vector3;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPICopy, BRepBuilderAPIMakeShape};

mod helpers;
use helpers::{
    DirectionInput, adjacent_face_for_edge, bfs_edge_chain, edge_endpoint_positions,
    edge_midpoint_and_tangent, normalize, resolve_ruled_direction,
};

/// World-space direction arrow for live Ruled Surface preview feedback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuledSurfaceArrow {
    pub origin: [f64; 3],
    pub tip: [f64; 3],
    pub direction: [f64; 3],
}

type RuledSurfaceInputs = (Shape, Vec<Shape>, Option<[f64; 3]>, BRepBuilderAPICopy);

impl NamedSolid {
    /// Chain vertex-connected boundary edges starting from `seed_edge` in deterministic order.
    /// Example: `body.boundary_edge_chain(&history, document, &edge_key)?`.
    pub fn boundary_edge_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_edge: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let keys = self.sorted_edge_keys(history, document)?;
        let seed = keys
            .iter()
            .position(|k| k.as_slice() == seed_edge)
            .ok_or("ruled surface edge chain: expected a live named edge on the body")?;
        let edges = self.resolve_edges(history, document, &keys)?;
        let face_edges = collect_face_edge_lists(self.native_shape(history, document)?)?;
        let endpoints: Vec<_> = edges
            .iter()
            .map(edge_endpoint_positions)
            .collect::<Result<_, _>>()?;
        Ok(bfs_edge_chain(&keys, &edges, &face_edges, &endpoints, seed))
    }

    fn sorted_edge_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut keys: Vec<Vec<u8>> = self
            .subentity_reference_keys(history, document)?
            .into_iter()
            .filter(|k| crate::identity::ReferenceEnvelope::decode(k).is_ok_and(|e| e.kind == 2))
            .collect();
        keys.sort();
        Ok(keys)
    }

    fn resolve_edges(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        keys: &[Vec<u8>],
    ) -> Result<Vec<Shape>, String> {
        keys.iter()
            .map(|k| self.native_edge(history, document, k).cloned())
            .collect()
    }

    /// Compute the 3D preview direction arrow on the first selected edge.
    /// Example: `body.ruled_surface_preview_arrow(&history, document, &resolved)?`.
    pub fn ruled_surface_preview_arrow(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedRuledSurface,
    ) -> Result<Option<RuledSurfaceArrow>, String> {
        let Some(first_key) = input.edges.first() else {
            return Ok(None);
        };
        let faces = collect_shapes(self.native_shape(history, document)?, ShapeEnum::Face)?;
        let edge = self.native_edge(history, document, first_key)?;
        let sweep = self.resolve_sweep_vector(history, document, input)?;
        let (mid, tangent) = edge_midpoint_and_tangent(edge)?;
        let adj = adjacent_face_for_edge(&faces, edge)?;
        let dir_in = DirectionInput::new(input, adj, mid, tangent, sweep);
        Ok(resolve_ruled_direction(&dir_in)?.map(|d| make_arrow(mid, d, input.distance)))
    }

    pub(in crate::kernel::prism::named) fn evaluate_ruled_surface_result(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        input: &ResolvedRuledSurface,
    ) -> Result<NamedSolid, BooleanFailure> {
        validate_ruled_input(input)?;
        let shell = self.build_ruled_shell(history, document, input)?;
        let topology = BlendNamedTopology::from_ruled_surface_shell(
            history,
            document,
            feature,
            shell,
            self.body_resolution_for_ruled(),
        )
        .map_err(BooleanFailure::Refused)?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }

    fn build_ruled_shell(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedRuledSurface,
    ) -> Result<Shape, BooleanFailure> {
        let (_, faces, sweep, mut copier) = self.prepare_ruled_inputs(history, document, input)?;
        let mut shell = make_empty_shell();
        let count = self.append_all_ruled_edges(
            (history, document, input),
            (&faces, sweep),
            (&mut copier, &mut shell),
        )?;
        if count == 0 {
            return Err(BooleanFailure::Refused(
                "ruled surface: expected at least one generated surface face".into(),
            ));
        }
        Ok(shell)
    }

    fn append_all_ruled_edges(
        &self,
        (history, document, input): (&DocumentEditHistory, DocumentGuid, &ResolvedRuledSurface),
        (faces, sweep): (&[Shape], Option<[f64; 3]>),
        (copier, shell): (&mut BRepBuilderAPICopy, &mut Shape),
    ) -> Result<usize, BooleanFailure> {
        let mut count = 0usize;
        for key in &input.edges {
            let edge = self
                .native_edge(history, document, key)
                .map_err(BooleanFailure::Refused)?;
            count += append_ruled_edge_faces(copier, shell, (faces, sweep, input), (key, edge))?;
        }
        Ok(count)
    }

    fn prepare_ruled_inputs(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedRuledSurface,
    ) -> Result<RuledSurfaceInputs, BooleanFailure> {
        let body = self
            .native_shape(history, document)
            .map_err(BooleanFailure::Refused)?
            .clone();
        let faces = collect_shapes(&body, ShapeEnum::Face).map_err(BooleanFailure::Refused)?;
        let sweep = self
            .resolve_sweep_vector(history, document, input)
            .map_err(BooleanFailure::Refused)?;
        let copier = crate::kernel::checked_shape::copy_shape(&body, "ruled surface input")
            .map_err(|c| BooleanFailure::Refused(c.to_string()))?;
        Ok((body, faces, sweep, copier))
    }

    fn body_resolution_for_ruled(&self) -> Option<PrismResolution> {
        match self {
            Self::Prism(body) => body.certification.as_ref().map(|c| c.resolution),
            Self::Derived(body) => body.resolution(),
        }
    }

    fn resolve_sweep_vector(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        input: &ResolvedRuledSurface,
    ) -> Result<Option<[f64; 3]>, String> {
        if let Some(dir) = input.vector_direction {
            return Ok(Some(normalize(dir).ok_or_else(|| {
                format!("ruled surface vector {dir:?}: expected a nonzero direction")
            })?));
        }
        if let Some(edge_key) = &input.vector_edge {
            let edge = self.native_edge(history, document, edge_key)?;
            let (_, tangent) = edge_midpoint_and_tangent(edge)?;
            return Ok(Some(tangent));
        }
        Ok(None)
    }
}

fn collect_face_edge_lists(body: &Shape) -> Result<Vec<Vec<Shape>>, String> {
    collect_shapes(body, ShapeEnum::Face)?
        .iter()
        .map(|face| collect_shapes(face, ShapeEnum::Edge))
        .collect()
}

fn make_arrow(
    mid: martensite_tkmath::gp::Point3,
    direction: [f64; 3],
    dist: f64,
) -> RuledSurfaceArrow {
    let len = dist.clamp(0.5, 2.5);
    let origin = [mid.x(), mid.y(), mid.z()];
    let tip = [
        origin[0] + direction[0] * len,
        origin[1] + direction[1] * len,
        origin[2] + direction[2] * len,
    ];
    RuledSurfaceArrow {
        origin,
        tip,
        direction,
    }
}

fn validate_ruled_input(input: &ResolvedRuledSurface) -> Result<(), BooleanFailure> {
    if input.edges.is_empty() {
        return Err(BooleanFailure::Refused(
            "ruled surface: expected at least one selected edge".into(),
        ));
    }
    if !input.distance.is_finite() || input.distance <= 0.0 {
        return Err(BooleanFailure::Refused(format!(
            "ruled surface distance {}: expected a finite positive distance",
            input.distance
        )));
    }
    Ok(())
}

fn make_empty_shell() -> Shape {
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    shell.into_shape()
}

fn append_ruled_edge_faces(
    copier: &mut BRepBuilderAPICopy,
    shell_shape: &mut Shape,
    (faces, sweep_vector, input): (&[Shape], Option<[f64; 3]>, &ResolvedRuledSurface),
    (key, source_edge): (&[u8], &Shape),
) -> Result<usize, BooleanFailure> {
    let direction = resolve_edge_extrusion_dir(faces, source_edge, sweep_vector, input)?;
    let edge_copy = copied_edge_shape(copier, key, source_edge)?;
    let prism_shape = extrude_edge_prism(&edge_copy, direction, input.distance)?;
    let generated =
        collect_shapes(&prism_shape, ShapeEnum::Face).map_err(BooleanFailure::Refused)?;
    for face in &generated {
        Builder
            .add(shell_shape, face)
            .map_err(|c| BooleanFailure::Refused(c.to_string()))?;
    }
    Ok(generated.len())
}

fn resolve_edge_extrusion_dir(
    faces: &[Shape],
    source_edge: &Shape,
    sweep_vector: Option<[f64; 3]>,
    input: &ResolvedRuledSurface,
) -> Result<[f64; 3], BooleanFailure> {
    let (mid, tangent) = edge_midpoint_and_tangent(source_edge).map_err(BooleanFailure::Refused)?;
    let adj = adjacent_face_for_edge(faces, source_edge).map_err(BooleanFailure::Refused)?;
    let dir_in = DirectionInput::new(input, adj, mid, tangent, sweep_vector);
    resolve_ruled_direction(&dir_in)
        .map_err(BooleanFailure::Refused)?
        .ok_or_else(|| {
            BooleanFailure::Refused("ruled surface: unable to resolve extrusion direction".into())
        })
}

fn copied_edge_shape(
    copier: &mut BRepBuilderAPICopy,
    key: &[u8],
    source_edge: &Shape,
) -> Result<Shape, BooleanFailure> {
    let copies = copier
        .modified(source_edge)
        .map_err(|c| BooleanFailure::Refused(c.to_string()))?;
    copies.first().cloned().ok_or_else(|| {
        BooleanFailure::Refused(format!(
            "ruled surface {}: expected one detached edge copy",
            super::diagnostics::format_shape_label(None, key, source_edge)
        ))
    })
}

fn extrude_edge_prism(
    edge_copy: &Shape,
    direction: [f64; 3],
    distance: f64,
) -> Result<Shape, BooleanFailure> {
    let disp = Vector3::new(
        direction[0] * distance,
        direction[1] * distance,
        direction[2] * distance,
    );
    let mut prism = BRepPrimAPIMakePrism::new(edge_copy, disp, true, true)
        .map_err(|c| BooleanFailure::Refused(format!("ruled surface prism: {c}")))?;
    prism
        .shape()
        .cloned()
        .map_err(|c| BooleanFailure::Refused(c.to_string()))
}
