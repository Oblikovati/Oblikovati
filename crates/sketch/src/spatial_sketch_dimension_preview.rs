// SPDX-License-Identifier: GPL-2.0-only
//! Domain-owned preview metadata and `PropertyPanelSpec` sync for `Sketch3D.Dimension` (#4453).

use super::{SpatialSketch, SpatialSketchLine, connected_lines_shared_vertex_in};
use crate::sketch::SketchEntityId;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

/// Resolved `(name, is_angle, generated_expression, unit)` metadata for a 3D sketch dimension.
pub(crate) type SpatialDimensionPreviewTuple = (String, bool, String, &'static str);

impl SpatialSketch {
    /// Resolve `(name, is_angle, generated_expression, unit)` for `entities`.
    ///
    /// # Examples
    /// ```no_run
    /// fn preview(sketch: &oblikovati_sketch::Sketch3D) {
    ///     let _ = sketch.preview_dimension_for_entities(&[1]);
    /// }
    /// ```
    pub fn preview_dimension_for_entities(
        &self,
        entities: &[u64],
    ) -> Option<SpatialDimensionPreviewTuple> {
        let name = self.next_dimension_name();
        match entities {
            [id] => self.preview_single_dimension(name, SketchEntityId(*id)),
            [a, b] => self.preview_pair_dimension(name, SketchEntityId(*a), SketchEntityId(*b)),
            _ => None,
        }
    }

    /// Synchronize resolved 3D dimension metadata onto `spec` from the actual selected `entities`.
    ///
    /// # Examples
    /// ```no_run
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// fn sync(sketch: &oblikovati_sketch::Sketch3D, spec: &mut PropertyPanelSpec) {
    ///     sketch.sync_dimension_panel_spec(spec, &[1], true);
    /// }
    /// ```
    pub fn sync_dimension_panel_spec(
        &self,
        spec: &mut PropertyPanelSpec,
        entities: &[u64],
        update_expr: bool,
    ) {
        let driven = is_driven_toggle_checked(spec);
        let Some(section) = spec.sections.first_mut() else {
            return;
        };
        section
            .controls
            .retain(|c| !matches!(c.id(), "dimensionHeading" | "dimensionUnit"));
        if let Some((name, is_angle, expr, unit)) = self.preview_dimension_for_entities(entities) {
            section
                .controls
                .splice(0..0, dimension_banner_notes(driven, &name, unit));
            update_dimension_expression(&mut section.controls, is_angle, &expr, update_expr);
        }
    }

    fn preview_single_dimension(
        &self,
        name: String,
        id: SketchEntityId,
    ) -> Option<SpatialDimensionPreviewTuple> {
        if let Some(line) = self.lines.iter().find(|l| l.id == id) {
            let a = self.point_pos(line.endpoints[0])?;
            let b = self.point_pos(line.endpoints[1])?;
            return Some(linear_preview(name, crate::vec3::dist(a, b) * 10.0));
        }
        if let Some(arc) = self.arcs.iter().find(|a| a.id == id) {
            return Some(linear_preview(name, arc.radius * 10.0));
        }
        let circle = self.extended.circles.iter().find(|c| c.id == id)?;
        Some(linear_preview(name, circle.radius * 10.0))
    }

    fn preview_pair_dimension(
        &self,
        name: String,
        first: SketchEntityId,
        second: SketchEntityId,
    ) -> Option<SpatialDimensionPreviewTuple> {
        if first == second {
            return None;
        }
        if let (Some(l1), Some(l2)) = (self.find_line(first), self.find_line(second)) {
            let deg = self.measure_two_line_angle_deg(l1, l2)?;
            return Some((name, true, format!("{deg:.2} deg"), "deg"));
        }
        let (p1, p2) = (self.point_pos(first)?, self.point_pos(second)?);
        Some(linear_preview(name, crate::vec3::dist(p1, p2) * 10.0))
    }

    fn find_line(&self, id: SketchEntityId) -> Option<SpatialSketchLine> {
        self.lines.iter().find(|l| l.id == id).copied()
    }

    fn point_pos(&self, id: SketchEntityId) -> Option<[f64; 3]> {
        self.points.iter().find(|p| p.id == id).map(|p| p.position)
    }

    fn measure_two_line_angle_deg(
        &self,
        l1: SpatialSketchLine,
        l2: SpatialSketchLine,
    ) -> Option<f64> {
        let (u1, u2) = self.two_line_unit_rays(l1, l2)?;
        let deg = crate::vec3::dot(u1, u2)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees();
        Some(deg.clamp(1e-2, 179.99))
    }

    fn two_line_unit_rays(
        &self,
        l1: SpatialSketchLine,
        l2: SpatialSketchLine,
    ) -> Option<([f64; 3], [f64; 3])> {
        let recipe = self.recipe();
        if let Some((shared, o1, o2)) = connected_lines_shared_vertex_in(&recipe, l1, l2) {
            return Some((self.ray_between(shared, o1)?, self.ray_between(shared, o2)?));
        }
        Some((
            self.ray_between(l1.endpoints[0], l1.endpoints[1])?,
            self.ray_between(l2.endpoints[0], l2.endpoints[1])?,
        ))
    }

    fn ray_between(&self, from: SketchEntityId, to: SketchEntityId) -> Option<[f64; 3]> {
        unit_ray(self.point_pos(from)?, self.point_pos(to)?)
    }
}

pub(super) fn is_driven_toggle_checked(spec: &PropertyPanelSpec) -> bool {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .any(|c| matches!(c, PanelControlSpec::Toggle { id, checked: true, .. } if id == "driven"))
}

fn dimension_banner_notes(driven: bool, name: &str, unit: &str) -> [PanelControlSpec; 2] {
    let prefix = if driven {
        "Driven Dimension"
    } else {
        "Edit Dimension"
    };
    [
        PanelControlSpec::Note {
            id: "dimensionHeading".into(),
            text: format!("{prefix} : {name}"),
        },
        PanelControlSpec::Note {
            id: "dimensionUnit".into(),
            text: unit.into(),
        },
    ]
}

fn update_dimension_expression(
    controls: &mut [PanelControlSpec],
    is_angle: bool,
    generated_expr: &str,
    update_expr: bool,
) {
    let target = if is_angle {
        Dimension::Angle
    } else {
        Dimension::Length
    };
    let expr = update_expr.then_some(generated_expr);
    for control in controls {
        update_one_dim_expr(control, target, expr);
    }
}

fn update_one_dim_expr(control: &mut PanelControlSpec, target: Dimension, expr: Option<&str>) {
    let PanelControlSpec::QuantityInput {
        id,
        dimension,
        expression,
        ..
    } = control
    else {
        return;
    };
    if id == "expression" {
        *dimension = target;
        if let Some(next) = expr {
            *expression = next.into();
        }
    }
}

fn linear_preview(name: String, mm: f64) -> SpatialDimensionPreviewTuple {
    (name, false, format!("{mm:.6} mm"), "mm")
}

fn unit_ray(from: [f64; 3], to: [f64; 3]) -> Option<[f64; 3]> {
    let v = crate::vec3::sub(to, from);
    let len = crate::vec3::norm(v);
    (len.is_finite() && len > crate::tolerances::DIRECTION_TOL)
        .then(|| crate::vec3::scale(v, 1.0 / len))
}

#[cfg(test)]
#[path = "spatial_sketch_dimension_preview_tests.rs"]
pub(super) mod tests;
