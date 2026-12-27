// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn validate_ids(definition: &SketchRevolveDefinition) -> Result<(), SketchRevolveCause> {
    if definition.sketch.0 == 0 {
        let msg = format!(
            "sketch {:?}: expected a nonzero source identity",
            definition.sketch
        );
        return Err(SketchRevolveCause::Definition(msg));
    }
    if let Some(axis) = definition.axis
        && axis.0 == 0
    {
        let msg = format!("revolve axis {axis:?}: expected a nonzero sketch entity identity");
        return Err(SketchRevolveCause::Definition(msg));
    }
    Ok(())
}

pub(super) fn validate_sources(
    definition: &SketchRevolveDefinition,
) -> Result<(), SketchRevolveCause> {
    validate_ids(definition)?;
    if definition.direction == SketchRevolveDirection::Asymmetric
        && definition.second_angle.is_none()
    {
        return Err(SketchRevolveCause::Definition(
            "revolve asymmetric direction: expected a second angle".into(),
        ));
    }
    crate::feature::sketch_prism::validation::validate_selection(&definition.selection)
        .map_err(|cause| SketchRevolveCause::Definition(cause.to_string()))?;
    validate_angle(definition.angle)?;
    definition.second_angle.map_or(Ok(()), validate_angle)
}

fn validate_angle(angle: DatumAngle) -> Result<(), SketchRevolveCause> {
    if angle.parameter_id() == Some(0) {
        return Err(SketchRevolveCause::Definition(format!(
            "revolve angle {angle:?}: expected a nonzero parameter identity"
        )));
    }
    angle.validate_source().map_err(SketchRevolveCause::Angle)
}
