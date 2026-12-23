// SPDX-License-Identifier: GPL-2.0-only
//! Bottom-up B-Rep construction from `BrepBodyModel` (`brep.createFromDefinition`) (#4217, #4246).
use super::{
    TransientBrepRegistry,
    definition_validate::validate_definition,
    nurbs::{
        build_bspline_surface, build_nurbs_edge, build_pcurve_edge, certify_shape,
        make_trimmed_nurbs_face, make_untrimmed_nurbs_face,
    },
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepEdgeModel, BrepFaceModel, BrepLoopModel,
};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Compound, Edge, Face, Shape, Shell, Vertex, Wire},
};
use martensite_tkernel::{message::ProgressRange, standard::Handle};
use martensite_tkg3d::geom::GeomSurface;
use martensite_tkmath::gp::{
    Axis2, Axis3, Circle3, Cone3, Cylinder3, Direction3, Plane3, Point3, Sphere3, Torus3,
};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace, BRepBuilderAPIMakeSolid,
    BRepBuilderAPIMakeVertex, BRepBuilderAPIMakeWire, BRepBuilderAPISewing,
};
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
            return Ok(BrepCreateFromDefinitionResult {
                handle: 0,
                stats: BrepBodyStats::default(),
                issues: Some(issues),
            });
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
    let (faces, face_keys, cos_edges) = build_faces(def, &edges)?;
    let has_faces = !faces.is_empty();
    let shape = assemble_lumps(def, &edges, &faces, &cos_edges)?;
    Ok((shape, face_keys, has_faces))
}

fn build_vertices(def: &BrepBodyModel) -> Result<Vec<Vertex>, String> {
    let mut out = Vec::new();
    for v in &def.vertices {
        let vert =
            BRepBuilderAPIMakeVertex::new(Point3::new(v.position[0], v.position[1], v.position[2]))
                .map_err(|cause| cause.to_string())?
                .vertex()
                .map_err(|cause| cause.to_string())?;
        out.push(vert);
    }
    Ok(out)
}

fn build_edges(def: &BrepBodyModel, verts: &[Vertex]) -> Result<Vec<Edge>, String> {
    let mut out = Vec::new();
    for e in &def.edges {
        out.push(build_single_edge(e, verts)?);
    }
    Ok(out)
}

fn build_single_edge(e: &BrepEdgeModel, verts: &[Vertex]) -> Result<Edge, String> {
    match e.curve.kind.as_str() {
        "lineSegment" | "polyline" => {
            let pts = e.curve.points.as_deref().unwrap_or(&[]);
            let p0 = Point3::new(pts[0], pts[1], pts[2]);
            let last = pts.len() - 3;
            let p1 = Point3::new(pts[last], pts[last + 1], pts[last + 2]);
            let _ = verts;
            BRepBuilderAPIMakeEdge::from_points(p0, p1)
                .map_err(|cause| format!("definition line edge: {cause}"))?
                .edge()
                .map_err(|cause| format!("definition line edge: {cause}"))
        }
        "arc" => {
            let c = e.curve.center.as_deref().unwrap_or(&[]);
            let n = e.curve.normal.as_deref().unwrap_or(&[]);
            let r = e.curve.ref_dir.as_deref().unwrap_or(&[]);
            let normal = Direction3::new(n[0], n[1], n[2]).map_err(|cause| cause.to_string())?;
            let x_dir = Direction3::new(r[0], r[1], r[2]).map_err(|cause| cause.to_string())?;
            let frame = Axis2::with_x_direction(Point3::new(c[0], c[1], c[2]), normal, x_dir)
                .map_err(|cause| cause.to_string())?;
            let circ = Circle3::new(frame, e.curve.radius).map_err(|cause| cause.to_string())?;
            let a0 = e.curve.start_angle;
            let a1 = a0 + e.curve.sweep_angle;
            if e.curve.sweep_angle.abs()
                >= 2.0 * std::f64::consts::PI - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
            {
                BRepBuilderAPIMakeEdge::from_circ(circ)
                    .map_err(|cause| format!("definition circle edge: {cause}"))?
                    .edge()
                    .map_err(|cause| format!("definition circle edge: {cause}"))
            } else {
                BRepBuilderAPIMakeEdge::from_circ_params(circ, a0, a1)
                    .map_err(|cause| format!("definition arc edge: {cause}"))?
                    .edge()
                    .map_err(|cause| format!("definition arc edge: {cause}"))
            }
        }
        "bspline" => {
            let bspline =
                e.curve.bspline.as_ref().ok_or_else(|| {
                    "definition bspline edge: missing bspline payload".to_string()
                })?;
            build_nurbs_edge(bspline)
        }
        other => Err(format!("unsupported curve kind {other:?}")),
    }
}

type BuiltFaces = (Vec<Face>, Vec<String>, Vec<Edge>);

fn build_faces(def: &BrepBodyModel, edges: &[Edge]) -> Result<BuiltFaces, String> {
    let mut faces = Vec::new();
    let mut keys = Vec::new();
    let mut cos_edges = Vec::new();
    for (idx, f) in def.faces.iter().enumerate() {
        let mut face = if f.surface.kind == "bspline" {
            let (face, face_cos) = build_bspline_face(idx, f, edges)?;
            cos_edges.extend(face_cos);
            face
        } else {
            build_analytic_face(idx, f, edges)?
        };
        if f.param_reversed {
            let mut s = Shape::from(face);
            s.reverse();
            face = martensite_tkbrep::topods::face(&s)
                .map(|fv| fv.to_face())
                .map_err(|cause| cause.to_string())?;
        }
        faces.push(face);
        let key = if f.associative_id != 0 {
            format!("face:{}", f.associative_id)
        } else {
            format!("face:{idx}")
        };
        keys.push(key);
    }
    Ok((faces, keys, cos_edges))
}

fn build_bspline_face(
    idx: usize,
    f: &BrepFaceModel,
    edges: &[Edge],
) -> Result<(Face, Vec<Edge>), String> {
    let bspline = f
        .surface
        .bspline
        .as_ref()
        .ok_or_else(|| format!("definition face[{idx}]: missing bspline surface payload"))?;
    let surface = build_bspline_surface(bspline)?;
    let mut maker = if f.loops.is_empty() {
        make_untrimmed_nurbs_face(&surface)?
    } else {
        let outer = build_loop_wire(&f.loops[0], edges, Some(&surface))?;
        make_trimmed_nurbs_face(&surface, &outer)?
    };
    for inner_loop in f.loops.iter().skip(1) {
        let inner = build_loop_wire(inner_loop, edges, Some(&surface))?;
        maker
            .add(&inner)
            .map_err(|cause| format!("definition face[{idx}] inner loop: {cause}"))?;
    }
    let face = maker
        .face()
        .map_err(|cause| format!("definition face[{idx}]: {cause}"))?;
    let mut cos_edges = Vec::with_capacity(f.curves_on_surface.len());
    for (ci, cos) in f.curves_on_surface.iter().enumerate() {
        let edge = build_pcurve_edge(cos, &surface)
            .map_err(|cause| format!("definition face[{idx}] curvesOnSurface[{ci}]: {cause}"))?;
        cos_edges.push(edge);
    }
    Ok((face, cos_edges))
}

fn build_analytic_face(idx: usize, f: &BrepFaceModel, edges: &[Edge]) -> Result<Face, String> {
    let outer = build_loop_wire(&f.loops[0], edges, None)?;
    let mut maker = make_face_on_surface(f, &outer)?;
    for inner_loop in &f.loops[1..] {
        let inner = build_loop_wire(inner_loop, edges, None)?;
        maker
            .add(&inner)
            .map_err(|cause| format!("definition face[{idx}] inner loop: {cause}"))?;
    }
    maker
        .face()
        .map_err(|cause| format!("definition face[{idx}]: {cause}"))
}

fn build_loop_wire(
    lp: &BrepLoopModel,
    edges: &[Edge],
    surface: Option<&Handle<dyn GeomSurface>>,
) -> Result<Wire, String> {
    let mut maker = BRepBuilderAPIMakeWire::new();
    for u in &lp.uses {
        let mut edge = if let (Some(pcurve), Some(surf)) = (&u.pcurve, surface) {
            build_pcurve_edge(pcurve, surf)?
        } else {
            edges[u.edge as usize].clone()
        };
        if u.opposed {
            let mut s = Shape::from(edge);
            s.reverse();
            edge = martensite_tkbrep::topods::edge(&s)
                .map(|ev| ev.to_edge())
                .map_err(|cause| cause.to_string())?;
        }
        maker
            .add_edge(&edge)
            .map_err(|cause| format!("definition loop edge {}: {cause}", u.edge))?;
    }
    maker
        .wire()
        .map_err(|cause| format!("definition loop wire: {cause}"))
}

fn make_face_on_surface(f: &BrepFaceModel, outer: &Wire) -> Result<BRepBuilderAPIMakeFace, String> {
    let s = &f.surface;
    let o = s.origin.as_deref().unwrap_or(&[0.0, 0.0, 0.0]);
    let pt = Point3::new(o[0], o[1], o[2]);
    match s.kind.as_str() {
        "plane" => {
            let n = s.normal.as_deref().unwrap_or(&[0.0, 0.0, 1.0]);
            let dir = Direction3::new(n[0], n[1], n[2]).map_err(|cause| cause.to_string())?;
            let plane = Plane3::new(pt, dir).map_err(|cause| cause.to_string())?;
            BRepBuilderAPIMakeFace::from_plane_wire(plane, outer, true)
                .map_err(|cause| format!("definition plane face: {cause}"))
        }
        "cylinder" => {
            let a = s.axis.as_deref().unwrap_or(&[0.0, 0.0, 1.0]);
            let dir = Direction3::new(a[0], a[1], a[2]).map_err(|cause| cause.to_string())?;
            let cyl = Cylinder3::new(axis3_from(pt, dir)?, s.radius)
                .map_err(|cause| cause.to_string())?;
            BRepBuilderAPIMakeFace::from_cylinder_wire(cyl, outer, true)
                .map_err(|cause| format!("definition cylinder face: {cause}"))
        }
        "cone" => {
            let a = s.axis.as_deref().unwrap_or(&[0.0, 0.0, 1.0]);
            let dir = Direction3::new(a[0], a[1], a[2]).map_err(|cause| cause.to_string())?;
            let cone = Cone3::new(axis3_from(pt, dir)?, s.half_angle, s.radius.max(0.0))
                .map_err(|cause| cause.to_string())?;
            BRepBuilderAPIMakeFace::from_cone_wire(cone, outer, true)
                .map_err(|cause| format!("definition cone face: {cause}"))
        }
        "sphere" => {
            let dir = Direction3::new(0.0, 0.0, 1.0).map_err(|cause| cause.to_string())?;
            let sph =
                Sphere3::new(axis3_from(pt, dir)?, s.radius).map_err(|cause| cause.to_string())?;
            BRepBuilderAPIMakeFace::from_sphere_wire(sph, outer, true)
                .map_err(|cause| format!("definition sphere face: {cause}"))
        }
        "torus" => {
            let a = s.axis.as_deref().unwrap_or(&[0.0, 0.0, 1.0]);
            let dir = Direction3::new(a[0], a[1], a[2]).map_err(|cause| cause.to_string())?;
            let torus = Torus3::new(axis3_from(pt, dir)?, s.major_radius, s.minor_radius)
                .map_err(|cause| cause.to_string())?;
            BRepBuilderAPIMakeFace::from_torus_wire(torus, outer, true)
                .map_err(|cause| format!("definition torus face: {cause}"))
        }
        other => Err(format!("unsupported surface kind {other:?}")),
    }
}

fn assemble_lumps(
    def: &BrepBodyModel,
    edges: &[Edge],
    faces: &[Face],
    cos_edges: &[Edge],
) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    if def.lumps.is_empty() {
        if !faces.is_empty() {
            let sewn = sew_faces(faces)?;
            let base = if def.solid {
                promote_solid_or_keep(sewn)?
            } else {
                sewn
            };
            if cos_edges.is_empty() {
                return Ok(base);
            }
            builder
                .add(&mut compound, &base)
                .map_err(|cause| cause.to_string())?;
            add_cos_wires(&builder, &mut compound, cos_edges)?;
            return Ok(Shape::from(compound));
        }
        let mut maker = BRepBuilderAPIMakeWire::new();
        for edge in edges {
            maker
                .add_edge(edge)
                .map_err(|cause| format!("definition wire edge: {cause}"))?;
        }
        return maker
            .wire()
            .map(Shape::from)
            .map_err(|cause| format!("definition wire: {cause}"));
    }

    // Single-shell lump with no free wires or COS edges returns the shell/solid directly
    // instead of wrapping in a single-child Compound (#4253, #4261).
    if def.lumps.len() == 1
        && def.lumps[0].shells.len() == 1
        && def.lumps[0].wires.is_empty()
        && cos_edges.is_empty()
    {
        let subset: Vec<Face> = def.lumps[0].shells[0]
            .faces
            .iter()
            .map(|&fi| faces[fi as usize].clone())
            .collect();
        let sewn = sew_faces(&subset)?;
        return if def.solid {
            promote_solid_or_keep(sewn)
        } else {
            Ok(sewn)
        };
    }

    for lump in &def.lumps {
        for sh in &lump.shells {
            let subset: Vec<Face> = sh
                .faces
                .iter()
                .map(|&fi| faces[fi as usize].clone())
                .collect();
            let sewn = sew_faces(&subset)?;
            let piece = if def.solid {
                promote_solid_or_keep(sewn)?
            } else {
                sewn
            };
            builder
                .add(&mut compound, &piece)
                .map_err(|cause| cause.to_string())?;
        }
        for wire_def in &lump.wires {
            let mut maker = BRepBuilderAPIMakeWire::new();
            for &ei in &wire_def.edges {
                maker
                    .add_edge(&edges[ei as usize])
                    .map_err(|cause| format!("definition free wire edge {ei}: {cause}"))?;
            }
            let wire = maker
                .wire()
                .map_err(|cause| format!("definition free wire: {cause}"))?;
            builder
                .add(&mut compound, &Shape::from(wire))
                .map_err(|cause| cause.to_string())?;
        }
    }
    add_cos_wires(&builder, &mut compound, cos_edges)?;
    Ok(Shape::from(compound))
}

fn add_cos_wires(
    builder: &BRepBuilder,
    compound: &mut Compound,
    cos_edges: &[Edge],
) -> Result<(), String> {
    for (ci, edge) in cos_edges.iter().enumerate() {
        let mut maker = BRepBuilderAPIMakeWire::new();
        maker
            .add_edge(edge)
            .map_err(|cause| format!("definition curvesOnSurface[{ci}] wire edge: {cause}"))?;
        let wire = maker
            .wire()
            .map_err(|cause| format!("definition curvesOnSurface[{ci}] wire: {cause}"))?;
        builder
            .add(compound, &Shape::from(wire))
            .map_err(|cause| cause.to_string())?;
    }
    Ok(())
}

fn sew_faces(faces: &[Face]) -> Result<Shape, String> {
    if faces.len() == 1 {
        let builder = BRepBuilder::default();
        let mut shell = Shell::default();
        builder.make_shell(&mut shell);
        builder
            .add(&mut shell, &Shape::from(faces[0].clone()))
            .map_err(|cause| cause.to_string())?;
        return Ok(Shape::from(shell));
    }
    let mut sewing = BRepBuilderAPISewing::new(
        crate::tolerances::COARSE_SOLVER_TOL,
        true,
        true,
        true,
        false,
    );
    for f in faces {
        sewing
            .add(&Shape::from(f.clone()))
            .map_err(|cause| format!("definition sewing add: {cause}"))?;
    }
    sewing
        .perform(&ProgressRange::default())
        .map_err(|cause| format!("definition sewing: {cause}"))?;
    Ok(sewing.sewed_shape().clone())
}

fn axis3_from(origin: Point3, dir: Direction3) -> Result<Axis3, String> {
    let ax2 = Axis2::new(origin, dir).map_err(|cause| cause.to_string())?;
    Axis3::new(origin, dir, ax2.x_direction()).map_err(|cause| cause.to_string())
}

fn promote_solid_or_keep(shape: Shape) -> Result<Shape, String> {
    if let Ok(shell) = martensite_tkbrep::topods::shell(&shape)
        && let Ok(maker) = BRepBuilderAPIMakeSolid::from_shell(&shell)
        && let Ok(solid) = maker.solid()
    {
        return Ok(Shape::from(solid));
    }
    Ok(shape)
}
