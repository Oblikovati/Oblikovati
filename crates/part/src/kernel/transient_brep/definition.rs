// SPDX-License-Identifier: GPL-2.0-only
//! Bottom-up B-Rep construction from `BrepBodyModel` (`brep.createFromDefinition`) (#4217, #4246).
use super::{
    TransientBrepRegistry,
    definition_edges::{build_edges, build_vertices},
    definition_lumps::assemble_lumps,
    definition_surfaces::analytic_surface,
    definition_validate::validate_definition,
    face_order::{FaceOrder, NumberedSurface, surfaces_of},
    joined_wire::joined_wire,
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
        let built = build_model_definition_shape(def)?;
        if def.faces.iter().any(|f| f.surface.kind == "bspline") {
            certify_shape(&built.shape, "definition")?;
        }
        let keys = built.face_keys(def);
        let adopted = self.adopt_with_definition(built.shape, keys, Some(def.clone()))?;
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

/// The shape of a definition.
pub(crate) struct DefinitionShape {
    pub(crate) shape: Shape,
    /// Which face of the definition each face of the shape is.
    pub(crate) face_order: FaceOrder,
    pub(crate) has_faces: bool,
}

impl DefinitionShape {
    fn of(shape: Shape, surfaces: &[NumberedSurface]) -> Result<Self, String> {
        Ok(Self {
            face_order: FaceOrder::read(&shape, surfaces)?,
            has_faces: !surfaces.is_empty(),
            shape,
        })
    }

    /// The transient key of each face, in the order of the faces of the shape.
    fn face_keys(&self, def: &BrepBodyModel) -> Vec<String> {
        let places = 0..def.faces.len();
        let numbers = places.filter_map(|place| self.face_order.number_at(place));
        numbers
            .map(|number| match def.faces[number].associative_id {
                0 => format!("face:{number}"),
                id => format!("face:{id}"),
            })
            .collect()
    }
}

/// Build a certified Martensite `Shape` from a validated `BrepBodyModel`.
///
/// # Example
/// `let shape = build_model_definition_shape(&body)?.shape;`
pub(crate) fn build_model_definition_shape(def: &BrepBodyModel) -> Result<DefinitionShape, String> {
    let issues = validate_definition(def);
    if let Some(first) = issues.first() {
        return Err(format!(
            "invalid B-Rep definition at {}: {}",
            first.path, first.problem
        ));
    }
    if let Some((shape, surfaces)) = super::bspline_shell::try_build_bspline_patch_shell(def)? {
        return DefinitionShape::of(shape, &surfaces);
    }
    let verts = build_vertices(def)?;
    let edges = build_edges(def, &verts)?;
    let (faces, cos_edges) = build_faces(def, &verts, &edges)?;
    let shape = assemble_lumps(def, &edges, &faces, &cos_edges)?;
    DefinitionShape::of(shape, &surfaces_of(&faces)?)
}

type BuiltFaces = (Vec<Face>, Vec<Edge>);

fn build_faces(
    def: &BrepBodyModel,
    verts: &[Vertex],
    edges: &[Edge],
) -> Result<BuiltFaces, String> {
    let mut faces = Vec::with_capacity(def.faces.len());
    let mut cos_edges = Vec::new();
    for (idx, f) in def.faces.iter().enumerate() {
        let (face, cos) = build_single_face(idx, f, verts, edges)?;
        faces.push(face);
        cos_edges.extend(cos);
    }
    Ok((faces, cos_edges))
}

fn build_single_face(
    idx: usize,
    f: &BrepFaceModel,
    verts: &[Vertex],
    edges: &[Edge],
) -> Result<(Face, Vec<Edge>), String> {
    let surface = face_surface(f).map_err(|c| format!("definition face[{idx}]: {c}"))?;
    let raw = build_trimmed_face(f, &surface, verts, edges)
        .map_err(|c| format!("definition face[{idx}]: {c}"))?;
    let cos = curves_on_surface(idx, f, &surface)?;
    Ok((oriented_face(raw, f.param_reversed)?, cos))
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
    let sides = lp.uses.iter().map(|u| resolve_loop_edge(u, edges, surface));
    joined_wire(&sides.collect::<Result<Vec<_>, _>>()?, "definition loop")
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
