// SPDX-License-Identifier: GPL-2.0-only
//! Tangent Arc placement state: remembers the picked source curve endpoint and builds previews.
use super::SketchPlacementState;
use oblikovati_model::history::TangentCircle;
use oblikovati_model::sketch::{
    SketchEntityId, SketchPathMember, SketchPlacementBinding, SketchPlacementField,
    SketchPlacementGeometry, SketchPlacementMember, SketchPlacementRecipe,
};

/// The curve endpoint a tangent arc leaves and its outward tangent direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TangentArcSource {
    pub curve: SketchEntityId,
    pub vertex: SketchEntityId,
    pub position: [f64; 2],
    pub along: [f64; 2],
}

impl SketchPlacementState {
    pub(crate) fn tangent_awaits_start(&self) -> bool {
        self.tool == crate::SketchPlacementTool::TangentArc && self.tangent_source.is_none()
    }
    pub(crate) fn tangent_source(&self) -> Option<TangentArcSource> {
        self.tangent_source
    }
    pub(crate) fn begin_tangent_arc(&mut self, source: TangentArcSource) -> Result<(), String> {
        self.accepted.clear();
        self.accept_point(source.position)?;
        self.tangent_source = Some(source);
        self.repeated_click = false;
        self.preview = None;
        self.resolved_preview = None;
        Ok(())
    }
    pub(crate) fn mark_repeated_click(&mut self) {
        self.repeated_click = true;
        self.preview = None;
        self.resolved_preview = None;
    }
    pub(crate) fn clear_repeated_click(&mut self) {
        self.repeated_click = false;
    }
    pub(crate) fn set_tangent_preview(
        &mut self,
        start: [f64; 2],
        end: [f64; 2],
        circle: TangentCircle,
    ) {
        let radius = (start[0] - circle.center[0]).hypot(start[1] - circle.center[1]);
        self.preview = Some(SketchPlacementRecipe {
            points: vec![circle.center, start, end],
            members: vec![SketchPlacementMember {
                geometry: SketchPlacementGeometry::Path(SketchPathMember::Arc {
                    center: 0,
                    endpoints: [1, 2],
                    counter_clockwise: circle.counter_clockwise,
                }),
                centerline: self.formats.centerline,
                construction: self.formats.construction,
            }],
            relations: Vec::new(),
            fields: vec![SketchPlacementField {
                label: "Radius".into(),
                binding: SketchPlacementBinding::Radius(0),
                value: radius,
                witness: [circle.center, start],
            }],
            picked_points: Default::default(),
            circular_checks: Vec::new(),
        });
    }
    pub(crate) fn clear_tangent_preview(&mut self) {
        self.preview = None;
        self.resolved_preview = None;
    }
    pub(crate) fn set_cursor_point(&mut self, point: Option<[f64; 2]>) {
        self.cursor_point = point;
    }
}
