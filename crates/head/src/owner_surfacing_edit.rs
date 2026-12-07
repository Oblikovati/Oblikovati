// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing feature hydration for Model Browser `Edit Feature`, parameter expression handling,
//! and enum conversion helpers for `SurfacingToolSession` (#4248, #4251, #4261).

use super::SurfacingToolSession;
use oblikovati_gui::{GuiSurfacingToolKind, tool_requires_picks};
use oblikovati_model::{
    feature::{
        FeatureId,
        surfacing_feature::{
            SurfacingCurveKind, SurfacingDeformKind, SurfacingFeatureDefinition, SurfacingMeshKind,
            SurfacingOperation,
        },
    },
    surfacing::{
        ContinuityOrder, SurfaceStructureMode,
        align_rebuild::AlignModifyMode,
        fillets_blends::SurfaceFilletMode,
        primary_surfaces::SkinCrownMode,
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};

impl SurfacingToolSession {
    /// Reopen an existing committed `SurfacingFeatureDefinition` for in-place Properties editing.
    pub fn from_existing_feature(
        feature_id: FeatureId,
        def: &SurfacingFeatureDefinition,
    ) -> Result<Self, String> {
        let tool = tool_kind_for_operation(def.operation())?;
        let mut session = Self::new(tool);
        session.editing_feature = Some(feature_id);
        hydrate_params_from_operation(&mut session, def.operation());
        let refs = def.input_refs();
        let mut picks = Vec::new();
        picks.extend(refs.body_refs.iter().cloned());
        picks.extend(refs.face_refs.iter().cloned());
        picks.extend(refs.sketch_curve_refs.iter().cloned());
        session.picked_inputs = picks;
        session.param_expressions = refs.parameter_expressions.clone();
        if let SurfacingOperation::Curve3D { curve, .. } = def.operation()
            && session.is_point_placement_curve_tool()
            && session.picked_inputs.is_empty()
        {
            session.placed_points = curve.control_points.clone();
        }
        // Keep pick_mode strict when inputs were picked or point-placed; allow editing legacy
        // ref-less features without forcing dummy picks.
        let has_inputs = !session.picked_inputs.is_empty() || !session.placed_points.is_empty();
        session.pick_mode = tool_requires_picks(tool) && has_inputs;
        Ok(session)
    }

    /// Set or clear a parametric expression on a scalar parameter of this session.
    pub fn set_param_expression(&mut self, key: &str, expression: String) -> Result<(), String> {
        let trimmed = expression.trim();
        if trimmed.is_empty() {
            self.param_expressions.remove(key);
            return Ok(());
        }
        if !self.params.contains_key(key) && !is_known_expression_alias(key) {
            return Err(format!(
                "set surfacing param expression: unknown parameter '{key}' for {:?}",
                self.tool
            ));
        }
        self.param_expressions
            .insert(key.to_string(), trimmed.to_string());
        Ok(())
    }

    /// Reset picks and editing target after `+ Apply and create new` while keeping options.
    pub fn reset_for_apply_and_new(&mut self) {
        self.editing_feature = None;
        self.picked_inputs.clear();
        self.placed_points.clear();
        self.last_snap_label = None;
        self.pick_mode = tool_requires_picks(self.tool);
    }
}

fn is_known_expression_alias(key: &str) -> bool {
    matches!(
        key,
        "crown"
            | "radius"
            | "distance"
            | "length"
            | "height"
            | "width"
            | "angle"
            | "angleRad"
            | "formFactor"
            | "smoothingFactor"
            | "magnitude"
            | "sizeX"
            | "sizeY"
            | "sizeZ"
            | "bottomRadius"
            | "topRadius"
            | "majorRadius"
            | "minorRadius"
    )
}

fn tool_kind_for_operation(op: &SurfacingOperation) -> Result<GuiSurfacingToolKind, String> {
    use GuiSurfacingToolKind as K;
    Ok(match op {
        SurfacingOperation::Skin { .. } => K::Skin,
        SurfacingOperation::Rail { .. } => K::Rail,
        SurfacingOperation::Square { .. } => K::Square,
        SurfacingOperation::Revolve { .. } => K::SurfaceRevolve,
        SurfacingOperation::PrimitivePlane { .. }
        | SurfacingOperation::PrimitiveCylinder { .. }
        | SurfacingOperation::PrimitiveSphere { .. }
        | SurfacingOperation::PrimitiveCone { .. }
        | SurfacingOperation::PrimitiveTorus { .. }
        | SurfacingOperation::PrimitiveCube { .. } => K::SurfacePrimitive,
        SurfacingOperation::SurfaceFillet { .. } => K::SurfaceFillet,
        SurfacingOperation::TrimSurface { .. } => K::TrimSurface,
        SurfacingOperation::UntrimSurface { .. } => K::UntrimSurface,
        SurfacingOperation::ExtendSurface { .. } => K::ExtendSurface,
        SurfacingOperation::AlignSurface { .. } => K::AlignSurface,
        SurfacingOperation::RebuildSurface { .. } => K::RebuildSurface,
        SurfacingOperation::FairSurface { .. } => K::FairSurface,
        SurfacingOperation::SubdSurface { .. } => K::SubdSurface,
        SurfacingOperation::CvSculpt { .. } => K::EditCvs,
        SurfacingOperation::Curve3D { kind, .. } => match kind {
            SurfacingCurveKind::CvCurve => K::CvCurve,
            SurfacingCurveKind::EditPointCurve => K::EditPointCurve,
            SurfacingCurveKind::BlendCurve => K::BlendCurve,
            SurfacingCurveKind::KeypointCurve => K::KeypointCurve,
            SurfacingCurveKind::CurveFillet => K::CurveFillet,
            SurfacingCurveKind::ReverseCurve => K::ReverseCurve,
            SurfacingCurveKind::RebuildCurve => K::RebuildCurve,
            SurfacingCurveKind::FairCurve => K::FairCurve,
            SurfacingCurveKind::PlanarizeCurve => K::PlanarizeCurve,
            SurfacingCurveKind::OffsetCurve => K::OffsetCurve,
            SurfacingCurveKind::SectionCurve => K::CvCurve,
        },
        SurfacingOperation::DeformSurface { kind, .. } => match kind {
            SurfacingDeformKind::LatticeFfd => K::LatticeFfd,
            SurfacingDeformKind::Bend => K::BendDeform,
            SurfacingDeformKind::Twist => K::TwistDeform,
            SurfacingDeformKind::Taper => K::TaperDeform,
            SurfacingDeformKind::Stretch => K::StretchDeform,
        },
        SurfacingOperation::MeshSurface { kind, .. } => match kind {
            SurfacingMeshKind::NurbsToMesh => K::NurbsToMesh,
            SurfacingMeshKind::MeshSmooth => K::MeshSmooth,
            SurfacingMeshKind::MeshReduce => K::MeshReduce,
            SurfacingMeshKind::MeshHoleFill => K::MeshHoleFill,
            SurfacingMeshKind::MeshOffset => K::MeshOffset,
            SurfacingMeshKind::FitNurbsFromMesh => K::FitNurbsFromMesh,
        },
        other => {
            return Err(format!(
                "edit surfacing feature: operation '{}' has no Properties editor mapping",
                other.browser_kind_name()
            ));
        }
    })
}

fn continuity_index(c: ContinuityOrder) -> f64 {
    match c {
        ContinuityOrder::G0Position | ContinuityOrder::FreeBoundary => 0.0,
        ContinuityOrder::G1Tangent | ContinuityOrder::ImpliedTangent => 1.0,
        ContinuityOrder::G2Curvature | ContinuityOrder::ImpliedCurvature => 2.0,
        ContinuityOrder::G3CurvatureRate => 3.0,
    }
}

fn flow_index(c: ContinuityOrder) -> f64 {
    match c {
        ContinuityOrder::G1Tangent => 1.0,
        ContinuityOrder::G2Curvature | ContinuityOrder::G3CurvatureRate => 2.0,
        _ => 0.0,
    }
}

fn hydrate_params_from_operation(session: &mut SurfacingToolSession, op: &SurfacingOperation) {
    let set = |s: &mut SurfacingToolSession, k: &str, v: f64| {
        if s.params.contains_key(k) && v.is_finite() {
            s.params.insert(k.to_string(), v);
        }
    };
    match op {
        SurfacingOperation::Skin { sections, options } => {
            set(session, "sections", sections.len().max(2) as f64);
            if let Some(opts) = options {
                match opts.crown {
                    SkinCrownMode::Off => set(session, "crown", 0.0),
                    SkinCrownMode::Proportional(v) => {
                        set(session, "crown_mode", 0.0);
                        set(session, "crown", v);
                    }
                    SkinCrownMode::Absolute(v) => {
                        set(session, "crown_mode", 1.0);
                        set(session, "crown", v);
                    }
                }
                set(
                    session,
                    "crown_flip",
                    if opts.crown_flip { 1.0 } else { 0.0 },
                );
                set(session, "crown_shape", opts.crown_shape);
                set(session, "crown_position", opts.crown_position);
                set(
                    session,
                    "explicit_control",
                    if opts.explicit_control { 1.0 } else { 0.0 },
                );
                set(
                    session,
                    "rebuild",
                    if opts.rebuild_spans.is_some() {
                        1.0
                    } else {
                        0.0
                    },
                );
                if let Some(spans) = opts.rebuild_spans {
                    set(session, "rebuild_spans", spans as f64);
                }
                set(
                    session,
                    "flow_control_start",
                    flow_index(opts.start_continuity),
                );
                set(session, "flow_control_end", flow_index(opts.end_continuity));
                set(
                    session,
                    "topology",
                    match opts.structure {
                        SurfaceStructureMode::MultipleSurfaces => 1.0,
                        SurfaceStructureMode::SingleSurface | SurfaceStructureMode::Bezier => 0.0,
                    },
                );
                set(session, "min_span", opts.min_span_length);
            }
        }
        SurfacingOperation::Rail {
            crown,
            continuity,
            parallel,
            ..
        } => {
            set(session, "crown", *crown);
            if let Some(c) = continuity {
                set(session, "continuity", continuity_index(*c));
            }
            set(
                session,
                "generation_mode",
                if *parallel { 1.0 } else { 0.0 },
            );
        }
        SurfacingOperation::Square {
            crown,
            boundary_continuity,
            ..
        } => {
            set(session, "crown", *crown);
            if let Some(c) = boundary_continuity {
                set(session, "boundary_continuity", continuity_index(*c));
            }
        }
        SurfacingOperation::Revolve { angle_rad, .. } => {
            set(session, "angle_deg", angle_rad.to_degrees());
        }
        SurfacingOperation::PrimitivePlane { width, height, .. } => {
            set(session, "primitive_kind", 0.0);
            set(session, "width", *width);
            set(session, "length", *height);
        }
        SurfacingOperation::PrimitiveCylinder { radius, height, .. } => {
            set(session, "primitive_kind", 1.0);
            set(session, "radius", *radius);
            set(session, "height", *height);
        }
        SurfacingOperation::PrimitiveSphere { radius, .. } => {
            set(session, "primitive_kind", 2.0);
            set(session, "radius", *radius);
        }
        SurfacingOperation::PrimitiveCone {
            bottom_radius,
            top_radius,
            height,
            ..
        } => {
            set(session, "primitive_kind", 3.0);
            set(session, "bottom_radius", *bottom_radius);
            set(session, "top_radius", *top_radius);
            set(session, "height", *height);
        }
        SurfacingOperation::PrimitiveTorus {
            major_radius,
            minor_radius,
            ..
        } => {
            set(session, "primitive_kind", 4.0);
            set(session, "major_radius", *major_radius);
            set(session, "minor_radius", *minor_radius);
        }
        SurfacingOperation::PrimitiveCube {
            size_x,
            size_y,
            size_z,
            ..
        } => {
            set(session, "primitive_kind", 5.0);
            set(session, "width", *size_x);
            set(session, "depth", *size_y);
            set(session, "height", *size_z);
        }
        SurfacingOperation::SurfaceFillet { spec } => {
            let mode = match spec.mode {
                SurfaceFilletMode::G0Chamfer => 0.0,
                SurfaceFilletMode::Circular => 1.0,
                SurfaceFilletMode::G1Tangent => 2.0,
                SurfaceFilletMode::Chordal => 3.0,
                SurfaceFilletMode::G2Curvature => 4.0,
                SurfaceFilletMode::G3Curvature => 5.0,
            };
            set(session, "section_mode", mode);
            set(session, "continuity", continuity_index(spec.continuity));
            set(session, "radius", spec.radius);
            set(session, "form_factor", spec.form_factor);
            set(session, "u_samples", spec.u_samples as f64);
            set(
                session,
                "flip_normal_a",
                if spec.flip_normal_a { 1.0 } else { 0.0 },
            );
            set(
                session,
                "flip_normal_b",
                if spec.flip_normal_b { 1.0 } else { 0.0 },
            );
        }
        SurfacingOperation::TrimSurface { keep, .. } => {
            let t = match keep {
                TrimKeepRegion::KeepInside => 0.0,
                TrimKeepRegion::KeepOutside => 1.0,
                TrimKeepRegion::Divide => 2.0,
            };
            set(session, "trim_type", t);
        }
        SurfacingOperation::UntrimSurface { face_index, .. } => {
            set(session, "face_index", *face_index as f64);
        }
        SurfacingOperation::ExtendSurface {
            edge,
            distance,
            mode,
            merge,
            ..
        } => {
            let m = match mode {
                ExtendMode::Linear => 0.0,
                ExtendMode::Extrapolate => 1.0,
                ExtendMode::Circular => 2.0,
                ExtendMode::AlongEdge | ExtendMode::Merge => 3.0,
            };
            let e = match edge {
                SurfaceBoundaryEdge::UMin => 0.0,
                SurfaceBoundaryEdge::UMax => 1.0,
                SurfaceBoundaryEdge::VMin => 2.0,
                SurfaceBoundaryEdge::VMax => 3.0,
            };
            set(session, "mode", m);
            set(session, "edge", e);
            set(session, "merge", if *merge { 1.0 } else { 0.0 });
            if let Some(d) = distance {
                set(session, "distance", *d);
            }
        }
        SurfacingOperation::AlignSurface {
            continuity,
            gap,
            options,
            ..
        } => {
            set(session, "continuity", continuity_index(*continuity));
            if let Some(g) = gap {
                set(session, "gap", *g);
            }
            if let Some(opt) = options {
                let m = match opt.modify {
                    AlignModifyMode::Project => 0.0,
                    AlignModifyMode::Edge => 1.0,
                };
                set(session, "modify", m);
                set(session, "tangent_scale", opt.tangent_scale);
                set(session, "curvature_scale", opt.curvature_scale);
            }
        }
        SurfacingOperation::RebuildSurface {
            u_degree,
            v_degree,
            u_spans,
            v_spans,
            non_rational,
            max_deviation,
            ..
        } => {
            set(session, "u_degree", *u_degree as f64);
            set(session, "v_degree", *v_degree as f64);
            set(session, "u_spans", *u_spans as f64);
            set(session, "v_spans", *v_spans as f64);
            set(
                session,
                "non_rational",
                if *non_rational { 1.0 } else { 0.0 },
            );
            set(session, "max_deviation", max_deviation.unwrap_or(0.0));
        }
        SurfacingOperation::FairSurface {
            smoothing_factor,
            iterations,
            lock_boundary,
            smooth_u,
            smooth_v,
            edge_influence,
            ..
        } => {
            set(session, "smoothing_factor", *smoothing_factor);
            set(session, "iterations", *iterations as f64);
            set(
                session,
                "lock_boundary",
                if *lock_boundary { 1.0 } else { 0.0 },
            );
            set(session, "smooth_u", if *smooth_u { 1.0 } else { 0.0 });
            set(session, "smooth_v", if *smooth_v { 1.0 } else { 0.0 });
            set(session, "edge_influence", *edge_influence);
        }
        SurfacingOperation::SubdSurface {
            subdiv_levels,
            edge_creases,
            ..
        } => {
            set(session, "subdiv_levels", *subdiv_levels as f64);
            if let Some(first) = edge_creases.first() {
                set(session, "crease_sharpness", first.sharpness);
            }
        }
        SurfacingOperation::CvSculpt { offsets, .. } => {
            if let Some(first) = offsets.first() {
                set(session, "u_index", first.u_index as f64);
                set(session, "v_index", first.v_index as f64);
                set(session, "delta_u", first.delta_uvn[0]);
                set(session, "delta_v", first.delta_uvn[1]);
                set(session, "delta_n", first.delta_uvn[2]);
            }
        }
        SurfacingOperation::DeformSurface {
            kind,
            magnitude,
            axis,
            range_min,
            range_max,
            lattice_counts,
            ..
        } => {
            let key = match kind {
                SurfacingDeformKind::LatticeFfd => "displacement",
                SurfacingDeformKind::Bend => "angle_deg",
                SurfacingDeformKind::Twist => "rate_deg",
                SurfacingDeformKind::Taper => "factor",
                SurfacingDeformKind::Stretch => "scale",
            };
            set(session, key, *magnitude);
            set(session, "axis", f64::from(*axis));
            set(session, "range_min", *range_min);
            set(session, "range_max", *range_max);
            if let Some([lu, lv, lw]) = lattice_counts {
                set(session, "lattice_u", *lu as f64);
                set(session, "lattice_v", *lv as f64);
                set(session, "lattice_w", *lw as f64);
            }
        }
        _ => {}
    }
}
