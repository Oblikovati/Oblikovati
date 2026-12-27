// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_solve::{ad::DualNumber, residual::ResidualError};
pub(super) fn alignment_residual(
    orientation: &DualNumber,
    quarter_turn: bool,
) -> Result<Vec<DualNumber>, ResidualError> {
    let target = if quarter_turn {
        std::f64::consts::FRAC_PI_2
    } else {
        0.0
    };
    // #3788: an unoriented axis repeats at pi; angle error retains a gradient at perpendicular seeds.
    let doubled = orientation.shifted(-target)?.scaled(2.0)?;
    Ok(vec![doubled.sin()?.atan2(&doubled.cos()?)?.scaled(0.5)?])
}
pub(super) fn pair_residual(
    variables: &[DualNumber],
    layouts: [super::axis_operand::AxisLayout; 2],
    perpendicular: bool,
) -> Result<Vec<DualNumber>, ResidualError> {
    let first = operand_angle(&variables[..layouts[0].width()], layouts[0])?;
    let second = operand_angle(&variables[layouts[0].width()..], layouts[1])?;
    alignment_residual(&second.minus(&first)?, perpendicular)
}
pub(super) fn operand_angle(
    variables: &[DualNumber],
    layout: super::axis_operand::AxisLayout,
) -> Result<DualNumber, ResidualError> {
    use super::axis_operand::AxisLayout;
    match layout {
        AxisLayout::Ellipse { major_axis } => ellipse_angle(&variables[0], major_axis),
        AxisLayout::Line => {
            let p0 = super::residual::point(variables, 0)?;
            let dir = super::residual::point(variables, 2)?.minus(&p0)?;
            let unit = super::line_residual::unit_direction(&dir)?;
            Ok(unit.components()[1].atan2(&unit.components()[0])?)
        }
    }
}

fn ellipse_angle(angle: &DualNumber, major_axis: bool) -> Result<DualNumber, ResidualError> {
    let shift = if major_axis {
        0.0
    } else {
        std::f64::consts::FRAC_PI_2
    };
    Ok(angle.shifted(shift)?)
}
#[cfg(test)]
#[path = "ellipse_axis/pairs_tests.rs"]
mod pair_tests;

#[cfg(test)]
#[path = "ellipse_axis_tests.rs"]
mod tests;
