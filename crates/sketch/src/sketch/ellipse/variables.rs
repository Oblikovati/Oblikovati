// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch::{Sketch2D, SketchEntityId, SketchError, variables::SketchVariable};
#[derive(Clone, Copy, Debug)]
pub(in crate::sketch) enum EllipseComponent {
    MajorRadius,
    MinorRadius,
    Orientation,
}
impl EllipseComponent {
    fn offset(self) -> usize {
        match self {
            Self::MajorRadius => 0,
            Self::MinorRadius => 1,
            Self::Orientation => 2,
        }
    }
}
pub(in crate::sketch) fn ellipse_variables(ellipse: SketchEntityId) -> [SketchVariable; 3] {
    [
        EllipseComponent::MajorRadius,
        EllipseComponent::MinorRadius,
        EllipseComponent::Orientation,
    ]
    .map(|component| SketchVariable::Ellipse { ellipse, component })
}
impl Sketch2D {
    pub(in crate::sketch) fn ellipse_column(
        &self,
        id: SketchEntityId,
        component: EllipseComponent,
    ) -> Result<usize, SketchError> {
        self.ellipses
            .iter()
            .position(|ellipse| ellipse.id() == id)
            .map(|index| {
                self.points.len() * 2 + self.circles.len() + index * 3 + component.offset()
            })
            .ok_or_else(|| {
                SketchError::Definition(format!(
                    "sketch ellipse {id:?}: expected an owned ellipse solver variable"
                ))
            })
    }
    pub(in crate::sketch) fn ellipse_values(&self) -> impl Iterator<Item = f64> + '_ {
        self.ellipses.iter().flat_map(|ellipse| {
            let [major, minor] = ellipse.radii();
            [major, minor, ellipse.orientation()]
        })
    }
    pub(in crate::sketch) fn apply_ellipse_values(
        &mut self,
        values: &[f64],
    ) -> Result<(), SketchError> {
        for (ellipse, values) in self.ellipses.iter_mut().zip(values.as_chunks::<3>().0) {
            *ellipse = ellipse
                .with_radii([values[0], values[1]])?
                .with_orientation(values[2])?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "variables_tests.rs"]
mod tests;
