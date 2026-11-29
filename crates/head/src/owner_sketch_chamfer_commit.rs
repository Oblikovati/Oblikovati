// SPDX-License-Identifier: GPL-2.0-only
//! Geometry and dimensional-constraint creation for 2D Sketch Chamfer.
#[path = "owner_sketch_chamfer_dims.rs"]
mod dims;

use super::super::super::*;
use super::{SketchChamferSession, SketchChamferState};
use crate::HeadSketchEdit;
use oblikovati_gui::GuiSketchChamferMethod;
use oblikovati_model::{
    history::{DocumentSnapshot, SketchCornerCreation},
    quantity::Dimension,
    sketch::{Sketch2D, SketchCornerSize, SketchEntityId, SketchLineEnd},
};

pub(super) const RANGE_WARNING: &str = "The expression evaluates out of the expected range.";

pub(super) struct ValidatedChamfer {
    pub(super) setbacks: [f64; 2],
    pub(super) first_expr: String,
    pub(super) second_expr: Option<String>,
    pub(super) angle_expr: Option<String>,
    pub(super) history_entry: String,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn commit_sketch_chamfer(
        &mut self,
        tool: &mut SketchChamferState,
        lines: [SketchEntityId; 2],
    ) -> Result<bool, String> {
        let session_cfg = self.sketch_memory.chamfer.clone();
        let edit = tool.edit;
        let (ends, bound, validated) = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let snapshot = session.snapshot();
            let geometry = snapshot
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let ends = matching_corner_ends(geometry, lines)?;
            let corner_angle = interior_corner_angle(geometry, lines, ends)?;
            let validated = match validate_chamfer_inputs(snapshot, &session_cfg, corner_angle) {
                Ok(v) => v,
                Err(_) => {
                    tool.warning = Some(RANGE_WARNING.into());
                    tool.first = None;
                    let _ = self.clear_geometric_picks(edit);
                    return Ok(true);
                }
            };
            let policy = oblikovati_model::sketch::SketchConstructionPolicy::default()
                .in_working_units(snapshot.parameters.units().working_scale())
                .map_err(|cause| cause.to_string())?;
            (ends, policy.maximum_point_residual, validated)
        };
        let create_dims = session_cfg.create_dimensions;
        let link_equal = session_cfg.equal_distance_link
            && session_cfg.method == GuiSketchChamferMethod::EqualDistance;
        let driver_override = if link_equal {
            tool.invocation_driver.clone()
        } else {
            None
        };
        let construction = self.sketch_formats.construction;
        let constructor = self.sketch_construction;
        let input = SketchCornerCreation {
            lines,
            ends,
            size: SketchCornerSize::ExtendedChamfer(validated.setbacks),
            construction,
        };
        let created_driver = self
            .files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Create sketch chamfer", |snapshot, ids| {
                let report = snapshot
                    .create_sketch_corner(edit.sketch, &input, &constructor, bound, ids)
                    .map_err(|cause| cause.to_string())?;
                if !create_dims {
                    return Ok(None);
                }
                dims::create_chamfer_dimensions(
                    snapshot,
                    edit.sketch,
                    &report,
                    session_cfg.method,
                    &validated,
                    driver_override.as_deref(),
                    ids,
                )
            })
            .map_err(|cause| cause.to_string())?;
        if tool.invocation_driver.is_none()
            && session_cfg.method == GuiSketchChamferMethod::EqualDistance
        {
            tool.invocation_driver = created_driver;
        }
        self.sketch_memory
            .chamfer
            .record_distance(&validated.history_entry);
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.sketch_chamfer_prompt(false);
        Ok(true)
    }

    pub(super) fn sketch_chamfer_corner_at_point(
        &self,
        edit: HeadSketchEdit,
        point_id: SketchEntityId,
    ) -> Result<Option<[SketchEntityId; 2]>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut incident = Vec::new();
        for line in geometry.lines() {
            if line
                .endpoints
                .iter()
                .any(|&ep| geometry.points_coincident(ep, point_id).unwrap_or(false))
            {
                incident.push(line.id);
            }
        }
        if incident.len() == 2 {
            Ok(Some([incident[0], incident[1]]))
        } else {
            Ok(None)
        }
    }
}

pub(super) fn evaluate_length_positive(snapshot: &DocumentSnapshot, expr: &str) -> Option<f64> {
    let q = snapshot
        .parameters
        .evaluate_scalar_expression(expr.trim(), Dimension::Length)
        .ok()?;
    (q.value.is_finite() && q.value > 0.0).then_some(q.value)
}

pub(super) fn evaluate_angle_valid(snapshot: &DocumentSnapshot, expr: &str) -> Option<f64> {
    let q = snapshot
        .parameters
        .evaluate_scalar_expression(expr.trim(), Dimension::Angle)
        .ok()?;
    (q.value.is_finite() && q.value > 0.0 && q.value < std::f64::consts::PI).then_some(q.value)
}

fn validate_chamfer_inputs(
    snapshot: &DocumentSnapshot,
    cfg: &SketchChamferSession,
    corner_angle: f64,
) -> Result<ValidatedChamfer, ()> {
    match cfg.method {
        GuiSketchChamferMethod::EqualDistance => {
            let d = evaluate_length_positive(snapshot, &cfg.distance).ok_or(())?;
            let formatted = format_history_length(snapshot, d);
            Ok(ValidatedChamfer {
                setbacks: [d, d],
                first_expr: normalize_length_expr(snapshot, &cfg.distance),
                second_expr: None,
                angle_expr: None,
                history_entry: formatted,
            })
        }
        GuiSketchChamferMethod::TwoDistances => {
            let d1 = evaluate_length_positive(snapshot, &cfg.distance1).ok_or(())?;
            let d2 = evaluate_length_positive(snapshot, &cfg.distance2).ok_or(())?;
            let formatted = format_history_length(snapshot, d1);
            Ok(ValidatedChamfer {
                setbacks: [d1, d2],
                first_expr: normalize_length_expr(snapshot, &cfg.distance1),
                second_expr: Some(normalize_length_expr(snapshot, &cfg.distance2)),
                angle_expr: None,
                history_entry: formatted,
            })
        }
        GuiSketchChamferMethod::DistanceAndAngle => {
            let d1 = evaluate_length_positive(snapshot, &cfg.distance).ok_or(())?;
            let theta = evaluate_angle_valid(snapshot, &cfg.angle).ok_or(())?;
            let sum = corner_angle + theta;
            if sum >= std::f64::consts::PI - 1e-9 || sum.sin().abs() <= 1e-12 {
                return Err(());
            }
            let d2 = d1 * theta.sin() / sum.sin();
            if !d2.is_finite() || d2 <= 0.0 {
                return Err(());
            }
            let formatted = format_history_length(snapshot, d1);
            Ok(ValidatedChamfer {
                setbacks: [d1, d2],
                first_expr: normalize_length_expr(snapshot, &cfg.distance),
                second_expr: None,
                angle_expr: Some(normalize_angle_expr(&cfg.angle)),
                history_entry: formatted,
            })
        }
    }
}

fn normalize_length_expr(snapshot: &DocumentSnapshot, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.parse::<f64>().is_ok() {
        let unit = snapshot
            .parameters
            .units()
            .preferred_name(Dimension::Length);
        format!("{trimmed} {unit}")
    } else {
        trimmed.to_string()
    }
}

fn normalize_angle_expr(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.parse::<f64>().is_ok() {
        format!("{trimmed} deg")
    } else {
        trimmed.to_string()
    }
}

fn format_history_length(snapshot: &DocumentSnapshot, value_cm: f64) -> String {
    let units = snapshot.parameters.units();
    let display = units.to_preferred(oblikovati_model::quantity::Quantity::new(
        value_cm,
        Dimension::Length,
    ));
    let unit = units.preferred_name(Dimension::Length);
    if (display - display.round()).abs() < 1e-6 {
        format!("{} {unit}", display.round() as i64)
    } else {
        format!("{display:.3} {unit}")
    }
}

fn matching_corner_ends(
    geometry: &Sketch2D,
    lines: [SketchEntityId; 2],
) -> Result<[SketchLineEnd; 2], String> {
    if lines[0] == lines[1] {
        return Err("Select two distinct lines".into());
    }
    let a = geometry
        .line(lines[0])
        .map_err(|cause| cause.to_string())?
        .endpoints;
    let b = geometry
        .line(lines[1])
        .map_err(|cause| cause.to_string())?
        .endpoints;
    for (i, pa) in a.into_iter().enumerate() {
        for (j, pb) in b.into_iter().enumerate() {
            if geometry
                .points_coincident(pa, pb)
                .map_err(|cause| cause.to_string())?
            {
                return Ok([
                    if i == 0 {
                        SketchLineEnd::First
                    } else {
                        SketchLineEnd::Last
                    },
                    if j == 0 {
                        SketchLineEnd::First
                    } else {
                        SketchLineEnd::Last
                    },
                ]);
            }
        }
    }
    Err("Selected lines must meet at a corner".into())
}

fn interior_corner_angle(
    geometry: &Sketch2D,
    lines: [SketchEntityId; 2],
    ends: [SketchLineEnd; 2],
) -> Result<f64, String> {
    let ray = |line_id: SketchEntityId, end: SketchLineEnd| -> Result<[f64; 2], String> {
        let eps = geometry
            .line(line_id)
            .map_err(|cause| cause.to_string())?
            .endpoints;
        let (c_idx, f_idx) = if end == SketchLineEnd::First {
            (0, 1)
        } else {
            (1, 0)
        };
        let c = geometry
            .point(eps[c_idx])
            .map_err(|cause| cause.to_string())?
            .position;
        let f = geometry
            .point(eps[f_idx])
            .map_err(|cause| cause.to_string())?
            .position;
        Ok([f[0] - c[0], f[1] - c[1]])
    };
    let r1 = ray(lines[0], ends[0])?;
    let r2 = ray(lines[1], ends[1])?;
    let cross = (r1[0] * r2[1] - r1[1] * r2[0]).abs();
    let dot = r1[0] * r2[0] + r1[1] * r2[1];
    Ok(cross.atan2(dot))
}
