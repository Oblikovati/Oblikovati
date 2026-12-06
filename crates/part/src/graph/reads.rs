// SPDX-License-Identifier: GPL-2.0-only
//! Dependency footprint extraction from [`PartFeatureRecipe`] into [`FeatureReadFootprint`].

use super::kind::ScalarExpr;
use super::recipe::{PartFeatureRecipe, WorkPlaneRecipe, WorkPointRecipe};
use oblikovati_foundation::{
    DatumFeatureId, FeatureId, FeatureReadFootprint, FeatureReadKey, ParameterId, SketchId,
};

struct ReadCollector(Vec<FeatureReadKey>);

impl ReadCollector {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn sketch(&mut self, id: SketchId) {
        self.0.push(FeatureReadKey::Sketch(id.raw()));
    }

    fn feature(&mut self, id: FeatureId) {
        self.0
            .push(FeatureReadKey::Feature(DatumFeatureId(id.raw())));
    }

    fn opt_feature(&mut self, id: Option<FeatureId>) {
        if let Some(id) = id {
            self.feature(id);
        }
    }

    fn scalar(&mut self, expr: ScalarExpr) {
        if let Some(param) = expr.parameter_id() {
            self.0.push(FeatureReadKey::Parameter(param.raw()));
        }
    }

    fn opt_scalar(&mut self, expr: Option<ScalarExpr>) {
        if let Some(e) = expr {
            self.scalar(e);
        }
    }

    fn parameter(&mut self, id: ParameterId) {
        self.0.push(FeatureReadKey::Parameter(id.raw()));
    }

    fn finish(self) -> FeatureReadFootprint {
        FeatureReadFootprint::new(self.0, false)
    }
}

/// Extract exact attributed sketch, feature, and parameter reads from a [`PartFeatureRecipe`].
pub(crate) fn recipe_reads(recipe: &PartFeatureRecipe) -> FeatureReadFootprint {
    let mut c = ReadCollector::new();
    match recipe {
        PartFeatureRecipe::Extrude(r) => {
            c.sketch(r.sketch_id);
            c.scalar(r.distance);
            c.opt_scalar(r.taper_angle_rad);
            c.opt_feature(r.target_body);
        }
        PartFeatureRecipe::Revolve(r) => {
            c.sketch(r.sketch_id);
            c.scalar(r.angle_rad);
            c.opt_feature(r.target_body);
        }
        PartFeatureRecipe::Sweep(r) => {
            c.sketch(r.profile_sketch_id);
            c.opt_feature(r.target_body);
        }
        PartFeatureRecipe::Loft(r) => {
            r.section_sketches.iter().for_each(|&s| c.sketch(s));
            c.opt_feature(r.target_body);
        }
        _ => collect_modify_and_datum_reads(recipe, &mut c),
    }
    c.finish()
}

fn collect_modify_and_datum_reads(recipe: &PartFeatureRecipe, c: &mut ReadCollector) {
    match recipe {
        PartFeatureRecipe::Fillet(r) => {
            c.feature(r.target_body);
            c.scalar(r.radius);
        }
        PartFeatureRecipe::Chamfer(r) => {
            c.feature(r.target_body);
            c.scalar(r.distance);
        }
        PartFeatureRecipe::Hole(r) => {
            c.feature(r.target_body);
            c.scalar(r.diameter);
            c.scalar(r.depth);
            c.opt_scalar(r.counterbore_diameter);
            c.opt_scalar(r.counterbore_depth);
        }
        PartFeatureRecipe::Shell(r) => {
            c.feature(r.target_body);
            c.scalar(r.thickness);
        }
        PartFeatureRecipe::MoveBody(r) => {
            c.feature(r.target_body);
            r.translation.iter().for_each(|&e| c.scalar(e));
            if let Some((_, _, angle)) = r.rotation_axis {
                c.scalar(angle);
            }
        }
        PartFeatureRecipe::DeleteBody(r) => c.feature(r.target_body),
        PartFeatureRecipe::Combine(r) => {
            c.feature(r.base_body);
            r.tool_bodies.iter().for_each(|&b| c.feature(b));
        }
        _ => collect_pattern_datum_extended_reads(recipe, c),
    }
}

fn collect_pattern_datum_extended_reads(recipe: &PartFeatureRecipe, c: &mut ReadCollector) {
    match recipe {
        PartFeatureRecipe::Draft(r) => {
            c.feature(r.target_body);
            c.scalar(r.angle_rad);
        }
        PartFeatureRecipe::Split(r) => c.feature(r.target_body),
        PartFeatureRecipe::ThickenOffset(r) => {
            c.feature(r.target_body);
            c.scalar(r.thickness);
        }
        PartFeatureRecipe::Mirror(r) => c.feature(r.target_body),
        PartFeatureRecipe::RectangularPattern(r) => {
            c.feature(r.target_body);
            c.scalar(r.spacing_1);
            c.scalar(r.spacing_2);
        }
        PartFeatureRecipe::CircularPattern(r) => {
            c.feature(r.target_body);
            c.scalar(r.total_angle_rad);
        }
        PartFeatureRecipe::WorkPlane(r) => collect_work_plane_reads(r, c),
        PartFeatureRecipe::WorkAxis(_) => {}
        PartFeatureRecipe::WorkPoint(r) => collect_work_point_reads(r, c),
        PartFeatureRecipe::Extended(r) => {
            r.referenced_sketches.iter().for_each(|&s| c.sketch(s));
            r.referenced_features.iter().for_each(|&f| c.feature(f));
            r.referenced_parameters.iter().for_each(|&p| c.parameter(p));
        }
        _ => {}
    }
}

fn collect_work_plane_reads(recipe: &WorkPlaneRecipe, c: &mut ReadCollector) {
    match recipe {
        WorkPlaneRecipe::Offset {
            base_plane,
            distance,
            ..
        } => {
            c.opt_feature(*base_plane);
            c.scalar(*distance);
        }
        WorkPlaneRecipe::ParallelThroughPoint { base_plane, .. } => c.opt_feature(*base_plane),
        WorkPlaneRecipe::AtAngleAboutAxis { angle_rad, .. } => c.scalar(*angle_rad),
        _ => {}
    }
}

fn collect_work_point_reads(recipe: &WorkPointRecipe, c: &mut ReadCollector) {
    match recipe {
        WorkPointRecipe::Coordinates(coords) => coords.iter().for_each(|&e| c.scalar(e)),
        WorkPointRecipe::AtReference { source_feature, .. } => c.opt_feature(*source_feature),
    }
}
