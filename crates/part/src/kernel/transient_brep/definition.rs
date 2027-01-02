// SPDX-License-Identifier: GPL-2.0-only
//! Bottom-up B-Rep construction from `BrepBodyModel` (`brep.createFromDefinition`) (#4217, #4246).
use super::{
    TransientBrepRegistry,
    definition_edges::{build_edges, build_vertices},
    definition_lumps::assemble_lumps,
    definition_surfaces::analytic_surface,
    definition_validate::validate_definition,
    nurbs::{
        build_bspline_surface, build_pcurve_edge, certify_shape, make_trimmed_nurbs_face,
        make_untrimmed_nurbs_face,
    },
    recorded_trim::RecordedTrim,
};
use crate::feature::non_parametric_base::{BrepBodyModel, BrepFaceModel, BrepLoopModel};
use martensite_tkbrep::topods::{self, Edge, Face, Shape, Vertex, Wire};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::GeomSurface;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeWire;
use oblikovati_api::{
    types::BrepBodyDefinition,
    wire::{BrepBodyStats, BrepCreateFromDefinitionResult},
};

impl TransientBrepRegistry {
    /// Validate a bottom-up `BrepBodyDefinition` and, when valid, construct and adopt the body.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub fn create_from_definition(
        &mut self,
        def: &BrepBodyDefinition,
    ) -> Result<BrepCreateFromDefinitionResult, String> {
        let model = BrepBodyModel::from(def);
        self.create_from_model_definition(&model)
    }

    /// Validate a NURBS-capable `BrepBodyModel` and, when valid, construct and adopt the body.
    pub fn create_from_model_definition(
        &mut self,
        def: &BrepBodyModel,
    ) -> Result<BrepCreateFromDefinitionResult, String> {
        let issues = validate_definition(def);
        if !issues.is_empty() {
            return Ok(invalid_definition_result(issues));
        }
        let (shape, face_keys, _) = build_model_definition_shape(def)?;
        if def.faces.iter().any(|f| f.surface.kind == "bspline") {
            certify_shape(&shape, "definition")?;
        }
        let adopted = self.adopt_with_definition(shape, face_keys, Some(def.clone()))?;
        Ok(BrepCreateFromDefinitionResult {
            handle: adopted.handle,
            stats: adopted.stats,
            issues: None,
        })
    }
}

fn invalid_definition_result(
    issues: Vec<oblikovati_api::types::BrepDefinitionIssue>,
) -> BrepCreateFromDefinitionResult {
    BrepCreateFromDefinitionResult {
        handle: 0,
        stats: BrepBodyStats::default(),
        issues: Some(issues),
    }
}

/// Build a certified Martensite `Shape` from a validated `BrepBodyModel`.
/// Returns `(shape, face_keys, has_faces)`.
pub(crate) fn build_model_definition_shape(
    def: &BrepBodyModel,
) -> Result<(Shape, Vec<String>, bool), String> {
    let issues = validate_definition(def);
    if let Some(first) = issues.first() {
        return Err(format!(
            "invalid B-Rep definition at {}: {}",
            first.path, first.problem
        ));
    }
    if let Some((shape, face_keys)) = super::bspline_shell::try_build_bspline_patch_shell(def)? {
        return Ok((shape, face_keys, true));
    }
    let verts = build_vertices(def)?;
    let edges = build_edges(def, &verts)?;
    let (faces, face_keys, cos_edges) = build_faces(def, &verts, &edges)?;
    let has_faces = !faces.is_empty();
    let shape = assemble_lumps(def, &edges, &faces, &cos_edges)?;
    Ok((shape, face_keys, has_faces))
}

type BuiltFaces = (Vec<Face>, Vec<String>, Vec<Edge>);

fn build_faces(
    def: &BrepBodyModel,
    verts: &[Vertex],
    edges: &[Edge],
) -> Result<BuiltFaces, String> {
    let mut faces = Vec::with_capacity(def.faces.len());
    let mut keys = Vec::with_capacity(def.faces.len());
    let mut cos_edges = Vec::new();
    for (idx, f) in def.faces.iter().enumerate() {
        let (face, key, cos) = build_single_face(idx, f, verts, edges)?;
        faces.push(face);
        keys.push(key);
        cos_edges.extend(cos);
    }
    Ok((faces, keys, cos_edges))
}

fn build_single_face(
    idx: usize,
    f: &BrepFaceModel,
    verts: &[Vertex],
    edges: &[Edge],
) -> Result<(Face, String, Vec<Edge>), String> {
    let surface = face_surface(f).map_err(|c| format!("definition face[{idx}]: {c}"))?;
    let raw = build_trimmed_face(f, &surface, verts, edges)
        .map_err(|c| format!("definition face[{idx}]: {c}"))?;
    let cos = curves_on_surface(idx, f, &surface)?;
    let key = if f.associative_id == 0 {
        format!("face:{idx}")
    } else {
        format!("face:{}", f.associative_id)
    };
    Ok((oriented_face(raw, f.param_reversed)?, key, cos))
}

fn build_trimmed_face(
    face: &BrepFaceModel,
    surface: &Handle<dyn GeomSurface>,
    vertices: &[Vertex],
    edges: &[Edge],
) -> Result<Face, String> {
    if RecordedTrim::is_complete(face, edges.len()) {
        RecordedTrim {
            face,
            surface,
            edges,
            vertices,
        }
        .build()
    } else {
        face_from_wires(face, surface, edges)
    }
}

fn face_surface(f: &BrepFaceModel) -> Result<Handle<dyn GeomSurface>, String> {
    match &f.surface.bspline {
        Some(payload) if f.surface.kind == "bspline" => build_bspline_surface(payload),
        _ => analytic_surface(&f.surface),
    }
}

fn oriented_face(face: Face, reversed: bool) -> Result<Face, String> {
    if !reversed {
        return Ok(face);
    }
    topods::face(&face.reversed())
        .map(|view| view.to_face())
        .map_err(|cause| cause.to_string())
}

/// Trim a surface with wires of 3D edges; the kernel finds the material side.
fn face_from_wires(
    f: &BrepFaceModel,
    surface: &Handle<dyn GeomSurface>,
    edges: &[Edge],
) -> Result<Face, String> {
    let recorded_on = (f.surface.kind == "bspline").then_some(surface);
    let mut maker = match f.loops.first() {
        None => make_untrimmed_nurbs_face(surface)?,
        Some(outer) => {
            make_trimmed_nurbs_face(surface, &build_loop_wire(outer, edges, recorded_on)?)?
        }
    };
    for inner_loop in f.loops.iter().skip(1) {
        maker
            .add(&build_loop_wire(inner_loop, edges, recorded_on)?)
            .map_err(|cause| format!("inner loop: {cause}"))?;
    }
    maker.face().map_err(|cause| cause.to_string())
}

fn curves_on_surface(
    idx: usize,
    f: &BrepFaceModel,
    surface: &Handle<dyn GeomSurface>,
) -> Result<Vec<Edge>, String> {
    let build = |(ci, cos)| {
        build_pcurve_edge(cos, surface)
            .map_err(|cause| format!("definition face[{idx}] curvesOnSurface[{ci}]: {cause}"))
    };
    f.curves_on_surface.iter().enumerate().map(build).collect()
}

fn build_loop_wire(
    lp: &BrepLoopModel,
    edges: &[Edge],
    surface: Option<&Handle<dyn GeomSurface>>,
) -> Result<Wire, String> {
    let mut maker = BRepBuilderAPIMakeWire::new();
    for u in &lp.uses {
        let edge = resolve_loop_edge(u, edges, surface)?;
        maker
            .add_edge(&edge)
            .map_err(|cause| format!("definition loop edge {}: {cause}", u.edge))?;
    }
    maker
        .wire()
        .map_err(|cause| format!("definition loop wire: {cause}"))
}

fn resolve_loop_edge(
    u: &crate::feature::non_parametric_base::BrepEdgeUseModel,
    edges: &[Edge],
    surface: Option<&Handle<dyn GeomSurface>>,
) -> Result<Edge, String> {
    let edge = match (&u.pcurve, surface) {
        (Some(pcurve), Some(surf)) => build_pcurve_edge(pcurve, surf)?,
        _ => edges[u.edge as usize].clone(),
    };
    if !u.opposed {
        return Ok(edge);
    }
    let mut s = Shape::from(edge);
    s.reverse();
    martensite_tkbrep::topods::edge(&s)
        .map(|ev| ev.to_edge())
        .map_err(|c| c.to_string())
}
