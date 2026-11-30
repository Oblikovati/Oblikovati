// SPDX-License-Identifier: GPL-2.0-only
//! Dimensional constraint creation for 2D Sketch Chamfer.
use super::ValidatedChamfer;
use oblikovati_gui::GuiSketchChamferMethod;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::{
        DocumentSnapshot, RecipeReservations, SketchCornerCreationReport, SketchDimensionCreation,
    },
    sketch::{
        DistanceMeasure, MeasuredDimensionOperands, SeededDimensionOperands,
        SketchDimensionalConstraintCreation, SketchEntityId,
    },
};

#[allow(clippy::too_many_arguments)]
pub(super) fn create_chamfer_dimensions(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    report: &SketchCornerCreationReport,
    method: GuiSketchChamferMethod,
    validated: &ValidatedChamfer,
    driver_override: Option<&str>,
    ids: &mut RecipeReservations<'_>,
) -> Result<Option<String>, String> {
    let first_expr = driver_override.unwrap_or(&validated.first_expr).to_string();
    let first_dim = add_distance_dim(
        snapshot,
        sketch,
        report.entity,
        report.virtual_corners[0],
        report.trimmed[0],
        first_expr,
        0.18,
        ids,
    )?;
    match method {
        GuiSketchChamferMethod::EqualDistance => {
            let _ = add_distance_dim(
                snapshot,
                sketch,
                report.entity,
                report.virtual_corners[1],
                report.trimmed[1],
                first_dim.clone(),
                -0.18,
                ids,
            )?;
        }
        GuiSketchChamferMethod::TwoDistances => {
            if let Some(expr2) = &validated.second_expr {
                let _ = add_distance_dim(
                    snapshot,
                    sketch,
                    report.entity,
                    report.virtual_corners[1],
                    report.trimmed[1],
                    expr2.clone(),
                    -0.18,
                    ids,
                )?;
            }
        }
        GuiSketchChamferMethod::DistanceAndAngle => {
            if let Some(angle_expr) = &validated.angle_expr {
                let text_point = angle_text_point(snapshot, sketch, report)?;
                let created = snapshot
                    .create_sketch_dimension(
                        sketch,
                        &SketchDimensionCreation {
                            operands: SketchDimensionalConstraintCreation::Seeded(
                                SeededDimensionOperands::ThreePointAngle([
                                    report.trimmed[0],
                                    report.virtual_corners[0],
                                    report.trimmed[1],
                                ]),
                            ),
                            expression: angle_expr.clone(),
                            reference: false,
                            text_point: Some(text_point),
                        },
                        Default::default(),
                        ids,
                    )
                    .map_err(|cause| cause.to_string())?;
                snapshot
                    .own_corner_relation(sketch, report.entity, created.constraint)
                    .map_err(|cause| cause.to_string())?;
            }
        }
    }
    Ok(Some(first_dim))
}

#[allow(clippy::too_many_arguments)]
fn add_distance_dim(
    snapshot: &mut DocumentSnapshot,
    sketch: DocumentSketchId,
    owner: SketchEntityId,
    corner: SketchEntityId,
    trimmed: SketchEntityId,
    expression: String,
    offset: f64,
    ids: &mut RecipeReservations<'_>,
) -> Result<String, String> {
    let (measure, text_point) = {
        let geometry = snapshot
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let a = geometry
            .point(corner)
            .map_err(|cause| cause.to_string())?
            .position;
        let b = geometry
            .point(trimmed)
            .map_err(|cause| cause.to_string())?
            .position;
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len = dx.hypot(dy).max(1e-6);
        let nx = -dy / len;
        let ny = dx / len;
        let measure = if dy.abs() <= 1e-6 {
            DistanceMeasure::Horizontal
        } else if dx.abs() <= 1e-6 {
            DistanceMeasure::Vertical
        } else {
            DistanceMeasure::Aligned
        };
        let text = [
            0.5 * (a[0] + b[0]) + nx * offset,
            0.5 * (a[1] + b[1]) + ny * offset,
        ];
        (measure, text)
    };
    let created = snapshot
        .create_sketch_dimension(
            sketch,
            &SketchDimensionCreation {
                operands: SketchDimensionalConstraintCreation::Measured(
                    MeasuredDimensionOperands::Distance {
                        points: [corner, trimmed],
                        measure,
                    },
                ),
                expression,
                reference: false,
                text_point: Some(text_point),
            },
            Default::default(),
            ids,
        )
        .map_err(|cause| cause.to_string())?;
    snapshot
        .own_corner_relation(sketch, owner, created.constraint)
        .map_err(|cause| cause.to_string())?;
    Ok(created.parameter_name)
}

fn angle_text_point(
    snapshot: &DocumentSnapshot,
    sketch: DocumentSketchId,
    report: &SketchCornerCreationReport,
) -> Result<[f64; 2], String> {
    let geometry = snapshot
        .sketches
        .get(sketch)
        .map_err(|cause| cause.to_string())?
        .geometry();
    let v = geometry
        .point(report.trimmed[0])
        .map_err(|cause| cause.to_string())?
        .position;
    let c = geometry
        .point(report.virtual_corners[0])
        .map_err(|cause| cause.to_string())?
        .position;
    let t2 = geometry
        .point(report.trimmed[1])
        .map_err(|cause| cause.to_string())?
        .position;
    Ok([(v[0] + c[0] + t2[0]) / 3.0, (v[1] + c[1] + t2[1]) / 3.0])
}
