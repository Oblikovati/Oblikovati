// SPDX-License-Identifier: GPL-2.0-only
//! The place of a copy of an object: a mirror image, a scale, a rotation and a translation (#4405).
use super::{
    ObjectPivot,
    symmetry::SymmetryPlane,
    transform::{SurfacingTransform, transform_brep_body},
    uv_directions::{UvChange, change_uv_directions},
};
use crate::{feature::non_parametric_base::BrepBodyModel, vec3};
use serde::{Deserialize, Serialize};

const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The image of an object at a plane.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ObjectMirror {
    pub plane: SymmetryPlane,
    /// The change of U and V that keeps the normals on the outer side. Without it the normals of
    /// the image point to the inner side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normals: Option<UvChange>,
}

/// The place of a copy, relative to its source. The pivot is the origin of the part.
///
/// The scale comes first, then the rotations about X, Y and Z, and then the translation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ObjectPlacement {
    /// In cm.
    pub translation: [f64; 3],
    /// In degrees.
    pub rotation: [f64; 3],
    pub scale: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror: Option<ObjectMirror>,
}

impl Default for ObjectPlacement {
    fn default() -> Self {
        Self {
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            mirror: None,
        }
    }
}

impl ObjectPlacement {
    /// The place of copy number `count` in a row of copies: each value applies `count` times.
    ///
    /// # Example
    /// `let third = ObjectPlacement { translation: [1.0, 0.0, 0.0], ..Default::default() }.times(3);`
    pub fn times(&self, count: u32) -> Self {
        let sum = |values: [f64; 3]| values.map(|value| value * f64::from(count));
        let power = |factor: f64| (1..count).fold(factor, |product, _| product * factor);
        Self {
            translation: sum(self.translation),
            rotation: sum(self.rotation),
            scale: self.scale.map(power),
            mirror: self.mirror.clone(),
        }
    }

    /// This change about `pivot` in place of the origin of the part.
    ///
    /// # Example
    /// `let double = ObjectPlacement { scale: [2.0; 3], ..Default::default() }.about([1.0, 0.0, 0.0])?;`
    pub fn about(&self, pivot: [f64; 3]) -> Result<Self, String> {
        let turn = Self {
            translation: [0.0; 3],
            ..self.clone()
        };
        let turned = turn.place_point(pivot)?;
        let translation = vec3::add(self.translation, vec3::sub(pivot, turned));
        Ok(Self {
            translation,
            ..turn
        })
    }

    /// Where a point goes. The mirror has no effect on it.
    pub(crate) fn place_point(&self, point: [f64; 3]) -> Result<[f64; 3], String> {
        let origin = ObjectPivot::default();
        let mut steps = self.steps().into_iter();
        steps.try_fold(point, |at, step| step.apply_point(&origin, at))
    }

    /// Whether the scale makes an image. The direction U of each surface then turns, which keeps
    /// the normals on the outer side.
    ///
    /// # Example
    /// `assert!(!ObjectPlacement::default().reverses_u());`
    pub fn reverses_u(&self) -> bool {
        self.scale.iter().product::<f64>() < 0.0
    }

    /// The copy of `body` at this place.
    ///
    /// # Example
    /// `let copy = ObjectPlacement::default().place(&body)?;`
    pub fn place(&self, body: &BrepBodyModel) -> Result<BrepBodyModel, String> {
        let mut copy = match &self.mirror {
            Some(mirror) => mirrored(body, mirror)?,
            None => body.clone(),
        };
        for step in self.steps() {
            copy = transform_brep_body(&copy, &ObjectPivot::default(), step)?;
        }
        Ok(copy)
    }

    /// The steps that have an effect; a value without an effect must not change the last digits.
    fn steps(&self) -> Vec<SurfacingTransform> {
        let mut steps = Vec::new();
        if self.scale != [1.0; 3] {
            let factors = self.scale;
            steps.push(SurfacingTransform::NonProportionalScale { factors });
        }
        let turns = AXES.into_iter().zip(self.rotation);
        let turns = turns.filter(|(_, degrees)| *degrees != 0.0);
        steps.extend(turns.map(|(axis, degrees)| SurfacingTransform::RotateAxis {
            axis,
            angle_rad: degrees.to_radians(),
        }));
        if self.translation != [0.0; 3] {
            let delta = self.translation;
            steps.push(SurfacingTransform::Translate { delta });
        }
        steps
    }
}

/// The transform reverses U, which keeps the normals. This function undoes that, and then makes the
/// change that the user selected.
fn mirrored(body: &BrepBodyModel, mirror: &ObjectMirror) -> Result<BrepBodyModel, String> {
    let pivot = ObjectPivot::default();
    let mut image = transform_brep_body(body, &pivot, mirror.plane.to_transform())?;
    if mirror.normals == Some(UvChange::ReverseU) {
        return Ok(image);
    }
    change_uv_directions(&mut image, UvChange::ReverseU)?;
    if let Some(change) = mirror.normals {
        change_uv_directions(&mut image, change)?;
    }
    Ok(image)
}

#[cfg(test)]
#[path = "object_placement_tests.rs"]
mod tests;
