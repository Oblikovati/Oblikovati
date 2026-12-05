// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite `martensite-tkhlr` exact Hidden-Line Removal projection (T08 #4271, ADR-0047).

use crate::document::{DrawingViewRecipe, ViewOrientation, ViewStyle};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topexp::Explorer, topods, topods::Shape};
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkhlr::{
    hlr_algo::Projector,
    hlr_brep::{Algo, HLRToShape, TypeOfResultingEdge},
};
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPICopy, BRepBuilderAPIMakeShape, BRepBuilderAPITransform,
};
use oblikovati_assembly::{ComponentSnapshot, EvaluatedAssembly};
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;
use std::sync::Arc;

/// Kernel edge classification emitted by exact Martensite HLR.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectedEdgeKind {
    Sharp,
    Smooth,
    Sewn,
    Outline,
}

/// One projected 2D drawing segment in sheet millimeters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedSegment2D {
    pub start_mm: [f64; 2],
    pub end_mm: [f64; 2],
    pub visible: bool,
    pub kind: ProjectedEdgeKind,
}

/// Output of projecting a `DrawingViewRecipe` through Martensite exact HLR.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectedView {
    pub view_id: u64,
    pub generation: u64,
    pub visible_segments: Vec<ProjectedSegment2D>,
    pub hidden_segments: Vec<ProjectedSegment2D>,
    pub bounds_mm: ([f64; 2], [f64; 2]),
}

/// Runs exact `martensite-tkhlr` hidden-line projection over immutable evaluated snapshots.
#[derive(Default)]
pub struct DrawingProjectionService {
    generation: u64,
}

impl DrawingProjectionService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Project an immutable `Arc<EvaluatedPart>` for a `DrawingViewRecipe`.
    pub fn project_part(
        &mut self,
        view: &DrawingViewRecipe,
        part: &Arc<EvaluatedPart>,
    ) -> Result<ProjectedView, DomainError> {
        let shapes: Vec<Shape> = part.bodies.values().map(|b| b.shape.clone()).collect();
        self.project_shapes(view, &shapes)
    }

    /// Project an immutable `Arc<EvaluatedAssembly>` by placing every resolved component shape.
    pub fn project_assembly(
        &mut self,
        view: &DrawingViewRecipe,
        assembly: &Arc<EvaluatedAssembly>,
    ) -> Result<ProjectedView, DomainError> {
        let mut shapes = Vec::new();
        collect_assembly_shapes(assembly, [0.0, 0.0, 0.0], &mut shapes)?;
        self.project_shapes(view, &shapes)
    }

    fn project_shapes(
        &mut self,
        view: &DrawingViewRecipe,
        shapes: &[Shape],
    ) -> Result<ProjectedView, DomainError> {
        if shapes.is_empty() {
            return Err(DomainError::invariant(
                "DrawingProjectionService",
                "expected at least one solid shape to project",
            ));
        }
        self.generation = self.generation.saturating_add(1);
        let axis = orientation_axis(view.orientation)?;
        let algo = Handle::new(
            Algo::new().map_err(|e| DomainError::invariant("HLR::Algo::new", e.to_string()))?,
        );
        let engine = algo
            .get()
            .ok_or_else(|| DomainError::invariant("HLR::Algo", "expected live HLR handle"))?;

        for shape in shapes {
            let mut copy = BRepBuilderAPICopy::with_shape(shape, true, false)
                .map_err(|e| DomainError::invariant("BRepBuilderAPICopy", e.to_string()))?;
            let copied = copy
                .shape()
                .map_err(|e| DomainError::invariant("BRepBuilderAPICopy::shape", e.to_string()))?;
            engine.add(copied, 0);
        }

        let projector = Projector::with_frame(axis)
            .map_err(|e| DomainError::invariant("HLR::Projector", e.to_string()))?;
        engine.set_projector(&projector);
        engine
            .update()
            .map_err(|e| DomainError::invariant("HLR::update", e.to_string()))?;
        engine
            .hide()
            .map_err(|e| DomainError::invariant("HLR::hide", e.to_string()))?;

        let output = HLRToShape::new(&algo);
        let visible_segments = sample_edges(&output, &projector, true, view)?;
        if visible_segments.is_empty() {
            return Err(DomainError::invariant(
                "DrawingProjectionService",
                "exact HLR produced zero visible edges for solid geometry",
            ));
        }
        let hidden_segments = match view.style {
            ViewStyle::HiddenLine => sample_edges(&output, &projector, false, view)?,
            ViewStyle::HiddenLineRemoved | ViewStyle::Shaded => Vec::new(),
        };
        let bounds_mm = compute_bounds(&visible_segments, &hidden_segments);
        Ok(ProjectedView {
            view_id: view.id,
            generation: self.generation,
            visible_segments,
            hidden_segments,
            bounds_mm,
        })
    }
}

fn collect_assembly_shapes(
    asm: &EvaluatedAssembly,
    parent_offset_cm: [f64; 3],
    out: &mut Vec<Shape>,
) -> Result<(), DomainError> {
    for occ in &asm.occurrences {
        let delta = [
            parent_offset_cm[0] + occ.transform.translation_cm.x,
            parent_offset_cm[1] + occ.transform.translation_cm.y,
            parent_offset_cm[2] + occ.transform.translation_cm.z,
        ];
        match &occ.snapshot {
            Some(ComponentSnapshot::Part(part)) => {
                for body in part.bodies.values() {
                    if delta.iter().all(|v| v.abs() < 1e-9) {
                        out.push(body.shape.clone());
                    } else {
                        let tr = Transform3::translation(delta);
                        let mut xform =
                            BRepBuilderAPITransform::with_shape(&body.shape, tr, true, false)
                                .map_err(|e| {
                                    DomainError::invariant("AssemblyHLR::Transform", e.to_string())
                                })?;
                        let moved = xform
                            .shape()
                            .map_err(|e| {
                                DomainError::invariant(
                                    "AssemblyHLR::Transform::shape",
                                    e.to_string(),
                                )
                            })?
                            .clone();
                        out.push(moved);
                    }
                }
            }
            Some(ComponentSnapshot::SubAssembly(sub)) => {
                collect_assembly_shapes(sub, delta, out)?;
            }
            None => {}
        }
    }
    Ok(())
}

fn orientation_axis(orientation: ViewOrientation) -> Result<Axis2, DomainError> {
    let (n, x) = orientation.frame_axes();
    let dir_n = Direction3::new(n[0], n[1], n[2])
        .map_err(|e| DomainError::invariant("HLR::normal", e.to_string()))?;
    let dir_x = Direction3::new(x[0], x[1], x[2])
        .map_err(|e| DomainError::invariant("HLR::x_dir", e.to_string()))?;
    Axis2::with_x_direction(Point3::new(0.0, 0.0, 0.0), dir_n, dir_x)
        .map_err(|e| DomainError::invariant("HLR::Axis2", e.to_string()))
}

fn sample_edges(
    output: &HLRToShape,
    projector: &Projector,
    visible: bool,
    view: &DrawingViewRecipe,
) -> Result<Vec<ProjectedSegment2D>, DomainError> {
    let kinds = [
        (ProjectedEdgeKind::Sharp, TypeOfResultingEdge::Sharp),
        (ProjectedEdgeKind::Smooth, TypeOfResultingEdge::Rg1Line),
        (ProjectedEdgeKind::Sewn, TypeOfResultingEdge::RgNLine),
        (ProjectedEdgeKind::Outline, TypeOfResultingEdge::OutLine),
    ];
    let mut segments = Vec::new();
    // Model coordinates are cm; convert to sheet mm via * 10.0 * view.scale.
    let scale_mm = 10.0 * view.scale;
    for (kind, native) in kinds {
        let compound = output
            .compound_of_edges(native, visible, true)
            .map_err(|e| DomainError::invariant("HLR::compound_of_edges", e.to_string()))?;
        if compound.is_null() {
            continue;
        }
        let mut explorer = Explorer::new(&compound, ShapeEnum::Edge, ShapeEnum::Shape)
            .map_err(|e| DomainError::invariant("HLR::Explorer", e.to_string()))?;
        while explorer.more() {
            let edge = topods::edge(explorer.current())
                .map_err(|e| DomainError::invariant("HLR::edge", e.to_string()))?;
            let curve = BRepAdaptorCurve::with_edge(&edge)
                .map_err(|e| DomainError::invariant("HLR::BRepAdaptorCurve", e.to_string()))?;
            let u0 = curve
                .first_parameter()
                .map_err(|e| DomainError::invariant("HLR::first_param", e.to_string()))?;
            let u1 = curve
                .last_parameter()
                .map_err(|e| DomainError::invariant("HLR::last_param", e.to_string()))?;
            if u0.is_finite() && u1.is_finite() && u1 > u0 {
                let samples = if kind == ProjectedEdgeKind::Sharp {
                    1
                } else {
                    4
                };
                let mut prev = eval_sheet_pt(&curve, projector, u0, scale_mm, view.origin_mm)?;
                for step in 1..=samples {
                    let u = u0 + (u1 - u0) * (f64::from(step) / f64::from(samples));
                    let next = eval_sheet_pt(&curve, projector, u, scale_mm, view.origin_mm)?;
                    segments.push(ProjectedSegment2D {
                        start_mm: prev,
                        end_mm: next,
                        visible,
                        kind,
                    });
                    prev = next;
                }
            }
            explorer
                .next()
                .map_err(|e| DomainError::invariant("HLR::Explorer::next", e.to_string()))?;
        }
    }
    Ok(segments)
}

fn eval_sheet_pt(
    curve: &BRepAdaptorCurve,
    projector: &Projector,
    u: f64,
    scale_mm: f64,
    origin_mm: [f64; 2],
) -> Result<[f64; 2], DomainError> {
    let mut pt = curve
        .value(u)
        .map_err(|e| DomainError::invariant("HLR::curve::value", e.to_string()))?;
    pt.transform(projector.full_transformation());
    Ok([
        origin_mm[0] + pt.x() * scale_mm,
        origin_mm[1] + pt.y() * scale_mm,
    ])
}

fn compute_bounds(
    visible: &[ProjectedSegment2D],
    hidden: &[ProjectedSegment2D],
) -> ([f64; 2], [f64; 2]) {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for seg in visible.iter().chain(hidden.iter()) {
        for p in [seg.start_mm, seg.end_mm] {
            min_x = min_x.min(p[0]);
            min_y = min_y.min(p[1]);
            max_x = max_x.max(p[0]);
            max_y = max_y.max(p[1]);
        }
    }
    if !min_x.is_finite() {
        ([0.0, 0.0], [0.0, 0.0])
    } else {
        ([min_x, min_y], [max_x, max_y])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::ViewKind;
    use oblikovati_foundation::DocumentId;
    use oblikovati_part::{
        BooleanOp, ExtrudeRecipe, PartDocument, PartEvaluationService, PartFeaturePayload,
    };
    use std::collections::BTreeSet;

    #[test]
    fn unit_hlr_projects_all_standard_orientations() {
        let mut part = PartDocument::new(DocumentId::try_new(1).unwrap(), "Cube");
        part.add_feature(
            None,
            PartFeaturePayload::Extrude(ExtrudeRecipe {
                sketch_id: None,
                profile_index: 0,
                distance_cm: 2.0,
                taper_deg: 0.0,
                symmetric: false,
                operation: BooleanOp::NewSolid,
            }),
            BTreeSet::new(),
        )
        .unwrap();
        let mut pe = PartEvaluationService::new();
        let eval = pe.evaluate(&mut part);
        let mut hlr = DrawingProjectionService::new();
        for orient in [
            ViewOrientation::Front,
            ViewOrientation::Back,
            ViewOrientation::Top,
            ViewOrientation::Bottom,
            ViewOrientation::Left,
            ViewOrientation::Right,
            ViewOrientation::IsoTopRight,
        ] {
            let recipe = DrawingViewRecipe {
                id: 1,
                name: "V".into(),
                kind: ViewKind::Base,
                source_doc_id: DocumentId::try_new(1).unwrap(),
                parent_view_id: None,
                orientation: orient,
                style: ViewStyle::HiddenLine,
                scale: 1.0,
                origin_mm: [100.0, 100.0],
                section_depth_cm: None,
                detail_radius_mm: None,
            };
            let proj = hlr.project_part(&recipe, &eval).unwrap();
            assert!(!proj.visible_segments.is_empty());
            assert!(proj.bounds_mm.1[0] > proj.bounds_mm.0[0]);
        }
    }
}
